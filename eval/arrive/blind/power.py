#!/usr/bin/env python3
"""How often the blind test of PLAN.md would hold its bar, by measure, size and number of tasks. `power.py` (numpy).

What it takes from data (all used material, so these are guesses about new material):
  today, sessions with every needed part: about 89% at 685 notes (eval/models, third part: 32 of 36), 65% at 5,000
  templated notes (eval/scale, part 2: 13 of 20). Honest notes at 2,500 are guessed at 78%.
  the new rule wins back a share of the sessions that miss a part: replay.json (eval/arrive's replays, the queries
  unchanged) says 85% at 700 and 58% at 2,000. In real sessions an agent asks again by itself, so 70, 50 and 30%.
  a task is done as decided in 71% of the sessions with every part (32 of 45) and 5% of the others (0 of 11).
  a session that misses a part has 2 of 3 parts in 8 of 10, else 1 of 3."""
import numpy as np
from statistics import NormalDist

Z = NormalDist().inv_cdf
TODAY = {700: 0.89, 2500: 0.78}
CLOSES = {"70%": 0.7, "50%": 0.5, "30%": 0.3}
RIGHT, RIGHT_MISSING = 0.71, 0.05
# How alike two sessions of one task are (a latent normal): in what arrives, and in what the agent then does.
ALIKE, ALIKE_DOING = 0.6, 0.7


def tests(projects, tasks, today, closes, spread, rng, n=2000, alike=ALIKE):
    """Draws `n` tests. For each measure: the gain of each project (points), shape (n, projects)."""
    shape = (n, projects, tasks)
    # The gain of a project: the middle one, moved by `spread` of it, never below nothing.
    gain = np.clip((1 - today) * closes * (1 + spread * rng.standard_normal((n, projects, 1))), -0.05, 1 - today)
    u, v = rng.standard_normal(shape), rng.standard_normal(shape)
    out = {}
    got = []
    for p in (np.full((n, projects, 1), today), today + gain):
        p = np.clip(p, 0.001, 0.999)
        cut = np.vectorize(Z)(p)
        every = np.sqrt(alike) * u + np.sqrt(1 - alike) * rng.standard_normal(shape) < cut
        parts = np.where(every, 1.0, np.where(rng.random(shape) < 0.8, 2 / 3, 1 / 3))
        doing = np.sqrt(ALIKE_DOING) * v + np.sqrt(1 - ALIKE_DOING) * rng.standard_normal(shape)
        right = doing < np.where(every, Z(RIGHT), Z(RIGHT_MISSING))
        got.append({"every part": every * 1.0, "parts": parts, "done": right * 1.0})
    for k in got[0]:
        out[k] = 100 * (got[1][k] - got[0][k]).mean(axis=2)
    return out


def holds(by_project):
    """The bar: the lower end of the 95% range over projects above 0 (the normal range of the projects' means)."""
    k = by_project.shape[1]
    t = {16: 2.13, 19: 2.10, 20: 2.09, 24: 2.07, 30: 2.05, 36: 2.03, 42: 2.02}[k]
    m, se = by_project.mean(axis=1), by_project.std(axis=1, ddof=1) / np.sqrt(k)
    return m - t * se > 0


if __name__ == "__main__":
    DESIGNS = ((16, 6), (19, 6), (24, 6), (30, 6), (36, 6), (24, 12), (42, 12))
    for size, today in TODAY.items():
        for name, closes in CLOSES.items():
            print(f"\n{size} notes, today {today:.0%}, the rule wins back {name} of the misses: gain of {100 * (1 - today) * closes:.1f} points of sessions")
            print(f"  {'projects x tasks':18}" + "".join(f"{m:>12}" for m in ("every part", "parts", "done")))
            for p, t in DESIGNS:
                x = tests(p, t, today, closes, 0.5, np.random.default_rng(1))
                print(f"  {f'{p} x {t} = {p * t}':18}" + "".join(f"{holds(x[m]).mean():>12.0%}" for m in ("every part", "parts", "done")))
    print("\n2500 notes, 50%, 24 x 6 = 144, by how alike two sessions of a task are, and how unlike the projects:")
    for alike in (0.3, 0.6, 0.8):
        for spread in (0.0, 0.5, 1.0):
            x = tests(24, 6, TODAY[2500], 0.5, spread, np.random.default_rng(2), alike=alike)
            print(f"  alike {alike}, spread {spread}: every part {holds(x['every part']).mean():.0%}, done {holds(x['done']).mean():.0%}")
    print("\nno gain at all, 24 x 6 (how often the bar holds by luck): ", end="")
    x = tests(24, 6, TODAY[2500], 0.0, 0.0, np.random.default_rng(3), n=4000)
    print("every part %.1f%%, done %.1f%%" % (100 * holds(x["every part"]).mean(), 100 * holds(x["done"]).mean()))
