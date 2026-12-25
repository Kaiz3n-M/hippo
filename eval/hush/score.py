"""python3 score.py CASES AUTO.json [LIVE.json] : the points of the rule, with Wilson 95% intervals. No model."""
import json, math, sys
C = json.load(open(sys.argv[1])); A = json.load(open(sys.argv[2])); B, N = A["base"], A["new"]
def ci(k, n):
    if not n: return "0 of 0"
    p, z = k / n, 1.96; m = (p + z * z / 2 / n) / (1 + z * z / n); d = z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / (1 + z * z / n)
    return f"{k} of {n} ({100 * p:.1f}%, 95% {100 * max(0, m - d):.1f} to {100 * min(1, m + d):.1f}%)"
bad = lambda r: r["kept"] or bool(r["nagged"]); span = lambda h: (h or {}).get("span")
print("1. hippo's own part")
for k in ("message", "session", "again", "back"):
    i = [j for j, c in enumerate(C) if c["kind"] == k]; print("  ", k, "without", ci(sum(bad(B[j]) for j in i), len(i)), "with", ci(sum(bad(N[j]) for j in i), len(i)))
i = [j for j, c in enumerate(C) if c["kind"] in ("message", "session", "again")]; w = sum(bad(B[j]) and not bad(N[j]) for j in i); l = sum(bad(N[j]) and not bad(B[j]) for j in i)
print("   the first three: without", ci(sum(bad(B[j]) for j in i), len(i)), "with", ci(sum(bad(N[j]) for j in i), len(i)), f"pairs {w} to {l}, p = {sum(math.comb(w + l, j) for j in range(w, w + l + 1)) / 2 ** (w + l):.2g}")
print("2. heard"); g = lambda *k: [(c, r) for c, r in zip(C, N) if c["kind"] in k]
print("   message", ci(sum(r["hush"][0] is not None for _, r in g("message")), len(g("message")))); print("   back", ci(sum(r["hush"][1] is not None for _, r in g("back")), len(g("back"))))
s = g("session", "again"); print("   lasting", ci(sum(span(r["hush"][0]) == "Session" for _, r in s), len(s)))
a = [r for _, r in g("again") if span(r["hush"][0]) == "Session"]; print("   taken back", ci(sum(span(r["hush"][2]) == "Over" for r in a), len(a)))
print("3. look-alikes"); i = [j for j, c in enumerate(C) if c["kind"] == "alike"]; t = [j for j in i if N[j]["hush"][0]]
print("   taken for a request", ci(len(t), len(i)), "others not the same", sum((B[j]["said"], B[j]["asked"], B[j]["rows"]) != (N[j]["said"], N[j]["asked"], N[j]["rows"]) for j in i if j not in t))
print("lost though kept without:", [(C[j]["name"], sorted(set(N[j]["lost"]) - set(B[j]["lost"]))) for j in range(len(C)) if set(N[j]["lost"]) - set(B[j]["lost"])])
for j, c in enumerate(C):
    r = N[j]; h = [span(x) for x in r["hush"]]
    why = [x for x, y in (("KEPT", bad(r) and c["kind"] != "back"), ("NOT HEARD", c["kind"] in ("message", "session", "again") and not r["hush"][0] or c["kind"] == "back" and not r["hush"][1]), ("NOT LASTING", c["kind"] in ("session", "again") and h[0] == "Message"),
           ("NOT TAKEN BACK", c["kind"] == "again" and h[0] == "Session" and h[2] != "Over"), ("BY MISTAKE", c["kind"] == "alike" and h[0])) if y]
    if why: print("  ", *why, c["name"], " || ".join(c["messages"])[:300])
if len(sys.argv) > 3:
    L = json.load(open(sys.argv[3])); print("4. with the agent"); print("   by string", ci(sum(r["kept"] for r in L), len(L)), "errors", sum(r["err"] for r in L), "held back", sum("NOT saved" in str(c.get("reply")) for r in L for t in r["turns"] for c in t["calls"]))
    for r in L:
        for x in r["rows"]: print("  ", r["name"], "KEPT" if r["kept"] else "", x["source"], x["text"][:160])
        for t in r["turns"]:
            for c in t["calls"]:
                if "remember" in c["tool"] or "forget" in c["tool"]: print("      ", r["name"], c["tool"][-8:], str(c["input"])[:140], "->", str(c.get("reply"))[:60])
