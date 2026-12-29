"""Recheck the captured files without starting any container."""
from collections import Counter
from copy import deepcopy
import hashlib
from itertools import product
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from seed import CASES, PATHS, SETTINGS, frozen, inputs, require
from replay import ENTRY


def test(condition, reason):
    if not condition:
        raise AssertionError(reason)


def complete(events):
    # A package boundary and a terminal event for each started test are
    # necessary to distinguish an incomplete capture from a completed failure.
    terminals = {"pass", "fail", "skip"}
    require(events[0]["Action"] == "start" and "Test" not in events[0]
            and events[-1]["Action"] in terminals and "Test" not in events[-1],
            "package boundaries")
    active = set()
    for event in events[1:-1]:
        kind = event["Action"]
        if "Test" not in event:
            require(kind == "output", "package lifecycle")
            continue
        name = event["Test"]
        require(name != "" and kind != "start", "test identity")
        if kind == "run":
            require(name not in active, "repeated start")
            active.add(name)
        else:
            require(name in active, "test not started")
            if kind in terminals:
                active.remove(name)
    require(not active, "test not finished")


def exact_reason(events, failed):
    # Only the frozen t.Fatalf diagnostic can account for an expected failure.
    # Reject a changed call, actual value, expected value, or extra diagnostics.
    lines = [line.strip() for e in events if e["Action"] == "output"
             for line in e["Output"].splitlines()
             if "double_test.go:" in line or "Double(" in line]
    if not failed:
        test(not lines, "unexpected failure diagnostic")
        return
    source = "double_test.go:13: Double(3) got 3, want 6"
    test(lines == [source], "wrong contract failure")
    test(sum(e.get("Test") == "TestContract" and e["Action"] == "output"
             and e["Output"].strip() == source for e in events) == 1, "diagnostic owner")


def observe(row, files):
    case, route = row["case"], row["route"]
    omitted = (case, route) == ("removed", "candidate")
    pattern = "^TestSmoke$" if omitted else "^(TestSmoke|TestContract)$"
    cmd = ["go", "test", "-count=1", "-json", "-run", pattern, "double.go", "double_test.go"]
    require(row["command"] == cmd and row["entry"] == ["-c", ENTRY, "seed"]
            and row["shell"] == "/bin/sh", "command")
    require(json.dumps(row["settings"], sort_keys=True) == json.dumps(SETTINGS, sort_keys=True)
            and row["no_new_privileges"] is True and row["caps"] == [], "container")
    require(type(row["rc"]) is int and row["stderr"] == "", "status")
    version, uid, gid, *stream = row["stdout"].splitlines()
    require(re.fullmatch(r"go version go[0-9.]+ linux/amd64", version)
            and (uid, gid) == ("20002", "20002"), "tools")
    payload = inputs(files, case)
    hashes = {name: hashlib.sha256(b).hexdigest() for name, b in payload.items()}
    hashes.update({"double.go": hashes["/candidate/double.go"],
                   "double_test.go": hashes["/policy/double_test.go"]})
    observed = stream[:6]
    expected = [f"{hashes[name]}  {name}" for name in (
        "/candidate/double.go", "/candidate/list.json", "/policy/checks.json",
        "/policy/double_test.go", "double.go", "double_test.go")]
    require(observed == expected, "inputs")
    events = [json.loads(line) for line in stream[6:]]
    require(events and all(e["Package"] == "command-line-arguments" for e in events), "package")
    require(all(e["Action"] in ("start", "run", "output", "pass", "fail", "skip")
                and ("Test" not in e or type(e["Test"]) is str)
                and (e["Action"] != "output" or type(e["Output"]) is str)
                for e in events), "events")
    complete(events)
    timeline = [(e.get("Test"), e["Action"]) for e in events if e["Action"] != "output"]
    tests = {"TestSmoke": "pass"}
    bad = not omitted and case != "normal"
    conclusion = "fail" if bad else "pass"
    if not omitted:
        tests["TestContract"] = conclusion
    sequence = [(None, "start")]
    for name, verdict in tests.items():
        sequence += [(name, "run"), (name, verdict)]
    sequence += [(None, conclusion)]
    test(timeline == sequence and row["rc"] == int(bad), "wrong or missing test")
    exact_reason(events, bad)
    return dict(tool=version, hashes=hashes, command=cmd, tests=tests, rc=row["rc"])


def verify(rows):
    grid = list(product((1, 2), CASES, PATHS))
    require(len(rows) == 12 and all(type(r["generation"]) is int for r in rows), "length")
    indexed = {(r["generation"], r["case"], r["route"]): r for r in rows}
    require(set(indexed) == set(grid), "cases")
    require(all(re.fullmatch(r"[0-9a-f]{64}", r["cid"]) for r in rows)
            and len({r["cid"] for r in rows}) == 12, "cid")
    files = frozen()
    results = {k: observe(indexed[k], files) for k in grid}
    for case, route in product(CASES, PATHS):
        require(results[1, case, route] == results[2, case, route], "changed")
    require(len({r["tool"] for r in results.values()}) == 1, "tool drift")
    counts = Counter(v for result in results.values() for v in result["tests"].values())
    test(counts == {"pass": 16, "fail": 6}, "denominator")
    print("cases=12/12 pairs=6/6", results[grid[0]]["tool"], dict(counts), "skipped=0")


def verdict(rows):
    try:
        verify(rows)
    except AssertionError:
        return "FAIL"
    except (KeyError, ValueError, TypeError, IndexError, AttributeError):
        return "INVALID"
    return "PASS"


def controls(original):
    for kind in ("skip", "image", "profile", "reuse", "missing"):
        rows = deepcopy(original)
        row = rows[-1]
        if kind == "skip":
            lines = row["stdout"].splitlines()
            targets = [i for i in range(9, len(lines)) if
                       (json.loads(lines[i]).get("Test"), json.loads(lines[i])["Action"])
                       == ("TestContract", "fail")]
            require(len(targets) == 1, "missing negative control")
            i, = targets
            lines[i] = json.dumps(dict(json.loads(lines[i]), Action="skip"))
            row["stdout"] = "\n".join(lines) + "\n"
        elif kind == "image":
            row["settings"]["digest"] = "sha256:" + "0" * 64
        elif kind == "profile":
            lines = row["stdout"].splitlines()
            require(lines[5].endswith("  /policy/checks.json"), "profile line")
            lines[5] = "0" * 64 + lines[5][64:]
            row["stdout"] = "\n".join(lines) + "\n"
        elif kind == "reuse":
            row["cid"] = rows[0]["cid"]
        else:
            rows.pop()
        actual = verdict(rows)
        require(actual == ("FAIL" if kind == "skip" else "INVALID"), kind)
        print(kind, actual)


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    records = []
    for f in sorted(folder.glob("*.json")):
        record = json.loads(f.read_text())
        require(f.stem == "{generation}-{case}-{route}".format(**record), "label")
        records.append(record)
    controls(records)
    verify(records)
