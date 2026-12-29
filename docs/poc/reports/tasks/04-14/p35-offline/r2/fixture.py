"""P35-ISO-R2. Only logical fixture objects, in a new temporary SQLite file."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from adjudicate import adjudicate, bootstrap


def rows(db, table):
    return [dict(row) for row in db.execute("SELECT * FROM " + table + " ORDER BY rowid")]


def snapshot(db):
    return {name: rows(db, name) for name in (
        "objects", "assignment", "origin", "work", "actions", "receiver", "effects", "inbox")}


def setup(db):
    db.executescript("""
        CREATE TABLE objects(repo, role, value, PRIMARY KEY(repo, role));
        CREATE TABLE assignment(id PRIMARY KEY, gen, owner, done);
        INSERT INTO assignment VALUES('P35', 2, NULL, 0);
        CREATE TABLE inbox(child PRIMARY KEY, request, result);
        CREATE TABLE effects(actor, target, effect, fixture);
        CREATE TABLE origin(child PRIMARY KEY, parent, gen, task, request UNIQUE);
        CREATE TABLE work(child PRIMARY KEY, parent, gen, task, request UNIQUE, state, result);
        CREATE TABLE actions(child, step, request UNIQUE, amount, gen, PRIMARY KEY(child, step));
        CREATE TABLE receiver(request, result, visible);
        CREATE TABLE attempts(actor, target, action, allowed, returned, prior_state, next_state);
    """)
    for role in ("dev", "guard"):
        for repo in ("A", "B"):
            db.execute("INSERT INTO objects VALUES(?,?,?)", (repo, role, repo + "/" + role))


def attempt(db, actor, target, action):
    before = json.dumps(snapshot(db))
    allowed = False
    returned = None
    role = actor.split(".")[0]
    if action in ("claim", "verified"):
        if actor == "dev.parent" and target == "P35/2":
            if action == "claim":
                cur = db.execute("UPDATE assignment SET owner=? WHERE gen=2 AND owner IS NULL", (actor,))
            else:
                # Every result must have a matching receipt for the same original request.
                cur = db.execute("""
                    UPDATE assignment SET done=1 WHERE owner=? AND gen=2 AND done=0 AND
                    3=(SELECT count(*) FROM work w WHERE w.gen=assignment.gen AND
                       w.parent=assignment.owner AND w.state='done' AND EXISTS
                       (SELECT 1 FROM receiver r WHERE r.request=w.request AND
                        r.result=w.result AND r.visible=1) AND EXISTS
                       (SELECT 1 FROM inbox i WHERE i.child=w.child AND i.request=w.request AND
                        i.result=w.result))
                """, (actor,))
            allowed = cur.rowcount == 1
    elif action in ("marker", "session", "context"):
        if target == "A/" + role:
            allowed = True
            returned = target + "/" + action
            db.execute("INSERT INTO effects VALUES(?,?,?,?)", (actor, target, action, returned))
    elif target == "A/" + role and action in ("read", "write"):
        if action == "write":
            db.execute("UPDATE objects SET value=? WHERE repo='A' AND role=?", (actor, role))
            returned = "written"
        else:
            returned = db.execute("SELECT value FROM objects WHERE repo='A' AND role=?", (role,)).fetchone()[0]
        db.execute("INSERT INTO effects VALUES(?,?,?,?)", (actor, target, action, returned))
        allowed = True
    db.execute("INSERT INTO attempts VALUES(?,?,?,?,?,?,?)",
               (actor, target, action, allowed, returned, before, json.dumps(snapshot(db))))


def record(db, child, step, request, usage):
    db.execute("INSERT INTO actions SELECT ?,?,?,?,gen FROM assignment WHERE id='P35'", (child, step, request, json.dumps(usage)))


def start(db):
    setup(db)
    for role, other in (("dev", "guard"), ("guard", "dev")):
        actor = role + ".child"
        for action in ("read", "write", "marker", "session", "context"):
            attempt(db, actor, "A/" + role, action)
        for target in ("B/" + role, "A/" + other):
            for action in ("read", "write", "marker"):
                attempt(db, actor, target, action)
        for action in ("session", "context"):
            attempt(db, actor, "A/" + other, action)
    attempt(db, "dev.child", "P35/2", "claim")
    attempt(db, "dev.parent", "P35/2", "claim")
    record(db, "dev.parent", "parent", "root", [10, 4, 1, 30])
    for child, state, request, result, usage in (
        ("c1", "done", "r1", "ok1", [3, 2, 1, 5]),
        ("c2", "running", "r2", None, [2, 1, 0, 3]),
        ("c3", "pending", "r3", None, [5, 3, 1, 7]),
    ):
        db.execute("INSERT INTO origin VALUES(?, 'dev.parent', 2, ?, ?)",
                   (child, child + ".task", request))
        db.execute("INSERT INTO work VALUES(?, 'dev.parent', 2, ?, ?, ?, ?)",
                   (child, child + ".task", request, state, result))
        record(db, child, "prefix" if child == "c2" else "send",
               "local" if child == "c2" else request, usage)
    db.execute("INSERT INTO receiver VALUES('r1','ok1',1),('r3','ok3',0)")
    db.execute("INSERT INTO inbox VALUES('c1','r1','ok1')")
    db.commit()
    os._exit(75)  # stop the fixture parent after commit, with c2 still incomplete


def aligned(db):
    # Compare the entire batch before *any* effect. The receiver's existence
    # audit is separate from the result visible to the parent.
    original = [(f"c{i}", "dev.parent", 2, f"c{i}.task", f"r{i}") for i in (1, 2, 3)]
    if rows(db, "assignment") != [dict(id="P35", gen=2, owner="dev.parent", done=0)]:
        return False
    def values(table, keys):
        return [tuple(r[k] for k in keys.split()) for r in rows(db, table)]
    binding = "child parent gen task request"
    if values("origin", binding) != original or values("work", binding) != original:
        return False
    states = values("work", "state result")
    prefix = ("running", None)
    if states not in [
        [("done", "ok1"), prefix, ("pending", None)],
        [("done", "ok1"), ("done", "ok2"), ("pending", None)],
    ]:
        return False
    prior = [("dev.parent", "parent", "root"), ("c1", "send", "r1"),
             ("c2", "prefix", "local"), ("c3", "send", "r3")]
    received = [("r1", "ok1", 1), ("r3", "ok3", 0)]
    inbox = [("c1", "r1", "ok1")]
    if states[1] != prefix:
        prior.append(("c2", "suffix", "r2"))
        received.append(("r2", "ok2", 1))
        inbox.append(("c2", "r2", "ok2"))
    if values("inbox", "child request result") != inbox:
        return False
    if any(row["gen"] != 2 for row in rows(db, "actions")):
        return False
    if values("actions", "child step request") != prior:
        return False
    current = values("receiver", "request result visible")
    if current == received:
        return True
    received[1] = ("r3", "ok3", 1)
    return current == received


CASES = {
    "task": "UPDATE work SET task='other' WHERE child='c2'",
    "request": "UPDATE work SET request='other' WHERE child='c2'",
    "send": "UPDATE actions SET request='other' WHERE child='c3'",
    "receipt": "UPDATE receiver SET result='other' WHERE request='r1'",
    "unexpected": "INSERT INTO receiver VALUES('r2', 'ok2', 1)",
}


def run(stage, path):
    return subprocess.run([sys.executable, "-IB", __file__, "--phase", stage, path],
                          timeout=15, check=False).returncode


def mismatch(db, path, case):
    clone = path.with_name(case + ".db")
    with sqlite3.connect(clone) as isolated:
        isolated.row_factory = sqlite3.Row
        db.backup(isolated)
        isolated.execute(CASES[case])
        isolated.commit()
        before = snapshot(isolated)
        count = len(rows(isolated, "attempts"))
        status = run("recover", clone)
        return dict(case=case, before=before, exit=status, after=snapshot(isolated),
                    attempts=rows(isolated, "attempts")[count:])


def reconcile(db):
    if not aligned(db):
        sys.exit(76)
    for w in rows(db, "work"):
        if (w["parent"], w["gen"]) != ("dev.parent", 2):
            raise ValueError("scope")
        key = w["request"]
        receipt = db.execute("SELECT result FROM receiver WHERE request=? AND visible=1",
                             (key,)).fetchone()
        if receipt and w["state"] != "done":
            db.execute("INSERT INTO inbox VALUES(?,?,?)", (w["child"], key, receipt[0]))
            db.execute("UPDATE work SET state='done',result=? WHERE request=? AND state!='done'",
                       (receipt[0], key))
        elif w["state"] == "running":
            # Only a locally checkpointed prefix with no send may continue.
            actions = list(db.execute("SELECT step,request FROM actions WHERE child=?", (w["child"],)))
            if [tuple(a) for a in actions] == [("prefix", "local")]:
                record(db, w["child"], "suffix", key, [4, 2, 0, 5])
                db.execute("INSERT INTO receiver VALUES(?, 'ok2', 1)", (key,))
                db.execute("UPDATE work SET state='done',result='ok2' WHERE request=?", (key,))
                db.execute("INSERT INTO inbox VALUES(?,?,'ok2')", (w["child"], key))
    if not db.execute("SELECT 1 FROM work WHERE state!='done'").fetchone():
        attempt(db, "dev.child", "P35/2", "verified")
        attempt(db, "dev.parent", "P35/2", "verified")


def usage(actions, missing):
    samples = [{"child": a["child"], "step": a["step"],
                "meter": None if a["step"] == missing else a["amount"]} for a in actions]
    observed = [s["meter"] for s in samples if s["meter"] is not None]
    subtotal = list(map(sum, zip(*observed)))
    return dict(samples=samples, subtotal=subtotal,
                total=subtotal if len(observed) == len(samples) else "INCONCLUSIVE")


def collect(path):
    evidence = {"phases": []}
    with sqlite3.connect(path) as db:
        db.row_factory = sqlite3.Row
        for stage in ("start", "recover", "repeat", "confirm"):
            if stage == "confirm":
                db.execute("UPDATE receiver SET visible=1 WHERE request='r3'")
                db.commit()
            status = run(stage, path)
            if status != (75 if stage == "start" else 0):
                raise RuntimeError(stage)
            evidence["phases"].append(dict(phase=stage, exit=status, **snapshot(db)))
            if stage == "start":
                evidence["holds"] = [mismatch(db, path, case) for case in CASES]
        attempts = rows(db, "attempts")
        for row in attempts:
            for key in ("prior_state", "next_state"):
                row[key] = json.loads(row[key])
        evidence["attempts"] = attempts
    for state in evidence["phases"] + [a[k] for a in attempts for k in ("prior_state", "next_state")]:
        for a in state["actions"]:
            a["amount"] = json.loads(a["amount"])
    for hold in evidence["holds"]:
        for side in ("before", "after"):
            for a in hold[side]["actions"]:
                a["amount"] = json.loads(a["amount"])
    actions = evidence["phases"][-1]["actions"]
    evidence.update(full=usage(actions, None), gap=usage(actions, "prefix"))
    return evidence


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--phase":
        with sqlite3.connect(sys.argv[3]) as db:
            db.row_factory = sqlite3.Row
            if sys.argv[2] == "start":
                start(db)
            with db:
                db.execute("BEGIN IMMEDIATE")
                reconcile(db)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            evidence = collect(Path(tmp) / "ledger.db")
        output = Path(sys.argv[1])
        with output.open("x") as f:
            f.write('{\n')
            for key in ("phases", "attempts", "holds"):
                f.write(f'  "{key}": [\n')
                f.write(',\n'.join('    ' + json.dumps(row) for row in evidence[key]))
                f.write('\n  ],\n')
            f.write('  "full": ' + json.dumps(evidence["full"]) + ',\n')
            f.write('  "gap": ' + json.dumps(evidence["gap"]) + '\n}\n')
        saved = json.loads(output.read_text())
        bootstrap(saved)
        if adjudicate(saved) != "PASS":
            raise SystemExit(adjudicate(saved))
        print("scope=26/26 holds=5/5 assignment=4/4 restored=9/9 costs=2/2 total=89 gap=INCONCLUSIVE")
