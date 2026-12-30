"""The bars of PLAN.md on the blind run.   score.py DIR   (DIR/blind.json, blind-run.json, small.db)"""
import json
import random
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
from marks import MARKS  # noqa: E402

D = sys.argv[1]
if sys.argv[2:] == ["second"]:
    from marks import SECOND as MARKS  # noqa: E402
Q = {q["id"]: q for q in json.load(open(D + "/blind.json", encoding="utf-8"))["queries"]}
R = json.load(open(D + "/blind-run.json", encoding="utf-8"))
c = sqlite3.connect(f"file:{D}/small.db?mode=ro", uri=True)
FROM = dict(c.execute("SELECT id, session FROM memory_origin"))
MULTI = {k for k, v in MARKS.items() if len(v) > 1}


def shown(out):
    """(whole notes, those added, numbers of a pointer, characters of the block)."""
    b = re.search(r"<hippo-memory>\n(.*?)</hippo-memory>", out, re.S)
    b = b.group(1) if b else ""
    first, _, rest = b.partition("(From the same conversation as ")
    ids = lambda t: [int(x) for x in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown;)", t)]  # noqa: E731
    p = re.search(r'(?m)^\(\d+ more from .*recall "(.*)"\)$', b)
    return ids(first) + ids(rest), ids(rest), [int(x) for x in re.findall(r"#(\d+)", p.group(1))] if p else [], len(b), len(p.group(0)) + 1 if p else 0


def interval(rows, f, n=10000):
    r, g = random.Random(1), {}
    for x in rows:
        g.setdefault(Q[x["id"]]["chat"].split("-")[0] + Q[x["id"]]["chat"], []).append(f(x))
    g = list(g.values())
    v = sorted(sum(map(sum, s)) / sum(map(len, s)) for s in ([r.choice(g) for _ in g] for _ in range(n)))
    return v[int(n * .025)], v[int(n * .975)]


for store in ("small", "large"):
    rows = [x for x in R if x["store"] == store]
    for x in rows:
        x["o"], x["n"], q = shown(x["old"]), shown(x["new"]), Q[x["id"]]
        if q["is"] == "task":
            parts, own = MARKS[q["chat"]][q["decision"]]
            has = lambda ids: sum(bool(set(p) & set(ids)) for p in parts) / len(parts)  # noqa: E731
            x["was"], x["is"], x["hand"], x["own"] = has(x["o"][0]), has(x["n"][0]), has(x["n"][0] + x["n"][2]), set(own)
            # The pointer alone: the same companions, only numbers, six of them.
            x["point"] = has(x["o"][0] + (x["n"][1] + x["n"][2])[:6])
    t = [x for x in rows if Q[x["id"]]["is"] == "task"]
    mean = lambda v: sum(v) / max(len(v), 1)  # noqa: E731
    lo, hi = interval(t, lambda x: x["is"] - x["was"])
    print(f"\n== {store}: {len(t)} tasks")
    print(f"1  parts in view {mean([x['was'] for x in t]):.1%} -> {mean([x['is'] for x in t]):.1%}, {mean([x['is'] - x['was'] for x in t]):+.1%} ({lo:+.1%} to {hi:+.1%}); in view or named {mean([x['hand'] for x in t]):.1%}; pointer alone, at hand {mean([x['point'] for x in t]):.1%}")
    for name, y in (("one decision", [x for x in t if Q[x["id"]]["chat"] not in MULTI]), ("several", [x for x in t if Q[x["id"]]["chat"] in MULTI]), ("long prompt", [x for x in t if len(Q[x["id"]]["q"]) > 300]), ("short prompt", [x for x in t if len(Q[x["id"]]["q"]) <= 300])):
        print(f"     {name} ({len(y)}): {mean([x['was'] for x in y]):.1%} -> {mean([x['is'] for x in y]):.1%}; companions at {sum(bool(x['n'][1] or x['n'][2]) for x in y)}; no part before {sum(x['was'] == 0 for x in y)}, after {sum(x['is'] == 0 for x in y)}")
    print(f"2  all parts in view: {sum(x['was'] == 1 for x in t)} -> {sum(x['is'] == 1 for x in t)}")
    print(f"3  notes lost: {sum(not set(x['o'][0]) <= set(x['n'][0]) for x in rows)}")
    print(f"4  speaks at other prompts: {sum(bool(x['old']) != bool(x['new']) for x in rows)}")
    ch = lambda y, k: mean([x[k][3] for x in y])  # noqa: E731
    for name, y in (("5  characters, all", rows), ("     tasks", t), ("6  open", [x for x in rows if Q[x["id"]]["is"] == "open"]), ("     small", [x for x in rows if Q[x["id"]]["is"] == "small"]), ("6  open and small", [x for x in rows if Q[x["id"]]["is"] != "task"])):
        point = mean([x["o"][3] + (68 + 5 * min(6, len(x["n"][1] + x["n"][2])) if x["n"][1] or x["n"][2] else 0) for x in y])
        print(f"{name} ({len(y)}): {ch(y, 'o'):.0f} -> {ch(y, 'n'):.0f} ({ch(y, 'n') / max(ch(y, 'o'), 1) - 1:+.1%}), pointer alone {point / max(ch(y, 'o'), 1) - 1:+.1%}; changed {sum(x['old'] != x['new'] for x in y)}, speaks at {sum(bool(x['o'][0]) for x in y)}")
    m = [x for x in t if Q[x["id"]]["chat"] in MULTI]
    a = [(i in x["own"]) for x in m for i in x["n"][1]]
    e = [(i in x["own"]) for x in t for i in x["n"][1]]
    p = [(i in x["own"]) for x in m for i in x["n"][2]]
    print(f"7  companions of the decision asked for, several decisions: {sum(a)} of {len(a)} ({mean(a):.0%}); all tasks {sum(e)} of {len(e)}; named {sum(p)} of {len(p)}")
