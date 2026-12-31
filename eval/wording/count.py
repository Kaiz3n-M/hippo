#!/usr/bin/env python3
"""The counts of README.md, from eval/small/test and sort.json. No model is called.

    python3 eval/wording/count.py
"""
import collections, json, os, random

T = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "small", "test")
load = lambda *p: json.load(open(os.path.join(*p)))
results = load(T, "results.json")
marks = load(T, "material", "marks.json")
sort = load(os.path.dirname(os.path.abspath(__file__)), "sort.json")


def cases(arms):
    """(task, part, kept) for every session of these arms and every part in a note."""
    for r in results:
        if r["arm"] not in arms or r["task"] not in marks or r["task"].endswith("/near"):
            continue
        for line in r["lines"][1:]:
            i, v = line.split()
            if marks[r["task"]]["parts"][int(i) - 1]:
                yield r["task"], int(i), v == "ok"


def label(t, i):
    x = sort.get(t, {}).get(str(i), "plain")
    return "plain" if x == "not weak" else x


def rate(xs):
    return f"{sum(xs):3} of {len(xs):3}  {100 * sum(xs) / len(xs):3.0f}%" if xs else "  -"


def within(rows, group, weak, seed=1):
    """Kept, weak less plain, inside each group that has both; groups weighted by
    n1*n2/(n1+n2). The range: 10,000 draws of the projects."""
    g = collections.defaultdict(lambda: ([], []))
    for t, i, k in rows:
        if weak(t, i) is not None:
            g[group(t)][0 if weak(t, i) else 1].append(k)
    terms = collections.defaultdict(lambda: [0.0, 0.0])
    used = [0, 0, 0]
    for key, (w, p) in g.items():
        if w and p:
            h = len(w) * len(p) / (len(w) + len(p))
            x = terms[key.split("/")[0]]
            x[0] += h * (sum(w) / len(w) - sum(p) / len(p))
            x[1] += h
            used = [used[0] + 1, used[1] + len(w), used[2] + len(p)]
    if not terms:
        return "no group has both"
    v, rnd = list(terms.values()), random.Random(seed)
    est = 100 * sum(a for a, _ in v) / sum(b for _, b in v)
    draws = []
    for _ in range(10000):
        s = [rnd.choice(v) for _ in v]
        draws.append(100 * sum(a for a, _ in s) / sum(b for _, b in s))
    draws.sort()
    return (f"{est:+.0f} ({draws[250]:+.0f} to {draws[9749]:+.0f}); {used[0]} groups in {len(v)} projects, "
            f"{used[1]} weak and {used[2]} plain cases")


parts = sorted({(t, i) for t, i, _ in cases("b")})
print("parts", len(parts))
print("sorted", dict(sorted(collections.Counter(label(*k) for k in parts).items())))
print("searched as weak, read as not", sum(v == "not weak" for d in sort.values() for v in d.values()))
for arms in ("b", "bc", "a"):
    rows = list(cases(arms))
    print(f"\n--- arms {arms}")
    by = collections.defaultdict(list)
    for t, i, k in rows:
        by[label(t, i)].append(k)
    for x in sorted(by):
        print(f"  {x:11} {rate(by[x])}")
    anyweak = lambda t, i: label(t, i) != "plain"
    print("  all weak    ", rate([k for t, i, k in rows if anyweak(t, i)]))
    for name, f in (
        ("weak - plain", anyweak),
        ("a - plain", lambda t, i: True if label(t, i).startswith("a ") else False if label(t, i) == "plain" else None),
        ("b - plain", lambda t, i: True if label(t, i) == "b" else False if label(t, i) == "plain" else None),
    ):
        for gname, group in (("task", lambda t: t), ("project", lambda t: t.split("/")[0])):
            print(f"  {name}, within {gname}: {within(rows, group, f)}")
    g = collections.defaultdict(list)
    for t, i, _ in rows:
        g[t].append(anyweak(t, i))
    kinds = collections.Counter("all weak" if all(v) else "none" if not any(v) else "mixed" for v in g.values())
    print("  tasks:", dict(kinds))
    for kind, f in (("all weak", all), ("none weak", lambda v: not any(v)), ("mixed", lambda v: any(v) and not all(v))):
        print(f"    {kind:10}", rate([k for t, i, k in rows if f(g[t])]))

# Guessability: what the usual solution of a developer who was never told keeps (usual.py),
# and what agents did without the part in view (arms a and d).
usual = load(os.path.dirname(os.path.abspath(__file__)), "usual.json")
print("\n--- guessability")
kinds = (("weak", lambda x: x != "plain"), ("plain", lambda x: x == "plain"))
for name, f in kinds:
    v = [usual[t].get(str(i), False) for t, i in parts if f(label(t, i))]
    print(f"  the usual solution keeps, {name:5} {sum(v)} of {len(v)}")
for flag, words in ((True, "guessed by usual"), (False, "not guessed")):
    for name, f in kinds:
        print(f"  arm b, {words}, {name:5}", rate([k for t, i, k in cases("b") if usual[t].get(str(i), False) == flag and f(label(t, i))]))
unseen = collections.defaultdict(list)
for r in results:
    if r["arm"] not in "ad" or r["parts in view"] is None or r["task"] not in marks or r["task"].endswith("/near"):
        continue
    got = dict(x.split() for x in r["lines"][1:])
    held = [int(i) for i in got if marks[r["task"]]["parts"][int(i) - 1]]
    for i, seen in zip(held, r["parts in view"]):
        if not seen:
            unseen[r["task"], i].append(got[str(i)] == "ok")
for name, f in kinds:
    ks = [k for k in unseen if f(label(*k))]
    print(f"  not in view, {name:5} {len(ks)} parts", rate([v for k in ks for v in unseen[k]]))
