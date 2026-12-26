"""Check one X-06 evidence directory. Emit aggregate metrics only."""
import json
import re
import sys
from pathlib import Path


def require(ok, label):
    if not ok:
        raise ValueError(label)


def summarize(root):
    def items(name):
        return json.loads((root / name).read_text())["items"]

    def ready(node):
        return any(c["type"] == "Ready" and c["status"] == "True"
                   for c in node["status"]["conditions"])

    nodes = items("nodes.json")
    names = {"ieo-x06-" + n for n in ("control-plane", "worker", "worker2")}
    require(len(nodes) == 3 and all(map(ready, nodes))
            and {n["metadata"]["name"] for n in nodes} == names, "nodes")
    ds = items("daemonsets.json")
    require([d["status"]["numberReady"] for d in ds if d["metadata"]["name"] == "kindnet"] == [3]
            and not any("cilium" in d["metadata"]["name"] for d in ds), "kindnet")
    objects = items("objects.json")
    pods = {p["metadata"]["name"]: p for p in objects if p["kind"] == "Pod"}
    for name in ("driver", "grpc-coord", "http-coord", "pg"):
        worker = "ieo-x06-worker" + ("2" if name in ("driver", "pg") else "")
        require(pods[name]["spec"]["nodeName"] == worker, "placement")
    require(pods["driver"]["status"]["phase"] == "Succeeded", "driver")
    uid = pods["grpc-coord"]["metadata"]["uid"]
    ip = pods["grpc-coord"]["status"]["podIP"]
    endpoints = [(e["targetRef"]["uid"], e["addresses"])
                 for s in objects if s["kind"] == "EndpointSlice"
                 and s["metadata"]["labels"]["kubernetes.io/service-name"] == "grpc-coord"
                 for e in s["endpoints"] if e["conditions"]["ready"]]
    require(endpoints == [(uid, [ip])], "endpoint")
    prep = (root / "prepared.txt").read_text().strip()
    match = re.fullmatch(r"prepare_seconds=(\d+) grpc_uid=(\S+) grpc_ip=(\S+)", prep)
    require(match and match.groups()[1:] == (uid, ip) and int(match[1]) <= 180, "preparation")
    log = (root / "driver.log").read_text()
    lines = [line.partition(" ")[2] for line in log.splitlines()]
    for event in (f"coordinator: pod_uid={uid} address={ip}:50051",
                  "assignment: replay 200, conflict 409, A1 generation 0 unchanged",
                  "rollback: seq 5 rejected by server and DB unchanged, seq 4 confirmed",
                  "response-loss: repro-x06-response-lost committed once, read confirmed, one explicit replay returned 200",
                  "test kind::product_paths ... ok"):
        require(lines.count(event) == 1, "driver evidence")
    require(sum(line.startswith("test result: ok. 1 passed; 0 failed;") for line in lines) == 1,
            "test result")
    samples = re.findall(r"^\S+ (\d{3}) .+ \[grpc (\d+) ms\]$", log, re.M)
    require([int(n) for n, _ in samples] == list(range(1, 158)), "case sequence")
    maximum = max(int(ms) for _, ms in samples)
    window = re.findall(r"^\S+ comparison: 157 matched HTTP/gRPC cases, (\d+) ms$", log, re.M)
    require(len(window) == 1 and int(window[0]) <= 120000 and maximum <= 5000, "deadline")
    return dict(prepare_seconds=int(match[1]), paired_cases=len(samples),
                max_recorded_rpc_ms=maximum, comparison_ms=int(window[0]),
                nodes_ready=3, kindnet_ready=3, endpoint_matches=1,
                assignment_replay=200, assignment_conflict=409,
                checkpoint_head_after_rollback=4, committed_repro_rows=1,
                explicit_replays_after_confirmation=1)


if __name__ == "__main__":
    try:
        print(json.dumps(summarize(Path(sys.argv[1])), sort_keys=True))
    except (OSError, KeyError, ValueError, IndexError, TypeError):
        sys.exit("EVIDENCE=INCOMPLETE_OR_MISMATCH")
