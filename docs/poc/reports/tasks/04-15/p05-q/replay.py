"""Reproduce the historical inventory. Never queries a live account or emits identifiers."""
from collections import Counter
from datetime import datetime
from hashlib import sha256
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
TASKS = HERE.parents[1]
FROZEN = "45b6df6a3fc1df98ede3b4e9e713bb45fd6dd92be6a785670f3815dc8129b345"
WINDOWS = {"five_hour": 1794479400, "seven_day": 1794729600}
SOURCES = (
    "01-04/first-probes-20261112/REPORT.md",
    "01-04/remaining-probes-20261112/REPORT.md",
    "02-04/provider-checkpoint-20261115/PROGRESS.md",
    "02-05/step8-plan-20261117/RESUME_PLAN.md",
    "02-05/stage9-20261122/REPORT.md",
    "02-08/followup-watch-20261124/CHECKPOINT.md",
    "04-05/p05-r/REPORT.md",
)


def require(condition, field):
    if not condition:
        raise ValueError(field)


def check_event(event):
    # Test the subscription and overage states separately. Unknown input stops replay.
    info = event["rate_limit_info"]
    require(info["status"] == "allowed", "subscription status changed")
    require(info["overageStatus"] == "rejected" and info["isUsingOverage"] is False,
            "overage observation changed")
    for name, reset in WINDOWS.items():
        window = info["unifiedWindows"][name]
        require(window["status"] == "allowed" and window["resetsAt"] == reset, name)


def inventory():
    require(sha256((HERE / "FREEZE.md").read_bytes()).hexdigest() == FROZEN, "L03")
    sources = {}
    for name in SOURCES:
        sources[name] = sha256((TASKS / name).read_bytes()).hexdigest()
    first = TASKS / "01-04/first-probes-20261112/evidence"
    for source in ("P1.json", "P3-identity.json"):
        p = first / source
        sources[str(p.relative_to(TASKS))] = sha256(p.read_bytes()).hexdigest()
    identity = json.loads((first / "P3-identity.json").read_bytes())["comparison"]
    require(identity["aud"] == identity["sub"] == "same", "P3 subject comparison")
    overlap = json.loads((first / "P1.json").read_bytes())["rounds"]
    require(len(overlap) == 2 and all(x["claude_intervals_overlap"] is True
                                    and x["both_ok_with_issued_session"] is True for x in overlap), "P1")
    sessions = []
    pairs = []
    for batch, expected in (("first", 9), ("remaining", 26)):
        root = TASKS / f"01-04/{batch}-probes-20261112/evidence/attempts"
        files = sorted(root.glob("*/stdout.jsonl"))
        require(len(files) == expected, "changed archive")
        for path in files:
            record = path.with_name("meta.json").read_bytes()
            meta = json.loads(record)
            require(path.parent.name == f"{meta['attempt']:02}-{meta['probe']}-{meta['role']}",
                    "role/probe mismatch")
            start, end = (datetime.fromisoformat(meta[k]) for k in ("started_at", "ended_at"))
            require(start.tzinfo and end.tzinfo and start < end, "attempt interval")
            data = path.read_bytes()
            events = [x for x in map(json.loads, data.splitlines()) if x["type"] == "rate_limit_event"]
            if batch == "first":
                require(meta["rate_limit_events"] == events, "raw event mismatch")
                if meta["probe"] in ("P1", "P3"):
                    require(len(events) == 1 and meta["exit_code"] == 0, "incomplete pair")
                    pairs.append((meta["probe"], meta["role"]))
            else:
                require(meta["rate_limit_status"] == [x["rate_limit_info"]["status"] for x in events],
                        "recorded status mismatch")
            require(len(events) <= 1, "unexpected multiple events")
            for event in events:
                check_event(event)
            sessions.append(dict(stream=str(path.relative_to(TASKS)), sha256=sha256(data).hexdigest(),
                                 meta_sha256=sha256(record).hexdigest(),
                                 started_at=meta["started_at"], ended_at=meta["ended_at"],
                                 status="allowed" if events else "no_event"))
    require(pairs == [(p, r) for p in ("P1", "P1", "P3", "P3") for r in ("development", "guardrail")],
            "P1/P3 order")
    counts = Counter(s["status"] for s in sessions)
    require(counts == {"allowed": 34, "no_event": 1}, "unexpected total")
    return dict(scope="historical_only", totals=dict(counts), paired_windows=4,
                windows_reset_epoch=WINDOWS, sources=sources, attempts=sessions)


if __name__ == "__main__":
    actual = inventory()
    require(actual == json.loads((HERE / "inventory.json").read_bytes()), "archive differs from inventory")
    print("historical streams=35 allowed=34 no_event=1 paired_windows=4 source_reports=7 pair_records=2")
    print("No live observations assessed. P05-Q remains INCONCLUSIVE.")
