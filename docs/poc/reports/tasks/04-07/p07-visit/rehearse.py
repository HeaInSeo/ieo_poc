"""Exercise the real CLI parsers against a loopback fixture and libvirt test driver."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_observe import capture, synthetic

KINDS = {
    "nodes": ("Node", False),
    "persistentvolumeclaims": ("PersistentVolumeClaim", True),
    "deployments": ("Deployment", True),
}
REQUESTS = []


def resources(index):
    return [dict(name=k, kind=KINDS[k][0], namespaced=KINDS[k][1], verbs=["list"])
            for k in index]


def listing(kind, version, count, start, details):
    items = []
    for n in range(count):
        meta = dict(name="sample-" + str(n), uid=synthetic(start + n))
        if kind != "Node":
            meta["namespace"] = "default"
        items.append(dict(kind=kind, apiVersion=version, metadata=meta, **details(n)))
    return dict(kind=kind + "List", apiVersion=version, items=items)


def fixtures():
    apps = {"groupVersion": "apps/v1", "version": "v1"}
    return {
        "/api": dict(kind="APIVersions", apiVersion="v1", versions=["v1"]),
        "/apis": dict(kind="APIGroupList", apiVersion="v1", groups=[
            dict(name="apps", versions=[apps], preferredVersion=apps)]),
        "/api/v1": dict(kind="APIResourceList", apiVersion="v1", groupVersion="v1",
                        resources=resources(["nodes", "persistentvolumeclaims"])),
        "/apis/apps/v1": dict(kind="APIResourceList", apiVersion="v1", groupVersion="apps/v1",
                              resources=resources(["deployments"])),
        "/api/v1/nodes": listing("Node", "v1", 3, 4, lambda n: dict(status=dict(
            conditions=[dict(type="Ready", status="True")], nodeInfo=dict(bootID=synthetic(n + 7))))),
        "/api/v1/persistentvolumeclaims": listing("PersistentVolumeClaim", "v1", 9, 10,
            lambda n: dict(spec=dict(volumeName="private-pv-" + str(n)), status=dict(phase="Bound"))),
        "/apis/apps/v1/deployments": listing("Deployment", "apps/v1", 3, 20, lambda n: dict(
            spec=dict(replicas=[1, 2, 1][n]), status={} if n == 2 else dict(readyReplicas=1))),
    }


class Fixture(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        path = urlsplit(self.path).path
        REQUESTS.append(path)
        data = self.server.responses.get(path)
        body = json.dumps(data).encode()
        self.send_response(200 if data else 404)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def require(check):
    if not check:
        raise RuntimeError("fixture mismatch")


def exercise(server, home):
    name = "loopback-fixture"
    config = home / "config"
    config.write_text(json.dumps({
        "apiVersion": "v1", "kind": "Config", "current-context": name, "users": [],
        "contexts": [{"name": name, "context": {"cluster": name}}],
        "clusters": [{"name": name, "cluster": {
            "server": "http://127.0.0.1:" + str(server.server_port)}}],
    }))
    env = {"HOME": str(home), "PATH": os.environ["PATH"], "KUBECONFIG": str(config)}

    def isolated(args):
        if args[0] == "virsh":
            args = ["virsh", "--readonly", "--connect", "test:///default",
                    "list", "--state-running", "--uuid"]
        else:
            require(args[0] == "kubectl" and args[1] in ("config", "--context=" + name))
            args = ["kubectl", "--kubeconfig=" + str(config)] + args[1:]
        return subprocess.run(args, check=True, timeout=20, env=env, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.decode()

    rc, out = capture(isolated)
    require(rc == 0 and "VM_RUNNING=1 NODE_READY=3 PVC_BOUND=9" in out)
    require("BELOW_DESIRED_OR_UNKNOWN=2" in out and "HISTORICAL_COUNTS_DIFFER" in out)
    require(name not in out and "private" not in out and synthetic(4) not in out)
    digest = out.split("LOCAL_SAMPLE_SHA256=")[1].splitlines()[0]
    same = capture(isolated, "--compare", digest)
    require(same[0] == 0 and "SAMPLE_EQUAL" in same[1])
    server.responses["/api/v1/nodes"]["items"][0]["status"]["nodeInfo"]["bootID"] = synthetic(30)
    changed = capture(isolated, "--compare", digest)
    require(changed[0] == 1 and "SAMPLE_CHANGED" in changed[1])
    server.responses["/api/v1/nodes"]["items"][1]["status"]["conditions"][0]["status"] = "Unknown"
    require(capture(isolated, "--compare", digest)[0] == 2)
    require(set(REQUESTS) == set(server.responses))
    # Two real kubeconfig entries differ only by a trailing space. The CLI
    # must stop after reading the name, before either inventory is queried.
    alternate = json.loads(config.read_text())
    alternate["current-context"] = name + " "
    alternate["contexts"].append({"name": name + " ", "context": {"cluster": name}})
    config.write_text(json.dumps(alternate))
    require(isolated(["kubectl", "config", "current-context"]) == name + " \n")
    calls = []

    def counted(args):
        calls.append(args)
        return isolated(args)

    rc, out = capture(counted, "--compare", digest)
    require(rc == 2 and "NO_COMPARISON" in out and "SHA256" not in out)
    require(calls == [["kubectl", "config", "current-context"]])
    print("AMBIGUOUS_CONTEXT held=1 inventory_commands=0")
    print("SYNTHETIC virsh=test kubectl=loopback initial=1 equal=1 changed=1 incomplete=1")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as root, HTTPServer(("127.0.0.1", 0), Fixture) as service:
        service.responses = fixtures()
        thread = threading.Thread(target=service.serve_forever, daemon=True)
        thread.start()
        try:
            exercise(service, Path(root))
        finally:
            service.shutdown()
            thread.join()
