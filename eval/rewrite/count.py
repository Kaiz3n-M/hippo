"""Counts judged development: python3 count.py KEEP RESULTS."""
import collections, json, re, sys
keep, res = sys.argv[1:3]; R = json.load(open(res)); it = json.load(open(keep + "/items.json")); v = {}
for i in range(3): v.update({int(a): (b, c.strip()) for a, b, c in re.findall(r"(?m)^\[?(\d+)\]?[ .:]+(TRUE|FALSE|FINE|LOST|WRONG)\b:?(.*)", open(f"{keep}/judge-{i}.txt").read())})
print("without an answer", [i for i in range(1, len(it) + 1) if i not in v]); by = {(r["arm"], r["name"]): r for r in R}; arms = list(dict.fromkeys(r["arm"] for r in R))
for a in arms:
    g = collections.Counter(v[i][0] for i, x in enumerate(it, 1) if x[0] == a and x[2] == "gone" and i in v); un = [(x[1], x[3]) for i, x in enumerate(it, 1) if x[0] == a and x[2] == "note" and v.get(i, "?")[0] == "FALSE"]
    left = sum(c["live"] for r in R if r["arm"] == a for c in r["changes"] if (r["name"], c["id"]) in un); q = [r for r in R if r["arm"] == a]
    said = sum(h["reply"].count("leaves out") for r in q for h in r["hippo"] if h["tool"] == "remember")
    print(f"{a:6} replaced {sum(g.values())} {dict(g)} | left outdated {left} of {len(un)} | reply spoke {said} | usd {sum(r['usd'] for r in q) / len(q):.4f} tools {sum(r['tools'] for r in q)} tokens {sum(sum(r['usage'].values()) for r in q)}")
for i, x in enumerate(it, 1):
    if x[2] == "gone" and v.get(i, ("?",))[0] in ("LOST", "WRONG"): print("  ", x[0], x[1], v[i][0], "|", x[4][:170], "=>", (x[5] or "(nothing)")[:230], "|", v[i][1][:120])
