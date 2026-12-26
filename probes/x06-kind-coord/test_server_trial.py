"""Exercise server-trial.sh with fake cluster commands. Never invoke real Podman."""
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
PASS = HERE.parents[1] / "docs/poc/reports/extra/X-06/evidence/kind-pass.tar.gz"


class TrialTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for name in ("bin", "probe", "config", "history"):
            (self.root / name).mkdir()
        (self.root / "SOURCE").write_text("synthetic\n")
        shutil.copy(HERE / "server-trial.sh", self.root)
        shutil.copy(HERE / "check_evidence.py", self.root / "probe")
        with tarfile.open(PASS) as archive:
            for name in ("driver.log", "objects.json", "nodes.json", "daemonsets.json", "prepared.txt"):
                item = archive.getmember("x06-evidence/" + name)
                self.assertTrue(item.isfile())
                (self.root / "history" / name).write_bytes(archive.extractfile(item).read())

    def stub(self, path, code):
        script = self.root / path
        script.write_text('#!/bin/bash\nset -eu\necho "$0 $*" >> "$PWD/calls"\n' + code + '\n')
        script.chmod(0o700)

    def simulate(self, case, result, creates, deletes, success=False):
        self.stub("bin/systemd-run", 'shift 5; exec "$@"')
        self.stub("bin/podman", """
if [[ $1 == info ]]; then
    controllers='"cpu","memory","pids"'
    if [[ "$CASE" == no_cpu ]]; then controllers='"memory","pids"'; fi
    printf '{"host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupControllers":[%s]},"store":{"graphRoot":"."}}' "$controllers"
fi""")
        self.stub("bin/df", "echo 'data x x 11999999 available'")
        self.stub("bin/kind", """
case "$1/$CASE" in
    get/occupied) echo ieo-x06;;
    create/create_error|load/load_error|delete/cleanup_error) exit 17;;
esac""")
        self.stub("bin/kubectl", """
case "$*" in
    "--kubeconfig $PWD/trial/kubeconfig --context kind-ieo-x06 "*) exit 0;;
    *) exit 2;;
esac""")
        self.stub("probe/run.sh", '[[ $CASE != product_error ]] || exit 3\ncp history/* "$3/"')
        subprocess.run(["bash", "-c", "sha256sum bin/* probe/* SOURCE server-trial.sh > SHA256SUMS"],
                       cwd=self.root, check=True)
        env = dict(PATH="/usr/bin:/bin", HOME=str(self.root), XDG_RUNTIME_DIR=str(self.root), CASE=case)
        p = subprocess.run(["bash", "server-trial.sh"], env=env, cwd=self.root,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
        self.assertEqual(p.returncode == 0, success, p.stdout)
        self.assertIn(result, p.stdout)
        calls = (self.root / "calls").read_text()
        self.assertEqual(calls.count("/bin/kind create cluster "), creates)
        self.assertEqual(calls.count("/bin/kind delete cluster "), deletes)

    def test_occupied(self):
        self.simulate("occupied", "STAGE=CLUSTER_NAME CLEANUP=NOT_CREATED", 0, 0)

    def test_missing_cpu(self):
        self.simulate("no_cpu", "STAGE=ROOTLESS_CGROUPS CLEANUP=NOT_CREATED", 0, 0)

    def test_create_error(self):
        self.simulate("create_error", "STAGE=CREATE CLEANUP=UNVERIFIED", 1, 0)

    def test_load_error(self):
        self.simulate("load_error", "X06=INCONCLUSIVE STAGE=LOAD CLEANUP=OK", 1, 1)

    def test_product_error(self):
        self.simulate("product_error", "X06=FAIL STAGE=PRODUCT_PATHS CLEANUP=OK", 1, 1)

    def test_pass(self):
        self.simulate("pass", "X06=PASS STAGE=COMPLETE CLEANUP=OK", 1, 1, True)

    def test_cleanup_error(self):
        self.simulate("cleanup_error", "X06=PASS STAGE=COMPLETE CLEANUP=CHECK", 1, 1)


if __name__ == "__main__":
    unittest.main()
