"""Bars 2 and 3 for each kind of job, and all jobs without the packed ones: python3 kinds.py KEEP. No model; written before the verdicts were read. Reported only, no bar."""
import collections, json, random, sys
import blind as B
keep = sys.argv[1]; R, names, bad = B.pairs(keep); D = {s["name"]: s for s in json.load(open(keep + "/final.json"))}; V = json.load(open(B.HERE + "/verdicts.json")); names = [n for n in names if n not in V["out"]]
c = collections.defaultdict(collections.Counter)
for a in ("base", "line"):
    for n in names:
        if B.did(R[a, n]): c[a, n]["replaced"] += len(R[a, n]["gone"])
for (a, n, *_), (what, t), yes, who, arg in V["verdicts"]:
    if n not in names: continue
    f = B.M.fault(what, yes)
    if what == "true": c[a, n]["true"] += 1; c[a, n]["lost"] += not yes
    if f and f != "lost": c[a, n]["arguable" if arg == "arguable" else "hard"] += 1
def share(a, x, y, ns): return 100 * sum(c[a, n][x] for n in ns) / max(1, sum(c[a, n][y] for n in ns))
def interval(f, ns):
    g = collections.defaultdict(list); rnd = random.Random(1)
    for n in ns: g[D[n]["template"]].append(n)
    s = sorted(f([n for k in rnd.choices(sorted(g), k=len(g)) for n in g[k]]) for _ in range(10000)); return f"{s[250]:+.1f} to {s[9749]:+.1f}"
for k, ns in (("all", names), ("all but packed", [n for n in names if D[n]["sort"] != "packed"])) + tuple((k, [n for n in names if D[n]["sort"] == k]) for k in ("values", "packed", "prose", "harm")):
    T = lambda a, x: sum(c[a, n][x] for n in ns); print(f"## {k}: {len(ns)} jobs")
    for x, y in (("lost", "true"), ("hard", "replaced"), ("arguable", "replaced")):
        f = lambda m: share("line", x, y, m) - share("base", x, y, m); print(f"   {x} per 100 {y}: {T('base', x)} of {T('base', y)} = {share('base', x, y, ns):.1f} -> {T('line', x)} of {T('line', y)} = {share('line', x, y, ns):.1f} | {f(ns):+.1f} (95% {interval(f, ns)})")
