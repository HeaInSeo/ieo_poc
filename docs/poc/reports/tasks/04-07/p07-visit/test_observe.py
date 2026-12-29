"""Only injected inputs are used here. Run with python3 -IB test_observe.py."""
import contextlib
import io
from pathlib import Path
import subprocess
import sys
import unittest
from uuid import UUID

sys.path.insert(0, str(Path(__file__).resolve().parent))
import observe


def synthetic(i):
    return str(UUID(int=i))


def baseline():
    return {
        "context": "fixture-private\n",
        "running": "".join(synthetic(i) + "\n" for i in (1, 2, 3)),
        "nodes": "".join("{}\t{}\tTrue\n".format(synthetic(i), synthetic(i + 3))
                         for i in (4, 5, 6)),
        "persistentvolumeclaims": "".join("{}\tprivate-pv-{}\tBound\n".format(synthetic(i), i)
                                          for i in range(10, 19)),
        "deployments.apps": "{}\t1\t1\n{}\t2\t1\n{}\t1\t\n".format(
            synthetic(20), synthetic(21), synthetic(22)),
    }


def capture(run, *args):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = observe.main(["--observe", *args], run)
    return code, out.getvalue()


class Comparison(unittest.TestCase):
    def setUp(self):
        self.data = baseline()
        self.digest = observe.observe(self.run_fixture)[0]

    def run_fixture(self, args):
        if args == ["kubectl", "config", "current-context"]:
            return self.data["context"]
        if args[0] == "virsh":
            self.assertEqual(args, ["virsh", "--readonly", "--connect", "qemu:///system",
                                    "list", "--state-running", "--uuid"])
            return self.data["running"]
        self.assertEqual(args[:4], ["kubectl", "--context=" + self.data["context"].split("\n")[0],
                                    "--request-timeout=10s", "get"])
        self.assertIn(args[4], ("nodes", "persistentvolumeclaims", "deployments.apps"))
        self.assertEqual(args[5:-1], [] if args[4] == "nodes" else ["--all-namespaces"])
        self.assertTrue(args[-1].startswith("--output=jsonpath="))
        return self.data[args[4]]

    def compare(self):
        return capture(self.run_fixture, "--compare", self.digest)

    def test_counts_and_redaction(self):
        code, out = capture(self.run_fixture)
        self.assertEqual(code, 0)
        self.assertIn("SAMPLE_ONLY", out)
        self.assertIn("VM_RUNNING=3 NODE_READY=3 PVC_BOUND=9", out)
        self.assertIn("DEPLOYMENTS=3 BELOW_DESIRED_OR_UNKNOWN=2", out)
        for value in ("private", synthetic(1), synthetic(10), synthetic(22)):
            self.assertNotIn(value, out)

    def test_reordered(self):
        for group in self.data:
            self.data[group] = "\n".join(reversed(self.data[group].splitlines())) + "\n"
        code, out = self.compare()
        self.assertEqual(code, 0)
        self.assertIn("SAMPLE_EQUAL", out)

    def test_same_counts_different_identity(self):
        for group, old, new in [
            ("context", "private", "other"),
            ("running", synthetic(1), synthetic(100)),
            ("nodes", synthetic(4), synthetic(100)),
            ("nodes", synthetic(7), synthetic(100)),
            ("persistentvolumeclaims", synthetic(10), synthetic(100)),
            ("persistentvolumeclaims", "pv-10", "pv-99"),
            ("deployments.apps", synthetic(20), synthetic(100)),
            ("deployments.apps", "1\t1\n", "1\t0\n"),
        ]:
            with self.subTest(group=group, old=old):
                self.data = baseline()
                self.data[group] = self.data[group].replace(old, new)
                code, out = self.compare()
                self.assertEqual(code, 1)
                self.assertIn("SAMPLE_CHANGED", out)

    def test_history_diff_and_missing_vm(self):
        self.data["running"] = self.data["running"].splitlines()[0]
        code, out = self.compare()
        self.assertEqual(code, 1)
        self.assertIn("HISTORICAL_COUNTS_DIFFER", out)

    def test_malformed_or_unready(self):
        for group, old, new in [
            ("running", synthetic(2), synthetic(1)),
            ("nodes", "True", "False"),
            ("nodes", "True", "Unknown"),
            ("nodes", "True", "True False"),
            ("nodes", synthetic(8), ""),
            ("nodes", synthetic(5), synthetic(4)),
            ("persistentvolumeclaims", "Bound", "Pending"),
            ("persistentvolumeclaims", "pv-11", "pv-10"),
            ("deployments.apps", "2\t1", "2\t?"),
            ("deployments.apps", "\t1\t1", "\t1"),
        ]:
            with self.subTest(group=group, old=old):
                self.data = baseline()
                self.data[group] = self.data[group].replace(old, new)
                code, out = self.compare()
                self.assertEqual(code, 2)
                self.assertNotIn("SHA256", out)

    def test_empty(self):
        for group in baseline():
            with self.subTest(group=group):
                self.data = baseline()
                self.data[group] = ""
                self.assertEqual(self.compare()[0], 2)

    def test_read_error(self):
        for fault in (PermissionError("private"), subprocess.TimeoutExpired("private", 1),
                      subprocess.CalledProcessError(1, "private", stderr=b"private")):
            calls = []

            def fail(args):
                calls.append(args)
                raise fault

            code, out = capture(fail)
            self.assertEqual(len(calls), 1)
            self.assertEqual(code, 2)
            self.assertNotIn("private", out)

    def test_ambiguous_context_stops_before_queries(self):
        for value in ("fixture-private \n", " fixture-private\n", "fixture-private\t\n",
                      "fixture-private\n\n", "fixture-private\nother\n", "fixture-private\x00\n"):
            with self.subTest(context=repr(value)):
                calls = []

                def switched(args):
                    calls.append(args)
                    if args == ["kubectl", "config", "current-context"]:
                        return value
                    # The apparently similar, unselected context would return
                    # the original sample and conceal any real change.
                    return self.run_fixture(args)

                code, out = capture(switched, "--compare", self.digest)
                self.assertEqual(code, 2)
                self.assertIn("NO_COMPARISON", out)
                self.assertNotIn("SHA256", out)
                self.assertEqual(calls, [["kubectl", "config", "current-context"]])

    def test_bad_reference_before_read(self):
        self.assertEqual(capture(self.fail, "--compare", "wrong")[0], 2)


if __name__ == "__main__":
    unittest.main()
