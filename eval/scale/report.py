#!/usr/bin/env python3
"""The figures of PLAN.md's second part. `report.py ROWS` (main.jsonl or part2.json); `report.py ROWS slim OUT`."""
import collections
import hashlib
import json
import os
import random
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
marks = J(H + "/../small/test/material/marks.json")
raw = open(sys.argv[1], encoding="utf-8").read()
rows = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
if sys.argv[2:3] == ["slim"]:
    keys = ["project", "task", "arm", "attempt", "lines", "requests", "wall", "usd", "broken", "tools", "first", "first_read", "usage", "window", "reached", "in_file", "searches", "reply", "diff"]
    json.dump([{k: r.get(k) for k in keys} for r in rows], open(sys.argv[3], "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    sys.exit()


def right(r):
    d = dict(x.rsplit(" ", 1) for x in r["lines"])
    parts = marks[f"{r['project']}/{r['task']}"]["parts"]
    return d.get("works") == "ok" and all(d.get(str(p + 1), "ok") == "ok" for p, v in enumerate(parts) if v)


g = {(f"{r['project']}/{r['task']}", r["arm"]): r for r in rows if not r["broken"]}
ts = sorted({t for t, a in g if (t, "o") in g and (t, "g") in g})
mean = lambda v: sum(v) / len(v)  # noqa: E731
print(f"{len(rows)} rows, {sum(bool(r['broken']) for r in rows)} broken, ${sum(r['usd'] for r in rows):.2f}; {len(ts)} tasks in both arms")
HALF = sorted({f"{r['project']}/{r['task']}" for r in J(H + "/../models/results-large.json") if r["task"] not in ("near", "none", "hard")}, key=lambda t: hashlib.sha256(t.encode()).hexdigest())[:18]
# The same tasks earlier: with the project's own notes (results.json, results-more.json) and with 685 notes (results-large.json).
EARLIER = {"own notes": ("results.json", "results-more.json"), "685 notes": ("results-large.json",)}
for label, sel in (("the half of the plan", HALF), ("all pairs run", ts)):
    print(f"\n{label}: {len(sel)} tasks")
    for a in "og":
        R = [g[t, a] for t in sel]
        print(f"  {a}: right {sum(map(right, R))} of {len(R)}; ${mean([r['usd'] for r in R]):.4f}, {mean([r['wall'] for r in R]):.0f} s, {mean([r['requests'] for r in R]):.1f} requests, {mean([sum(r['usage'].values()) for r in R]):.0f} tokens, first request {mean([r['first'] for r in R]):.0f} ({mean([r['first_read'] for r in R]):.0f} from cache)")
        print(f"     {'recall calls' if a == 'o' else 'searches or reads of notes/'}: {sum(r['searches'] for r in R)}, {sum(r['searches'] > 0 for r in R)} of {len(R)} sessions; needed parts that reached the session {sum(sum(r['reached']) for r in R)} of {sum(len(r['reached']) for r in R)}"
              + (f", of which in CLAUDE.md {sum(sum(r['in_file']) for r in R)}" if a == "g" else "")
              + f"; all of them in {sum(all(r['reached']) for r in R)} sessions, {sum(right(r) for r in R if all(r['reached']))} of those right; some missing {sum(not all(r['reached']) for r in R)}, {sum(right(r) for r in R if not all(r['reached']))} right")
    d = [(right(g[t, "o"]), right(g[t, "g"])) for t in sel]
    by = collections.defaultdict(lambda: [0, 0])
    for t, (o, q) in zip(sel, d):
        c = by[t.split("/")[0]]
        c[0], c[1] = c[0] + o - q, c[1] + 1
    v, rnd = list(by.values()), random.Random(1)
    out = sorted(100 * sum(x for x, _ in s) / sum(n for _, n in s) for s in (rnd.choices(v, k=len(v)) for _ in range(10000)))
    print(f"  o less g: {100 * sum(o - q for o, q in d) / len(sel):+.1f} points, 95% {out[250]:+.0f} to {out[-251]:+.0f}\n  o only {[t for t, (o, q) in zip(sel, d) if o and not q]}\n  g only {[t for t, (o, q) in zip(sel, d) if q and not o]}\n  both wrong {[t for t, (o, q) in zip(sel, d) if not o and not q]}")
    for name, files in EARLIER.items():
        e = {(f"{r['project']}/{r['task']}", r["arm"]): r for f in files for r in J(f"{H}/../models/{f}") if r["arm"] in "of" and not r["broken"]}
        print(f"  with {name}: o {sum(right(e[t, 'o']) for t in sel)}, file {sum(right(e[t, 'f']) for t in sel)}")
