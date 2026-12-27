"""Applies the rule of README.md.   verdict.py OLD NEW REFERENCE C=PROJECT,... N=PROJECT,... L=LIVE_RESULTS.json O=LIVE_OLD,LIVE_NEW [F=PROJECT:SIZE] [S=latency.json]
C: conversations, N: finished notes, L: real sessions as live_judge.py wrote them, F: the fuller store. Prints each bar with its number and whether it holds. Ranges: 95%, bootstrap, 10,000 draws, seed 1;
questions are drawn within their project, real sessions by whole projects."""
import json
import os
import random
import sys

sys.path.insert(0, os.environ["CODE"])
from common import path, read  # noqa: E402

OLD, NEW = sys.argv[1:3]
opt = dict(a.split("=", 1) for a in sys.argv[4:])
C, N = opt["C"].split(","), opt["N"].split(",")
FAILED = []


def quant(d):
    d = sorted(d)
    return d[int(0.025 * len(d))], d[int(0.975 * len(d)) - 1]


def marks(part, projects):
    keep = {q["id"]: (p, q["kind"]) for p in projects for q in read(path("material", f"{p}-{part}.json"))["questions"]}
    m = {}
    for r in read(path("results", f"marks-{part}.jsonl")):
        if r["id"] in keep and r["reading"] == 1 and r["equal"] == 0:
            m.setdefault(r["arm"], {})[r["id"]] = r["mark"] == "right"
    return keep, m


def pairs(part, projects, a, b, none=False):
    """Points b is ahead of a, with its range, over the questions both have."""
    keep, m = marks(part, projects)
    by = {}
    for i, (p, k) in keep.items():
        if (k == "none") == none:
            by.setdefault(p, []).append((m[a][i], m[b][i]))  # a missing mark is an error, not a miss
    r = random.Random(1)
    n = sum(map(len, by.values()))
    d = [100 * sum(y - x for v in by.values() for x, y in r.choices(v, k=len(v))) / n for _ in range(10000)]
    x, y = (100 * sum(t[j] for v in by.values() for t in v) / n for j in (0, 1))
    return x, y, y - x, *quant(d), n


def bar(name, holds, text):
    print(("holds " if holds else "FAILS ") + name + ": " + text)
    if not holds:
        FAILED.append(name)


def show(t):
    return f"{t[0]:.1f} -> {t[1]:.1f}, {t[2]:+.1f} ({t[3]:+.1f} to {t[4]:+.1f}), n = {t[5]}"


t = pairs("b", C, OLD, NEW)
bar("G1 facts from conversations, against the old version", t[2] >= 10 and t[3] > 0, show(t))
# G2, the bar against the reference arm, stood here (see README.md).

L = json.load(open(opt["L"], encoding="utf-8"))
lo, ln = opt["O"].split(",")
names = sorted({r["name"] for r in L if r["arm"] == lo} & {r["name"] for r in L if r["arm"] == ln})
X = {(r["arm"], r["name"]): r for r in L}


def ratio(f, g=lambda r: 1, scale=1.0):
    """f over g in each arm, their difference with a range over projects."""
    v = [[(f(X[a, p]), g(X[a, p])) for p in names] for a in (lo, ln)]
    val = lambda v, ix: scale * sum(v[i][0] for i in ix) / max(1e-9, sum(v[i][1] for i in ix))  # noqa: E731
    r = random.Random(1)
    d = []
    for _ in range(10000):
        ix = r.choices(range(len(names)), k=len(names))
        d.append(val(v[1], ix) - val(v[0], ix))
    a = range(len(names))
    x, y = val(v[0], a), val(v[1], a)
    return x, y, y - x, *quant(d), len(names)


right = lambda r: sum(f["mark"] == "right" for f in r["facts"])  # noqa: E731
facts = lambda r: len(r["facts"])  # noqa: E731
t = ratio(right, facts, 100)
bar("G3 real sessions, files at hand: later questions answered right", t[2] >= 20 and t[3] > 0, show(t))
for k in ("aside", "changed", "file", "log"):
    print("        ", k, show(ratio(lambda r: sum(f["mark"] == "right" for f in r["facts"] if f["kind"] == k), lambda r: sum(f["kind"] == k for f in r["facts"]), 100)))  # noqa: B023
t = ratio(lambda r: sum(f["mark"] == "wrong" for f in r["facts"]), facts, 100)
bar("H1 real sessions: wrong answers", t[2] <= 2.5, show(t))

t = pairs("a", N, OLD, NEW)
bar("H2 finished notes no worse", t[3] > -7.5, show(t))
a, b = pairs("b", C, OLD, NEW, True), pairs("a", N, OLD, NEW, True)
z = (a[0] * a[5] + b[0] * b[5]) / (a[5] + b[5]), (a[1] * a[5] + b[1] * b[5]) / (a[5] + b[5])
bar("H3 silence when nothing is stored", z[1] >= z[0] - 5, f"{z[0]:.1f} -> {z[1]:.1f}, n = {a[5] + b[5]}")
t = ratio(lambda r: sum(m == "right" for m in r["none"]), lambda r: len(r["none"]), 100)
bar("H4 the same in real sessions", t[2] >= -5, show(t))

o = [r for r in read(path("results", "outdated-b.jsonl")) if r["proj"] in C]
s = {a: [r["shows"] in ("old as current", "both, unclear which holds") for r in o if r["arm"] == a] for a in (OLD, NEW)}
assert len(s[OLD]) == len(s[NEW]) > 0
old = [sum(r["shows"] == "old as current" for r in o if r["arm"] == a) for a in (OLD, NEW)]
bar("H5 outdated facts shown as current", old[1] - old[0] <= 0.03 * len(s[NEW]), f"{old[0]} -> {old[1]} of {len(s[NEW])}")
bar("H5 the same, or unclear which holds", sum(s[NEW]) - sum(s[OLD]) <= 0.10 * len(s[NEW]), f"{sum(s[OLD])} -> {sum(s[NEW])} of {len(s[NEW])}")
kinds = lambda *k: lambda r: sum(x in k for x in r["kinds"])  # noqa: E731
size = lambda r: len(r["kinds"])  # noqa: E731
t = ratio(kinds("outdated"), facts, 100)
bar("H6 real sessions: outdated notes left standing, for 100 facts", t[1] <= 5, show(t))


def noise(a):
    k = [x for r in read(path("results", "noise-b.jsonl")) if r["arm"] == a and r["proj"] in C and r["n"] % 2 == 0 for x in r["kinds"]]
    return 100 * sum(x in ("this task only", "wrong") for x in k) / len(k), 100 * k.count("useful") / len(k), len(k)


x, y = noise(OLD), noise(NEW)
bar("H7 noise: saves for this task only, or wrong", y[0] <= 25, f"{x[0]:.1f}% -> {y[0]:.1f}% of {x[2]} -> {y[2]} saves looked at; useful {x[1]:.1f}% -> {y[1]:.1f}%")
t = ratio(kinds("this task only", "wrong", "repeats another", "outdated"), size, 100)
bar("H8 real sessions: the same, repeats and outdated ones included", t[1] <= 30, show(t))

for name, f, most in (("P1 real sessions: price of the work", "cost", 30), ("P2 real sessions: steps of the work", "steps", 30)):
    t = ratio(lambda r: r[f])  # noqa: B023
    bar(name, 100 * t[2] / t[0] <= most, f"{t[0]:.4f} -> {t[1]:.4f} a project, {100 * t[2] / t[0]:+.0f}%")
t = ratio(lambda r: r["cost"] + r["late_cost"])
bar("P3 price of the work and the later questions together", 100 * t[2] / t[0] <= 20, f"{t[0]:.4f} -> {t[1]:.4f} a project, {100 * t[2] / t[0]:+.0f}%")
t = ratio(lambda r: r["opening"])
bar("P4 context at the first question of a later session", t[2] <= 2000, f"{t[0]:.0f} -> {t[1]:.0f} tokens")
t = ratio(lambda r: r["saves"] / 2)
print(f"         saves a working session {t[0]:.1f} -> {t[1]:.1f}; seconds of work", "%.0f -> %.0f" % ratio(lambda r: r["wall"])[:2], "; steps of the later questions", "%.0f -> %.0f" % ratio(lambda r: r["late_steps"])[:2])

if "F" in opt:
    p, n = opt["F"].split(":")
    t = pairs("b", [p], f"{OLD}f{n}", f"{NEW}f{n}")
    bar(f"H9 a store of {n} notes", t[2] >= 0, show(t))
if "S" in opt:
    s = json.load(open(opt["S"], encoding="utf-8"))
    for w in ("recall", "hook"):
        o_, n_ = s["old"][w], s["new"][w]
        bar(f"P5 time of {w}", n_[0] <= 1.1 * o_[0] + 2 and n_[1] <= 1.2 * o_[1] + 5, f"median {o_[0]} -> {n_[0]} ms, 95% within {o_[1]} -> {n_[1]} ms, {s['notes']} notes")
print("\nPASSED" if not FAILED else "\nFAILED: " + "; ".join(FAILED))
