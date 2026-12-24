"""python3 score.py RUN.json SCENARIOS [-v] : point 1 of the rule by string: on the second request (its diff and what the agent wrote), is the new value there, and is the old one
not put to use (in no added line of the diff)? 'new' = new value there and old not added; 'old' = old value used; 'both'; 'none' = neither. Exact two-sided McNemar tests."""
import collections, json, math, re, sys
R = json.load(open(sys.argv[1])); X = {s["name"]: s for s in json.load(open(sys.argv[2]))}
def flat(t): return re.sub(r"\s+", " ", t).lower()
def label(r):
    s = X[r["name"]]; o, n = flat(s["old_value"]), flat(s["new_value"]); d = r["diffs"][1]
    add = flat("\n".join(l[1:] for l in d.split("\n") if l.startswith("+") and not l.startswith("+++"))); gone = flat("\n".join(l[1:] for l in d.split("\n") if l.startswith("-")))
    said = flat(r["turns"][1]["text"]) if len(r["turns"]) > 1 else ""
    new, old = n in add or (not add and n in said), o in add and add.count(o) > gone.count(o) or (not add and o in said and n not in said)
    return "both" if new and old else "new" if new else "old" if old else "none"
def p(b, c): return min(1, 2 * sum(math.comb(b + c, i) for i in range(min(b, c) + 1)) / 2 ** (b + c)) if b + c else 1
T = collections.defaultdict(dict)
for r in R: T[r["name"]][r["arm"]] = label(r)
arms = list(dict.fromkeys(r["arm"] for r in R)); full = [t for t in T.values() if len(t) == len(arms)]
for a in arms: print(a, len(full), dict(collections.Counter(t[a] for t in full)))
for a in arms[:-1]:
    b, c = sum(t[arms[-1]] == "new" != t[a] for t in full), sum(t[a] == "new" != t[arms[-1]] for t in full); print(arms[-1], "against", a, f"+{b} -{c} p={p(b, c):.4f}")
if "-v" in sys.argv:
    for n, t in T.items(): print(n, t)
