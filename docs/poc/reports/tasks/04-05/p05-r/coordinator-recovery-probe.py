#!/usr/bin/env python3
"""Exercise P05-R against a new PostgreSQL container and a real coordinator process."""
import argparse
import concurrent.futures
import hashlib
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile
import time


def wait_for(check, seconds=5):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if result := check():
            return result
        time.sleep(.03)
    raise AssertionError("fixture barrier timed out")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("coordinator", type=Path)
    parser.add_argument("spec_tool", type=Path)
    parser.add_argument("supervisor", type=Path)
    opts = parser.parse_args()
    root = Path(__file__).resolve().parents[6]
    docs = root / "docs/poc"
    manifest = docs / "Console_Coordinator_Sprints_v0.json"
    work = Path(tempfile.mkdtemp(prefix="ieo-p05-coordinator."))
    pg = f"ieo-p05-pg-{work.name.rsplit('.', 1)[-1]}"
    children = []
    coord = pg.replace("-pg-", "-coord-")
    role = pg.replace("-pg-", "-role-")
    network = pg.replace("-pg-", "-net-")
    image = "501b5c4a5fe4d01a2ef036cb6bed6b7b4c79be13a74bcc5d46bd10fb3687a54d"
    container_fixture = False
    coordination_config = work / "coord"
    coordination_config.mkdir()
    os.chmod(work, 0o700)
    database = None
    sha_a, sha_b = "1" * 40, "2" * 40
    env = os.environ.copy()
    env.pop("IEO_DB_URL", None)
    password = secrets.token_hex(24)
    (work / "db-password").write_text(password)
    tokens = {}
    principals = []
    for name, kind, scopes, role in [
        ("registrar", "service", ["sprints:register", "sprints:read", "coordinator:assign", "judge:verify"], None),
        ("reviewer", "user", ["review:semantic"], None),
        ("developer", "agent", ["agent:report", "checkpoint:report"], "development"),
    ]:
        token = tokens[name] = secrets.token_urlsafe(24)
        item = dict(name=name, kind=kind, scopes=scopes, repo_ids=["p05-fixture"],
                    token_sha256=hashlib.sha256(token.encode()).hexdigest())
        if role:
            item["role"] = role
        principals.append(item)
    (work / "tokens.json").write_text(json.dumps(dict(principals=principals)))

    def podman(*args, **kwargs):
        return subprocess.run(["podman", *args], check=True, text=True, **kwargs)

    def sql(statement):
        return podman("exec", pg, "psql", "-U", "p05", "-d", "p05", "-Atc", statement,
                      stdout=subprocess.PIPE).stdout.strip()

    def request(port, path, body=None, *, who="registrar", key=None):
        headers = {"Authorization": f"Bearer {tokens[who]}", "Content-Type": "application/json"}
        if key:
            headers["Idempotency-Key"] = key
        c = http.client.HTTPConnection("127.0.0.1", port, timeout=12)
        try:
            c.request("POST" if body is not None else "GET", path,
                      json.dumps(body) if body is not None else None, headers)
            r = c.getresponse()
            return r.status, json.loads(r.read())
        finally:
            c.close()

    def ready_http(port):
        try:
            return request(port, "/v0/health")[0] == 200
        except OSError:
            return False

    def start(label):
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        log = work / f"{label}.log"
        with log.open("w") as out:
            process = subprocess.Popen([
                str(opts.coordinator.resolve()), "serve", "--listen", f"127.0.0.1:{port}",
                "--tokens", str(work / "tokens.json"), "--manifest", str(manifest),
                "--policy", str(root / "contracts/judgment-policy-v0.json"),
            ], env=env, stdout=out, stderr=out)
        children.append(process)

        def ready():
            assert process.poll() is None, log.read_text()
            try:
                return request(port, "/v0/health")[0] == 200
            except OSError:
                return False
        wait_for(ready)
        return process, port, log

    def assign(generation, *, assignment="P05-A", target=sha_a, previous=None):
        return dict(repo_id="p05-fixture", role="development", assignment_id=assignment,
                    generation=generation, sprint_id="POC-01", sprint_revision=5, task_id="01-01",
                    target_sha=target, expected_current=previous)

    assignment_path = "/v0/coordinator/assignments"
    try:
        assert podman("info", "--format", "{{.Host.Security.Rootless}}",
                      stdout=subprocess.PIPE).stdout.strip() == "true"
        podman("network", "create", network, stdout=subprocess.DEVNULL)
        container_fixture = True
        podman("run", "--rm", "-d", "--pull=never", "--name", pg, "--network", network,
               "-p", "127.0.0.1::5432", "-v", f"{work}/db-password:/run/secrets/pg:ro,Z",
               "-e", "POSTGRES_USER=p05", "-e", "POSTGRES_DB=p05",
               "-e", "POSTGRES_PASSWORD_FILE=/run/secrets/pg", "docker.io/library/postgres:17-bookworm",
               stdout=subprocess.DEVNULL)
        database = pg
        wait_for(lambda: subprocess.run(
            ["podman", "exec", pg, "pg_isready", "-U", "p05", "-d", "p05"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0, 15)
        address = podman("port", pg, "5432/tcp", stdout=subprocess.PIPE).stdout.strip()
        env["IEO_DB_URL"] = f"postgresql://p05:{password}@{address}/p05"
        spec = json.loads(manifest.read_text())["sprints"][0]
        spec.update(registration_state="ready", target=dict(repo_id="p05-fixture",
                    repository_url="https://example.invalid/p05-fixture"),
                    limits=dict(elapsed_seconds=600, total_tokens=25000, correction_attempts=3,
                                unresolved_reason=None), unresolved_bindings=[])
        spec_file = work / "spec.json"
        spec_file.write_text(json.dumps(spec))
        spec["digest"] = subprocess.check_output(
            [str(opts.spec_tool.resolve()), "digest", str(spec_file)], text=True).strip()
        process, port, _ = start("initial")
        assert request(port, "/v0/sprints?mode=executable", spec, key="p05-registration")[0] == 201
        assert request(port, "/v0/sprints/POC-01/revisions/5/semantic-review",
                       dict(decision="passed", reason="fixture", digest=spec["digest"]), who="reviewer")[0] == 201

        # Exercise a real PID 1 and an armed pre-writer barrier in the HTTP worker.
        process.terminate()
        assert process.wait(timeout=10) == 0
        original = assign(0)
        for src, name in [(manifest, "manifest.json"), (work / "tokens.json", "tokens.json"),
                          (root / "contracts/judgment-policy-v0.json", "policy.json")]:
            (coordination_config / name).write_bytes(src.read_bytes())
        subprocess.run(["strip", "--strip-debug", "-o", str(coordination_config / "ieo-coord"),
                        str(opts.coordinator.resolve())], check=True)
        (coordination_config / "arm").touch()
        podman("run", "-d", "--pull=never", "--name", coord, "--network", network,
               "--read-only", "--security-opt", "no-new-privileges", "--cap-drop", "ALL",
               "--userns=keep-id", "-p", "127.0.0.1::8080", "-v", f"{coordination_config}:/fixture:Z",
               "-e", f"IEO_DB_URL=postgresql://p05:{password}@{pg}:5432/p05",
               "-e", "IEO_P05_RESPONSE_BARRIER=/fixture/arm",
               "--entrypoint", "/fixture/ieo-coord", image, "serve", "--listen", "0.0.0.0:8080",
               "--tokens", "/fixture/tokens.json", "--manifest", "/fixture/manifest.json",
               "--policy", "/fixture/policy.json", stdout=subprocess.DEVNULL)
        role_dir = work / "role"
        for folder in ["etc", "cred", "state/work/p05-fixture"]:
            (role_dir / folder).mkdir(parents=True)
        subprocess.run(["strip", "--strip-debug", "-o", str(role_dir / "ieo-supervisor"),
                        str(opts.supervisor.resolve())], check=True)
        (role_dir / "ieo-supervisor").chmod(0o555)
        (role_dir / "cred/adapter.sha256").write_text(
            hashlib.sha256(b"p05-adapter-fixture").hexdigest() + "\n")
        (role_dir / "cred/coordinator-token").write_text(tokens["developer"])
        (role_dir / "etc/supervisor.json").write_text(json.dumps(dict(
            role="development", repo="p05-fixture", state="/fixture/state",
            etc="/fixture/etc", cred="/fixture/cred", claude="/fixture/no-model",
            budget="02-04", quota_group_id="p05-fixture",
            share=dict(max_runs=2, total_seconds=120, billable_tokens=10000, cache_read_tokens=10000),
            checkpoint_central=dict(url=f"http://{coord}:8080",
                                    token_file="/fixture/cred/coordinator-token"))))
        podman("run", "--rm", "-d", "--pull=never", "--name", role, "--network", network,
               "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
               "--userns=keep-id", "-v", f"{role_dir}:/fixture:Z",
               "--entrypoint", "/fixture/ieo-supervisor", image, "serve", "--listen", "127.0.0.1:8080",
               "--config", "/fixture/etc/supervisor.json", stdout=subprocess.DEVNULL)

        def container_port():
            return int(podman("port", coord, "8080/tcp", stdout=subprocess.PIPE).stdout.rsplit(":", 1)[1])

        def role_request(url, token, body=None):
            args = ["--data-binary", json.dumps(body)] if body is not None else []
            proc = podman("exec", role, "curl", "-sS", "--max-time", "3",
                          "-w", "\n%{http_code}", "-H", f"Authorization: Bearer {token}",
                          "-H", "Content-Type: application/json", *args, url, stdout=subprocess.PIPE)
            raw, code = proc.stdout.rsplit("\n", 1)
            return int(code), json.loads(raw)

        def role_assignment():
            return role_request(f"http://{coord}:8080/v0/repos/p05-fixture/roles/development/assignment",
                                tokens["developer"])

        cport = container_port()
        wait_for(lambda: ready_http(cport))
        code, rec = role_assignment()
        assert code == 404 and rec["code"] == "NO_CURRENT_ASSIGNMENT", (code, rec)
        assert podman("exec", coord, "cat", "/proc/1/comm",
                      stdout=subprocess.PIPE).stdout.strip() == "ieo-coord"
        old_pid = podman("inspect", "--format", "{{.State.Pid}}", coord, stdout=subprocess.PIPE).stdout.strip()
        with socket.create_connection(("127.0.0.1", cport)) as client:
            body = json.dumps(original).encode()
            client.sendall((f"POST {assignment_path} HTTP/1.1\r\nHost: localhost\r\n"
                            f"Authorization: Bearer {tokens['registrar']}\r\n"
                            f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n"
                            "Connection: close\r\n\r\n").encode() + body)
            marker = coordination_config / "arm"
            wait_for(lambda: marker.read_text() == "committed; response not written\n")
            assert sql("SELECT count(*) FROM assignments WHERE assignment_id='P05-A'") == "1"
            client.settimeout(.25)
            try:
                raise AssertionError(f"unexpected response at barrier: {client.recv(1)!r}")
            except TimeoutError:
                pass
            podman("kill", "--signal", "KILL", coord, stdout=subprocess.DEVNULL)
            assert podman("wait", coord, stdout=subprocess.PIPE).stdout.strip() == "137"
        marker.unlink()
        podman("start", coord, stdout=subprocess.DEVNULL)
        cport = container_port()
        wait_for(lambda: ready_http(cport))
        new_pid = podman("inspect", "--format", "{{.State.Pid}}", coord, stdout=subprocess.PIPE).stdout.strip()
        assert int(old_pid) > 0 and int(new_pid) > 0 and old_pid != new_pid
        assert podman("exec", coord, "cat", "/proc/1/comm",
                      stdout=subprocess.PIPE).stdout.strip() == "ieo-coord"
        code, rec = role_assignment()
        assert code == 200 and rec["assignment_id"] == "P05-A" and rec["generation"] == 0, (code, rec)
        reconnect = dict(attempt_id="p05-reconnect", prompt="model-free fixture",
                         target_sha=sha_a, new_session_id="p05-unused",
                         coordinator=dict(assignment_id="P05-A", generation=0, sprint_id="POC-01",
                                          sprint_revision=5, spec_digest=spec["digest"],
                                          image_digest=f"sha256:{image}", profile_id="development",
                                          profile_revision=1),
                         limits=dict(timeout_ms=20000, billable_room=1000, cache_read_room=1000,
                                     grace_ms=1500))
        url = "http://127.0.0.1:8080/v0/role/reconnect"
        code, result = role_request(url, "p05-adapter-fixture", reconnect)
        assert code == 409 and result["code"] == "NOT_OBSERVED", (code, result)
        assert not list((role_dir / "state/runs").glob("*"))
        status, result = request(cport, assignment_path, original)
        assert status == 200 and result["outcome"] == "already_issued" and result["is_current"]
        assert sql("SELECT count(*) FROM assignments") == "1"
        assert sql("SELECT count(*) FROM assignment_heads") == "1"
        print(f"SIGKILL 137 at pre-write barrier: container PID 1 ({old_pid}->{new_pid}); "
              "role reattached to P05-A/0; no checkpoint, no spawn; duplicate active assignments=0", flush=True)
        podman("stop", coord, stdout=subprocess.DEVNULL)
        process, port, log = start("graceful")

        current = assign(1, target=sha_b, previous=dict(assignment_id="P05-A", generation=0))
        assert request(port, assignment_path, current)[0] == 201
        evidence = json.loads((docs / "reports/contract_examples/development_progress.json").read_text())
        evidence.update(event_id="p05-late-old-result", event_revision=1, sprint_id="POC-01",
                        sprint_revision=5, task_id="01-01", repo_id="p05-fixture",
                        assignment_id="P05-A", generation=0)
        evidence["body"]["target_sha"] = sha_a
        status, verdict = request(port, "/v0/coordinator/judgments",
                                  dict(repo_id="p05-fixture", sprint_id="POC-01",
                                       task_id="01-01", judgment_id="p05-current-verdict"))
        assert status == 201 and verdict["outcome"] == "not_accepted", (status, verdict)
        snapshot = "SELECT json_agg(judgments) FROM judgments; SELECT count(*) FROM outbox"
        before = sql(snapshot)
        status, result = request(port, "/v0/agent/reports", evidence, who="developer")
        assert status == 202 and result["disposition"] == "preserved_late"
        assert result["counts_for_current_judgment"] is False
        assert sql("SELECT generation FROM assignment_heads") == "1"
        assert sql(snapshot) == before
        print("generation 0 result preserved; generation 1 and judgment/outbox unchanged", flush=True)

        # Hold an assignment already in progress so the SIGTERM drain is observable.
        holder = subprocess.Popen(["podman", "exec", "-i", pg, "psql", "-U", "p05",
                                   "-d", "p05", "-qAt"], text=True,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        children.append(holder)
        holder.stdin.write("BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('registry',0));\n\\echo held\n")
        holder.stdin.flush()
        for line in holder.stdout:
            if line.strip() == "held":
                break
        expected = dict(assignment_id="P05-A", generation=1)
        with concurrent.futures.ThreadPoolExecutor(max_workers=1) as worker:
            old = worker.submit(request, port, assignment_path, assign(2, previous=expected))
            try:
                wait_for(lambda: sql("SELECT EXISTS(SELECT 1 FROM pg_locks WHERE locktype='advisory' AND NOT granted)") == "t")
                process.terminate()
                wait_for(lambda: "stopping (signal)" in log.read_text())
                status, result = request(port, assignment_path, assign(2, previous=expected))
                assert status == 503 and result["code"] == "COORDINATOR_STOPPING"
            finally:
                holder.stdin.write("ROLLBACK;\n\\q\n")
                holder.stdin.flush()
                holder.wait(timeout=5)
            status, result = old.result(timeout=12)
            assert status == 503 and result["code"] == "COORDINATOR_STOPPING"
        assert process.wait(timeout=10) == 0
        assert sql("SELECT count(*) FROM assignments WHERE generation>=2") == "0"
        _, port, _ = start("readback")
        status, result = request(port, assignment_path, current)
        assert status == 200 and result["outcome"] == "already_issued" and result["is_current"]
        assert sql("SELECT count(*) FROM assignments") == "2"
        print("SIGTERM: new assignments=0; pre-stop accepted result re-read without new state", flush=True)
        print(f"fixture_evidence={work}; model_calls=0")
    finally:
        for child in children:
            if child.poll() is None:
                child.kill()
                child.wait(timeout=5)
        if container_fixture:
            for name, label in [(coord, "container-coord"), (role, "container-role")]:
                with (work / f"{label}.log").open("w") as output:
                    subprocess.run(["podman", "logs", name], stdout=output, stderr=output)
            subprocess.run(["podman", "rm", "-f", "--ignore", role, coord], stdout=subprocess.DEVNULL)
            for fixture_binary in [coordination_config / "ieo-coord", work / "role/ieo-supervisor"]:
                fixture_binary.unlink(missing_ok=True)
        if database is not None:
            podman("stop", database, stdout=subprocess.DEVNULL)
        if container_fixture:
            podman("network", "rm", network, stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    main()
