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
import signal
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
    opts = parser.parse_args()
    root = Path(__file__).resolve().parents[6]
    docs = root / "docs/poc"
    manifest = docs / "Console_Coordinator_Sprints_v0.json"
    work = Path(tempfile.mkdtemp(prefix="ieo-p05-coordinator."))
    pg = f"ieo-p05-pg-{work.name.rsplit('.', 1)[-1]}"
    children = []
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
        ("developer", "agent", ["agent:report"], "development"),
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
        podman("run", "--rm", "-d", "--pull=never", "--name", pg,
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

        # The coordinator can send into the relay, but no response is forwarded to the client.
        # Observe the committed row independently, then kill the coordinator before delivery.
        original = assign(0)
        with socket.socket() as relay, socket.create_connection(("127.0.0.1", port)) as upstream:
            relay.bind(("127.0.0.1", 0))
            relay.listen(1)
            client = socket.create_connection(relay.getsockname())
            try:
                with relay.accept()[0] as peer:
                    body = json.dumps(original).encode()
                    client.sendall((f"POST {assignment_path} HTTP/1.1\r\nHost: localhost\r\n"
                                    f"Authorization: Bearer {tokens['registrar']}\r\n"
                                    f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n"
                                    "Connection: close\r\n\r\n").encode() + body)
                    peer.settimeout(3)
                    forwarded = b""
                    while not forwarded.endswith(body):
                        data = peer.recv(65536)
                        assert data
                        forwarded += data
                    upstream.sendall(forwarded)
                    wait_for(lambda: sql("SELECT count(*) FROM assignments WHERE assignment_id='P05-A'") == "1")
                    process.kill()
                    assert process.wait(timeout=5) == -signal.SIGKILL
                assert client.recv(1) == b""
            finally:
                client.close()

        process, port, log = start("graceful")
        status, result = request(port, assignment_path, original)
        assert status == 200 and result["outcome"] == "already_issued" and result["is_current"]
        assert sql("SELECT count(*) FROM assignments") == "1"
        assert sql("SELECT count(*) FROM assignment_heads") == "1"
        print("SIGKILL: original assignment recovered; duplicate active assignments=0", flush=True)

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
        if database is not None:
            podman("stop", database, stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    main()
