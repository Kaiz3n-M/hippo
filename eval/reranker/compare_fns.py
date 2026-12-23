"""Shared by compare.py and hook.py."""
from math import comb
import numpy as np
import replay as R


def first(rows, a, k):
    out = []
    for r in rows:
        c = sorted((c for c in r["cands"] if c["rr"] is not None), key=lambda c: -(a * c["rr"] + R.LAM * c["fs"]))
        out.append(int(bool(r["expected"]) and any(x["id"] in r["expected"] for x in c[:k])))
    return np.array(out)


def pm(x, y, m=slice(None)):
    g, l = int((y > x)[m].sum()), int((y < x)[m].sum())
    n = g + l
    p = sum(comb(n, i) for i in range(max(g, l), n + 1)) / 2 ** n if n else 1
    return f"+{g} -{l} (one-sided p {p:.2f})"
