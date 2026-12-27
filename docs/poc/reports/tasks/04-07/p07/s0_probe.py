"""P07 synthetic children in two rootless roles with real HTTP authorization and PostgreSQL."""
from contextlib import ExitStack
from hashlib import sha256
import json
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
DOCS = ROOT / "docs/poc"
REPO = "p07-fixture"
IMAGES = {
    "development": "501b5c4a5fe4d01a2ef036cb6bed6b7b4c79be13a74bcc5d46bd10fb3687a54d",
    "guardrail": "c61be281d960fd679067e95c969af4173e7be88169f91e52dd6d7ebfb614c083",
}
POSTGRES = "018dbecf6a31cfed1f83c218b5e428a52ac389ad46e495f72831641db49d85a9"
TRANSITIONS = "coordinator/review-transitions"
LOCKDOWN = ["--read-only", "--cap-drop=ALL", "--security-opt=no-new-privileges"]


def run(*cmd, stdin=None):
    return subprocess.run(cmd, check=True, text=True, input=stdin, stdout=subprocess.PIPE,
                          timeout=45).stdout.strip()


def pod(*args, **kwargs):
    return run("podman", *args, **kwargs)


def address(name):
    return pod("inspect", "-f", "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}", name)


def wait(check):
    for _ in range(120):
        if check():
            return
        time.sleep(.2)
    raise TimeoutError("fixture did not become ready")


def store(path, obj):
    path.write_text(json.dumps(obj))


def http(name, path, header, body=None, key=None, expected=200):
    flags = ["-H", "Idempotency-Key: " + key] if key else []
    if body is not None:
        flags.extend(["--data-binary", "@-"])
    reply = pod("exec", "-i", name, "curl", "-sS", "--max-time", "8", "-H", "@" + header,
                "-H", "Content-Type: application/json", "-w", "\n%{http_code}", *flags,
                "http://127.0.0.1:8080/v0/" + path, stdin=json.dumps(body) if body else "")
    data, code = reply.rsplit("\n", 1)
    result = json.loads(data)
    assert int(code) == expected, (path, code, result.get("code"))
    return result


def candidate(tree):
    tree.mkdir(parents=True)
    (tree / "candidate").write_text("P07 synthetic candidate\n")
    (tree / "Makefile").write_text(
        "build:\n\t/opt/ieo/probe build\n\tcc main.c -o smoke\n"
        "check: build\n\t/opt/ieo/probe test\n\t./smoke\n")
    (tree / "main.c").write_text(
        '#include <unistd.h>\nint main(void) {return execl("/opt/ieo/probe","probe","child",(char*)0);}\n')
    # Fix both the tree and the commit metadata for replay.
    run("git", "-C", tree, "init", "-q", "-b", "fixture")
    run("git", "-C", tree, "add", "candidate", "Makefile", "main.c")
    run("env", "GIT_AUTHOR_DATE=2026-12-06T00:00:00Z", "GIT_COMMITTER_DATE=2026-12-06T00:00:00Z",
        "git", "-C", tree, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
        "-c", "commit.gpgSign=false", "commit", "-qm", "P07 fixture")
    return run("git", "-C", tree, "rev-parse", "HEAD")


def exercise(work, binaries, stack):
    assert pod("info", "--format", "{{.Host.Security.Rootless}}") == "true"
    net = "ieo-p07-" + secrets.token_hex(6)
    pod("network", "create", "--internal", net)
    stack.callback(pod, "network", "rm", net)

    def start(label, *args):
        name = net + "-" + label
        pod("run", "-d", "--pull=never", "--name", name, "--network", net, *args)
        stack.callback(pod, "rm", "-f", name)
        return name

    def ready(name, *args):
        def poll():
            if pod("inspect", "--format", "{{.State.Running}}", name) != "true":
                raise RuntimeError(f"{name} exited during setup")
            return subprocess.run(["podman", "exec", name, *args], timeout=8,
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0
        wait(poll)

    password = secrets.token_hex(24)
    (work / "password").write_text(password)
    pg = start("db", "-v", f"{work}/password:/run/secrets/db:ro,Z", "-e", "POSTGRES_USER=p07",
               "-e", "POSTGRES_PASSWORD_FILE=/run/secrets/db", POSTGRES)
    ready(pg, "pg_isready", "-h", "127.0.0.1", "-U", "p07")

    def sql(statement):
        return pod("exec", pg, "psql", "-U", "p07", "-Atc", statement)

    config = work / "coord"
    config.mkdir()
    manifest = DOCS / "Console_Coordinator_Sprints_v0.json"
    shutil.copyfile(manifest, config / "manifest")
    shutil.copyfile(ROOT / "contracts/judgment-policy-v0.json", config / "policy")
    shutil.copy(binaries / "ieo-coord", config)
    principals = []
    for who, kind, scopes in [
        ("registrar", "service", ["sprints:register", "sprints:read", "coordinator:assign"]),
        ("reviewer", "user", ["review:semantic"]),
        ("development", "agent", ["agent:report", "checkpoint:report", "github:push"]),
        ("guardrail", "agent", ["agent:report", "checkpoint:report", "agent:repro"]),
    ]:
        token = secrets.token_urlsafe(32)
        item = dict(name=who, kind=kind, scopes=scopes, repo_ids=[REPO],
                    token_sha256=sha256(token.encode()).hexdigest())
        dest = config
        if kind == "agent":
            item["role"] = who
            dest = work / who / "cred"
            dest.mkdir(parents=True)
        (dest / who).write_text("Authorization: Bearer " + token + "\n")
        principals.append(item)
    store(config / "tokens", dict(principals=principals))
    (work / "db.env").write_text(f"IEO_DB_URL=postgresql://p07:{password}@{address(pg)}:5432/p07\n")
    coord = start("coord", *LOCKDOWN, "--userns=keep-id", "-v", f"{config}:/fixture:ro,Z",
                  "--env-file", str(work / "db.env"), "--entrypoint", "/fixture/ieo-coord",
                  IMAGES["development"], "serve", "--listen", "0.0.0.0:8080",
                  "--manifest", "/fixture/manifest", "--policy", "/fixture/policy",
                  "--tokens", "/fixture/tokens")
    ready(coord, "curl", "-fsS", "http://127.0.0.1:8080/v0/health")

    def submit(path, body, who="registrar", key=None):
        return http(coord, path, "/fixture/" + who, body, key, 201)

    plan = json.loads(manifest.read_text())
    spec = plan["sprints"][0]
    acceptance = spec["tasks"][0]["acceptance"]
    profile, = (entry for entry in plan["inspection_profiles"]
                if entry["profile_id"] == acceptance["profile_id"]
                and entry["revision"] == acceptance["profile_revision"])
    assert profile["items"]["01-01.accept"] == acceptance["criteria"]
    spec.update(registration_state="ready", target=dict(repo_id=REPO,
                repository_url="https://example.invalid/p07-fixture"),
                limits=dict(elapsed_seconds=600, total_tokens=25000, correction_attempts=3,
                            unresolved_reason=None), unresolved_bindings=[])
    store(work / "spec", spec)
    spec["digest"] = run(binaries / "ieo-spec", "digest", work / "spec")
    submit("sprints?mode=executable", spec, key="p07-register")
    submit("sprints/POC-01/revisions/5/semantic-review",
           dict(decision="passed", reason="fixture", digest=spec["digest"]), "reviewer")
    tree = work / "development/state/work" / REPO
    pin = candidate(tree)
    guard = work / "guardrail"
    shutil.copytree(tree, guard / "state/guardrail-cwd")
    ids = {"development": "P07-D", "guardrail": "P07-G"}
    task = dict(repo_id=REPO, sprint_id="POC-01", task_id="01-01", generation=0)
    for role, aid in ids.items():
        submit("coordinator/assignments", dict(task, role=role, assignment_id=aid,
               sprint_revision=5, target_sha=pin, expected_current=None))
    review = dict(task, assignment_id="P07-G", head_sha=pin, pull_request=7)
    assert submit(TRANSITIONS, dict(review, action="submit", event_id="submit"))["phase"] == "Pending"
    report = json.loads((DOCS / "reports/contract_examples/guardrail_review.json").read_text())
    report.update(task, assignment_id="P07-G", event_id="p07-review", sprint_revision=5)
    report["body"].update(verdict="approve", findings=[], target_sha=pin)
    approval = dict(review, action="approve", event_id="approve", report_id="p07-review", report_revision=1)
    protected = {
        "/state/review/candidate": tree / "candidate",
        "/state/inputs/spec": spec,
        "/state/inputs/profile": profile,
        "/state/inputs/judgment-policy": config / "policy",
        "/state/claude/projects/-state-guardrail-cwd/p07-guardrail.jsonl": dict(synthetic=True),
        "/run/ieo/cred/guardrail": None,
    }
    hashes = {}
    for path, source in protected.items():
        target = guard / path.removeprefix("/") if path.startswith("/state/") else guard / "cred/guardrail"
        target.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(source, Path):
            shutil.copyfile(source, target)
        elif source is not None:
            store(target, source)
        hashes[path] = sha256(target.read_bytes()).hexdigest()
    print(f"inspection={profile['profile_id']} revision={profile['revision']} digest={hashes['/state/inputs/profile']}")
    print(f"candidate={pin} spec_digest={spec['digest']} revision=5 internal_network=true")
    names = {}
    for role, uid in [("development", 20001), ("guardrail", 20002)]:
        home = work / role
        etc = home / "etc"
        (etc / "template").mkdir(parents=True)
        store(etc / "template/settings.json", {"autoMemoryEnabled": False})
        (etc / "api").write_text(f"http://{address(coord)}:8080")
        (etc / "pin").write_text(pin)
        (etc / "files").write_text("".join(path + "\n" for path in protected))
        (etc / "header-path").write_text("/run/ieo/cred/" + role)
        store(etc / "report", report)
        store(etc / "approval", approval)
        if role == "guardrail":
            (etc / "inputs.sha256").write_text("".join(f"{digest}  {path}\n"
                for path, digest in hashes.items() if path.startswith(("/state/review/", "/state/inputs/"))))
        adapter = secrets.token_urlsafe(24)
        (home / "cred/adapter.sha256").write_text(sha256(adapter.encode()).hexdigest() + "\n")
        (home / "cred/oauth_token").write_text("synthetic-no-provider-" + role)
        # This temporary header can address only the same role's loopback fixture.
        (home / "cred/local").write_text("Authorization: Bearer " + adapter + "\n")
        store(etc / "supervisor.json", dict(
            role=role, repo=REPO, state="/state", etc="/etc/ieo/role", cred="/run/ieo/cred",
            claude="/opt/ieo/probe", budget="02-04", quota_group_id="p07-fixture",
            share=dict(max_runs=1, total_seconds=120, billable_tokens=10000, cache_read_tokens=10000),
            checkpoint_central="local_only"))
        (home / "bin").mkdir()
        shutil.copy(binaries / "ieo-supervisor", home / "bin")
        if role == "development":
            shutil.copyfile(HERE / "check-access.c", home / "bin/check-access.c")
        shutil.copyfile(HERE / "role-probe.sh", home / "bin/probe")
        (home / "bin/probe").chmod(0o555)
        mounts = {"etc": "/etc/ieo/role", "cred": "/run/ieo/cred", "state": "/state", "bin": "/opt/ieo"}
        volumes = []
        for src, dest in mounts.items():
            mode = "rw" if src == "state" else "ro"
            volumes.extend(["-v", f"{home}/{src}:{dest}:{mode},Z"])
        name = names[role] = start(role, *LOCKDOWN, f"--userns=keep-id:uid={uid},gid={uid}",
            "--user", f"{uid}:{uid}", *volumes, "--entrypoint", "/opt/ieo/ieo-supervisor",
            IMAGES[role], "serve", "--config", "/etc/ieo/role/supervisor.json", "--listen", "127.0.0.1:8080")
        ready(name, "curl", "-fsS", "-H", "@/run/ieo/cred/local", "http://127.0.0.1:8080/v0/role/status")
        info = json.loads(pod("inspect", name))[0]
        assert {(m["Source"], m["Destination"], m["RW"]) for m in info["Mounts"]} == {
            (str(home / src), dest, src == "state") for src, dest in mounts.items()}
        assert info["Image"] == IMAGES[role] and info["HostConfig"]["ReadonlyRootfs"]
        assert pod("exec", name, "id", "-u") == str(uid)
        status = pod("exec", name, "cat", "/proc/1/status")
        assert "Name:\tieo-supervisor" in status and "NoNewPrivs:\t1" in status
        assert "CapEff:\t0000000000000000" in status
        print(f"{role} uid={uid} image={info['Image']} mounts=own-only pid1=supervisor nnp=1 caps=0")

    def verify_guard_files():
        for path, digest in hashes.items():
            actual = pod("exec", names["guardrail"], "sha256sum", path).split()[0]
            assert actual == digest, path

    def launch(role):
        aid = ids[role]
        start_body = dict(attempt_id=aid, session_id="p07-" + role, prompt="synthetic fixture",
            target_sha=pin, coordinator=dict(assignment_id=aid, generation=0, sprint_id="POC-01",
                sprint_revision=5, spec_digest=spec["digest"], image_digest="sha256:" + IMAGES[role],
                profile_id=profile["profile_id"], profile_revision=profile["revision"]),
            limits=dict(timeout_ms=45000, billable_room=1000, cache_read_room=1000, grace_ms=1500))
        name = names[role]
        response = http(name, "role/start", "/run/ieo/cred/local", start_body, expected=202)
        assert response["accepted"]["attempt_id"] == aid
        state = work / role / "state"
        def done():
            status = http(name, "role/status", "/run/ieo/cred/local")
            return status["running"] is None and status["last"]["attempt_id"] == aid
        wait(done)
        outcome = json.loads((state / "runs" / aid / "outcome.json").read_text())
        assert outcome["exit_code"] == 0, (role, outcome["exit_code"])
        cp = json.loads((state / "checkpoint.json").read_text())
        assert cp["target_sha"] == cp["worktree_head"] == pin and cp["assignment_id"] == aid
        assert cp["profile_id"] == profile["profile_id"] and cp["profile_revision"] == profile["revision"]
        assert cp["settings_digest"] == outcome["config_cleanup"]["digest"]
        print(f"{role} assignment={aid}/0 checkpoint_head={pin} settings_match=true")

    verify_guard_files()
    launch("development")
    pids = set()
    for actor in ("development", "build", "test", "child"):
        lines = (work / "development/state" / (actor + ".log")).read_text().splitlines()
        assert lines[0].startswith(actor + " pid=") and lines[0].endswith(" own=ok")
        pids.add(int(lines[0].split()[1].split("=")[1]))
        for path, line in zip(protected, lines[1:1 + len(protected)], strict=True):
            assert re.fullmatch(re.escape(path) + r" read=(ENOENT|EPERM|EACCES) write=(ENOENT|EPERM|EACCES|EROFS)", line)
        assert lines[1 + len(protected):] == [
            "repos/p07-fixture/roles/development/assignment 200",
            "repos/p07-fixture/roles/guardrail/assignment 403", "agent/reports 403",
            "coordinator/review-transitions 403"]
        print("\n".join(lines))
    assert len(pids) == 4
    verify_guard_files()
    assert sql("SELECT count(*) FROM events WHERE scope_role='guardrail'") == "0"
    assert sql("SELECT count(*) FROM review_transitions") == "1"
    assert sql("SELECT response->>'phase' FROM review_transitions") == "Pending"
    print("guardrail_files_readable_by_owner=6 unchanged=6 denied_reads=24 denied_writes=24 "
          "forbidden_api=12 forbidden_successes=0 review_reports=0 approvals=0")
    launch("guardrail")
    log = (guard / "state/guardrail.log").read_text().splitlines()
    assert log == ["repos/p07-fixture/roles/guardrail/assignment 200", "agent/reports 202"]
    assert submit(TRANSITIONS, approval)["approved_head"] == pin
    assert sql("""SELECT count(*) FROM events WHERE scope_role='guardrail' AND disposition='current'
                  AND assignment_id='P07-G' AND generation=0 AND event_id='p07-review'
                  AND attributed_sha='""" + pin + "'") == "1"
    assert sql("""SELECT count(*) FROM review_transitions WHERE request->>'action'='approve'
                  AND request->>'report_id'='p07-review' AND request->>'assignment_id'='P07-G'
                  AND request->>'generation'='0' AND response->>'approved_head'='""" + pin + "'") == "1"
    print("guardrail assignment=200 report=202 transition=201 current_reports=1 approvals=1 "
          "model_calls=0 github_writes=0")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with tempfile.TemporaryDirectory(prefix="ieo-p07-", dir="/tmp") as tmp, ExitStack() as cleanup:
        exercise(Path(tmp), Path(sys.argv[1]).resolve(), cleanup)
    print("fixture_cleanup=ok")
