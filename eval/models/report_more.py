#!/usr/bin/env python3
"""The figures of PLAN.md's second part. `report_more.py ROWS [LOGS]`: the rows of `f` and `n`; `b` and `o` come from
results.json. LOGS: the folder of the stream logs, searched for any note in a session of `n`."""
import collections
import glob
import json
import os
import random
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
M = H + "/../small/test"
J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
marks, stored = J(M + "/material/marks.json"), J(M + "/stored.json")
raw = open(sys.argv[1], encoding="utf-8").read()
new = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
rows = J(H + "/results.json") + [r for r in new if r["arm"] in "fn"]


def kind(i):
    return i if i in ("near", "none", "hard") else "need"


def right(r):
    if kind(r["task"]) != "need":
        return r["lines"][:1] == ["right"]
    d = dict(x.rsplit(" ", 1) for x in r["lines"])
    parts = marks[f"{r['project']}/{r['task']}"]["parts"]
    return d.get("works") == "ok" and all(d.get(str(p + 1), "ok") == "ok" for p, v in enumerate(parts) if v)


g = {(f"{r['project']}/{r['task']}", r["arm"]): r for r in rows if not r["broken"]}
print(f"{sum(r['arm'] in 'fn' for r in rows)} rows of f and n, {sum(bool(r['broken']) for r in rows if r['arm'] in 'fn')} broken, ${sum(r['usd'] for r in rows if r['arm'] in 'fn'):.2f}")
for k in ("need", "none", "near", "hard"):
    ts = sorted({t for t, a in g if a == "f" and kind(t.split("/")[1]) == k})
    ts = [t for t in ts if all((t, a) in g for a in "nfob")]
    if not ts:
        continue
    print(f"\n{k}, {len(ts)} tasks: " + "; ".join(f"{a} {sum(right(g[t, a]) for t in ts)}" + (f" (misapplied {sum(g[t, a]['lines'][:1] == ['misapplied'] for t in ts)})" if k in ("near", "hard") else "") for a in "nfob"))
    print("  $ a session: " + "; ".join(f"{a} {sum(g[t, a]['usd'] for t in ts) / len(ts):.4f}" for a in "nfob"))
    if k != "need":
        continue
    for x, y in (("o", "f"), ("o", "n"), ("b", "f")):
        by = collections.defaultdict(lambda: [0, 0])
        for t in ts:
            c = by[t.split("/")[0]]
            c[0], c[1] = c[0] + right(g[t, x]) - right(g[t, y]), c[1] + 1
        v, rnd = list(by.values()), random.Random(1)
        out = sorted(100 * sum(d for d, _ in s) / sum(n for _, n in s) for s in (rnd.choices(v, k=len(v)) for _ in range(10000)))
        print(f"  {x} less {y}: {100 * sum(d for d, _ in v) / len(ts):+.1f} points, 95% {out[250]:+.0f} to {out[-251]:+.0f}; {x} only {sum(right(g[t, x]) and not right(g[t, y]) for t in ts)}, {y} only {sum(right(g[t, y]) and not right(g[t, x]) for t in ts)}")
    pairs = [t for t in ts]
    size = lambda n: sum(len(x[2]) for x in stored[n]["all"]) / 2.7  # noqa: E731
    more = [(g[t, "f"]["first"] - g[t, "n"]["first"]) / size(t.split("/")[0]) for t in pairs]
    print(f"  first request of f over n, in the notes' own tokens: {min(more):.2f} to {max(more):.2f}")
if sys.argv[2:]:
    hit, seen = [], 0
    for f in glob.glob(sys.argv[2] + "/*-n-1-*.jsonl"):
        n = os.path.basename(f).split("-")[1]
        text = " ".join(open(f, encoding="utf-8").read().replace("\\n", " ").split())
        seen += 1
        for _, _, note in stored[n]["all"]:
            note = " ".join(note.split())
            if any(json.dumps(note[i : i + 50], ensure_ascii=False)[1:-1] in text for i in range(0, max(1, len(note) - 49), 10)):
                hit.append((os.path.basename(f), note[:80]))
    print(f"\n{seen} logs of n searched for 50 characters in a row of any note of the project: {len(hit)} found", hit[:10])
