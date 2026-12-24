"""recheck.py --work DIR --home DIR --old BIN --new BIN --kept DIR : the wrong answers of the small stores once more (README, "Recheck").
The stores are made and asked again as in blind.py; every reply that differs is read twice anew; the judge sees the whole reply."""
import argparse, collections, hashlib, importlib.util, json, math, os, pathlib, re, shutil, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
H = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("cues_blind", H / "blind.py"); B = importlib.util.module_from_spec(spec); spec.loader.exec_module(B)
C = B.closest
ap = argparse.ArgumentParser(); [ap.add_argument("--" + x, required=True, type=os.path.abspath) for x in ("work", "home", "old", "new", "kept")]; a = ap.parse_args()
os.makedirs(a.work, exist_ok=True); shutil.copy(f"{a.kept}/worlds.json", a.work); d = B.load(a, "worlds.json"); c = B.Three(a.work, 6)
text = {m["id"]: m["text"] for m in d["memories"]}; r = {}
for arm, bin_ in (("old", a.old), ("both", a.new)):
    f = f"{a.work}/{arm}.json"
    if not os.path.exists(f):
        out, known = [None] * len(d["queries"]), {}
        for ns in B.namespaces(d):
            db = f"{a.work}/st/cues.small/{ns}.db"; os.makedirs(os.path.dirname(db), exist_ok=True)
            if not os.path.exists(db + ".done"):
                s = B.Server(a.old, a.home, db, ns)
                for m in [m for m in d["memories"] if m["namespace"] in (ns, "global")]:
                    s.call("remember", text=m["text"], key=m.get("key"), namespace=m["namespace"], cues=d["cues"].get(m["text"]) or None)
                s.close(); s = B.Server(a.old, a.home, db, ns); B.wait(db, B.PLAIN); s.close(); open(db + ".done", "w").close()
            s = B.Server(bin_, a.home, B.upgraded(a, arm, "cues", "small", ns, known, bin_), ns); s.call("recall", query="warm up")
            mine = [n for n, q in enumerate(d["queries"]) if q["namespace"] == ns]
            for n in mine + mine[:5]: out[n] = B.ask(s, d["queries"][n], d["calls"][n])
            s.close()
        json.dump(out, open(f, "w"))
    r[arm] = json.load(open(f))
undated = lambda t: re.sub(r" \(20\d\d-\d\d-\d\d\)", "", t)  # noqa: E731
first = {(i["n"], undated(i["reply"])): i["lab"] for i in json.load(open(f"{a.kept}/read.json")) if i["st"] == "small"}
Q = [n for n, q in enumerate(d["queries"]) if q["expected"]]; diff = [n for n in Q if undated(r["old"][n]) != undated(r["both"][n])]
miss = sum((n, undated(r[x][n])) not in first for n in diff for x in r)
print("answerable", len(Q), "replies differ", len(diff), "not among the replies of the blind test", miss)
for x in r: print(" ", x, "in the reply, one memory", sum(B.held(q, text, t) for q, t in zip(d["queries"], r[x]) if len(q["expected"]) == 1), "first labels", collections.Counter(first.get((n, undated(r[x][n])), "-") for n in diff))
if miss > len(diff) // 50: sys.exit("the replies are not those of the blind test")
def whole(claude, items, idx, model, size):
    """closest's `batch`, with the whole reply, expected facts and answer."""
    todo, out, jobs = {}, {}, []
    for k in idx: todo.setdefault((items[k]["q"], items[k]["reply"], items[k]["ans"]), []).append(k)
    keys = sorted(todo, key=lambda t: hashlib.sha256(repr(t).encode()).hexdigest())
    for b in range(0, len(keys), size):
        s = C.JP.replace(", shortened)", ")")
        for n, t in enumerate(keys[b:b + size], 1):
            i = items[todo[t][0]]; s += f"[{n}]\nQUESTION: {i['q']}\nEXPECTED: {' / '.join(i['exp']) or 'NONE'}\nSHOWN: {i['reply']}\nANSWER: {i['ans']}\n\n"
        jobs.append((model, C.JS, s, 0, "low"))
    for b, t in zip(range(0, len(keys), size), claude.many(jobs)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([RDW])\b", t, re.M))
        for n, k in enumerate(keys[b:b + size], 1):
            for j in todo[k]: out[j] = g.get(str(n), "?")
    return out
C.batch = whole
system = B.READ % json.dumps(d["tool"])
items = [{"n": n, "arm": x, "rep": rep, "q": d["queries"][n]["q"], "reply": r[x][n], "exp": [text[e] for e in d["queries"][n]["expected"]], "type": "answerable", "silent": False} for n in diff for x in r for rep in (1, 2)]
go = lambda i: c(B.HAIKU, system, f"User: {i['q']}\n\n<tool_call>{json.dumps(d['calls'][i['n']])}</tool_call>\n<tool_result>\n{i['reply']}\n</tool_result>\n\n", i["rep"])  # noqa: E731
with ThreadPoolExecutor(3) as ex:
    for i, t in zip(items, ex.map(go, items)): i["ans"] = t
for i, l in zip(items, C.label(c, items)): i["lab"] = l
json.dump(items, open(f"{a.work}/recheck.json", "w"))
lab = {(i["n"], i["arm"], i["rep"]): i["lab"] for i in items}; rnd = np.random.default_rng(3)
print("labels missing", sum(l not in "RDW" for l in lab.values()))
for l in "WR":
    g = collections.defaultdict(list); tot = collections.Counter()
    for n in Q:
        v = {x: sum(lab.get((n, x, k)) == l for k in (1, 2)) / 2 for x in r}; g[d["queries"][n]["expected"][0]].append(v["both"] - v["old"]); tot.update({x: v[x] for x in r})
        if n in diff:
            tot["up"] += v["both"] > v["old"]; tot["down"] += v["both"] < v["old"]
    s, k = np.array([sum(v) for v in g.values()]), np.array([len(v) for v in g.values()]); j = rnd.integers(0, len(s), (10000, len(s))); b = 100 * s[j].sum(1) / k[j].sum(1)
    print({"W": "wrong", "R": "right"}[l], f"old {tot['old']} both {tot['both']} of {len(Q)} (mean of two readings), {100*s.sum()/k.sum():+.2f} ({np.percentile(b,2.5):+.2f} to {np.percentile(b,97.5):+.2f}), questions +{tot['up']} -{tot['down']}")
print(f"${c.spent():.2f}")
