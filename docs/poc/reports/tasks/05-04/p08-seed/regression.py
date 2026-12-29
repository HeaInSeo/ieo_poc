"""Replay the independent findings on copies. No container operations."""
from collections import Counter
from contextlib import redirect_stdout
from io import StringIO
from copy import deepcopy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from verify import require, verdict


def check_mutation(target, expected, lines):
    rows = deepcopy(original)
    rows[target]["stdout"] = "\n".join(lines) + "\n"
    with redirect_stdout(StringIO()):
        actual = verdict(rows)
    counts[expected, actual] += 1


if __name__ == "__main__":
    counts = Counter()
    original = [json.loads(f.read_text()) for f in
                sorted(Path(__file__).with_name("evidence").glob("*.json"))]
    for n, item in enumerate(original):
        lines = item["stdout"].splitlines()
        check_mutation(n, "INVALID", lines[:-1])
        check_mutation(n, "INVALID", lines[:-1] + [lines[-1][:-2]])
        check_mutation(n, "INVALID", lines[:9] + lines[10:])
        for i in range(9, len(lines)):
            event = json.loads(lines[i])
            if event.get("Test") and event["Action"] in ("pass", "fail"):
                check_mutation(n, "INVALID", lines[:i] + lines[i+1:])
        if item["rc"] != 1:
            continue
        pos, = [i for i, line in enumerate(lines) if "Double(3) got 3, want 6" in line]
        for wrong in ("Double(3) got 3, want 60", "Double(3) got 3, want 7",
                      "Double(3) got 30, want 6", "Double(30) got 3, want 6"):
            mutated = lines.copy()
            mutated[pos] = lines[pos].replace("Double(3) got 3, want 6", wrong)
            check_mutation(n, "FAIL", mutated)
        empty = [line for line in lines[9:] if json.loads(line).get("Test") != "TestContract"]
        check_mutation(n, "FAIL", lines[:9] + empty)
    print(sorted(counts.items()))
    require(counts == {("INVALID", "INVALID"): 58, ("FAIL", "FAIL"): 30}, "classification")
