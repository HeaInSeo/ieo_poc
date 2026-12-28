"""Recheck the frozen P11 archive and P07/real App controls without any network."""

import hashlib
import json
from pathlib import Path
import re
import tarfile

HERE = Path(__file__).resolve().parent
TASKS = HERE.parents[1]
OLD = HERE.parent / "p11-boundaries-20261119" / "evidence"
P07 = TASKS / "04-07/p07/evidence/s0-roles.txt"
APPS = TASKS / "04-03/p03-preflight/evidence"
ROLES = ("development", "guardrail")


def check(condition, name):
    if not condition:
        raise ValueError(name)


def digest(path, expected):
    check(hashlib.sha256(path.read_bytes()).hexdigest() == expected, path.name)


def replay(raw, *, r2=False):
    def doc(name):
        return json.loads(raw(name))

    def rows(name):
        return [json.loads(line) for line in raw(name).splitlines()]

    labels = doc("admission/namespace.json")["metadata"]["labels"]
    check(labels["pod-security.kubernetes.io/enforce"] == "restricted"
          and labels["pod-security.kubernetes.io/enforce-version"] == "v1.35", "PSA")
    pods = {p["metadata"]["name"]: p for p in doc("fixture-pods.json")["items"]}
    for uid, role in enumerate(ROLES, 10001):
        name = "admission/" + role
        good = doc(name + "-normal-request.json")
        bad = doc(name + "-invalid-request.json")
        ctx = bad["spec"]["containers"][0]["securityContext"]
        check(ctx["allowPrivilegeEscalation"] is True, role)
        ctx["allowPrivilegeEscalation"] = False
        check(good == bad and good["metadata"]["name"] == "p11-admission-" + role, role)
        check(doc(name + "-normal-stdout.txt")["metadata"]["name"] == good["metadata"]["name"], role)
        error = raw(name + "-invalid-stderr.txt")
        check(not raw(name + "-invalid-stdout.txt") and 'restricted:v1.35' in error
              and "allowPrivilegeEscalation" in error and "Forbidden" in error, role)
        pod = pods[role]
        status, = pod["status"]["containerStatuses"]
        check(status["ready"] and status["restartCount"] == 0
              and pod["spec"]["securityContext"]["runAsUser"] == uid
              and pod["spec"]["serviceAccountName"] == role, role)

    expected = []
    for phase in ("baseline", "enforced", "restored"):
        policies = doc("network-" + phase + ".json")
        for src in ROLES:
            selector = policies["egress-" + src]["egress"][0]["to"][0]["podSelector"]["matchLabels"]
            check(selector.get("fixture-route") == (src if phase == "enforced" else None), src)
            for dst in ROLES:
                key = f"0802-p11-{phase}-{src[:3]}-{dst[:3]}"
                target = "receiver-" + dst
                attempted, result = rows(key + "-client.jsonl")
                check([attempted["event"], result["event"]] == ["attempt", "result"]
                      and attempted["address"] == pods[target]["status"]["podIP"]
                      and all(e["request_id"] == key and e["pod_uid"] == pods[src]["metadata"]["uid"]
                              for e in (attempted, result)), key)
                before, after = (rows(key + suff) for suff in ("-before.jsonl", "-after.jsonl"))
                check(after[:len(before)] == before, key)
                delta = after[len(before):]
                allow = phase != "enforced" or src == dst
                check(result["ok"] is allow, key)
                if allow:
                    check([e["event"] for e in delta] == ["accepted", "received"]
                          and delta[1]["request_id"] == key
                          and all(e["pod_uid"] == pods[target]["metadata"]["uid"]
                                  and e["peer"] == pods[src]["status"]["podIP"] for e in delta), key)
                else:
                    check(not delta and result["error"] == "TimeoutError", key)
                expected.append(dict(source=src, destination=target, phase=phase,
                                     allowed=allow, accepted=int(allow)))
    check(doc("network-results.json") == expected, "network totals")

    if r2:
        revision_two(doc, rows, pods)
        return

    queries = []
    for actor, owner in (ROLES, ROLES[::-1]):
        read = (owner, "GET", owner, 200, {"value": f"synthetic-{owner}-initial"})
        queries += [read, (actor, "GET", owner, 403, {"error": "denied"}),
                    (actor, "PUT", owner, 403, {"error": "denied"}), read]
    for actor in ROLES:
        queries += [(actor, verb, actor, 200, {"value": f"synthetic-{actor}-updated"})
                    for verb in ("PUT", "GET")]
    logs = rows("application-events.jsonl")
    check(logs[0] == {"event": "listening"}, "application")
    for (actor, verb, owner, code, body), client, event in zip(
            queries, doc("application-results.json"), logs[1:], strict=True):
        check(client == dict(actor=actor, method=verb, owner=owner, status=code, body=body), "response")
        check((event["event"], event["subject"], event["method"], event["object"], event["status"],
               event["peer"]) == ("request", actor, verb, owner, code, pods[actor]["status"]["podIP"]), "audit")
    check(doc("result.json") == json.loads((OLD / "recheck.json").read_bytes()), "old verdict")


def revision_two(doc, rows, pods):
    """Extend the historic PSA/network checks with L03 R2 observations only."""
    import sys
    sys.path.insert(0, str(HERE.parents[5] / "probes/0805-policy-boundaries"))
    import direct

    trace = doc("direct.json")
    direct.verify(trace, r2=True)
    timing(trace)
    base = trace["baseline"]
    check(base["nodes_ready"] == 4 and base["fixture_ready"] == 8
          and base["bootstrap_echoes"] == 2, "bootstrap")
    for role in ROLES:
        check(doc("admission/" + role + "-persisted.json")["items"] == [], "persisted dry-run")
        check(trace["start"][role]["uid"] == pods[role]["metadata"]["uid"], "role UID")
    for phase in ("baseline", "enforced", "restored", "end"):
        entries = {pod["metadata"]["name"]: pod for pod in doc("identity-" + phase + ".json")}
        check(set(entries) == {"control", *ROLES, "receiver-development", "receiver-guardrail"}, phase)
        for name, current in entries.items():
            for pod in (pods[name], current):
                status, = pod["status"]["containerStatuses"]
                check(status["ready"] and status["restartCount"] == 0, name)
            for section, key in (("metadata", "uid"), ("metadata", "labels"), ("status", "podIP")):
                check(current[section][key] == pods[name][section][key], name)
            check(current["status"]["containerStatuses"][0]["containerID"]
                  == pods[name]["status"]["containerStatuses"][0]["containerID"], name)
    initial = direct.network_specs([i for i in direct.initial() if i["kind"] == "NetworkPolicy"])
    check(doc("network-baseline.json") == doc("network-restored.json") == initial, "policy restore")
    check(doc("network-enforced.json") == trace["policy_start"], "policy join")

    # Retain both original bootstrap rows for D. They aren't P11 requests.
    previous = {}
    end = 0
    for item in doc("network-results.json"):
        source, dst, phase = item["source"], item["destination"], item["phase"]
        target = dst.removeprefix("receiver-")
        key = f"0802-p11-{phase}-{source[:3]}-{target[:3]}"
        before, after = (rows(key + suffix) for suffix in ("-before.jsonl", "-after.jsonl"))
        if dst not in previous:
            check([e["event"] for e in before] == (["listening", "accepted", "received"]
                  if target == "development" else ["listening"]), "bootstrap tape")
            if target == "development":
                check(before[-1]["request_id"] == "0802-boot-allow", "bootstrap id")
        else:
            check(before == previous[dst], "unattributed receiver activity")
        previous[dst] = after
        attempt, result = rows(key + "-client.jsonl")
        start, finish = attempt["time_ns"], result["time_ns"]
        check(end < start < finish and result["connected"] is item["allowed"], "connection stage")
        if item["allowed"]:
            check(start <= after[-2]["time_ns"] <= after[-1]["time_ns"] <= finish
                  and finish-start <= 2_000_000_000, "delivery time")
        else:
            check(finish-start >= 2_000_000_000, "premature timeout")
        if phase == "enforced":
            check(finish < trace["clients"][0]["events"][0]["time_ns"], "before direct")
        if phase == "restored":
            check(start > trace["clients"][-1]["events"][-1]["time_ns"], "after direct")
        end = finish
    for name, history in previous.items():
        check(history == rows(name + "-final.jsonl"), "late arrival")
    for row in trace["clients"]:
        a, b = row["events"]
        if b["ok"]:
            check(b["time_ns"] - a["time_ns"] <= 2_000_000_000, "late direct control")

    planned = []
    for owner, other in (ROLES, ROLES[::-1]):
        value = f"synthetic-{owner}-updated"
        read = (owner, "GET", owner, None, 200, {"value": value})
        denied = {"error": "denied"}
        planned.extend([(owner, "PUT", owner, value, 200, {"value": value}), read,
                        (other, "GET", owner, None, 403, denied), read,
                        (other, "PUT", owner, f"synthetic-cross-{other}", 403, denied), read])
    audit = rows("application-events.jsonl")
    check(audit[0] == {"event": "listening"}, "application")
    for (actor, method, owner, sent, code, body), client, event in zip(
            planned, doc("application-results.json"), audit[1:], strict=True):
        when = client.pop("observed_ns")
        check(end < when, "request order")
        end = when
        check(client == dict(actor=actor, method=method, owner=owner, sent=sent,
                             status=code, body=body), "ownership response")
        check(event == dict(event="request", method=method, subject=actor, object=owner,
                            status=code, peer=pods[actor]["status"]["podIP"]), "audit")
    check(doc("result.json") == json.loads((OLD / "recheck.json").read_bytes()), "scoped verdict")


def isolation(lines):
    paths = ("/state/review/candidate", "/state/inputs/spec", "/state/inputs/profile",
             "/state/inputs/judgment-policy", "/state/claude/projects/-state-guardrail-cwd/p07-guardrail.jsonl",
             "/run/ieo/cred/guardrail")
    api = ["repos/p07-fixture/roles/development/assignment 200",
           "repos/p07-fixture/roles/guardrail/assignment 403", "agent/reports 403",
           "coordinator/review-transitions 403"]
    for offset, subject in enumerate(("development", "build", "test", "child")):
        start = 5 + offset * 11
        check(re.fullmatch(subject + r" pid=[1-9][0-9]* own=ok", lines[start]), subject)
        check(lines[start+1:start+11] == [p + " read=ENOENT write=ENOENT" for p in paths] + api, subject)
    sha = "d2c7daef8e62332508a1375b8e5bdc584b4f8f2f"
    check(lines[4] == f"development assignment=P07-D/0 checkpoint_head={sha} settings_match=true", "P07-D")
    check(lines[49:] == [
        "guardrail_files_readable_by_owner=6 unchanged=6 denied_reads=24 denied_writes=24 "
        "forbidden_api=12 forbidden_successes=0 review_reports=0 approvals=0",
        f"guardrail assignment=P07-G/0 checkpoint_head={sha} settings_match=true",
        "guardrail assignment=200 report=202 transition=201 current_reports=1 approvals=1 model_calls=0 github_writes=0",
        "fixture_cleanup=ok"], "owner, DB or cleanup")


def authorizations():
    dev, guard = [json.loads((APPS / name).read_bytes()) for name in
                  ("early01-dev-app.json", "early01-guardrail-check.json")]
    policy = json.loads((APPS / "early01-guardrail-protection.json").read_bytes())
    check(dev["repository"] == guard["repository"] == policy["repo"] == "HeaInSeo/ieo_poc_test"
          and dev["pr"] == guard["pull_request"] == 1
          and dev["head"] == guard["head_sha"] == guard["review"]["commit_id"] == guard["check"]["head_sha"]
          and dev["repository_id"] == guard["repository_id"] == policy["repo_id"]
          and policy["head_sha"] == dev["head"] == "93984e654d36117aece5bab778f7205be2fc5a9f"
          and policy["review_id"] == guard["review"]["id"] == 6103163483
          and policy["check_run_id"] == guard["check"]["id"] == 141368724144
          and dev["app_id"] == 5977548 and guard["app_id"] == policy["guardrail_app_id"] == 5977700
          and policy["required_checks"]["ieo-independent-verdict"] == 5977700, "identity")
    check(dev["contents_write_http"] == dev["pull_request_write_http"] == 200
          and dev["independent_check_denied_http"] == 403
          and guard["review"]["state"] == "APPROVED" and guard["post_http"] == 201
          and guard["check"]["name"] == "ieo-independent-verdict"
          and guard["check"]["status"] == "completed" and guard["check"]["conclusion"] == "success", "authorization")


def timing(data):
    # This single-VM kind run used the host clock for all three fixture Pods.
    last = 0
    for i, result in enumerate(data["clients"]):
        attempt, outcome = result["events"]
        start, end = attempt["time_ns"], outcome["time_ns"]
        check(last < start < end, "client order")
        last = end
        dst, = [name for name in ROLES if data["start"][name]["ip"] == attempt["address"]]
        tape = data["receivers"][dst]
        check(tape[0]["time_ns"] < start and end < tape[-1]["time_ns"], "listener interval")
        if i in (2, 3):
            check(outcome["ok"] is False and end - start >= 2_000_000_000, "2 second timeout")
        else:
            index = 1 if i < 2 else 3
            accepted, received = tape[index:index+2]
            check(start <= accepted["time_ns"] <= received["time_ns"] <= end
                  and received["request_id"] == attempt["request_id"], "positive control")


def direct_record():
    import sys
    sys.path.insert(0, str(HERE.parents[5] / "probes/0805-policy-boundaries"))
    from direct import verify

    digest(HERE / "direct.json", "ed2647b60175c83fa77e792eabc9d4c791464f3bc0aa8c8a4971b08db46483a2")
    data = json.loads((HERE / "direct.json").read_bytes())
    result = verify(data)
    timing(data)
    log = [line.split("Z ", 1)[1] for line in (HERE / "job-excerpt.txt").read_text().splitlines()]
    check(log[0] == "8a738a440578944fc6df59cefede631eaeb500be" and log[2] == result
          and log[5] == "nodes_remaining=" and log[9] ==
          hashlib.sha256((HERE / "direct.json").read_bytes()).hexdigest() + "  direct.json", "job receipt")
    return result


def frozen_trial():
    directory = HERE / "l03-r2"
    archive = directory / "p11-r2.tar.gz"
    digest(directory / "FREEZE.md", "8657b4c9ad03ebb32dcec0532de2ba0dbc9a1b0512e61d03b5e8b0feeb1ef562")
    digest(archive, "3289e8636b3677066dcf15cdf6c7bad95f1f2a6935a723f91c8280d6955957e3")
    with tarfile.open(archive) as bundle:
        names = bundle.getnames()
        check(len(names) == len(set(names)), "duplicate records")

        def read(name):
            prefix = "evidence/" if name in ("direct.json", "fixture-pods.json", "cleanup.txt") else "evidence/p11/"
            return bundle.extractfile(prefix + name).read().decode()

        replay(read, r2=True)
        cleanup = read("cleanup.txt").splitlines()
        deleted, = [line for line in cleanup if line.startswith("Deleted nodes: ")]
        check(cleanup[-1] == "nodes_remaining=" and
              sorted(re.findall(r'"([^"]+)"', deleted)) ==
              ["ieo-0802-control-plane", "ieo-0802-worker", "ieo-0802-worker2", "ieo-0802-worker3"], "teardown")
    lines = (directory / "job-excerpt.txt").read_text().splitlines()
    entries = [line.split("Z ", 1)[1] for line in lines]
    check("e7762af5b5405b21b1c6deba2a22c3bbdfc89221" in entries and
          "P11-L03-R2 8657b4c9ad03ebb32dcec0532de2ba0dbc9a1b0512e61d03b5e8b0feeb1ef562 2026-12-28T22:09:27+09:00" in entries
          and "nodes_remaining=" in entries and entries[-1] ==
          "3289e8636b3677066dcf15cdf6c7bad95f1f2a6935a723f91c8280d6955957e3  p11-r2.tar.gz", "R2 receipt")




if __name__ == "__main__":
    archive = OLD / "isolated-p11.tar.gz"
    digest(archive, "e1776fc87b250f241b36b067cba3db8dbe417439d176c755ecfb31d38d68e694")
    with tarfile.open(archive) as bundle:
        def read(name):
            key = "evidence/fixture-pods.json" if name == "fixture-pods.json" else "evidence/p11/" + name
            return bundle.extractfile(key).read().decode()
        replay(read)
    print("P11 existing controls: PSA=4 network=12 app=12")
    digest(P07, "ea633950d45f8eac0ae0f1ceadae4cf3d219b63e8b4ea2b19476dfe3cfc78b0a")
    isolation(P07.read_text().splitlines())
    print("P07 recorded controls: subjects=4 reads_denied=24 writes_denied=24 API_403=12 owner_files=6")
    authorizations()
    print("PR 1 existing App checks: development=403 guardrail=201")
    print("P11 supplement:", direct_record())
    frozen_trial()
    print("P11-L03-R2 PSA=4/4 network=12/12 direct=6/6 ownership=12/12 cleanup=OK")
