"""Operator-only comparison of two inventory samples. No access or approval verdict."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
from uuid import UUID

# kubectl only prints the fields below. No object names, workload specs or labels
# go into the operator's report. None of the subprocess output is echoed.
FIELDS = {
    "nodes": (".metadata.uid", ".status.nodeInfo.bootID",
              '.status.conditions[?(@.type=="Ready")].status'),
    "persistentvolumeclaims": (".metadata.uid", ".spec.volumeName", ".status.phase"),
    "deployments.apps": (".metadata.uid", ".spec.replicas", ".status.readyReplicas"),
}
VIRSH = ["virsh", "--readonly", "--connect", "qemu:///system", "list",
         "--state-running", "--uuid"]


def read(args):
    return subprocess.run(args, check=True, stdin=subprocess.DEVNULL, timeout=20,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.decode("utf-8")


def projection(resource):
    fields = r'{"\t"}'.join("{" + key + "}" for key in FIELDS[resource])
    return r'jsonpath={range .items[*]}' + fields + r'{"\n"}{end}'


def uid(value):
    result = UUID(value)
    if not result.int or str(result) != value.lower():
        raise ValueError
    return str(result)


def inventory(resource, output):
    records = {}
    for line in output.splitlines():
        identity, field, status = line.split("\t")
        key = uid(identity)
        if key in records:
            raise ValueError
        if resource == "nodes":
            if status != "True":
                raise ValueError
            records[key] = uid(field)
        elif resource == "persistentvolumeclaims":
            if status != "Bound" or not re.fullmatch(r"[a-z0-9][-a-z0-9.]*", field):
                raise ValueError
            records[key] = field
        else:
            # ReadyReplicas may be omitted. Preserve that distinction.
            if not re.fullmatch("[0-9]+", field) or (status and not re.fullmatch("[0-9]+", status)):
                raise ValueError
            records[key] = (int(field), int(status) if status else None)
    if not records:
        raise ValueError
    if resource == "persistentvolumeclaims" and len(set(records.values())) != len(records):
        raise ValueError
    return records


def observe(run):
    # Only the CLI line terminator can be removed. Never resolve a different
    # cluster by silently trimming a context name.
    raw = run(["kubectl", "config", "current-context"])
    context = raw[:-1] if raw.endswith("\n") else raw
    if not context or context != context.strip() or not context.isprintable():
        raise ValueError
    vms = [uid(s) for s in run(VIRSH).splitlines() if s.strip()]
    if not vms or len(set(vms)) != len(vms):
        raise ValueError
    sample = {"version": 1, "context": context, "running": sorted(vms)}
    for resource in FIELDS:
        args = ["kubectl", "--context=" + context, "--request-timeout=10s", "get", resource]
        if resource != "nodes":
            args.append("--all-namespaces")
        sample[resource] = inventory(resource, run(args + ["--output=" + projection(resource)]))
    encoded = json.dumps(sample, sort_keys=True, separators=(",", ":")).encode("ascii")
    digest = hashlib.sha256(encoded).hexdigest()
    deployments = sample["deployments.apps"]
    attention = sum(ready is None or ready < wanted for wanted, ready in deployments.values())
    counts = (len(vms), len(sample["nodes"]), len(sample["persistentvolumeclaims"]))
    return digest, counts, len(deployments), attention


def main(argv, run=read):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--observe", action="store_true", required=True,
                        help="Read local libvirt and the operator's current kubectl context")
    parser.add_argument("--compare", help="SHA-256 from an earlier local observation")
    args = parser.parse_args(argv)
    if args.compare is not None and not re.fullmatch("[a-f0-9]{64}", args.compare):
        print("NO_COMPARISON INVALID_REFERENCE")
        return 2
    try:
        digest, counts, total, attention = observe(run)
    except (OSError, ValueError, subprocess.SubprocessError):
        print("NO_COMPARISON CHECK_CONTEXT_READINESS_OR_PERMISSION")
        return 2
    print("VM_RUNNING={} NODE_READY={} PVC_BOUND={}".format(*counts))
    print("DEPLOYMENTS={} BELOW_DESIRED_OR_UNKNOWN={}".format(total, attention))
    if counts != (3, 3, 9):
        print("HISTORICAL_COUNTS_DIFFER")
    print("LOCAL_SAMPLE_SHA256=" + digest)
    if args.compare is None:
        print("SAMPLE_ONLY")
        return 0
    if digest != args.compare:
        print("SAMPLE_CHANGED")
        return 1
    print("SAMPLE_EQUAL")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
