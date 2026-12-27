"""Bar 1's power at the number of unseen notes really drawn: python3 power1.py KEEP_OF_STAGE_B FINAL. No model."""
import json, os, sys
p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "power.py"); __file__ = p; exec(open(p).read().split("for name, kw in")[0])
F = json.load(open(sys.argv[2])); S = {(x["job"], x["note"]): not x["start"] and not x["prompt"] for x in json.load(open(os.path.dirname(sys.argv[2]) + "/seen.json"))}
per = collections.defaultdict(int); total = collections.Counter()
for f in F:
    u = sum(S[f["n"], c["note"]] for c in f["changes"]); total[f["sort"], "unseen"] += u; total[f["sort"], "shown"] += len(f["changes"]) - u
    if f["sort"] in ("values", "packed") and u: per[f["template"], f["n"]] = u
print(dict(total)); G = sorted({k[0] for k in per}); U = [j for j in J if D["base", j][0]]
for name, drop in (("gain as in stage B", 1.), ("half of it", .5), ("a third", 1 / 3), ("none", 0.)):
    ok = 0
    for _ in range(1000):
        o = np.zeros((2, len(G), 6))
        for (g, n), u in per.items():
            j = U[rng.integers(len(U))]; b = D["base", j][1] / D["base", j][0]; l = b - drop * (b - D["line", j][1] / D["line", j][0])
            for a, q in ((0, b), (1, l)): o[a, G.index(g)] += [u, rng.binomial(u, min(max(q, 0), 1)), 0, 0, 0, 0]
        d, lo, hi = boot(o, 0, 1); ok += d <= -.20 and hi < -.10
    print(f"bar 1 with {sum(per.values())} unseen notes in {len(per)} jobs, {name}: passes in {ok / 1000:.0%}")
