#!/usr/bin/env python3
"""The figures of PLAN.md's third part. `report_large.py ROWS`: the rows of `f` and `o` on the large stores, as
main.jsonl or as results-large.json. `report_large.py ROWS slim OUT` writes the latter. The small runs come from
results.json (`o`) and results-more.json (`f`)."""
import collections
import hashlib
import json
import os
import random
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
marks, stored = J(H + "/../small/test/material/marks.json"), J(H + "/../small/test/stored.json")
raw = open(sys.argv[1], encoding="utf-8").read()
rows = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
for r in rows:
    r.setdefault("recalls", sum(1 for c, _ in r.get("recalled") or [] if "query" in c or "ids" in c))
if sys.argv[2:3] == ["slim"]:
    keys = ["project", "task", "arm", "attempt", "lines", "requests", "wall", "usd", "broken", "tools", "recalls", "first", "first_read", "usage", "shown", "reply", "diff"]
    json.dump([{k: r.get(k) for k in keys} for r in rows], open(sys.argv[3], "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    sys.exit()


def kind(i):
    return i if i in ("near", "none", "hard") else "need"


def right(r):
    if kind(r["task"]) != "need":
        return r["lines"][:1] == ["right"]
    d = dict(x.rsplit(" ", 1) for x in r["lines"])
    parts = marks[f"{r['project']}/{r['task']}"]["parts"]
    return d.get("works") == "ok" and all(d.get(str(p + 1), "ok") == "ok" for p, v in enumerate(parts) if v)


key = lambda r: f"{r['project']}/{r['task']}"  # noqa: E731
g = {(key(r), r["arm"]): r for r in rows if not r["broken"]}
small = {(key(r), r["arm"]): r for f in ("results.json", "results-more.json") for r in J(f"{H}/{f}") if r["arm"] in "of" and not r["broken"]}
mean = lambda v: sum(v) / len(v)  # noqa: E731
print(f"{len(rows)} rows, {sum(bool(r['broken']) for r in rows)} broken, ${sum(r['usd'] for r in rows):.2f}")
for k in ("need", "none", "near", "hard"):
    ts = sorted({t for t, a in g if kind(t.split("/")[1]) == k})
    ts = [t for t in ts if (t, "f") in g and (t, "o") in g]
    if not ts:
        continue
    print(f"\n{k}, {len(ts)} tasks")
    for a in "of":
        R = [g[t, a] for t in ts]
        tok = [sum(r["usage"].values()) for r in R]
        out = [r["usage"]["outputTokens"] for r in R]
        print(f"  {a}: right {sum(map(right, R))}" + (f", misapplied {sum(r['lines'][:1] == ['misapplied'] for r in R)}" if k in ("near", "hard") else "")
              + f"; ${mean([r['usd'] for r in R]):.4f}, {mean([r['wall'] for r in R]):.0f} s, {mean([r['requests'] for r in R]):.1f} requests, {mean(tok):.0f} tokens ({mean(out):.0f} out), first request {mean([r['first'] for r in R]):.0f} ({mean([r['first_read'] for r in R]):.0f} from cache)")
        if a == "o":
            c = [r["recalls"] for r in R]
            print(f"     recall: {sum(c)} calls, {sum(x > 0 for x in c)} of {len(R)} sessions; notes that came in: {mean([len(r['shown']) for r in R]):.0f} of 685 (min {min(len(r['shown']) for r in R)}, max {max(len(r['shown']) for r in R)})")
    d = [(right(g[t, "o"]), right(g[t, "f"])) for t in ts]
    by = collections.defaultdict(lambda: [0, 0])
    for t, (o, f) in zip(ts, d):
        c = by[t.split("/")[0]]
        c[0], c[1] = c[0] + o - f, c[1] + 1
    v, rnd = list(by.values()), random.Random(1)
    out = sorted(100 * sum(x for x, _ in s) / sum(n for _, n in s) for s in (rnd.choices(v, k=len(v)) for _ in range(10000)))
    print(f"  o less f: {100 * sum(o - f for o, f in d) / len(ts):+.1f} points, 95% {out[250]:+.0f} to {out[-251]:+.0f}; o only {[t for t, (o, f) in zip(ts, d) if o and not f]}, f only {[t for t, (o, f) in zip(ts, d) if f and not o]}, both wrong {[t for t, (o, f) in zip(ts, d) if not o and not f]}")
    for a in "of":
        s = [t for t in ts if (t, a) in small]
        both = sum(right(g[t, a]) and right(small[t, a]) for t in s)
        print(f"  {a}, against the project's own notes alone ({len(s)} tasks): {sum(right(small[t, a]) for t in s)} then, {sum(right(g[t, a]) for t in s)} now; right both times {both}, wrong both times {sum(not right(g[t, a]) and not right(small[t, a]) for t in s)}; lost {[t for t in s if right(small[t, a]) and not right(g[t, a])]}, gained {[t for t in s if not right(small[t, a]) and right(g[t, a])]}; then ${mean([small[t, a]['usd'] for t in s]):.4f}")
    if k == "need":
        seen = {}
        for t in ts:
            n = t.split("/")[0]
            text = {i: x for i, _, x in stored[n]["all"]}
            need = {i for p in marks[t]["parts"] for i in (p if isinstance(p, list) else [p]) if p}
            got = set(g[t, "o"]["shown"])
            seen[t] = all(hashlib.sha256(text[i].encode()).hexdigest()[:12] in got for i in need)
        for label, val in (("every note marked for the task came in", True), ("some did not", False)):
            s = [t for t in ts if seen[t] == val]
            print(f"  o, {label}: {len(s)} sessions, {sum(right(g[t, 'o']) for t in s)} right")
