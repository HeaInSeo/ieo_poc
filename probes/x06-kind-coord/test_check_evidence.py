"""Replay the three historical X-06 archives without a cluster or credentials."""
import json
import re
import tarfile
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from check_evidence import summarize

DATA = Path(__file__).resolve().parents[2] / "docs/poc/reports/extra/X-06/evidence"


class EvidenceTest(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def load(self, name="kind-pass"):
        with tarfile.open(DATA / (name + ".tar.gz")) as archive:
            for field in ("prepared.txt", "driver.log", "objects.json", "nodes.json", "daemonsets.json"):
                info = archive.getmember("x06-evidence/" + field)
                self.assertTrue(info.isfile())
                (self.root / field).write_bytes(archive.extractfile(info).read())

    def test_previous_pass(self):
        self.load()
        result = summarize(self.root)
        original = json.loads((DATA / "kind-summary.json").read_text())
        self.assertEqual(result, {**{k: v for k, v in original.items() if k not in
                                     {"verdict", "grpc_pod_uid", "grpc_pod_ip", "pod_nodes"}},
                                  "nodes_ready": 3, "kindnet_ready": 3, "endpoint_matches": 1})

    def test_previous_failures(self):
        for name in ("first-attempt", "second-attempt"):
            with self.subTest(name=name):
                self.load(name)
                with self.assertRaises(ValueError):
                    summarize(self.root)

    def test_driver_mutations(self):
        self.load()
        driver = self.root / "driver.log"
        original = driver.read_text()
        for pattern, replacement in [
            (" 157 session status:", " 156 session status:"),
            (r"\[grpc \d+ ms\]", "[grpc 5001 ms]"),
            ("4707 ms", "120001 ms"),
            ("rollback: seq 5", "rollback: seq 6"),
            ("replay 200, conflict 409", "replay 200, conflict 200"),
            ("committed once", "committed twice"),
        ]:
            with self.subTest(pattern=pattern):
                changed = re.sub(pattern, replacement, original, count=1)
                self.assertNotEqual(original, changed)
                driver.write_text(changed)
                with self.assertRaises(ValueError):
                    summarize(self.root)

    def test_wrong_endpoint(self):
        self.load()
        objects = self.root / "objects.json"
        data = json.loads(objects.read_text())
        for obj in data["items"]:
            if obj["kind"] == "EndpointSlice":
                for endpoint in obj["endpoints"]:
                    endpoint["targetRef"]["uid"] = "other"
        objects.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "endpoint"):
            summarize(self.root)


if __name__ == "__main__":
    unittest.main()
