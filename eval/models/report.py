#!/usr/bin/env python3
"""The figures of PLAN.md. `report.py ROWS [fails]` (main.jsonl of run.py, or results.json); `fails`: the failing
sessions of arm `b` in the order to read them."""
import hashlib
import json
import os
import random
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
M = H + "/../small/test/material"
marks = json.load(open(M + "/marks.json", encoding="utf-8"))
raw = open(sys.argv[1], encoding="utf-8").read()
rows = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
sha = lambda t: hashlib.sha256(t.encode()).hexdigest()  # noqa: E731


def half(ts):
    return set(sorted(ts, key=sha)[: (len(ts) + 1) // 2])


def kind(i):
    return i if i in ("near", "none", "hard") else "need"


def right(r):
    if kind(r["task"]) != "need":
        return r["lines"][:1] == ["right"]
    d = dict(x.rsplit(" ", 1) for x in r["lines"])
    parts = marks[f"{r['project']}/{r['task']}"]["parts"]
    return d.get("works") == "ok" and all(d.get(str(p + 1), "ok") == "ok" for p, v in enumerate(parts) if v)


last = {}
for r in rows:
    last[f"{r['project']}/{r['task']}", r["arm"]] = r
good = {k: r for k, r in last.items() if not r["broken"]}
print(f"{len(rows)} rows, {sum(bool(r['broken']) for r in rows)} broken rows, {len(last) - len(good)} units broken twice, ${sum(r['usd'] for r in rows):.2f}")
planned = {k: half({t for t, a in last if a == "b" and kind(t.split('/')[1]) == k}) for k in ("need", "none", "near", "hard")}
for k in ("need", "none", "near", "hard"):
    ts = sorted({t for t, a in good if kind(t.split("/")[1]) == k})
    both = [t for t in ts if t in planned[k] and (t, "b") in good and (t, "o") in good]
    b = [good[t, "b"] for t in ts if (t, "b") in good]
    line = f"{k}: b {sum(map(right, b))}/{len(b)}"
    if both:
        x, y = [right(good[t, "b"]) for t in both], [right(good[t, "o"]) for t in both]
        line += f"; on the half with both: b {sum(x)}/{len(both)}, o {sum(y)}/{len(both)}"
        if k == "need":
            by = {}
            for t, p, q in zip(both, x, y):
                c = by.setdefault(t.split("/")[0], [0, 0])
                c[0], c[1] = c[0] + p - q, c[1] + 1
            v, rnd = list(by.values()), random.Random(1)
            out = sorted(100 * sum(d for d, _ in s) / sum(n for _, n in s) for s in (rnd.choices(v, k=len(v)) for _ in range(10000)))
            line += f"; b less o {100 * (sum(x) - sum(y)) / len(both):+.1f} points, 95% {out[250]:+.0f} to {out[-251]:+.0f}"
    if k in ("near", "hard"):
        line += f"; misapplied b {sum(r['lines'][:1] == ['misapplied'] for r in b)}, o {sum(good[t, 'o']['lines'][:1] == ['misapplied'] for t in ts if (t, 'o') in good)}"
    print(line)
for a in "bo":
    rs = [r for (t, x), r in good.items() if x == a]
    print(f"{a}: ${sum(r['usd'] for r in rs) / len(rs):.4f} and {sum(r['requests'] for r in rs) / len(rs):.1f} requests a session")
if sys.argv[2:] == ["fails"]:
    for t in sorted((t for (t, a), r in good.items() if a == "b" and kind(t.split("/")[1]) == "need" and not right(r)), key=sha):
        print(t, good[t, "b"]["lines"])
