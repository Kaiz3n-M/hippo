"""How `recall` could put the question and its other wordings (`also`) together, at equal length.
phrases.py KEEP [half]     on scaleN.pkl of replay.py; no model

A wide reply (k above 10) in which anything clears the threshold is today in the reranker's order of `query` alone: `also` counts for nothing.
Each way below keeps the first few of that reply and fills the rest of its length."""
import os
import pickle
import sys
from collections import Counter

import numpy as np

from ways import F, half, rest, kin, swap, turns, vectors

K = sys.argv[1]


def rrf(lists, c):
    s = Counter()
    for v in lists:
        for r, i in enumerate(v[:400], 1):
            s[i] += 1 / (c + r)
    return [i for i, _ in s.most_common()]


def orders(d, vec):
    ids, a, b = vec
    s = np.array([(a @ np.array(o) + F * (b @ np.array(f))) / 3 for o, f in d["each"]])
    by = lambda x: [int(i) for i in ids[np.argsort(-x, kind="stable")[:400]]]  # noqa: E731
    each = [by(x) for x in s]
    return {"question alone": each[0], "mean": by(s.mean(0)), "best wording": by(s.max(0)), "in turn": turns(each), "fusion, 60": rrf(each, 60), "fusion, 10": rrf(each, 10), "each": each}


def fill(ids, lst, first):
    a = ids[:first]
    return (a + [i for i in lst if i not in a])[: len(ids)]


def ways():
    w = {"today": lambda ids, o: ids}
    for name in ("question alone", "mean", "best wording", "in turn", "fusion, 60", "fusion, 10"):
        w[f"{name}; first 3 stay"] = lambda ids, o, n=name: fill(ids, o[n], 3)
    for m in (0, 5, 10):
        w[f"mean; first {m} stay"] = lambda ids, o, m=m: fill(ids, o["mean"], m)
        w[f"in turn; first {m} stay"] = lambda ids, o, m=m: fill(ids, o["in turn"], m)
    w["today and mean by turns"] = lambda ids, o: turns_([ids, o["mean"]], len(ids))
    w["today, mean, in turn by turns"] = lambda ids, o: turns_([ids, o["mean"], o["in turn"]], len(ids))
    for c in (5, 10, 30):
        w[f"today and wordings fused, {c}"] = lambda ids, o, c=c: rrf([ids] + o["each"], c)[: len(ids)]
        w[f"the same; first 3 stay, {c}"] = lambda ids, o, c=c: fill(ids, rrf([ids] + o["each"], c), 3)
    return w


turns_ = lambda ls, n: turns([v[: max(n, 1)] for v in ls])[:n]  # noqa: E731


def load(size):
    z = pickle.load(open(f"{K}/scale{size}.pkl", "rb"))
    vec = vectors(K + "/master.db", z["mem"])
    for x in z["rows"]:
        for c in x["calls"]:
            if c["d"]:
                c["ids"] = [i for i in c["ids"] if i in z["mem"]]
                c["o"] = orders(c["d"], vec)
                c["rk"] = {"encoders": {i: r for r, (_, i) in enumerate(c["d"]["near"])}}
                c["wide"] = len(c["ids"]) > 10
    return z


def count(rows, mem, f, wide, c_=None):
    r = Counter()
    for x in rows:
        P, start = [set(p) for p in x["parts"] if p], set(x["start"]) | set(x["prompt"])
        if not any(c["d"] and c["wide"] == wide for c in x["calls"]):
            continue
        had, was, need = set(start), set(start), x["kind"] == "need"
        for c in x["calls"]:
            new = f(c["ids"], c["o"]) if c["d"] and c["wide"] == wide else c["ids"]
            if c_ and c["d"] and c["wide"] == wide:  # the conversation's own, in the place of what was seen or is last
                new = swap(new, rest(new, had, mem, c_, c["rk"], 3, 3, 1), had)
            if c["d"] and c["wide"] == wide:
                k = "" if need else "no "
                r[k + "calls"] += 1
                r[k + "chars"] += sum(len(mem[i][0]) + 20 for i in new)
                if need:
                    r["call"] += sum(bool(p & set(new)) for p in P)
                    r["of"] += len(P)
            had |= set(new)
            was |= set(c["ids"])
        if need:
            r["n"] += 1
            r["parts"] += len(P)
            r["view"] += sum(bool(p & had) for p in P)
            r["all"] += all(p & had for p in P)
            r["lost"] += sum(bool(p & was) and not p & had for p in P)
            r["won"] += sum(bool(p & had) and not p & was for p in P)
    return r


if __name__ == "__main__":
    print("parts in the call's own reply; in all replies of the session; sessions with all parts; parts lost and won; characters a call | at questions that nothing answers")
    for size in (700, 2000, 5000, 10000):
        if not os.path.exists(f"{K}/scale{size}.pkl"):
            continue
        z = load(size)
        for wide in (True, False):
            for h in (0, 1) if sys.argv[2:] else (None,):
                rows = [x for x in z["rows"] if h is None or half(x["project"]) == h]
                print(f"\n{size} notes, {'more than 10' if wide else 'up to 10'} notes in the reply{'' if h is None else f', half {h}'}")
                conv = kin(z["mem"])
                todo = [(w, f, None) for w, f in ways().items()] + [(w + " + talk", f, conv) for w, f in ways().items() if w in ("today", "fusion, 10; first 3 stay", "the same; first 3 stay, 10", "in turn; first 3 stay")]
                for w, f, c_ in todo:
                    r = count(rows, z["mem"], f, wide, c_)
                    print(f"  {w:32} call {r['call']:3d}/{r['of']}  session {r['view']:3d}/{r['parts']}  all {r['all']:3d}/{r['n']}  -{r['lost']} +{r['won']}  chars {r['chars'] / max(1, r['calls']):5.0f} ({r['calls']}) | {r['no chars'] / max(1, r['no calls']):5.0f} ({r['no calls']})")
