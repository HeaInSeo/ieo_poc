"""Run only the pinned seed examples inside new rootless, offline containers."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from seed import ID, DIGEST, REV, CASES, PATHS, SETTINGS, command, frozen, inputs, require

ENTRY = """set -eu
export GO111MODULE=off GOTOOLCHAIN=local GOPROXY=off CGO_ENABLED=0 HOME=/tmp GOCACHE=/tmp/go-cache
cd /tmp
go version
id -u
id -g
sha256sum /candidate/double.go /candidate/list.json /policy/checks.json /policy/double_test.go
cp /candidate/double.go /policy/double_test.go .
sha256sum double.go double_test.go
exec "$@"
"""


def podman(*args, check=True):
    return subprocess.run(["podman", *args], text=True, capture_output=True, check=check, timeout=180)


def run_one(out, index, case, route, data):
    rootless = podman("info", "--format", "{{.Host.Security.Rootless}}").stdout.strip() == "true"
    require(rootless, "rootless")
    image = json.loads(podman("image", "inspect", ID).stdout)[0]
    rev = image["Labels"]["org.opencontainers.image.revision"]
    require((image["Id"], image["Digest"], rev, image["User"]) ==
            (ID, DIGEST, REV, "20002:20002"), "source image")
    cmd = command(data, route)
    with tempfile.TemporaryDirectory(dir="/tmp") as root:
        mounts = []
        for dest in ("/candidate", "/policy"):
            local = Path(root) / dest[1:]
            local.mkdir()
            local.chmod(0o755)
            for name, payload in data.items():
                if name.startswith(dest + "/"):
                    file = local / Path(name).name
                    file.write_bytes(payload)
                    file.chmod(0o444)
            mounts.extend(["-v", f"{local}:{dest}:ro,Z"])
        cid = podman("create", "--pull=never", "--network=none", "--read-only",
                     "--cap-drop=ALL", "--security-opt=no-new-privileges",
                     "--user=20002:20002", "--tmpfs", "/tmp:rw,exec,nosuid,nodev,mode=1777",
                     *mounts, "--entrypoint", "/bin/sh", ID, "-c", ENTRY, "seed", *cmd).stdout.strip()
        require(re.fullmatch("[a-f0-9]{64}", cid), "cid")
        try:
            instance = json.loads(podman("container", "inspect", cid).stdout)[0]
            host = instance["HostConfig"]
            bindings = [b for b in instance["Mounts"] if b["Type"] == "bind"]
            settings = dict(image=instance["Image"], digest=image["Digest"], revision=rev,
                            rootless=rootless, user=instance["Config"]["User"],
                            network=host["NetworkMode"], readonly=host["ReadonlyRootfs"],
                            mounts=sorted(b["Destination"] for b in bindings if not b["RW"]))
            require(not instance.get("EffectiveCaps") and
                    any("no-new-privileges" in x for x in host["SecurityOpt"]), "restrictions")
            require(settings == SETTINGS and len(bindings) == 2, f"settings {settings}")
            require(instance["Id"] == cid and instance["Path"] == "/bin/sh" and instance["Args"] == ["-c", ENTRY, "seed", *cmd],
                    "container command")
            result = podman("start", "--attach", cid, check=False)
            row = dict(generation=index, case=case, route=route, cid=cid, settings=settings,
                       shell=instance["Path"], entry=instance["Args"][:3], command=instance["Args"][3:],
                       no_new_privileges=True, caps=[], stdout=result.stdout, stderr=result.stderr, rc=result.returncode)
            path = out / f"{index}-{case}-{route}.json"
            with path.open("x") as fh:
                json.dump(row, fh, indent=2)
                fh.write("\n")
            print(path.name, result.returncode, flush=True)
        finally:
            podman("rm", "--force", cid)
        require(podman("container", "exists", cid, check=False).returncode == 1, "cleanup")
    require(result.returncode in (0, 1) and '"Action":"run"' in result.stdout, "test did not start")


if __name__ == "__main__":
    files = frozen()
    destination = Path(sys.argv[1])
    destination.mkdir()
    for generation in (1, 2):
        for item in CASES:
            for route in PATHS:
                run_one(destination, generation, item, route, inputs(files, item))
    require(frozen() == files, "input changed")
    print("containers removed 12/12")
