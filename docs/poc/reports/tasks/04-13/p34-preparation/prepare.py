"""Render inert forms for P34. No supervisor, credentials, database or external IO."""
import csv
import hashlib
import io
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROLES = {"development": "dev", "guardrail": "guardrail"}
FIELDS = """
repo boundary sprint role logical_name intervention effect decision_revision input_digest
document_revision_ref document_digest_ref approval_ref assignment_ref generation target_sha
profile_ref image_digest policy_ref workspace_ref session_ref instance_ref pod_or_container_ref
process_ref checkpoint_ref prior_effects_ref working_changes_ref exclusive_lease_ref delivery_ref
takeover_ref first_action_ref lookup_ref memory_source decision_applied_ref compact_event_ref
external_observation_ref startup_ms restore_ms wait_ms execution_ms cpu_ms peak_rss_bytes
idle_cpu_ms idle_rss_bytes child_usage_ref parent_usage_ref rollup_ref quota_group_ref
clarifications repeated_work measurement_source_ref observation_time evidence_ref disposition
""".split()


def digest(value):
    data = json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(data.encode("utf-8")).hexdigest()


def render():
    src = json.loads((HERE / "inputs.json").read_text(encoding="utf-8"))
    if src["executable"] is not False or any(src[k] is not None for k in ("budget", "profile", "runtime")):
        raise ValueError("preparation only")
    sprints = {s["id"]: s for s in src["sprints"]}
    decisions = {d["id"]: d for d in src["decisions"]}
    if (len(src["sprints"]) != 3 or len(src["decisions"]) != 2 or
            [(s["id"], s["after"], s["decision"]) for s in src["sprints"]] != [
                ("S1", None, "D1"), ("S2", "S1", "D1"), ("S3", "S2", "D2")]):
        raise ValueError("decision chain")
    table = io.StringIO()
    rows = csv.DictWriter(table, fieldnames=FIELDS, lineterminator="\n")
    rows.writeheader()
    seen = set()
    for item in src["boundaries"]:
        if (item["id"] in seen or not item["roles"] or
                not set(item["roles"]).issubset(ROLES)):
            raise ValueError("boundary or role")
        seen.add(item["id"])
        sprint = sprints[item["sprint"]]
        doc = decisions[sprint["decision"]]
        for role, suffix in ROLES.items():
            rows.writerow(dict(repo=src["repo"], boundary=item["id"], sprint=sprint["id"],
                               role=role, logical_name=src["repo"] + "-" + suffix,
                               intervention="target" if role in item["roles"] else "observe_only",
                               effect=item["effect"], decision_revision=doc["revision"],
                               input_digest=digest({"sprint": sprint, "decision": doc})))
    if seen != {"start", "process", "dev", "review", "both", "compact", "fresh"}:
        raise ValueError("incomplete plan")
    return table.getvalue()


if __name__ == "__main__":
    form = render()
    if sys.argv[1:] == ["--check"]:
        if form.encode("utf-8") != (HERE / "observations.csv").read_bytes():
            raise SystemExit("stale form")
        print("P34 inputs=3 boundaries=7 forms=14 observations=0 executable=false")
    elif not sys.argv[1:]:
        sys.stdout.write(form)
    else:
        raise SystemExit("usage: prepare.py [--check]")
