"""Mutate copies of P11/P07 records only. No cluster or role accounts needed."""

from copy import deepcopy
import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[5] / "probes/0805-policy-boundaries"))
import direct
import recheck


class Replay(unittest.TestCase):
    def test_l03_r2(self):
        import tarfile
        with tarfile.open(HERE / "l03-r2/p11-r2.tar.gz") as archive:
            data = {m.name.removeprefix("evidence/").removeprefix("p11/"):
                    archive.extractfile(m).read().decode() for m in archive if m.isfile()}
        recheck.replay(data.__getitem__, r2=True)
        for path, change in [
            ("admission/guardrail-persisted.json", lambda x: x["items"].append({})),
            ("direct.json", lambda x: x["clients"][2]["events"][1].update(connected=True)),
            ("direct.json", lambda x: x["clients"].insert(2, x["clients"].pop(3))),
            ("identity-end.json", lambda x: x[1]["metadata"].update(uid="changed")),
            ("network-enforced.json", lambda x: x.pop("p11-positive")),
            ("application-results.json", lambda x: x[2].update(status=200)),
            ("application-results.json", lambda x: x[3].update(body={"value": "changed"})),
            ("application-results.json", lambda x: x[4].update(sent=None)),
            ("application-results.json", lambda x: x[11].update(observed_ns=0)),
        ]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                doc = json.loads(data[path])
                change(doc)
                recheck.replay({**data, path: json.dumps(doc)}.__getitem__, r2=True)
        for name in ("receiver-guardrail-final.jsonl", "receiver-development-final.jsonl"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                changed = {**data, name: data[name] + '{"event":"accepted"}\\n'}
                recheck.replay(changed.__getitem__, r2=True)



    def test_p07(self):
        tape = recheck.P07.read_text().splitlines()
        recheck.isolation(tape)
        for position in (4, 5, 11, 14, 22, 33, 48, 49, 50, 51):
            with self.subTest(line=position+1), self.assertRaises(ValueError):
                changed = tape.copy()
                changed[position] = "unconfirmed"
                recheck.isolation(changed)

    def test_timing(self):
        original = json.loads((HERE / "direct.json").read_bytes())
        recheck.timing(original)
        for index in range(6):
            changed = deepcopy(original)
            event, result = changed["clients"][index]["events"]
            result["time_ns"] = event["time_ns"] + 1
            with self.subTest(index=index), self.assertRaises(ValueError):
                recheck.timing(changed)

    def test_direct(self):
        data = json.loads((HERE / "direct.json").read_text())
        direct.verify(data)
        changes = {
            "lost after-control": lambda x: x["clients"].pop(),
            "unconfirmed listener": lambda x: x["receivers"]["guardrail"].pop(),
            "not listening": lambda x: x["clients"][2]["events"][1].update(error="ConnectionRefusedError"),
            "direct success": lambda x: x["clients"][3].update(code=0),
            "policy changed": lambda x: x["policy_end"].pop("egress-development"),
            "other pod": lambda x: x["end"]["development"].update(uid="new"),
            "other reply": lambda x: x["receivers"]["development"][2].update(request_id="other"),
            "unknown peer": lambda x: x["receivers"]["guardrail"][1].update(peer="unknown"),
            "missing source": lambda x: x["clients"][2]["events"][0].update(pod_uid=""),
            "wrong target": lambda x: x["clients"][3]["events"][0].update(address="wrong"),
            "extra accept": lambda x: x["receivers"]["guardrail"].insert(3, {"event": "accepted"}),
        }
        for name, change in changes.items():
            with self.subTest(name=name), self.assertRaises(ValueError):
                mutated = deepcopy(data)
                change(mutated)
                direct.verify(mutated)


if __name__ == "__main__":
    unittest.main()
