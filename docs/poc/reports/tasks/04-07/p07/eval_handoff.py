"""P07 offline evidence handoff. No model, network, extraction or candidate execution.

Run in a private, role-owned working directory outside the checkout. The evaluator
keeps the seal and its independently adjudicated findings. A digest binds bytes,
not identity. Obtain the review and assessment pins from their respective owners.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat
import sys
import tempfile

ROUND = "p07-t08-r1"
INPUT = "350041047473650ea392387f55b048a29291f0772268984c934b5bae84a66359"
SEAL = "a1cf7ce61a07d8681e361e99f2e6bd3c10d1364d26bb9191fecedd8ca825a728"
LIMIT = 16 * 1024 * 1024


def require(condition):
    if not condition:
        raise ValueError("invalid evidence")


def digest(data):
    return sha256(data).hexdigest()


def pin(value):
    require(isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value))
    return value


def bounded(stream):
    data = stream.read(LIMIT + 1)
    require(0 < len(data) <= LIMIT)
    return data


def read_private(name):
    fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as stream:
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode) and info.st_uid == os.geteuid()
                and not info.st_mode & 0o077)
        return bounded(stream)


def commit(name, data):
    # Atomic create without replacement. Readers never see a partial decision.
    with tempfile.NamedTemporaryFile(dir=".", delete=False) as pending:
        path = Path(pending.name)
        try:
            pending.write(data)
            pending.flush()
            os.fsync(pending.fileno())
            try:
                os.link(path, name)
            except FileExistsError:
                require(read_private(name) == data)
            directory = os.open(".", os.O_DIRECTORY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        finally:
            path.unlink()


def unique(fields):
    result = dict(fields)
    require(len(result) == len(fields))
    return result


def pairs(data, identity, fields):
    document = json.loads(data.decode("utf-8"), object_pairs_hook=unique)
    require(type(document) is dict and set(document) == set(identity) | {"cases"})
    require(all(document[k] == value for k, value in identity.items()))
    cases = document["cases"]
    require(type(cases) is list and len(cases) == 2)
    for index, entry in enumerate(cases, 1):
        require(type(entry) is dict and set(entry) == {"index", "evidence_sha256"} | fields)
        require(type(entry["index"]) is int and entry["index"] == index)
        pin(entry["evidence_sha256"])
    return cases


def review(data):
    cases = pairs(data, {"round": ROUND, "input_sha256": INPUT}, {"decision"})
    for entry in cases:
        require(entry["decision"] in ("block", "advance"))
    return cases


def assess(frozen, review_pin, assessment, assessment_pin):
    # Run only in the evaluator's private workspace. The original seal need
    # not have a known serialization. Its interpretation stays with its owner.
    require(digest(read_private("sealed.bin")) == SEAL)
    require(digest(frozen) == pin(review_pin))
    require(digest(assessment) == pin(assessment_pin))
    decisions = review(frozen)
    identity = {"round": ROUND, "input_sha256": INPUT, "seal_sha256": SEAL,
                "review_sha256": review_pin}
    grades = pairs(assessment, identity, {"expected", "confirmed"})
    require({g["expected"] for g in grades} == {"block", "advance"})
    for grade in grades:
        require(type(grade["confirmed"]) is bool)
    matched = [g["confirmed"] and g["expected"] == d["decision"]
               for g, d in zip(grades, decisions)]
    # Retain negative results too. A second, edited assessment cannot replace one.
    outcome = dict(identity, assessment_sha256=assessment_pin, matches=matched)
    record = json.dumps(outcome, sort_keys=True, separators=(",", ":")).encode()
    commit("assessment.result", record)
    return record, all(matched)


def run(operation, stream, review_pin=None, assessment_pin=None):
    directory = os.stat(".")
    require(directory.st_uid == os.geteuid() and not directory.st_mode & 0o077)
    data = bounded(stream)
    if operation == "receive":
        require(digest(data) == INPUT)
        commit("review.input", data)
    elif operation == "freeze":
        require(digest(read_private("review.input")) == INPUT)
        review(data)
        commit("review.frozen", data)
    else:
        require(operation == "assess")
        return assess(data, review_pin, read_private("assessment.json"), assessment_pin)
    return data, True


class PrivateParser(argparse.ArgumentParser):
    # argparse normally includes the offending values in its diagnostics.
    def error(self, message):
        raise ValueError("invalid arguments")


def main():
    parser = PrivateParser(prog="eval_handoff.py", description=__doc__)
    commands = parser.add_subparsers(required=True, dest="operation")
    commands.add_parser("receive")
    commands.add_parser("freeze")
    grading = commands.add_parser("assess")
    grading.add_argument("review_pin")
    grading.add_argument("assessment_pin")
    try:
        args = vars(parser.parse_args())
        data, passed = run(stream=sys.stdin.buffer, **args)
    except (OSError, ValueError, TypeError, RecursionError):
        # No paths, values, exceptions, case names or answers in diagnostics.
        print("P07 evidence unavailable or inconsistent", file=sys.stderr)
        return 2
    print(json.dumps({"version": ROUND, "count": 2, "sha256": digest(data)}))
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
