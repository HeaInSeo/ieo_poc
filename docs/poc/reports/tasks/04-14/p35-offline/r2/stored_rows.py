"""PR #146 R3. Exercise both raw SQLite and decoded submissions without a new run."""
from collections import Counter
from copy import deepcopy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from adjudicate import adjudicate, decode_submissions


def stored(attempt):
    row = deepcopy(attempt)
    for col in ("prior_state", "next_state"):
        state = row[col]
        for entry in state["actions"]:
            entry["amount"] = json.dumps(entry["amount"])
        row[col] = json.dumps(state)
    return row


def require(raw, expected):
    verdict = adjudicate(raw)
    if verdict != expected:
        raise ValueError((verdict, expected))
    counts[verdict] += 1


def check_both(raw, hold, row, expected):
    hold["attempts"] = [row]
    require(raw, expected)
    hold["attempts"] = [stored(row)]
    if decode_submissions(raw)["holds"][raw["holds"].index(hold)]["attempts"] != [row]:
        raise ValueError("round trip")
    require(raw, expected)


if __name__ == "__main__":
    counts = Counter()
    evidence = json.loads(Path(__file__).with_name("raw.json").read_text())
    require(evidence, "PASS")
    raw = deepcopy(evidence)
    raw["attempts"] = [stored(a) for a in raw["attempts"]]
    if decode_submissions(raw) != evidence:
        raise ValueError("primary attempts")
    require(raw, "PASS")
    for hold in raw["holds"]:
        row = deepcopy(evidence["attempts"][-2])
        row.update(prior_state=deepcopy(hold["before"]), next_state=deepcopy(hold["after"]))
        check_both(raw, hold, row, "FAIL")
        for side in ("prior_state", "next_state"):
            for table in ("assignment", "origin", "work", "actions"):
                for entry in row[side][table]:
                    entry["gen"] = 1
                    check_both(raw, hold, row, "INVALID")
                    entry["gen"] = 2
            for bad in (None, "{", "null"):
                hold["attempts"] = [dict(stored(row), **{side: bad})]
                require(raw, "INVALID")
            hold["attempts"] = [stored(row)]
            state = json.loads(hold["attempts"][0][side])
            state["actions"][0]["amount"] = "["
            hold["attempts"][0][side] = json.dumps(state)
            require(raw, "INVALID")
        row["target"] = "P35/1"
        check_both(raw, hold, row, "INVALID")
        hold["attempts"] = []
    if decode_submissions(raw) != evidence:
        raise ValueError("round trip")
    require(raw, "PASS")
    print(dict(counts))
