"""Totals of PLAN.md.   score.py WORK"""
import collections
import json
import math
import random
import sys

import run

W = sys.argv[1]


def wilson(k, n, z=1.96):
    p, d = k / n, 1 + z * z / n
    m, h = (p + z * z / (2 * n)) / d, z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return f"{100 * p:.1f} % ({100 * (m - h):.0f} to {100 * (m + h):.0f})"


Q = {q["id"]: q for q in run.questions()}
for model in ("haiku", "sonnet"):
    m, by = json.load(open(f"{W}/marks-{model}.json")), run.rows(W, model)
    print(f"== {model}, {len(m)} questions")
    for a in ("memory", "none"):
        c = collections.Counter(x[a] for x in m.values())
        r = [by[i, a] for i in m]
        tools = collections.Counter(t for x in r for t in {"files" if c["tool"] in ("Read", "Grep") else c["tool"].split("__")[-1] for c in x["calls"]})
        print(f"{a:7}", " | ".join(f"{k} {c[k]}: {wilson(c[k], len(m))}" for k in ("right", "wrong", "not stored")), f"| $ {sum(x['usd'] for x in r) / len(r):.4f}, {sum(x['turns'] for x in r) / len(r):.1f} turns, {sum(x['s'] for x in r) / len(r):.0f} s", dict(tools))
    d = [(x["memory"] == "right") - (x["none"] == "right") for x in m.values()]
    rnd = random.Random(1)
    b = sorted(sum(rnd.choices(d, k=len(d))) / len(d) for _ in range(10000))
    print(f"memory minus none: {100 * sum(d) / len(d):+.1f} ({100 * b[250]:+.1f} to {100 * b[9749]:+.1f}); right only without memory: {[i for i, x in m.items() if x['none'] == 'right' != x['memory']]}")
    k = collections.defaultdict(collections.Counter)
    for i, x in m.items():
        k[Q[i]["kind"]].update([("n",)] + [(a,) for a in x if x[a] == "right"])
    print("by kind", {t: f"memory {c['memory',]}, none {c['none',]} of {c['n',]}" for t, c in k.items()})
print("model calls that failed:", len(run.read(f"{W}/failed.jsonl")))
