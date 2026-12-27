"""Power of the bars from stage B's sessions: python3 power.py KEEP_OF_STAGE_B. No model."""
import collections, json, os, random, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE + "/../measure"); import stage_b as X, measure as M
R = [r for r in X.sessions(sys.argv[1]) if r["arm"] != "reply"]; V = json.load(open(HERE + "/../measure/verdicts-b.json")); J = sorted({r["name"] for r in R}); D = collections.defaultdict(lambda: np.zeros(6))
# per arm and job: unseen, of them left; true statements judged, lost; replaced notes, wrong of any kind
for r in R:
    for c in r["changes"]:
        u = not c["start"] and not c["prompt"]; D[r["arm"], r["name"]] += [u, u and c["live"], 0, 0, not c["live"], 0]
for w, k, a, _ in V:
    if w[0] != "reply": D[w[0], w[1]] += [0, 0, k[0] == "true", k[0] == "true" and not a, 0, bool(M.fault(k[0], a))and k[0] != "true"]
T = {a: sum(D[a, j] for j in J) for a in ("base", "line")}; print("stage B: unseen, left, true, lost, replaced, wrong", {a: t.astype(int).tolist() for a, t in T.items()})
rng = np.random.default_rng(1)
def world(N, G, frac=1.0, even=False, worse=0.0, drop=1.0):
    """One test: N jobs in G repositories with stage B's rates by job; `frac`: size of a job; `even`: the line loses as 0.18.1 does; `worse`: and this much more; `drop`: share of bar 1's gain that is real."""
    out = np.zeros((2, G, 6))
    for n in range(N):
        j = J[rng.integers(len(J))]; b, l = D["base", j], D["line", j]
        for a, d in ((0, b), (1, l)):
            u, t, rep = (rng.binomial(int(d[i]), frac) for i in (0, 2, 4))
            pl = b[1] / max(b[0], 1); pl = pl if a == 0 else pl - drop * (pl - l[1] / max(l[0], 1))
            p = d[3] / max(d[2], 1)
            if a == 1 and even: p = min(1, b[3] / max(b[2], 1) + worse)
            out[a, n % G] += [u, rng.binomial(u, min(max(pl, 0), 1)), t, rng.binomial(t, p), rep, rng.binomial(rep, min(1, d[5] / max(d[4], 1)))]
    return out
def boot(o, i, k, B=600):
    G = o.shape[1]; s = rng.integers(G, size=(B, G)); x = o[:, s].sum(2); r = x[..., k] / np.maximum(x[..., i], 1); d = np.sort(r[1] - r[0]); t = o.sum(1); return t[1, k] / max(t[1, i], 1) - t[0, k] / max(t[0, i], 1), d[int(.025 * B)], d[int(.975 * B)]
for name, kw in (("as stage B", {}), ("half of bar 1's gain", {"drop": .5}), ("no gain", {"drop": 0.}), ("line loses as often as the base", {"even": True}), ("5 points more", {"even": True, "worse": .05}), ("10 points more", {"even": True, "worse": .10}), ("20 points more", {"even": True, "worse": .20})):
    for N in (48,):
        W = [world(N, 12, .75, **kw) for _ in range(400)]; b1 = [boot(o, 0, 1) for o in W]; b2 = [boot(o, 2, 3) for o in W]
        print(f"{name:32} jobs {N}: bar 1 (fall 20, end above 10) {np.mean([d <= -.20 and h < -.10 for d, l, h in b1]):.0%}; bar 2, upper end below +5 {np.mean([h <= .05 for d, l, h in b2]):.0%}, +8 {np.mean([h <= .08 for d, l, h in b2]):.0%}, +10 {np.mean([h <= .10 for d, l, h in b2]):.0%}; unseen {np.mean([o[0, :, 0].sum() for o in W]):.0f}, true statements {np.mean([o[0, :, 2].sum() for o in W]):.0f}/{np.mean([o[1, :, 2].sum() for o in W]):.0f}, half width {np.mean([(h - l) / 2 for d, l, h in b2]):.3f}")
