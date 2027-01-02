"""Stage 2.  python3 match.py dev OUT_FOLDER     every scorer on development, and the choice
             python3 match.py held OUT_FOLDER    the one held-out run, with choice.json"""
import json, math, re, shutil, sys
import numpy as np
from common import *
import gte
from pairs import *
from ordinary import ORDINARY

SCORERS = ("potion", "rerank", "fused", "gte")
LINE = re.compile(r"^(-?[\d.]+)\s+cos (-?[\d.]+) .* rr (-?[\d.]+)\s+#(\d+) ")
VEC = {}


def vec(t):
    if t not in VEC:
        VEC[t] = gte.encode(t)
    return VEC[t]


class Store:
    def __init__(self, name):
        shutil.rmtree(os.path.join(WORK, name), ignore_errors=True)
        self.e, self.cwd = env(name)
        self.texts = {}

    def add(self, t):
        if t in self.texts.values():
            return
        out = run(self.e, self.cwd, "remember", t)
        m = re.match(r"saved #(\d+) *\n", out)
        if not m:
            raise SystemExit(f"not stored as given: {t!r}: {out}")
        self.texts[int(m[1])] = t

    def best(self, q):
        """{scorer: (score, stored text)}: the best stored message by each."""
        if not self.texts:
            return {}
        out = run(self.e, self.cwd, "recall", "--explain", "-k", "20", "--", q)
        rows = [m for m in map(LINE.match, out.splitlines()) if m]
        res = {}
        for s, col in (("fused", 1), ("potion", 2), ("rerank", 3)):
            if rows:
                top = max(rows, key=lambda m: float(m[col]))
                res[s] = (float(top[col]), self.texts[int(top[4])])
        res["gte"] = max((float(vec(q) @ vec(t)), t) for t in self.texts.values())
        return res


def pairs(half, filtered):
    """The pairs of one half against one store of all their first messages."""
    groups = {"same": SAME, "other": OTHER, "oneoff": ONEOFF, "reversed": REVERSED}
    st = Store(f"p{half}{int(filtered)}")
    cases = [(g, a, b) for g, v in groups.items() for i, (a, b) in enumerate(v) if i % 2 == half]
    for _, a, _ in cases:
        if not filtered or candidate(a):
            st.add(a)
    return st, [{"group": g, "first": a, "second": b, "best": st.best(b) if not filtered or candidate(b) else {}}
                for g, a, b in cases]


def conversations(filtered):
    out = []
    for name, convs in projects():
        st = Store(f"c{name}{int(filtered)}")
        for i, c in enumerate(convs):
            if i:
                out += [{"project": name, "second": t, "best": st.best(t) if not filtered or candidate(t) else {}} for t in c]
            for t in c:
                if candidate(t) if filtered else SHAPED.match(t):
                    st.add(t)
    return out


def score(row, s):
    return row["best"].get(s, (-math.inf, ""))[0]


def found(row, s, t):
    return score(row, s) >= t and row["best"][s][1] == row["first"]


def counts(rows, ords, s, t, true):
    same = [r for r in rows if r["group"] == "same"]
    return {
        "found": sum(found(r, s, t) for r in same), "same": len(same),
        **{g: sum(score(r, s) >= t for r in rows if r["group"] == g) for g in ("other", "oneoff", "reversed")},
        "ordinary": sum(score(r, s) >= t and [r["second"], r["best"][s][1]] not in true for r in ords), "of": len(ords),
    }


here = os.path.dirname(os.path.abspath(__file__))
mode, outdir = sys.argv[1], sys.argv[2]
judged = os.path.join(here, "judged.json")
true = json.load(open(judged)) if os.path.exists(judged) else []

if mode == "dev":
    cache = os.path.join(outdir, "dev.json")
    if os.path.exists(cache):
        data = json.load(open(cache))
    else:
        data = {str(f): {"pairs": pairs(0, f)[1], "ord": conversations(f)} for f in (0, 1)}
        json.dump(data, open(cache, "w"))
    table = []
    for f in ("1", "0"):
        rows, ords = data[f]["pairs"], data[f]["ord"]
        for s in SCORERS:
            # The lowest threshold that keeps both development limits.
            values = sorted({score(r, s) for r in rows + ords if score(r, s) > -math.inf})
            for t in values:
                c = counts(rows, ords, s, t, true)
                if c["other"] + c["oneoff"] + c["reversed"] <= 1 and c["ordinary"] <= 0.005 * c["of"]:
                    break
            else:
                t, c = math.inf, counts(rows, ords, s, math.inf, true)
            table.append({"scorer": s, "filter": f == "1", "threshold": t, **c})
    for r in table:
        print(json.dumps(r))
    choice = max(table, key=lambda r: (r["found"], r["filter"]))
    print("choice:", json.dumps(choice))
    json.dump({"table": table, "choice": choice}, open(os.path.join(here, "choice.json"), "w"), indent=1)
    print("\nhighest ordinary matches, to be read:")
    for f in ("1", "0"):
        for s in SCORERS:
            for r in sorted(data[f]["ord"], key=lambda r: -score(r, s))[:4]:
                print(f, s, round(score(r, s), 3), json.dumps([r["second"], r["best"][s][1]]))
else:
    ch = json.load(open(os.path.join(here, "choice.json")))["choice"]
    s, t, f = ch["scorer"], ch["threshold"], ch["filter"]
    st, rows = pairs(1, f)
    ords = [{"second": q, "best": st.best(q) if not f or candidate(q) else {}} for q in ORDINARY]
    c = counts(rows, ords, s, t, [])
    near = c["other"] + c["oneoff"] + c["reversed"]
    marks = {"M1 ordinary <= 1": c["ordinary"] <= 1, "M2 near <= 1": near <= 1, "M3 found >= 15": c["found"] >= 15}
    json.dump({"choice": ch, "counts": c, "marks": marks, "pairs": rows,
               "ordinary_offers": [r for r in ords if score(r, s) >= t]}, open(os.path.join(here, "result.json"), "w"), indent=1)
    print(json.dumps(c), marks, "candidates among first", len(st.texts))
