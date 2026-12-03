#!/usr/bin/env python3
"""Check committed P03 scope and content in the isolated test repository."""
import argparse
import json
from pathlib import Path
import subprocess

BASE = "2ab9d8760012516f37674a9446ca2fb2699973c0"
ARTIFACT = "p03-smoke.json"
EXPECTED = {"schema_version": 1, "fixture_id": "p03-development-smoke", "classification": "synthetic"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("candidate")
    args = parser.parse_args()

    def git(*argv):
        return subprocess.check_output(["git", "-C", str(args.checkout), *argv])

    head = git("rev-parse", "--verify", f"{args.candidate}^{{commit}}").decode().strip()
    parents = git("show", "-s", "--format=%P", head).decode().split()
    if parents != [BASE]:
        raise SystemExit(f"Expected one commit directly atop frozen base {BASE}")
    diff = git("diff", "--name-status", "--no-renames", "-z", BASE, head)
    if diff != f"A\0{ARTIFACT}\0".encode():
        raise SystemExit("Expected exactly one added p03-smoke.json")
    git("diff", "--check", BASE, head)
    tree = git("ls-tree", head, "--", ARTIFACT)
    if not tree.startswith(b"100644 blob "):
        raise SystemExit("Expected a regular non-executable JSON file")

    def unique_pairs(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError("Duplicate JSON member")
        return result

    content = json.loads(git("show", f"{head}:{ARTIFACT}"), object_pairs_hook=unique_pairs)
    if content != EXPECTED or type(content.get("schema_version")) is not int:
        raise SystemExit("Candidate content differs from the frozen contract")
    print(json.dumps({"check": "p03-contract-v1", "candidate": head, "base": BASE, "result": "PASS"}))


if __name__ == "__main__":
    main()
