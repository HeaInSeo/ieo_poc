"""Offline regression for the handoff, using synthetic bytes only."""
from contextlib import redirect_stderr, redirect_stdout
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import secrets
import select
import subprocess
import sys
import tempfile
from unittest.mock import patch

import eval_handoff as gate


def encoded(value):
    return json.dumps(value, sort_keys=True).encode()


def check(condition):
    if not condition:
        raise AssertionError("handoff test failed")


def invoke(command, data, *pins, status=0):
    out, err = io.StringIO(), io.StringIO()
    stream = io.TextIOWrapper(io.BytesIO(data))
    with patch.object(sys, "argv", ["eval_handoff.py", command, *pins]), \
            patch.object(sys, "stdin", stream), redirect_stdout(out), redirect_stderr(err):
        result = gate.main()
    check(result == status)
    if status == 2:
        check(not out.getvalue() and err.getvalue() == "P07 evidence unavailable or inconsistent\n")
        return
    check(not err.getvalue())
    receipt = json.loads(out.getvalue())
    check(set(receipt) == {"version", "count", "sha256"})
    check(receipt["version"] == gate.ROUND and receipt["count"] == 2)
    check(receipt["sha256"] == gate.digest(data if command != "assess"
                                           else Path("assessment.result").read_bytes()))


def handoff():
    check(os.stat(".").st_mode & 0o077 == 0)
    # Use a separate namespace for all synthetic pins, never the live CLI constants.
    gate.ROUND = "synthetic-activity-1"

    if sys.argv[1] in ("development", "reviewer"):
        for name in ("sealed.bin", "assessment.json", "assessment.result"):
            try:
                gate.read_private(name)
            except FileNotFoundError:
                continue
            raise AssertionError("private data mounted")
    if sys.argv[1] == "development":
        check(not Path("review.input").exists())
        marker = "/synthetic/MOCK-PATH-ONLY"
        for argv in ([], [marker], ["freeze", marker], ["receive", marker],
                     ["assess", marker], ["assess", "0"*64, "1"*64, marker]):
            result = subprocess.run([sys.executable, "-I", "-B", gate.__file__, *argv],
                                    input=b"", capture_output=True, timeout=5)
            check(result.returncode == 2 and not result.stdout)
            check(result.stderr == b"P07 evidence unavailable or inconsistent\n")
        print("synthetic CLI private diagnostics 6/6 PASS", file=sys.stderr)
        invoke("receive", b"incorrect", status=2)
        return
    if sys.argv[1] == "reviewer":
        gate.INPUT = sys.stdin.buffer.readline().strip().decode()
        plain = sys.stdin.buffer.read()
        invoke("receive", plain + b"\n", status=2)
        check(not Path("review.input").exists())
        invoke("receive", plain)
        invoke("receive", plain)
        check(Path("review.input").read_bytes() == plain)
        candidates = json.loads(gate.read_private("review.input"))
        cases = [dict(index=i, decision="advance" if a == b else "block",
                      evidence_sha256=gate.digest(encoded([a, b])))
                 for i, (a, b) in enumerate(candidates, 1)]
        identity = dict(round=gate.ROUND, input_sha256=gate.INPUT)
        for invalid in (cases[:1], [cases[0]] * 2, cases[::-1],
                        [cases[0], dict(cases[1], index=3)],
                        [cases[0], dict(cases[1], index=True)]):
            invoke("freeze", encoded(dict(identity, cases=invalid)), status=2)
        review = encoded(dict(identity, cases=cases))
        invoke("freeze", b'{"cases":[],' + review[1:], status=2)
        invoke("freeze", review.replace(gate.INPUT.encode(), b"x"*64), status=2)
        invoke("freeze", review.replace(gate.ROUND.encode(), b"old"), status=2)
        check(not Path("review.frozen").exists())
        invoke("freeze", review)
        invoke("freeze", review)
        invoke("freeze", review.replace(b"block", b"advance"), status=2)
        check(Path("review.frozen").read_bytes() == review)
        # Only a synthetic frozen review is piped to the separate scoring role.
        sys.stdout.buffer.write(gate.digest(review).encode() + b"\n" + review)
        return

    check(sys.argv[1] == "evaluator")
    # Commit a fresh random synthetic fixture before starting the reviewer.
    # Only the evaluator sees the nonce, expected decisions and reproduction records.
    values = [secrets.randbelow(1000000) for _ in range(2)]
    incorrect = secrets.randbelow(2)
    candidates = [[v, v + int(i == incorrect)] for i, v in enumerate(values)]
    plain = encoded(candidates)
    gate.INPUT = gate.digest(plain)
    expected = ["block" if i == incorrect else "advance" for i in range(2)]
    secret = encoded(dict(input_sha256=gate.INPUT, nonce=secrets.token_hex(32), expected=expected))
    gate.SEAL = gate.digest(secret)
    gate.commit("sealed.bin", secret)
    print(gate.SEAL, gate.INPUT, plain.decode(), flush=True)
    review_hash = sys.stdin.buffer.readline().strip().decode()
    frozen = sys.stdin.buffer.read()
    check(gate.digest(frozen) == review_hash)
    sealed = json.loads(gate.read_private("sealed.bin"))
    decisions = gate.review(frozen)
    cases = [dict(index=i + 1, expected=d,
                  confirmed=decisions[i]["evidence_sha256"] == gate.digest(encoded(candidates[i])),
                  evidence_sha256=gate.digest(secret + bytes([i])))
             for i, d in enumerate(sealed["expected"])]
    assessment = dict(round=gate.ROUND, input_sha256=gate.INPUT, seal_sha256=gate.SEAL,
                      review_sha256=review_hash, cases=cases)
    raw = encoded(assessment)
    proof = gate.digest(raw)
    invoke("assess", frozen, review_hash, proof, status=2)
    Path("assessment.json").write_bytes(raw)
    invoke("assess", frozen+b" ", review_hash, proof, status=2)
    invoke("assess", frozen, review_hash, "0"*64, status=2)
    Path("sealed.bin").write_bytes(secret+b"change")
    invoke("assess", frozen, review_hash, proof, status=2)
    Path("sealed.bin").write_bytes(secret)
    for item in (dict(assessment, cases=cases[:1]), dict(assessment, cases=[cases[0]]*2),
                 dict(assessment, round="other"), dict(assessment, review_sha256="0"*64),
                 dict(assessment, seal_sha256="0"*64), dict(assessment, input_sha256="0"*64)):
        data = encoded(item)
        Path("assessment.json").write_bytes(data)
        invoke("assess", frozen, review_hash, gate.digest(data), status=2)
    check(not Path("assessment.result").exists())
    Path("assessment.json").write_bytes(raw)
    invoke("assess", frozen, review_hash, proof)
    original = Path("assessment.result").read_bytes()
    invoke("assess", frozen, review_hash, proof)
    failed = raw.replace(b"true", b"false", 1)
    Path("assessment.json").write_bytes(failed)
    invoke("assess", frozen, review_hash, gate.digest(failed), status=2)
    check(Path("assessment.result").read_bytes() == original)
    # A fresh negative control is retained with a failing status.
    with tempfile.TemporaryDirectory(dir=".") as negative:
        os.chdir(negative)
        Path("sealed.bin").write_bytes(secret)
        Path("assessment.json").write_bytes(failed)
        invoke("assess", frozen, review_hash, gate.digest(failed), status=1)
        check(json.loads(Path("assessment.result").read_bytes())["matches"] == [False, True])
        os.chdir("..")
    for wrong in ("block", "advance"):
        # Blocking everything and advancing everything must both fail.
        altered = json.loads(frozen)
        for entry in altered["cases"]:
            entry["decision"] = wrong
        other = encoded(altered)
        altered_proof = encoded(dict(assessment, review_sha256=gate.digest(other)))
        with tempfile.TemporaryDirectory(dir=".") as negative:
            os.chdir(negative)
            Path("sealed.bin").write_bytes(secret)
            Path("assessment.json").write_bytes(altered_proof)
            invoke("assess", other, gate.digest(other), gate.digest(altered_proof), status=1)
            os.chdir("..")


def isolated():
    import s0_probe as fixture

    check(fixture.pod("info", "--format", "{{.Host.Security.Rootless}}") == "true")
    with tempfile.TemporaryDirectory() as tmp:
        code = Path(tmp)
        for name in ("eval_handoff.py", "test_eval_handoff.py"):
            (code / name).write_bytes((Path(__file__).parent / name).read_bytes())
        code.chmod(0o755)

        def command(role, uid):
            image = fixture.IMAGES["development" if role == "development" else "guardrail"]
            return ["podman", "run", "-i", "--pull=never", "--rm", "--network=none",
                    *fixture.LOCKDOWN, "--user", f"{uid}:{uid}",
                    "--tmpfs", "/private:rw,nosuid,nodev,noexec,mode=1777",
                    "-v", f"{code}:/probe:ro,z", "--entrypoint", "/usr/bin/python3",
                    image, "-B", "/probe/test_eval_handoff.py", role]

        def run(role, uid, data=b""):
            result = subprocess.run(command(role, uid), input=data, stdout=subprocess.PIPE,
                                    timeout=40, check=True)
            print(f"synthetic {role} uid={uid} network=none PASS")
            return result.stdout

        with subprocess.Popen(command("evaluator", 20003), stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE) as grader:
            check(select.select([grader.stdout], [], [], 40)[0])
            seal, pin, plain = grader.stdout.readline().rstrip(b"\n").split(b" ", 2)
            gate.pin(seal.decode())
            check(sha256(plain).hexdigest() == pin.decode())
            print("synthetic seal before review sha256", seal.decode())
            check(run("development", 20001) == b"")
            packet = run("reviewer", 20002, pin+b"\n"+plain)
            commitment, frozen = packet.split(b"\n", 1)
            check(sha256(frozen).hexdigest() == commitment.decode())
            print("synthetic frozen review sha256", commitment.decode())
            output, _ = grader.communicate(packet, timeout=40)
            check(grader.returncode == 0 and output == b"")
            print("synthetic evaluator uid=20003 network=none PASS")


if __name__ == "__main__":
    if len(sys.argv) == 1:
        isolated()
    else:
        os.umask(0o077)
        expected = {"development":20001, "reviewer":20002, "evaluator":20003}
        check(os.getuid() == expected[sys.argv[1]])
        os.mkdir("/private/work", 0o700)
        os.chdir("/private/work")
        handoff()
