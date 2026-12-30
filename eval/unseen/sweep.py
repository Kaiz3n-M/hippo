"""Can any measure tell the notes of the decision asked for from the rest of its conversation?   sweep.py KEEP WORK

For each measure every possible line is tried; shown is the one that wins most parts while at least 40% (and 30%) of what is told belongs to the decision, at tasks from conversations with several decisions.
The lines are chosen on the very tasks they are counted on, so these figures flatter. Then the measures together, fitted by logistic regression without the project that is counted (leave one out)."""
import json
import math
import sys

import rest  # noqa: E402
from rest import CASES, by, marks, tell

KIN = json.load(open(sys.argv[2] + "/kin.json"))


def kin(how, k=4):
    def f(c, i):
        v = [KIN[c["id"]].get(str(j), {}).get(str(i), [0] * 7)[k] for j in c["with"]]
        return how(v) if v else 0
    return f


def beside_best(c, i):
    """Places from the shown note that is nearest to the message."""
    best = max(c["with"], key=lambda j: c["near"]["message"].get(j, [0] * 7)[4])
    return -abs(i - best)


def between(c, i):
    return float(any(j < i for j in c["with"]) and any(j > i for j in c["with"]))


def over_shown(way):
    def f(c, i):
        n = c["near"][way]
        return n.get(i, [0] * 7)[4] - sum(n.get(j, [0] * 7)[4] for j in c["with"]) / len(c["with"])
    return f


M = {f"{w}, {s}": by(w, s) for w in ("message", "file", "both") for s in rest.SCORES}
M |= {f"{w}, against the shown ones": over_shown(w) for w in ("message", "file", "both")}
M |= {"nearest place": lambda c, i: -c["place"][i], "places from the best shown note": beside_best, "between two shown": between, "nearest shown note, encoders": kin(max), "shown notes in the mean, encoders": kin(lambda v: sum(v) / len(v)), "nearest shown note, words": kin(max, 1)}


def auc(value, cs):
    """How often a note of the decision stands above one of another decision, within a task."""
    n = w = 0
    for c in cs:
        a, b = ([value(c, i) for i in c["pool"] if (i in c["own"]) == x] for x in (True, False))
        n += len(a) * len(b)
        w += sum((x > y) + (x == y) / 2 for x in a for y in b)
    return w / n if n else 0


def fitted():
    """A probability for each note, from a fit on the other projects."""
    import numpy as np
    names = ["message, encoders", "message, rare words", "file, encoders", "file, rare words", "both, encoders", "both, words", "message, against the shown ones", "both, against the shown ones", "nearest place", "places from the best shown note", "between two shown", "nearest shown note, encoders", "shown notes in the mean, encoders", "nearest shown note, words"]
    rows = [(c["id"].split("-")[0], c["id"], i, [max(M[n](c, i), -20) for n in names], i in c["own"], c["many"]) for c in CASES if c["pool"] for i in c["pool"]]
    p = {}
    for project in {r[0] for r in rows}:
        tr = [r for r in rows if r[0] != project and r[5]]
        x, y = np.array([r[3] for r in tr], float), np.array([r[4] for r in tr], float)
        mu, sd = x.mean(0), x.std(0) + 1e-9
        x = np.c_[np.ones(len(x)), (x - mu) / sd]
        w = np.zeros(x.shape[1])
        for _ in range(3000):
            w -= 0.1 * (x.T @ (1 / (1 + np.exp(-x @ w)) - y) / len(y) + 0.02 * np.r_[0, w[1:]])
        for r in rows:
            if r[0] == project:
                p[r[1], r[2]] = float(1 / (1 + math.exp(-(np.r_[1, (np.array(r[3]) - mu) / sd] @ w))))
    return lambda c, i: p[c["id"], i]


M["all of them, fitted on the other projects"] = fitted()
many = [c for c in CASES if c["many"] and c["pool"]]
print("| measure | above, of pairs in a task | line for 40%: parts won, told, of the decision (several / all), tells at tasks, where nothing was decided | line for 30% |\n|---|---:|---|---|")
for name, v in M.items():
    lines = sorted({v(c, i) for c in CASES for i in c["pool"]})
    cells = []
    for bar in (0.4, 0.3):
        best = None
        for l in lines:
            r = marks(lambda c: tell(c, v, l))
            if r["told many"] >= 5 and r["same many"] / r["told many"] >= bar and (best is None or r["has"] > best["has"]):
                best = r
        cells.append(f"{best['has'] - best['had']} of 120; {best['told']}; {best['same many'] / best['told many']:.0%} / {best['same'] / best['told']:.0%}; {best['speaks']} of 96; {best['open told']} of 48" if best else "none")
    print(f"| {name} | {auc(v, many):.2f} | {cells[0]} | {cells[1]} |")
