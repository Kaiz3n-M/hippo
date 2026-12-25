"""python3 count.py OUT.json... : the counts of README.md from what replay.py wrote. Prints numbers and kinds, no text of a session."""
import collections, json, math, random, sys
def cp(k, n, a=.05):
    """Exact 95% interval of k in n."""
    cdf = lambda k, p: sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k + 1))
    def solve(f):
        lo, hi = 0., 1.
        for _ in range(60):
            m = (lo + hi) / 2; lo, hi = (m, hi) if f(m) else (lo, m)
        return lo
    return (0. if k == 0 else solve(lambda p: 1 - cdf(k - 1, p) < a / 2)), (1. if k == n else solve(lambda p: cdf(k, p) > a / 2))
def boot(R, num, den):
    """Interval over projects drawn again: runs of one project are not independent."""
    by = collections.defaultdict(list); [by[r["set"], r["name"]].append(r) for r in R]; K = list(by); g = random.Random(1); o = []
    for _ in range(2000):
        S = [s for k in g.choices(K, k=len(K)) for r in by[k] for s in r["sessions"]]; d = sum(map(den, S)); o.append(sum(num(s) and den(s) for s in S) / d if d else 0)
    o.sort(); return o[50], o[1949], len(K)
def line(t, R, den=lambda s: True):
    S = [s for r in R for s in r["sessions"] if den(s)]; q = lambda s: bool(s["questions"]); k = sum(map(q, S))
    if not S: return print(f"  {t}: none")
    lo, hi = cp(k, len(S)); a, b, n = boot(R, q, den); m = sum(len(s["questions"]) for s in S)
    print(f"  {t}: {k} of {len(S)} sessions = {k/len(S):.1%} (exact {lo:.1%} to {hi:.1%}; by project, {n}: {a:.1%} to {b:.1%}); questions {m}, a session {m/len(S):.3f}, most {max(len(s['questions']) for s in S)}")
for f in sys.argv[1:]:
    R = [r for r in json.load(open(f)) if "skipped" not in r]; print(f.split("/")[-1])
    for name, X in [("all", R)] + [(s, [r for r in R if r["set"] == s]) for s in sorted({r["set"] for r in R})]:
        print(name, "runs", len(X), "tool calls", sum(s["calls"] for r in X for s in r["sessions"]), "saves", sum(s["saves"] for r in X for s in r["sessions"]))
        line("every session", X); line("later sessions of a project", [{**r, "sessions": r["sessions"][1:]} for r in X])
        line("chance: a risky value stored, a call after it", X, lambda s: s["any"]); line("chance: an open one", X, lambda s: s["open"]); line("chance: an open one of an earlier session", X, lambda s: s["open_earlier"])
    V = [v for r in R for v in r["values"]]; print("values in memories by state", dict(collections.Counter(v[2] for v in V)))
    print("by kind and state", {k: dict(collections.Counter(v[2] for v in V if v[1] == k)) for k in sorted({v[1] for v in V})})
    Q = [(v[1], q["tool"]) for r in R for s in r["sessions"] for q in s["questions"] for v in q["values"]]; print("questions by kind", dict(collections.Counter(k for k, _ in Q)), "by tool", dict(collections.Counter(t for _, t in Q)))
    W = [w for r in R for w in r["wrong"]]; print("opened", len(W), "| of these, loosely, typed before", sum(w["typed"] for w in W), "| written by the agent before", sum(w["wrote"] for w in W))
