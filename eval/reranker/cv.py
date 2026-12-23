"""cv.py DUMPS BASE MODEL[@ALPHA]...: hook.py's measure with scale and offset
chosen on four fifths of the questions and counted on the fifth left out
(questions about the same memory, and the same question asked of another
store, stay together); mean of 20 random splits. Silence asked for in the
chosen part: the shipped model's own there. (The mix and the recipe were still
chosen on all of them.)"""
import sys, random
import numpy as np
import replay as R
from compare_fns import first
from evaluate import scores

dumps, base, *specs = sys.argv[1:]
rows = R.load(dumps, R.SETS + R.CROSS); P = R.pairs(rows); k = R.kinds(rows)
group = {}
for r in rows:  # first by the memory that answers it, then by the question
    if r["expected"]: group.setdefault(r["q"], r["set"] + r["expected"][0])
gid = np.array([group.get(r["q"], r["q"]) for r in rows]); names = sorted(set(gid))


def table(scales):
    return {a: (np.array([R.opens_at(r, a) for r in rows]), first(rows, a, 3) == 1) for a in scales}


def count(v): return np.array([v[k == n].sum() for n in ("ans", "offtopic", "unknown", "cross")], float)


R.attach(rows, scores(dumps, base, base, P))
at, top = table([1.0])[1.0]
ship = np.where(k == "ans", top & (at <= 0), at > 0)
print("shipped", count(ship))
for s in specs:
    R.attach(rows, scores(dumps, base, s, P)); T = table(R.SCALES); tot = []
    for seed in range(20):
        random.seed(seed); f = dict(zip(names, random.sample([i % 5 for i in range(len(names))], len(names)))); fold = np.array([f[g] for g in gid])
        got = np.zeros(len(rows), bool)
        for i in range(5):
            tr, best = fold != i, None
            for a, (at, top) in T.items():
                b = 99.0
                for n in ("offtopic", "unknown", "cross"):
                    m = tr & (k == n); b = min(b, np.sort(at[m])[::-1][int(ship[m].sum()) - 1] - 1e-4)
                n = (top & (at <= b) & tr).sum()
                if best is None or n > best[0]: best = n, a, b
            at, top = T[best[1]]
            got[~tr] = np.where(k == "ans", top & (at <= best[2]), at > best[2])[~tr]
        tot.append(count(got))
    print(s.split("/")[-1], np.mean(tot, 0).round(1), "sd", np.std(tot, 0).round(1), flush=True)
