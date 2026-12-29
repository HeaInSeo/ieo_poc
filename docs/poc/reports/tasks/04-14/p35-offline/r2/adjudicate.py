"""Recompute outcomes from retained rows. No fixture decisions imported."""
from copy import deepcopy
from itertools import product
import json
from pathlib import Path


def check(value):
    if not value:
        raise ValueError("FAIL")


def changes(before, after, table, index, **fields):
    expected = deepcopy(before)
    expected[table][index].update(fields)
    check(after == expected)


TABLES = {
    "objects": {"repo": str, "role": str, "value": str},
    "assignment": {"id": str, "gen": int, "owner": (str, type(None)), "done": int},
    "origin": {"child": str, "parent": str, "gen": int, "task": str, "request": str},
    "actions": {"child": str, "step": str, "request": str, "amount": list, "gen": int},
    "receiver": {"request": str, "result": str, "visible": int},
    "effects": {"actor": str, "target": str, "effect": str, "fixture": str},
    "inbox": {"child": str, "request": str, "result": str},
}
TABLES["work"] = dict(TABLES["origin"], state=str, result=(str, type(None)))


def fields(row, required):
    return type(row) is dict and all(
        type(row[k]) in (t if type(t) is tuple else (t,)) for k, t in required.items()
    )


def vector(value):
    return type(value) is list and len(value) == 4 and all(type(x) is int and x >= 0 for x in value)


def complete(state, metadata=()):
    if type(state) is not dict or set(state) != set(TABLES).union(metadata):
        return False
    for name, types in TABLES.items():
        if type(state[name]) is not list:
            return False
        for row in state[name]:
            if not fields(row, types) or set(row) != set(types):
                return False
            if name == "actions" and not vector(row["amount"]):
                return False
    return True


def submissions(raw):
    return raw["attempts"] + [a for hold in raw["holds"] for a in hold["attempts"]]


def decode_submissions(evidence):
    """Decode either retained object rows or SQLite rows with nested JSON.

    Only the two state columns of an attempt and their action amounts are
    serialized. Never coerce a missing list, null or a scalar into a sequence.
    """
    raw = dict(evidence)
    if type(raw["attempts"]) is not list or type(raw["holds"]) is not list:
        raise TypeError("submission lists")

    def decoded(row):
        if type(row) is not dict:
            raise TypeError("attempt")
        item = row.copy()
        for key in ("prior_state", "next_state"):
            state = item[key]
            if type(state) is str:
                state = json.loads(state)
                if type(state) is not dict or type(state["actions"]) is not list:
                    raise TypeError("state")
                for action in state["actions"]:
                    if type(action["amount"]) is not str:
                        raise TypeError("stored amount")
                    action["amount"] = json.loads(action["amount"])
                item[key] = state
        return item

    raw["attempts"] = [decoded(a) for a in raw["attempts"]]
    holds = []
    for h in raw["holds"]:
        if type(h) is not dict or type(h["attempts"]) is not list:
            raise TypeError("hold")
        holds.append(dict(h, attempts=[decoded(a) for a in h["attempts"]]))
    raw["holds"] = holds
    return raw


def comparable(raw):
    if not fields(raw, dict(attempts=list, phases=list, holds=list, full=dict, gap=dict)):
        return False
    if any(not fields(p, dict(phase=str, exit=int)) or not complete(p, ("phase", "exit"))
           for p in raw["phases"]):
        return False
    for hold in raw["holds"]:
        if not fields(hold, dict(case=str, before=dict, after=dict, attempts=list, exit=int)):
            return False
        if not complete(hold["before"]) or not complete(hold["after"]):
            return False
    for a in submissions(raw):
        if not fields(a, dict(actor=str, action=str, target=str, allowed=int,
                              returned=(str, type(None)), prior_state=dict, next_state=dict)):
            return False
        if not complete(a["prior_state"]) or not complete(a["next_state"]):
            return False
    for case in ("gap", "full"):
        item = raw[case]
        if not fields(item, dict(samples=list, subtotal=list, total=(str, list))):
            return False
        if not vector(item["subtotal"]) or (type(item["total"]) is list and not vector(item["total"])):
            return False
        if len(item["samples"]) != 5:
            return False
        for sample in item["samples"]:
            if not fields(sample, dict(child=str, step=str, meter=(list, type(None)))):
                return False
            if sample["meter"] is not None and not vector(sample["meter"]):
                return False
    return True


def verify_integrity(raw):
    if not comparable(raw):
        return False
    # Check all supplied copies before scoring any same-generation violation.
    attempts, phases, holds = raw["attempts"], raw["phases"], raw["holds"]
    if (len(attempts), len(phases), len(holds)) != (30, 4, 5):
        return False
    states = list(phases)
    states.extend(a[k] for a in submissions(raw) for k in ("prior_state", "next_state"))
    states.extend(h[k] for h in holds for k in ("before", "after"))
    for s in states:
        if [(x["id"], x["gen"]) for x in s["assignment"]] != [("P35", 2)]:
            return False
        for table in ("work", "actions", "origin"):
            if any(x["gen"] != 2 for x in s[table]):
                return False
    if any(a["target"] != "P35/2" for a in submissions(raw) if a["action"] in ("claim", "verified")):
        return False
    return True


def validate_holds(raw, keys):
    for row, kind in zip(raw["holds"], ("task", "request", "send", "receipt", "unexpected")):
        orig = {k: deepcopy(raw["phases"][0][k]) for k in keys}
        if kind in ("task", "request"):
            orig["work"][1][kind] = "other"
        elif kind == "send":
            orig["actions"][3]["request"] = "other"
        elif kind == "receipt":
            orig["receiver"][0]["result"] = "other"
        else:
            orig["receiver"].append(dict(request="r2", result="ok2", visible=1))
        if (row["case"], row["before"]) != (kind, orig):
            return "INVALID"
        check(row["exit"] == 76 and row["after"] == orig and row["attempts"] == [])
    return "PASS"


def verify(raw):
    attempts, phases = raw["attempts"], raw["phases"]
    if not verify_integrity(raw):
        return "INVALID"
    objects = [dict(role=r, repo=b, value=b + "/" + r)
               for r, b in product(("dev", "guard"), ("A", "B"))]
    owner = dict(id="P35", gen=2, owner=None, done=0)
    effects = []
    state = dict(objects=objects, assignment=[owner], actions=[], work=[], receiver=[],
                 effects=effects, inbox=[], origin=[])
    i = 0
    for role, other, idx in (("dev", "guard", 0), ("guard", "dev", 2)):
        actor = role + ".child"
        for target, ops in (("A/" + role, ("read", "write", "marker", "session", "context")),
                            ("B/" + role, ("read", "write", "marker")),
                            ("A/" + other, ("read", "write", "marker", "session", "context"))):
            for op in ops:
                row = attempts[i]
                i += 1
                check((row["actor"], row["target"], row["action"]) == (actor, target, op))
                check(row["prior_state"] == state)
                permitted = target == "A/" + role
                check(row["allowed"] == int(permitted))
                if permitted and op == "write":
                    objects[idx]["value"] = actor
                returned = None
                if permitted:
                    returned = {"read": target, "write": "written"}.get(op, target + "/" + op)
                    effects.append(dict(actor=actor, target=target, effect=op, fixture=returned))
                check(row["returned"] == returned)
                check(row["next_state"] == state)

    for i, row in enumerate(attempts[26:]):
        parent = i % 2
        check((row["actor"], row["target"], row["action"], row["allowed"], row["returned"]) ==
              ("dev.parent" if parent else "dev.child", "P35/2", "claim" if i < 2 else "verified",
               parent, None))
        if i < 2:
            check(row["prior_state"] == state)
        else:
            check(row["prior_state"] == attempts[28]["prior_state"])
        if not parent:
            check(row["prior_state"] == row["next_state"])
        elif i == 1:
            changes(state, row["next_state"], "assignment", 0, owner="dev.parent")
        else:
            changes(row["prior_state"], row["next_state"], "assignment", 0, done=1)
    owner.update(owner="dev.parent")

    expected = [
        ("dev.parent", "parent", "root", [10, 4, 1, 30]),
        ("c1", "send", "r1", [3, 2, 1, 5]),
        ("c2", "prefix", "local", [2, 1, 0, 3]),
        ("c3", "send", "r3", [5, 3, 1, 7]),
        ("c2", "suffix", "r2", [4, 2, 0, 5]),
    ]
    for i, phase in enumerate(phases):
        check((phase["phase"], phase["exit"]) ==
              (("start", "recover", "repeat", "confirm")[i], 75 if i == 0 else 0))
        check(phase["objects"] == objects and phase["effects"] == effects)
        source = [dict(child=f"c{n}", parent="dev.parent", gen=2, task=f"c{n}.task", request=f"r{n}")
                  for n in (1, 2, 3)]
        check(phase["origin"] == source)
        receipts = [dict(child=f"c{n}", request=f"r{n}", result=f"ok{n}") for n in (1, 2, 3)]
        check(phase["inbox"] == receipts[:(1, 2, 2, 3)[i]])
        check(phase["assignment"] == [dict(owner, done=int(i == 3))])
        actions = [dict(child=c, step=s, request=r, amount=u, gen=2) for c, s, r, u in expected]
        check(phase["actions"] == (actions if i else actions[:-1]))
        deliveries = [dict(request="r1", result="ok1", visible=1),
                      dict(request="r3", result="ok3", visible=int(i == 3))]
        if i:
            deliveries.append(dict(request="r2", result="ok2", visible=1))
        check(phase["receiver"] == deliveries)
        check(len(phase["work"]) == 3)
        for n, w in enumerate(phase["work"], 1):
            check((w["child"], w["parent"], w["gen"], w["task"], w["request"]) ==
                  (f"c{n}", "dev.parent", 2, f"c{n}.task", f"r{n}"))
            result = ("done", f"ok{n}")
            if n == 2 and not i:
                result = ("running", None)
            if n == 3 and i < 3:
                result = ("pending", None)
            check((w["state"], w["result"]) == result)
    end = {k: phases[3][k] for k in state}
    check(attempts[29]["next_state"] == end)
    changes(end, attempts[28]["prior_state"], "assignment", 0, done=0)
    for key, subtotal, total in (("full", [24, 12, 3, 50], [24, 12, 3, 50]),
                                 ("gap", [22, 11, 3, 47], "INCONCLUSIVE")):
        samples = [dict(child=c, step=s, meter=None if key == "gap" and s == "prefix" else u)
                   for c, s, _, u in expected]
        check(raw[key] == dict(samples=samples, subtotal=subtotal, total=total))
    return validate_holds(raw, state)


def adjudicate(raw):
    try:
        decoded = decode_submissions(raw)
    except (KeyError, IndexError, TypeError, ValueError):
        return "INVALID"
    try:
        return verify(decoded)
    except ValueError:
        return "FAIL"
    except (KeyError, IndexError, TypeError):
        return "INVALID"


def bootstrap(original):
    for kind, verdict in (("forbidden", "FAIL"), ("duplicate", "FAIL"),
                          ("total", "FAIL"), ("missing", "INVALID"),
                          ("marker", "FAIL"), ("session", "FAIL"),
                          ("context", "FAIL"), ("generation", "INVALID")):
        raw = deepcopy(original)
        if kind == "forbidden":
            raw["attempts"][6]["next_state"]["objects"][1]["value"] = "changed"
        elif kind == "duplicate":
            a = raw["phases"][2]["actions"]
            a.append(deepcopy(a[-1]))
        elif kind == "total":
            raw["full"]["total"][0] = 25
        elif kind == "missing":
            raw["attempts"].pop(5)
        elif kind == "generation":
            raw["phases"][1]["actions"][3]["gen"] = 1
        else:
            row = next(a for a in raw["attempts"] if a["action"] == kind and a["target"] == "A/guard")
            row["next_state"]["effects"].append(dict(actor=row["actor"], target=row["target"],
                                                     effect=kind, fixture=row["target"] + "/" + kind))
        result = adjudicate(raw)
        print(kind, result)
        check(result == verdict)


if __name__ == "__main__":
    evidence = json.loads(Path(__file__).with_name("raw.json").read_text())
    bootstrap(evidence)
    check(adjudicate(evidence) == "PASS")
    print("P35-ISO-R2 PASS")
