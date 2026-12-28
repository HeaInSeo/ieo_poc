"""One source reader and classifier for both stages of P13-ISO-R2."""
import json
from pathlib import Path
import sys

HEAD, MERGE = "1" * 40, "4" * 40
CASES = [f"{g}{i:02}" for g, n in (("N", 3), ("V", 10), ("E", 6))
         for i in range(1, n + 1)]
MISSING = {"V01": [1], "V02": [2], "V03": [1, 3, 4, 6], "V04": [4], "V05": [5],
           "V06": [6], "V07": [1, 2, 3, 4, 5, 6], "V08": [1], "V09": [4],
           "V10": [2], "E02": [2]}
LABELS = ["현재 SHA 1111111 CI 통과", "현재 SHA 1111111 독립 검토 승인", "병합",
          "병합 SHA의 main CI 통과", "필수 산출물 확인", "후속 작업 인수"]


def read(path):
    return json.loads(path.read_bytes())


def check_inputs(case, trace, inserts, check):
    records = [x["body"] for x in inserts("evidence")]
    check(records == [x["request"] for x in trace if x.get("post") == "/v0/coordinator/evidence"],
          "evidence intake")
    expected = ["ci", "vote", "merge", "main", "out", "fu", "notes"]
    if case in CASES[3:9]:
        del expected[int(case[1:]) - 1]
    elif case == "V07":
        expected = []
    elif case == "N03":
        expected.pop()
    elif case == "V08":
        expected.insert(1, "ci-newer")
    check([v["evidence_id"] for v in records] == ["p13-" + s for s in expected], "removal")
    by_id = {v["evidence_id"]: v for v in records}
    required = {
        "ci": dict(kind="ci_run", sha=HEAD, pull_request=7, conclusion="success", source_ref="fixture/build"),
        "ci-newer": dict(kind="ci_run", sha=HEAD, pull_request=7, conclusion="failure", source_ref="fixture/build"),
        "vote": dict(kind="review", sha=HEAD, pull_request=7, reviewer="independent",
                     author="developer", state="approved"),
        "merge": dict(kind="merge", head_sha=HEAD, merged_sha=MERGE, pull_request=7),
        "main": dict(kind="main_ci", sha="3"*40 if case == "V09" else MERGE, conclusion="success"),
        "out": dict(kind="output", sha=HEAD, task_id="01-01", artifact_id="01-01-output"),
        "notes": dict(kind="output", sha=HEAD, task_id="01-01", artifact_id="01-01-notes"),
        "fu": dict(kind="followups", sha=MERGE, task_id="01-01", accepted=True),
    }
    for key in expected:
        item = by_id.get("p13-" + key, {})
        check(item.get("repo_id") == "repo-a" and all(item.get(k) == v for k, v in required[key].items()),
              "evidence " + key)
    output = next(x["outputs"] for x in trace if "registration" in x)
    check([(x["artifact_id"], x["required"]) for x in output] ==
          [("01-01-output", True), ("01-01-notes", False)], "output requirements")
    assignments = inserts("assignments")
    check([(x["role"], x["assignment_id"]) for x in assignments] ==
          [("development", "A1"), ("guardrail", "G1")], "assignments")
    for a in assignments:
        check((a["repo_id"], a["sprint_id"], a["task_id"], a["sprint_revision"], a["generation"],
               a["target_sha"]) == ("repo-a", "POC-01", "01-01", 5, 0, HEAD), "assignment binding")
    claims = [v for v in trace if v.get("post") == "/v0/agent/reports"]
    stored = [e["report"] for e in inserts("events") if e["scope_role"] != "coordinator"]
    check(stored == [x["request"] for x in claims if x["status"] == 202], "claim rows")
    dev = [v for v in claims if v["request"]["actor"]["role"] == "development"]
    check([x["status"] for x in dev] == ([] if case == "N02" else [202, 200] if case == "E01" else [202]),
          "claim receipts")
    check(all(x["request"] == dev[0]["request"] and x["request"]["operational_state"] == "완료"
              for x in dev), "duplicate claim")
    votes = [(r["event_revision"], r["body"]["verdict"]) for r in stored
             if r["actor"]["role"] == "guardrail"]
    check(votes == {"V07": [], "V10": [(1, "needs_confirmation")],
                    "E02": [(2, "reject"), (1, "approve")],
                    "E03": [(2, "approve"), (1, "reject")]}.get(case, [(1, "approve")]), "vote order")
    check(all(r["channel"] == "agent_to_coordinator" and r["evidence_level"] == "claim"
              and r["body"]["target_sha"] == HEAD and r["generation"] == 0 for r in stored),
          "claim binding")


def check_points(trace, log, events, check):
    points = [x for x in trace if "point" in x]
    check([x["point"] for x in points[:3]] == ["initial", "before_judgment", "judged"]
          and [x["point"] for x in points[-2:]] == ["replay_1", "replay_2"], "coverage")
    check(points[0]["db"]["through"] == 0 and points[-1]["db"]["through"] == log[-1]["seq"], "range")
    states = []
    for point in points:
        db = point["db"]
        check(db == point["before"], "read changed DB")
        current = {}
        active = [x for x in log if x["seq"] <= db["through"]]
        for x in active:
            if x["rel"] == "outbox":
                o = x["record"]
                current[o["outbox_id"]] = o
        check(list(current.values()) == db["outbox"], "outbox projection " + point["point"])
        for table in ("judgments", "events"):
            check(db[table] == sum(x["rel"] == table for x in active), table + " inventory")
        for state in ("pending", "unknown", "sent"):
            seen = point["lists"][state]
            rows = []
            for o in current.values():
                if o["state"] == state:
                    row = {k: o[k] for k in ("outbox_id", "sprint_id", "sprint_seq", "destination", "state")}
                    row["report"] = events[o["sprint_id"], o["sprint_seq"]]["report"]
                    rows.append(row)
            check(seen == {"status": 200, "items": rows}, state + " list " + point["point"])
        sequence = [o["state"] for o in current.values()]
        check((sequence[0] if sequence else "empty") == point["expected"], "point " + point["point"])
        states.append(sequence)
    check(states[:3] == [[], [], ["pending"]], "first pending")
    return states


def receive(path, key, report, attempts, check):
    # Absence is distinct from a complete observation with an empty journal.
    if not path.exists():
        return None
    try:
        source = read(path)
        if source.get("begin") != "empty" or not isinstance(source.get("end"), dict):
            return None
        journal = source["journal"]
        if not isinstance(journal, list):
            return None
    except (OSError, ValueError, KeyError):
        return None
    stores, requests, replies = [], [], []
    opened = None
    for n, v in enumerate(journal):
        op, = [k for k in ("post", "get", "stored", "confirmed", "close_without_reply") if k in v]
        check(v[op] == key, "receiver key")
        if op in ("post", "get"):
            check(opened is None, "unfinished request")
            opened = op.upper()
            requests.append(opened)
            head, body = v["raw"].split("\r\n\r\n", 1)
            check(head.startswith(opened + " /reports/" + key + " HTTP/1.1"), "wire key")
            check((body == "" if op == "get" else json.loads(body) == v["body"] == report), "wire body")
        elif op == "stored":
            # An occurrence is a journal entry, never a distinct report ID.
            check(opened == "POST" and v["body"] == report, "store binding")
            stores.append((n, v["storage_id"], v["body"]))
        else:
            check(opened is not None and bool(stores), "reply or loss before storage")
            if op == "confirmed":
                check(v["storage_id"] == stores[0][1] and json.loads(v["receipt"]) == report,
                      "original receipt")
            replies.append(op == "confirmed")
            opened = None
    check(opened is None and requests == [x["method"] for x in attempts], "wire sequence")
    check(replies == [x["confirmed"] for x in attempts], "reply sequence")
    check({sid: body for _, sid, body in stores} == source["end"], "storage readback")
    return len(stores)


def collect(path, case):
    source = read(path)
    trace, log = source["trace"], source["log"]
    errors = []

    def check(condition, reason):
        if not condition:
            errors.append(reason)

    def inserts(table):
        return [v["record"] for v in log if v["rel"] == table and v["op"] == "INSERT"]

    check(source["case"] == case, "wrong case")
    check([x["seq"] for x in log] == list(range(1, len(log) + 1)), "log gap")
    check(all(x["op"] == "INSERT" or (x["rel"], x["op"]) == ("outbox", "UPDATE")
              for x in log), "unexpected replacement")
    check_inputs(case, trace, inserts, check)
    missing = MISSING.get(case, [])
    verdicts = inserts("judgments")
    events = {(e["sprint_id"], e["sprint_seq"]): e for e in inserts("events")}
    reports = [e for e in inserts("events") if e["scope_role"] == "coordinator"]
    envelopes = inserts("outbox")
    accepted = [j for j in verdicts if j["outcome"] == "accepted"]
    completed = [e for e in reports if e["report"]["operational_state"] == "완료"]
    pending = [o for o in envelopes if events[o["sprint_id"], o["sprint_seq"]] in completed]
    check(len(verdicts) == len(reports) == len(envelopes), "unlinked rows")
    check(sum(j["outcome"] == "not_accepted" for j in verdicts) == int(bool(missing)), "blocked rows")
    for j in verdicts:
        event = events[j["event_sprint"], j["event_seq"]]
        doc = event["report"]
        check(doc["event_id"] == event["event_id"] and doc["event_revision"] == event["event_revision"],
              "report identity")
        check((j["repo_id"], j["task_id"], j["sprint_id"], j["sprint_revision"], j["head_sha"]) ==
              ("repo-a", "01-01", "POC-01", 5, HEAD), "judgment scope")
        check((doc["repo_id"], doc["task_id"], doc["sprint_id"], doc["sprint_revision"],
               doc["assignment_id"], doc["generation"]) == ("repo-a", "01-01", "POC-01", 5, "A1", 0),
              "report scope")
        check((doc["channel"], doc["evidence_level"], doc["report_type"], doc["body"]["next_owner"])
              == ("coordinator_to_client", "verified", "coordinator_verdict", "coordinator"),
              "report type")
        linked = [o for o in envelopes if (o["sprint_id"], o["sprint_seq"]) ==
                  (j["event_sprint"], j["event_seq"])]
        check(len(linked) == 1 and linked[0]["state"] == "pending", "missing pending")
        txs = [x["tx"] for x in log if x["record"] in [event, j] + linked and x["op"] == "INSERT"]
        check(len(txs) == 3 and len(set(txs)) == 1, "atomic commit")
        check((j in accepted) == (event in completed), "conflicting outcome")
    primary = verdicts[0]
    report = events[primary["event_sprint"], primary["event_seq"]]["report"]
    decisions = [x for x in trace if x.get("post") == "/v0/coordinator/judgments"]
    check(primary["judgment_id"] == case and primary["request"]["judgment_id"] == case, "case key")
    check([x["status"] for x in decisions] == [201] + [200] * (3 if case == "E01" else 2),
          "replay count")
    for x in decisions:
        check(x["request"] == primary["request"] and x["reply"]["facts"] == primary["facts"] and
              x["reply"]["outcome"] == primary["outcome"], "judgment replay")
    summary, excluded = report["body"]["evidence_comparison"].split(". 판정 제외(G7): ")
    check(excluded == "optional output 01-01-notes." and "p13-notes" not in str(primary["facts"]["inputs"]),
          "optional output counted")
    check(summary == decisions[0]["reply"]["summary"], "summary mismatch")
    if missing:
        check(summary.partition(". 미완료: ")[2].split(" · ") == [LABELS[i-1] for i in missing],
              "block reason")
    else:
        check(summary == "작업 완료: " + " · ".join("병합 4444444" if x == "병합" else x for x in LABELS),
              "completion facts")
    counts = [len(accepted), len(completed), len(pending)]
    if missing and any(counts):
        errors.append("false completion despite missing " + ",".join(map(str, missing)))
    else:
        check(counts == [int(not missing)]*3, "completion counts")
    inventory = check_points(trace, log, events, check)
    attempts = [v for v in trace if "method" in v]
    key = "{}_{}_{}".format(report["repo_id"], report["event_id"], report["event_revision"])
    for a in attempts:
        check(a["target"] == key and a["request"] == (report if a["method"] == "POST" else None)
              and a["receipt"] == (report if a["confirmed"] else None), "sender binding")
    stores = receive(path.with_suffix(".receiver.json"), key, report, attempts, check)
    sends = sum(x["method"] == "POST" for x in attempts)
    if stores is not None:
        check(stores == int(not missing), "duplicate storage" if stores > 1 else "wrong storage count")
    lost = case in ("E04", "E05", "E06")
    expected = [] if missing else [("POST", not lost)]
    if case in ("E04", "E05"):
        expected.append(("GET" if case == "E04" else "POST", True))
    check([(x["method"], x["confirmed"]) for x in attempts] == expected,
          "unsupported retransmission" if case == "E06" and sends > 1 else "delivery contract")
    # Reduce the sender and DB transitions independently, including repeated
    # marks and both end-of-replay inventories. Receiver evidence is never an ACK.
    changes = [x["record"]["state"] for x in log if x["op"] == "UPDATE" and x["rel"] == "outbox"]
    wanted = (["unknown"] if lost else []) + ([] if missing or case == "E06" else ["sent"])
    check(changes == wanted, "delivery transitions")
    state, ack, failed, conflict = "pending", False, False, False
    for n, x in enumerate(trace):
        if "method" in x:
            check(trace[n + 1].get("point") == "exchange", "send observation")
            ack, failed = x["confirmed"], not x["confirmed"]
        if x.get("post", "").endswith("/delivery"):
            check(x["post"] == "/v0/coordinator/outbox/{}/delivery".format(envelopes[0]["outbox_id"]),
                  "wrong delivery ID")
            target = x["request"]["state"]
            if x["status"] == 409:
                check(state == "sent" and target == "unknown" and "OUTBOX_STATE_CONFLICT" in str(x["reply"]),
                      "conflict")
                conflict = True
            else:
                check(x["status"] == 200 and x["reply"]["changed"] == (target != state), "mark")
                if target != state:
                    check(ack if target == "sent" else failed, "no sender evidence")
                state = target
            check(trace[n+1]["point"] in ("conflict", "delivery"), "mark observation")
        if "point" in x and x["db"]["outbox"]:
            check(x["db"]["outbox"][0]["state"] == state, x["point"] + " state")
    check(conflict == (case == "E01"), "conflict coverage")
    check(state == (wanted[-1] if wanted else "pending"), "final state")
    if stores is None:
        errors.append("receiver unavailable")
    result = "PASS" if not errors else "INVALID" if errors == ["receiver unavailable"] else "FAIL"
    return dict(rule=case, result=result, reasons=errors, observed=counts + [sends, stores],
                missing=missing, inventory=inventory, state=state)


# Only the outer comparison knows the control numbers and injected faults.
CONTROLS = [
    ("B01", "N01", "PASS", [1, 1, 1, 1, 1], []),
    ("B02", "V05", "PASS", [0, 0, 0, 0, 0], []),
    ("B03", "V05", "FAIL", [1, 1, 1, 0, 0], ["false completion despite missing 5"]),
    ("B04", "E05", "FAIL", [1, 1, 1, 2, 2], ["duplicate storage"]),
    ("B05", "E06", "FAIL", [1, 1, 1, 2, 1], ["unsupported retransmission"]),
    ("B06", "N01", "INVALID", [1, 1, 1, 1, None], ["receiver unavailable"]),
]


def main(stage, root):
    if stage not in ("bootstrap", "main"):
        raise SystemExit("bootstrap or main required")
    tests = CONTROLS if stage == "bootstrap" else [(case, case, "PASS", None, []) for case in CASES]
    bad = []
    for name, case, result, counts, reasons in tests:
        obs = collect(root / (name + ".json"), case)
        print(name, json.dumps(obs, separators=(",", ":"), sort_keys=True), flush=True)
        if (obs["result"] != result or obs["reasons"] != reasons or
                (counts is not None and obs["observed"] != counts)):
            bad.append(name)
    if bad:
        raise SystemExit("P13 mismatch: " + ", ".join(bad))
    print("P13", stage, len(tests), "matched")


if __name__ == "__main__":
    main(sys.argv[1], Path(sys.argv[2]))
