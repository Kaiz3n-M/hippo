#!/usr/bin/env python3
"""Two arms of run.py on one set, scenario by scenario: compare.py SET.json BEFORE.json AFTER.json"""
import json
import math
import sys

RETIRE = ("corrected", "onlywrong", "passing", "partly")
data, a, b = (json.load(open(p, encoding="utf-8")) for p in sys.argv[1:4])
of = {s["id"]: s for s in data}


def lost(r):
    """A note that is still true is gone, and no live one holds its distinctive words."""
    s = of[r["id"]]
    others = any(i != r["target"] for i in r["gone"])
    own = r["kind"] not in RETIRE and r["target"] in r["gone"] and not any(
        s["old"].lower() in t.lower() for t in r["live"])
    return others or own


def per(rows, f, kinds=RETIRE):
    out = {}
    for r in rows:
        if r["kind"] in kinds:
            out.setdefault(r["id"], []).append(f(r))
    return {k: sum(v) / len(v) for k, v in out.items()}


for name, f in (("old gone", lambda r: r["old_gone"]), ("still shown as current", lambda r: r["stale_recall"])):
    x, y = per(a, f), per(b, f)
    n = sum(r["kind"] in RETIRE for r in a)
    up, down = sum(y[k] > x[k] for k in x), sum(y[k] < x[k] for k in x)
    m = up + down
    p = min(1, 2 * sum(math.comb(m, j) for j in range(max(up, down), m + 1)) / 2**m) if m else 1
    print(f"{name}: {sum(f(r) for r in a if r['kind'] in RETIRE)} -> {sum(f(r) for r in b if r['kind'] in RETIRE)} "
          f"of {n} readings; {len(x)} scenarios, more in {up}, fewer in {down}, two-sided sign test p = {p:.2g}")
for name, rows in (("before", a), ("after", b)):
    bad = [r for r in rows if lost(r)]
    print(f"possible loss of a true note, {name}: {len(bad)} of {len(rows)} readings; read these:")
    for r in bad:
        print("  ", r["id"], r["rep"], "|", " / ".join(r["lost"]), "=>", " / ".join(r["live"][-1:]))
