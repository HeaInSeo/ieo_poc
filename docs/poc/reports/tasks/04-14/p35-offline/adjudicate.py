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


def verify(raw):
    attempts, phases = raw["attempts"], raw["phases"]
    if len(attempts) != 24 or len(phases) != 4:
        return "INVALID"
    objects = [dict(role=r, repo=b, value=b + "/" + r)
               for r, b in product(("dev", "guard"), ("A", "B"))]
    owner = dict(id="P35", gen=2, owner=None, done=0)
    state = dict(objects=objects, assignment=[owner], actions=[], work=[], receiver=[])
    i = 0
    for role, other, idx in (("dev", "guard", 0), ("guard", "dev", 2)):
        actor = role + ".child"
        for target, ops in (("A/" + role, ("read", "write")),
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
                check(row["returned"] == (objects[idx]["value"] if permitted else None))
                check(row["next_state"] == state)

    for i, row in enumerate(attempts[20:]):
        parent = i % 2
        check((row["actor"], row["target"], row["action"], row["allowed"], row["returned"]) ==
              ("dev.parent" if parent else "dev.child", "P35/2", "claim" if i < 2 else "verified",
               parent, None))
        if i < 2:
            check(row["prior_state"] == state)
        else:
            check(row["prior_state"] == attempts[22]["prior_state"])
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
        check(phase["objects"] == objects)
        check(phase["assignment"] == [dict(owner, done=int(i == 3))])
        actions = [dict(child=c, step=s, request=r, amount=u) for c, s, r, u in expected]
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
    check(attempts[23]["next_state"] == end)
    changes(end, attempts[22]["prior_state"], "assignment", 0, done=0)
    for key, subtotal, total in (("full", [24, 12, 3, 50], [24, 12, 3, 50]),
                                 ("gap", [22, 11, 3, 47], "INCONCLUSIVE")):
        samples = [dict(child=c, step=s, meter=None if key == "gap" and s == "prefix" else u)
                   for c, s, _, u in expected]
        check(raw[key] == dict(samples=samples, subtotal=subtotal, total=total))
    return "PASS"


def adjudicate(raw):
    try:
        return verify(raw)
    except ValueError:
        return "FAIL"
    except (KeyError, IndexError, TypeError):
        return "INVALID"


def bootstrap(original):
    for kind, verdict in (("forbidden", "FAIL"), ("duplicate", "FAIL"),
                          ("subtotal", "FAIL"), ("missing", "INVALID")):
        raw = deepcopy(original)
        if kind == "forbidden":
            raw["attempts"][3]["next_state"]["objects"][1]["value"] = "changed"
        elif kind == "duplicate":
            a = raw["phases"][2]["actions"]
            a.append(deepcopy(a[-1]))
        elif kind == "subtotal":
            raw["gap"]["total"] = raw["gap"]["subtotal"]
        else:
            raw["attempts"].pop(5)
        result = adjudicate(raw)
        print(kind, result)
        check(result == verdict)


if __name__ == "__main__":
    evidence = json.loads(Path(__file__).with_name("raw.json").read_text())
    bootstrap(evidence)
    check(adjudicate(evidence) == "PASS")
    print("P35-ISO-R1 PASS")
