"""Offline regression checks for PR #146 R2-1 and R2-2 on the saved evidence."""
from collections import Counter
from copy import deepcopy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from adjudicate import adjudicate, bootstrap


def require(raw, verdict):
    actual = adjudicate(raw)
    if actual != verdict:
        raise ValueError((actual, verdict))
    counts[actual] += 1


if __name__ == "__main__":
    evidence = json.loads(Path(__file__).with_name("raw.json").read_text())
    counts = Counter()
    require(evidence, "PASS")
    bootstrap(evidence)
    for hold in evidence["holds"]:
        original = hold.pop("attempts")
        require(evidence, "INVALID")
        for value in (None, False, 0, "", {}, "[]", [None], [{}]):
            hold["attempts"] = value
            require(evidence, "INVALID")
        hold["attempts"] = [deepcopy(evidence["attempts"][-1])]
        require(evidence, "FAIL")
        hold["attempts"] = original
    for row in evidence["attempts"]:
        value = row.pop("returned")
        require(evidence, "INVALID")
        row["returned"] = value
        for side in ("prior_state", "next_state"):
            state = row[side]
            for table in list(state):
                original = state.pop(table)
                require(evidence, "INVALID")
                for value in (None, {}, False, 0):
                    state[table] = value
                    require(evidence, "INVALID")
                state[table] = original
    require(evidence, "PASS")
    print(dict(counts))
