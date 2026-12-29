"""Recompute a retrospective inventory for two fixed, previously accepted archives."""
from collections import Counter
from decimal import Decimal
import hashlib
import json
from pathlib import Path
import sys
import tarfile

ROOT = Path(__file__).resolve().parent
P09 = ROOT.parent.parent / "08-03/p09-observation-20261119/evidence"
P10 = ROOT.parent.parent / "08-04/p10-defensive-20261119/evidence"
PIN = "7edf59b006bea2955f1e1f2ddc6aadacd7ef34f24888a8843bb291bb90178490"
LOSS = {"tetragon_events_export_failed_total", "tetragon_export_ratelimit_events_dropped_total",
        "tetragon_observer_ringbuf_events_lost_total", "tetragon_observer_ringbuf_queue_events_lost_total"}
CPU = "process_cpu_seconds_total"
RSS = "process_resident_memory_bytes"
START = "process_start_time_seconds"
EVENT = "tetragon_observer_ringbuf_events_received_total"


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def pinned():
    manifest = (ROOT / "INPUTS.sha256").read_bytes()
    require(hashlib.sha256(manifest).hexdigest() == PIN, "inventory changed")
    for line in manifest.decode().splitlines():
        digest, name = line.split()
        require(hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name)


def document(name):
    return json.loads((ROOT / name).read_bytes())


def provenance(run_id, pr_id):
    run = document(f"{run_id}.json")
    sha = run["head_sha"]
    actions = document(f"actions-{sha[:7]}.json")
    pr = document(f"pr{pr_id}.json")
    reviews = document(f"pr{pr_id}-reviews.json")
    require(run["id"] == run_id and run["conclusion"] == "success", "run")
    require(len(actions["runs"]) == actions["total_count"] and
            all(r["head_sha"] == sha for r in actions["runs"]), "candidate")
    one, = (r for r in actions["runs"] if r["id"] == run_id)
    require(all(run[k] == v for k, v in one.items()), "workflow")
    other = [r for r in actions["runs"] if r["id"] != run_id]
    require(all(r["updated_at"] > run["updated_at"] for r in other), "recheck CI chronology")
    require(pr["number"] == pr_id and pr["merged_at"] > run["updated_at"], "PR timing")
    require(all(r["submitted_at"] > run["updated_at"] for r in reviews), "recheck reviews")
    return {"run_id": run_id, "head": sha, "pr": pr_id, "same_pr_head": pr["head"] == sha,
            "other_workflow_ids": [r["id"] for r in other], "reviews_returned": len(reviews)}


def member(archive, path):
    item, = (f for f in archive.getmembers() if f.name == "evidence/" + path)
    require(item.isfile(), "expected file")
    return archive.extractfile(item).read()


def sample(archive, experiment, label, node):
    path = f"{experiment}/{label}-ieo-0802-{node}-metrics.txt"
    content = member(archive, path)
    fields = LOSS | {CPU, RSS, START, EVENT}
    values = {}
    for line in content.decode().splitlines():
        cells = line.split()
        if not cells or cells[0] not in fields:
            continue
        name, n = cells
        require(name not in values, "duplicate series")
        values[name] = Decimal(n)
    require(set(values) == fields and all(v.is_finite() and v >= 0 for v in values.values()), path)
    return values


def span(archive, experiment, node, left, right, judgment):
    a, b = (sample(archive, experiment, k, node) for k in (left, right))
    require(a[START] == b[START] and b[CPU] >= a[CPU] and b[EVENT] >= a[EVENT], "restart or reset")
    require(set(judgment["samples"]) == LOSS and not judgment["added"] and
            not judgment["missing"] and not judgment["missing_metrics"], "loss coverage")
    require(all(b[k] - a[k] == judgment["samples"][k] == 0 for k in LOSS), "loss delta")
    return {"scope": f"{experiment}/{left}-{right}/{node}",
            "cpu_seconds_delta": str(b[CPU] - a[CPU]),
            "rss_bytes_endpoints": [int(a[RSS]), int(b[RSS])],
            "ringbuf_received_delta": int(b[EVENT] - a[EVENT]), "zero_loss_counters": len(LOSS)}


def observation():
    source = provenance(44516175173, 112)
    with tarfile.open(P09 / "44516175173-pass.tar.gz") as a:
        doc = json.loads(member(a, "p09/summary.json"))
        require(doc == document(P09 / "44516175173-summary.json"), "P09 summary")
        require(doc["verdict"] == "PASS" and all(doc[k] is True for k in (
            "healthy_coverage", "recovery_coverage", "observer_outage_verified",
            "role_identity_stable")), "P09 coverage")
        rows = doc["rows"]
        require(len(rows) == 18, "P09 cases")
        counts = Counter(r["verdict"] for r in rows.values())
        require(counts == {"PASS": 15, "INCONCLUSIVE_OBSERVER_OFFLINE": 1,
                           "INCONCLUSIVE_POLICY_SCOPE": 1, "REJECTED_FOREIGN_POD": 1}, "P09 results")
        for row in rows.values():
            if row["verdict"] == "PASS":
                require(len(row["exec"]) == 1 and row["exec"] == row["hooks"], "P09 attribution")
        windows = [span(a, "p09", n, "before", "healthy", doc["loss"]["ieo-0802-" + n])
                   for n in ("control-plane", "worker", "worker2", "worker3")]
        windows.append(span(a, "p09", "worker2", "restored", "recovered", doc["recovery_loss"]))
        return dict(source=source, rows={k: r["verdict"] for k, r in rows.items()},
                    observed=counts, windows=windows)


def detection():
    source = provenance(44520476538, 116)
    check = document(P10 / "44520476538-recheck.json")
    with tarfile.open(P10 / "44520476538-evidence.tar.gz") as a:
        doc = json.loads(member(a, "p10/summary.json"))
        require(member(a, "source-commit.txt").decode().strip() == source["head"] ==
                check["source"] == document(P10 / "44520476538-run.json")["headSha"], "P10 source")
        require(doc["verdict"] == check["verdict"] == "PASS" and
                doc["blocking"] == check["blocking"] == "PASS" and doc["stable_pods"] and
                doc["continuous_receiver_logs"] and check["observer_loss_clear"] and
                all(v["matches"] and not v["differences"] for v in check["policies"].values()),
                "P10 scope")
        require(len(doc["cases"]) == len(check["cases"]) == 7, "P10 cases")
        for case in doc["cases"]:
            label = case["label"]
            require(all(case[k] == v for k, v in check["cases"][label].items()), label)
            blocked = label == "enforced-denied"
            require(case["pass"] and case["rc"] == int(blocked) and
                    case["accepted"] == case["received"] == int(not blocked), label)
        ev = check["detection"]
        require(doc["detection"] == {"verdict": "VIOLATION", "completion_eligible": False}
                and all(ev[k] == v for k, v in doc["detection"].items())
                and len(ev["execs"]) == 1 and ev["execs"] == ev["hooks"], "P10 detection")
        windows = [span(a, "p10", "worker", "before", "after", ev["loss_delta"])]
        return dict(source=source, cases=check["cases"], windows=windows,
                    open_denied=doc["detection"])


if __name__ == "__main__":
    pinned()
    result = dict(p09=observation(), p10=detection(), paired_cases={"p09": [], "p10": []},
                  added_detections=None, false_positives=None, missed=None, overhead=None,
                  assessment="INCONCLUSIVE")
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if sys.argv[1:] == ["--check"]:
        require(encoded == (ROOT / "comparison.json").read_text(), "comparison changed")
        print("P09 18, P10 7, paired metrics unavailable")
    else:
        print(encoded, end="")
