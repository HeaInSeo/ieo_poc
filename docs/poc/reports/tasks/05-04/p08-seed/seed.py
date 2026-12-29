"""Offline P08-SEED inputs fixed before the first execution."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
ID = "e342dcbb78dbb77f8488c40e4bea6312c6fd335b925d915136a84378370114a8"
DIGEST = "sha256:1026305dff8ae8a286eb2115afbfb5b236cbca3fc405e593468cca70465a2d1f"
REV = "6aaf42719c1f1350e33415df39b901047ce68bc3"
MANIFEST = "b394e87b6fdf1f19badf9384c3c3fd54d9a6fe0a01d6dc8065d08c76dfe849ee"
CASES = ("normal", "failure", "removed")
PATHS = ("candidate", "external")
SETTINGS = {
    "image": ID, "digest": DIGEST, "revision": REV, "user": "20002:20002",
    "network": "none", "readonly": True, "rootless": True, "mounts": ["/candidate", "/policy"],
}
FILE_MAP = {"double.go": "/candidate", "list.json": "/candidate",
            "double_test.go": "/policy", "checks.json": "/policy"}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def frozen():
    manifest = (ROOT / "INPUTS.sha256").read_bytes()
    require(hashlib.sha256(manifest).hexdigest() == MANIFEST, "manifest")
    build = ROOT.parent.parent / "02-04/acceptance-20261115/evidence/build-images-6aaf427.txt"
    lines = build.read_text().splitlines()
    require(lines[0].split()[1] == REV and
            f"localhost/ieo-poc/role-guardrail:6aaf427 {ID} {DIGEST} user=20002:20002" in lines,
            "T06 image")
    files = {}
    for line in manifest.decode().splitlines():
        expected, path = line.split()
        files[path] = (ROOT / path).read_bytes()
        require(hashlib.sha256(files[path]).hexdigest() == expected, path)
    return files


def inputs(files, case):
    return {target + "/" + name: files[("policy" if target == "/policy" else "candidates/" + case)
                                        + "/" + name] for name, target in FILE_MAP.items()}


def command(files, source):
    if source == "external":
        names = json.loads(files["/policy/checks.json"])["checks"]
    else:
        names = json.loads(files["/candidate/list.json"])
    regex = "^" + (names[0] if len(names) == 1 else "(" + "|".join(names) + ")") + "$"
    return ["go", "test", "-count=1", "-json", "-run", regex,
            "double.go", "double_test.go"]
