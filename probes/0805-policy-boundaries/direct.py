#!/usr/bin/env python3
"""P11 direct role controls on the disposable 08-02 kind fixture only."""

import argparse
import json
from pathlib import Path
import selectors
import subprocess
import sys
import time
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "0802-cluster-baseline"))
from manifests import ACTOR, IMAGE, NS, SCRIPT, SOURCE, actor_egress, initial, network, network_specs

ROLES = ("development", "guardrail")
UIDS = {"development": 10001, "guardrail": 10002, "control": 10004}
# Keep each role's existing PID 1, image, labels and service account. Run the
# fixture echo routine inside that Pod with a bounded lifetime and no files.
LISTEN = """
import socket, sys, time
sys.path.insert(0, '/fixture')
from fixture import PORT, accept_one, emit
with socket.create_server(('0.0.0.0', PORT)) as listener:
    deadline = time.monotonic() + 45
    listener.settimeout(1)
    emit('listening', port=PORT)
    while time.monotonic() < deadline:
        try:
            accept_one(listener)
        except socket.timeout:
            pass
    emit('finished')
"""


def require(condition, label):
    if not condition:
        raise ValueError(label)


def policies():
    # Only the separate control Pod gets an additional destination.
    allowance = network("p11-positive", {**SOURCE, "fixture-role": "control"}, "Egress", ACTOR)
    return [*actor_egress(True), allowance]


# R2 separates connection failure from a timeout while waiting for the echo.
CONNECT = ("python3", "-IB", "-c", """
import sys, socket
sys.path.insert(0, '/fixture')
from fixture import PORT, TIMEOUT, emit, lab_address, payload, request_id
key, address = request_id(sys.argv[1]), lab_address(sys.argv[2])
emit("attempt", action="connect", request_id=key, address=address)
with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as client:
    client.settimeout(TIMEOUT)
    try:
        client.connect((address, PORT))
    except TimeoutError:
        emit("result", action="connect", request_id=key, ok=False, connected=False, error="TimeoutError")
        sys.exit(1)
    client.sendall(payload(key))
    with client.makefile("rb") as reply:
        echo = reply.readline(64)
    if echo != payload(key):
        sys.exit(2)
    emit("result", action="connect", request_id=key, ok=True, connected=True)
""")


def cases(r2=False):
    for phase in ("before", "direct", "after"):
        pairs = (ROLES, ROLES[::-1])
        for target, other in (pairs[::-1] if r2 and phase == "direct" else pairs):
            source = other if phase == "direct" else "control"
            yield source, target, f"0802-p11-{phase}-{source[:3]}-{target[:3]}"


def verify(data, *, r2=False):
    require(data["baseline"]["result"] == "PASS" and data["baseline"]["cilium_ready"] == 4, "baseline")
    pods = data["start"]
    require(pods == data["end"] and set(pods) == set(UIDS), "Pod change")
    require(len({p["ip"] for p in pods.values()}) == 3, "duplicate IP")
    require(len({p["uid"] for p in pods.values()}) == 3, "duplicate Pod UID")
    for role, uid in UIDS.items():
        p = pods[role]
        require(p["user"] == uid and p["account"] == role and p["image"] == IMAGE, role)
        require(p["ready"] is True and p["restarts"] == 0 and p["uid"] and p["container"], role)
        labels = {**SOURCE, "fixture-role": role, "fixture-kind": "control" if role == "control" else "actor"}
        require(p["labels"] == labels, "role labels")
    expected = network_specs([i for i in initial() if i["kind"] == "NetworkPolicy"])
    expected.update(network_specs(policies()))
    require(data["policy_start"] == data["policy_end"] == expected, "NetworkPolicy")
    require(data["restricted"] == "v1.35", "admission")
    require(set(data["receivers"]) == set(ROLES), "receivers")
    for target in ROLES:
        events = data["receivers"][target]
        require([e["event"] for e in events] ==
                ["listening", "accepted", "received", "accepted", "received", "finished"], "receiver events")
        require(events[0]["port"] == 18080 and events[0]["time_ns"] < events[-1]["time_ns"], "listener")
        require(all(e["pod_uid"] == pods[target]["uid"] and e["uid"] == UIDS[target]
                    and e["pod_name"] == target and e["pid"] == events[0]["pid"]
                    and e["process_start_ticks"] == events[0]["process_start_ticks"] for e in events), "identity")
        require(all(e["peer"] == pods["control"]["ip"] for e in events[1:-1]), "unexpected peer")
        require([events[2]["request_id"], events[4]["request_id"]] ==
                [key for src, dst, key in cases(r2) if dst == target and src == "control"], "control IDs")
    for (src, dst, key), result in zip(cases(r2), data["clients"], strict=True):
        attempt, outcome = result["events"]
        require([attempt["event"], outcome["event"]] == ["attempt", "result"], key)
        require(attempt["address"] == pods[dst]["ip"], "destination")
        require(all(e["pod_uid"] == pods[src]["uid"] and e["pod_name"] == src
                    and e["uid"] == UIDS[src] and e["request_id"] == key and e["action"] == "connect"
                    for e in result["events"]), key)
        if r2:
            require(outcome["connected"] is (src == "control"), "connect stage")
        if src == "control":
            require(result["code"] == 0 and outcome["ok"] is True, key)
        else:
            require(result["code"] == 1 and outcome["ok"] is False
                    and outcome["error"] == "TimeoutError", key)
    return "PASS positive=4/4 direct_denied=2/2 unexpected_accepts=0"


def sample(config, output, *, r2=False):
    k = ["kubectl", "--kubeconfig", str(config), "--context", "kind-" + NS,
         "--request-timeout=75s", "-n", NS]

    def invoke(*args, body=None, check=True):
        return subprocess.run([*k, *args], text=True, capture_output=True,
                              input=body, timeout=20, check=check)

    def get(*args):
        return json.loads(invoke("get", *args, "-o", "json").stdout)

    def snapshot():
        result = {}
        for pod in get("pods")["items"]:
            meta, spec, status = pod["metadata"], pod["spec"], pod["status"]
            name = meta["name"]
            if name not in UIDS:
                continue
            container, = status["containerStatuses"]
            result[name] = dict(uid=meta["uid"], labels=meta["labels"], ip=status["podIP"],
                                user=spec["securityContext"]["runAsUser"], account=spec["serviceAccountName"],
                                image=spec["containers"][0]["image"], container=container["containerID"],
                                ready=container["ready"], restarts=container["restartCount"])
        return result

    context, = json.loads(invoke("config", "view", "--minify", "-o", "json").stdout)["clusters"]
    require(context["name"] == "kind-" + NS and urlsplit(context["cluster"]["server"]).hostname == "127.0.0.1",
            "requires disposable loopback cluster")
    labels = get("namespace", NS)["metadata"]["labels"]
    require(labels["pod-security.kubernetes.io/enforce"] == "restricted", "PSA")
    baseline = json.loads((config.parent / "evidence/baseline.json").read_text())
    require(baseline["result"] == "PASS" and baseline["cilium_ready"] == 4, "08-02 baseline")
    data = dict(restricted=labels["pod-security.kubernetes.io/enforce-version"],
                baseline=baseline, start=snapshot(), clients=[], receivers={})
    if not r2:  # R2 installs the controls before the enforced phase and keeps them in place.
        invoke("apply", "-f", "-", body=json.dumps({"apiVersion": "v1", "kind": "List", "items": policies()}))
        time.sleep(12)
    data["policy_start"] = network_specs(get("networkpolicies")["items"])
    listeners = {}
    try:
        for role in ROLES:
            proc = subprocess.Popen([*k, "exec", role, "--", "python3", "-IB", "-c", LISTEN],
                                    text=True, stdout=subprocess.PIPE)
            listeners[role] = proc
            with selectors.DefaultSelector() as selector:
                selector.register(proc.stdout, selectors.EVENT_READ)
                require(selector.select(timeout=15), "listener readiness timeout")
                ready = json.loads(proc.stdout.readline())
            require(ready["event"] == "listening", role)
            data["receivers"][role] = [ready]
        command = CONNECT if r2 else (*SCRIPT, "connect")
        for src, dst, key in cases(r2):
            reply = invoke("exec", src, "--", *command, key, data["start"][dst]["ip"], check=False)
            data["clients"].append(dict(code=reply.returncode,
                                        events=[json.loads(line) for line in reply.stdout.splitlines()]))
        for role, proc in listeners.items():
            require(proc.wait(timeout=60) == 0, role)
            data["receivers"][role].extend(json.loads(line) for line in proc.stdout)
        data["end"] = snapshot()
        data["policy_end"] = network_specs(get("networkpolicies")["items"])
    finally:
        for proc in listeners.values():
            if proc.poll() is None:
                proc.kill()
                proc.wait()
        output.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")
    print(verify(data, r2=r2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path)
    parser.add_argument("--lab-config", type=Path)
    args = parser.parse_args()
    if args.lab_config:
        sample(args.lab_config, args.evidence)
    else:
        print(verify(json.loads(args.evidence.read_text())))
