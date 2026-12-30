"""The figures of the trials as built, a and b side by side.   counted.py KEEP WORK      WORK has built.json (built.py)."""
import json
import random
import re
import sqlite3
import sys
from collections import Counter

from needs import NEEDS

sys.path.append(sys.path[0] + "/../together")
from marks import MARKS, SECOND  # noqa: E402
from parts import PARTS  # noqa: E402

K, W = sys.argv[1] + "/", sys.argv[2]
B = json.load(open(W + "/built.json"))


def cases(size):
    for d, marks in (("together", MARKS), ("together2", SECOND)):
        b = json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))
        many = {x["id"] for x in b["chats"] if len(x["decisions"]) > 1}
        for q in b["queries"]:
            parts, own = marks[q["chat"]][q["decision"]] if q["is"] == "task" else ([], [])
            yield q["id"].split("-")[0], q["is"], q.get("chat") in many, [set(p) for p in parts], set(own), B[f"{size}.{q['id']}"]


def count(cs, way):
    r = Counter()
    for _, kind, many, parts, own, x in cs:
        t = set(x[way])
        r[kind] += 1
        r[kind + " told"] += bool(t)
        r[kind + " chars"] += x[way + " chars"]
        if kind != "task":
            continue
        shown = set(x["shown"])
        r["told"] += len(t)
        r["same"] += len(t & own)
        if many:
            r["told many"] += len(t)
            r["same many"] += len(t & own)
        a, b = ([bool(p & s) for p in parts] for s in (shown, shown | t))
        r["parts"] += len(a)
        r["had"] += sum(a)
        r["has"] += sum(b)
        r["all had"] += all(a)
        r["all has"] += all(b)
    return r


def spread(per, f):
    rnd, names = random.Random(1), sorted(per)
    v = sorted(f(sum((per[rnd.choice(names)] for _ in names), Counter())) for _ in range(4000))
    return v[100], v[3900]


share = lambda r: 100 * r["same many"] / max(r["told many"], 1)  # noqa: E731
points = lambda r: 100 * (r["has"] - r["had"]) / max(r["parts"], 1)  # noqa: E731


def together(size):
    cs = list(cases(size))
    names = sorted({c[0] for c in cs})
    kinds = sorted({c[1] for c in cs} - {"task"})
    print(f"\n## together, {size} store: {len(cs)} messages")
    for way in "ab":
        per = {p: count([c for c in cs if c[0] == p], way) for p in names}
        r = sum(per.values(), Counter())
        print(f"{way}: parts in view {r['had']} -> {r['has']} of {r['parts']}, {points(r):+.1f} points ({'%.1f to %.1f' % spread(per, points)}); all parts {r['all had']} -> {r['all has']} of {r['task']}; belong, several decisions {r['same many']} of {r['told many']} = {share(r):.0f}% ({'%.0f to %.0f' % spread(per, share)}), all {r['same']} of {r['told']}")
        print(f"   told at {r['task told']} of {r['task']} tasks, {r['task chars'] / max(r['task told'], 1):.0f} characters there; " + "; ".join(f"{k}: {r[k + ' told']} of {r[k]}" for k in kinds) + f"; mean over all messages {sum(r[k + ' chars'] for k in ['task', *kinds]) / len(cs):.0f} characters")
        print("   by project: " + ", ".join(f"{p} {per[p]['same many']}/{per[p]['told many']}" for p in names))
    print("the same notes told by both at", sum(set(c[5]["a"]) == set(c[5]["b"]) for c in cs), "of", len(cs))


def sde():
    """The bugs with their real modules, the message and one file read: the marked parts of each decision, and with them the notes that the hidden tests need (needs.py)."""
    said, flat = {}, lambda t: " ".join(t.split())
    for s in re.split(r"(?m)^## ", open(K + "sdebench/live/stored.md", encoding="utf-8").read())[1:]:
        t = s.split("\n")[0].removeprefix("boltons-")
        c = sqlite3.connect(f"file:{K}sdebench/stores/boltons-{t}.plain.db?mode=ro&immutable=1", uri=True)
        at = {flat(x): i for i, x in c.execute("SELECT id, text FROM memories")}
        said[t] = {int(i): at[flat(x)] for i, x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s)}
    bugs = sorted(k[4:] for k in B if k.startswith("sde."))
    print(f"\n## sde-bench, real modules, one session a bug: {len(bugs)}")
    for name, of in (("parts", lambda b: PARTS.get(b, [])), ("parts and what the tests need", lambda b: [*PARTS.get(b, []), *(n for _, n in NEEDS.get(b, []) if n)])):
        for w in "ab":
            per = {}
            for b in bugs:
                x, parts = B["sde." + b], {frozenset(said[b][i] for i in p) for p in of(b)}
                shown, t, own = set(x["shown"]), set(x[w]), set(said[b].values())
                per[b] = Counter({"told": bool(t), "chars": x[w + " chars"], "notes": len(t), "own": len(t & own), "parts": len(parts), "had": sum(bool(p & shown) for p in parts), "has": sum(bool(p & (shown | t)) for p in parts),
                                  "all had": all(p & shown for p in parts), "all has": all(p & (shown | t) for p in parts)})
            r = sum(per.values(), Counter())
            print(f"{w}: {name}: {r['had']} -> {r['has']} of {r['parts']}, {points(r):+.1f} points ({'%.1f to %.1f' % spread(per, points)}); all {r['all had']} -> {r['all has']}; told at {r['told']}, {r['chars'] / max(r['told'], 1):.0f} characters; of the bug's conversation {r['own']} of {r['notes']}")
    print("won by one alone:", {b: (B["sde." + b]["a"], B["sde." + b]["b"]) for b in bugs if set(B["sde." + b]["a"]) != set(B["sde." + b]["b"])})


for size in ("small", "large"):
    if any(k.startswith(size) for k in B):
        together(size)
sde()
