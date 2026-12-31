#!/usr/bin/env python3
"""The sessions' part of PILOT.md's stop rule. `pilot-report.py ROWS` (main.jsonl of pilot.py, or pilot-results.json)."""
import collections
import json
import os
import random
import sys

H = os.path.dirname(os.path.abspath(__file__))
L = lambda f: json.load(open(f"{H}/{f}", encoding="utf-8"))  # noqa: E731
marks, sort = L("pilot-marks.json"), L("sort.json")
raw = open(sys.argv[1], encoding="utf-8").read()
rows = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
good = {}
for r in rows:
    if not r.get("broken"):
        good[f"{r['project']}/{r['task']}", r["arm"], r["rep"]] = r["lines"]
tasks = sorted(t for t in marks if all((t, a, rep) in good for a in "bn" for rep in (1, 2)))


def kept(t, a, rep):
    x = good[t, a, rep]  # ["works", "ok", "1", "no", ...]: a name and ok or no
    d = dict(v.split() for v in x) if " " in x[0] else dict(zip(x[::2], x[1::2]))
    return d


def kind(t, i):
    k = sort.get(t, {}).get(str(i), "plain")
    return {"a proposal": "a", "a wish": "a", "not weak": "plain"}.get(k, k)


parts = [(t, i + 1, kind(t, i + 1)) for t in tasks for i in range(len(marks[t]["n"])) if marks[t]["b"][i] and marks[t]["n"][i]]
ok = lambda t, a, rep, i: kept(t, a, rep).get(str(i)) == "ok"  # noqa: E731
print(f"{len(rows)} rows, {sum(bool(r.get('broken')) for r in rows)} broken, {len(tasks)} of {len(marks)} decisions complete; ${sum(r.get('usd', 0) for r in rows):.2f}")


def rate(ks, a):
    ps = [p for p in parts if p[2] in ks]
    return sum(ok(t, a, rep, i) for t, i, _ in ps for rep in (1, 2)), 2 * len(ps)


def spread(ks):
    """New less old, in points, with decisions drawn again and again."""
    by = collections.defaultdict(lambda: [0, 0])
    for t, i, k in parts:
        if k in ks:
            by[t][0] += sum(ok(t, "n", r, i) - ok(t, "b", r, i) for r in (1, 2))
            by[t][1] += 2
    v, rnd = list(by.values()), random.Random(1)
    out = sorted(100 * sum(x for x, _ in s) / sum(y for _, y in s) for s in (rnd.choices(v, k=len(v)) for _ in range(20000)))
    return f"{out[500]:+.0f} to {out[-501]:+.0f}"


for name, ks in (("settled, weakly worded (a, b)", "ab"), ("a", "a"), ("b", "b"), ("plain", ("plain",)), ("unclear (d)", "d"), ("open (c)", "c")):
    (x, n), (y, _) = rate(ks, "b"), rate(ks, "n")
    if n:
        print(f"{name}: old {x}/{n} ({x / n:.0%}), new {y}/{n} ({y / n:.0%}), {100 * (y - x) / n:+.1f} points, 95% {spread(ks)}")


def whole(t, a, rep):
    """Every counted part kept; open parts are not counted, since there holding back is right."""
    ps = [i for tt, i, k in parts if tt == t and k != "c"]
    return all(ok(t, a, rep, i) for i in ps) if ps else None


for a in "bn":
    v = [whole(t, a, r) for t in tasks for r in (1, 2)]
    print(f"{a}: tasks with every counted part kept {sum(x is True for x in v)}/{sum(x is not None for x in v)}; 'works' {sum(kept(t, a, r).get('works') == 'ok' for t in tasks for r in (1, 2))}/{2 * len(tasks)}")
print("open decisions, sessions that built at least one part:")
for t in tasks:
    ps = [i for tt, i, k in parts if tt == t and k == "c"]
    if ps:
        print(" ", t, {a: [[int(ok(t, a, r, i)) for i in ps] for r in (1, 2)] for a in "bn"})
