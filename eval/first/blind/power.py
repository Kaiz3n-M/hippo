"""How many projects the second test needs: tests drawn from the first one, their gain moved to a true one, judged by bar 1 as run.py does.   power.py [half] [PROJECTS...]

half: only about every second task of a project is asked."""
import json
import os
import sys
from collections import defaultdict

import numpy as np

TRUE, TESTS, DRAWN = (10, 14, 17), 1000, 1000
HALF, SIZES = "half" in sys.argv, [int(x) for x in sys.argv[1:] if x != "half"]
D = os.path.dirname(os.path.abspath(__file__))
marks, gain = json.load(open(D + "/material/marks.json")), defaultdict(lambda: defaultdict(list))
for x in map(json.loads, open(D + "/result/record.jsonl")):
    parts = [set(p) for p in marks[x["id"]]["parts"] if p] if x["is"] == "task" else []
    if parts:
        view = [sum(bool(p & {i for t in x[w] for i in t}) for p in parts) / len(parts) for w in ("off", "on")]
        gain[x["store"]][x["id"][:-1]].append(100 * (view[1] - view[0]))
STORES, TALKS = ("small", "large"), sorted(gain["small"])
NAMES = sorted({t.split("/")[0] for t in TALKS})
# project, conversation, task, store: the gains, and whether there is a task
G, T = np.zeros((6, 6, 4, 2)), np.zeros((6, 6, 4, 2))
for p, n in enumerate(NAMES):
    for c in range(6):
        for s, st in enumerate(STORES):
            v = gain[st].get(f"{n}/c{c + 1}", [])
            G[p, c, : len(v), s], T[p, c, : len(v), s] = v, 1
MEAN = G.sum((0, 1, 2)) / T.sum((0, 1, 2))
rnd = np.random.default_rng(1)


def held(n, move):
    """One test of n projects: whether bar 1 holds in both stores, and in each."""
    p, c = rnd.integers(6, size=n), rnd.integers(6, size=(n, 6))
    asked = T[p[:, None], c] * (rnd.random((n, 6, 4, 1)) < (0.5 if HALF else 1))
    s, m = (G[p[:, None], c] * asked).sum(2), asked.sum(2)
    s = s + m * move
    at = s.sum((0, 1)) / m.sum((0, 1))
    q, d = rnd.integers(n, size=(DRAWN, n)), rnd.integers(6, size=(DRAWN, n, 6))
    a, b = s[q[:, :, None], d].sum((1, 2)), m[q[:, :, None], d].sum((1, 2))
    low = np.quantile(a / b, 0.025, axis=0)
    ok = (at >= 10) & (low > 4)
    return ok.all(), *ok


print(f"the first test: {MEAN[0]:+.1f} small, {MEAN[1]:+.1f} large; how often bar 1 holds in both stores (small, large)\n\n| projects | " + " | ".join(f"true gain {t}" for t in TRUE) + " |\n|---|" + "---|" * len(TRUE))
for n in SIZES or (6, 12, 18, 24, 30, 36, 42, 48):
    cells = []
    for t in TRUE:
        r = np.mean([held(n, t - MEAN) for _ in range(TESTS)], axis=0)
        cells.append(f"{r[0]:.0%} ({r[1]:.0%}, {r[2]:.0%})")
    print(f"| {n} | " + " | ".join(cells) + " |", flush=True)
