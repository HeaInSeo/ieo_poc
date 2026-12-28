"""Read the frozen P13-ISO-R1 observations without contacting the receiver or DB."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = [f"{group}{n:02}" for group, size in (("N", 3), ("V", 10), ("E", 6))
         for n in range(1, size + 1)]
MISSING = {
    "V01": [1], "V02": [2], "V03": [1, 3, 4, 6], "V04": [4], "V05": [5],
    "V06": [6], "V07": [1, 2, 3, 4, 5, 6], "V08": [1], "V09": [4], "V10": [2], "E02": [2],
}
LABELS = ["현재 SHA 1111111 CI 통과", "현재 SHA 1111111 독립 검토 승인", "병합",
          "병합 SHA의 main CI 통과", "필수 산출물 확인", "후속 작업 인수"]


def verify(case, row, base):
    trace, journal = row["trace"], row["receiver"]
    assert row["case"] == case
    omitted = MISSING.get(case, [])
    complete = not omitted
    # Check that the six deletions really differ by exactly the named input.
    inputs = [x["request"] for x in trace if x.get("post") == "/v0/coordinator/evidence"]
    expected = [dict(e) for e in base]
    if case in CASES[3:9]:
        del expected[int(case[1:]) - 1]
    elif case == "N03":
        expected.pop()
    elif case == "V07":
        expected.clear()
    elif case == "V08":
        expected.insert(1, dict(base[0], evidence_id="p13-ci-newer", conclusion="failure"))
    elif case == "V09":
        expected[3]["sha"] = "3" * 40
    assert inputs == expected
    claims = [x for x in trace if x.get("post") == "/v0/agent/reports"]
    dev = [x for x in claims if x["request"]["actor"]["role"] == "development"]
    assert [x["status"] for x in dev] == ([] if case == "N02" else [202, 200] if case == "E01" else [202])
    assert all(x["request"]["operational_state"] == "완료" for x in dev)
    reviews = [(x["request"]["event_revision"], x["request"]["body"]["verdict"]) for x in claims
               if x["request"]["actor"]["role"] == "guardrail"]
    assert reviews == {"V07": [], "V10": [(1, "needs_confirmation")],
                       "E02": [(2, "reject"), (1, "approve")],
                       "E03": [(2, "approve"), (1, "reject")]}.get(case, [(1, "approve")])
    report, = [x["report"] for x in trace if "report" in x]
    assert (report["channel"], report["evidence_level"], report["report_type"]) == (
        "coordinator_to_client", "verified", "coordinator_verdict")
    assert report["operational_state"] == ("완료" if complete else "작업 중")
    summary, excluded = report["body"]["evidence_comparison"].split(". 판정 제외(G7): ")
    assert excluded == "optional output 01-01-notes."
    if omitted:
        assert summary.split(". 미완료: ")[1].split(" · ") == [LABELS[n - 1] for n in omitted]
    else:
        assert summary == "작업 완료: " + " · ".join(
            "병합 4444444" if label == "병합" else label for label in LABELS)
    points = [x for x in trace if "point" in x]
    assert [x["point"] for x in points[:3]] == ["initial", "before_judgment", "judged"]
    assert [x["point"] for x in points[-2:]] == ["replay_1", "replay_2"]
    for x in points[:2]:
        assert all(x["db"][k] == 0 for k in ("judgments", "accepted", "reports", "outbox"))
    final = "pending" if not complete else "unknown" if case == "E06" else "sent"
    for point in points[2:]:
        db = point["db"]
        assert db["accepted"] == int(complete)
        assert db["claims"] == int(case != "N02")
        assert db["judgments"] == db["reports"] == db["outbox"] == 1
        link = db["link"]
        assert link["event"] == link["body"] == report["event_id"] and link["id"] == case
        assert link["revision"] == report["event_revision"]
        item, = [v for bucket in point["lists"].values() for v in bucket["items"]]
        assert item["outbox_id"] == link["outbox_id"] and item["state"] == link["state"]
        assert item["report"] == report["event_id"] and item["sprint_seq"] == link["seq"]
    assert points[2]["db"]["link"]["state"] == "pending"
    assert all(x["db"]["link"]["state"] == final for x in points[-2:])
    events = [next(k for k in x if k != "body") for x in journal]
    required = ["post", "stored", "confirmed"] if complete else []
    if case in ("E04", "E05", "E06"):
        required = ["post", "stored", "close_without_reply"]
        required += {"E04": ["get", "confirmed"], "E05": ["post", "confirmed"], "E06": []}[case]
        assert next(x for x in points if x["point"] == "delivery")["db"]["link"]["state"] == "unknown"
    assert events == required
    key = f'{report["repo_id"]}_{report["event_id"]}_{report["event_revision"]}'
    for kind, record in zip(events, journal):
        assert record[kind] == key
        if kind in ("post", "stored"):
            assert record["body"] == report
    return int(complete), events.count("post"), events.count("stored"), int(final == "sent"), int(final == "unknown")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    expected = {f"raw/{case}.json" for case in CASES} | {"raw/test.log", "FREEZE.md"}
    for line in (ROOT / "SHA256SUMS").read_text().splitlines():
        digest, path = line.split("  ")
        expected.remove(path)
        assert hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == digest, path
    assert not expected
    data = {k: json.loads((ROOT / f"raw/{k}.json").read_bytes()) for k in CASES}
    baseline = [x["request"] for x in data["N01"]["trace"] if x.get("post") == "/v0/coordinator/evidence"]
    assert [v["kind"] for v in baseline] == ["ci_run", "review", "merge", "main_ci", "output", "followups", "output"]
    totals = tuple(map(sum, zip(*(verify(k, data[k], baseline) for k in CASES))))
    assert totals == (8, 9, 8, 7, 1)
    print("P13-ISO-R1 19/19 (complete, POST, stored, sent, unknown)", totals)
