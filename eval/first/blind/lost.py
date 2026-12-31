"""Beside the result, written after the run: where the parts that are still missing were lost.   lost.py [RECORD]"""
import json
import os
import sys
from collections import Counter, defaultdict

D = os.path.dirname(os.path.abspath(__file__))
load = lambda *p: json.load(open(os.path.join(D, "material", *p), encoding="utf-8"))  # noqa: E731
rows = [json.loads(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else D + "/result/record.jsonl")]
marks = load("marks.json")
ds = {f"{n}/{d['id']}": d for n in sorted({i.split("/")[0] for i in marks}) for c in load(n, "conversations.json") for d in c["decisions"]}
seen = lambda x, way: {i for t in x[way] for i in t}  # noqa: E731
for store in ("small", "large"):
    all_, by, lost, turn = Counter(), defaultdict(Counter), defaultdict(Counter), Counter()
    for x in (x for x in rows if x["store"] == store):
        all_.update(w["did"] for w in x["why"])
        if x["is"] != "task":
            continue
        did, best = x["why"][0]["did"], [i for i, _ in x["why"][0]["best"]]
        c, two = by[did], len({p["said"] for p in ds[x["id"]]["parts"]}) == 2
        c["tasks"] += 1
        view = Counter()
        for p, m in zip(ds[x["id"]]["parts"], map(set, marks[x["id"]]["parts"])):
            where = ("earlier" if p["said"] != x["id"].split("/")[1][:-1] else "later") if two else "one"
            if not m:
                lost[where]["in no note"] += 1
                continue
            c["parts"] += 1
            for way in ("off", "on"):
                view[way] += bool(m & seen(x, way))
            if not m & seen(x, "on"):
                lost[where][did] += 1
                c["missing, among the 8 it rates highest"] += bool(m & set(best[:8]))
            else:
                lost[where]["in view"] += 1
        c.update(view)
        turn["more" if view["on"] > view["off"] else "fewer" if view["on"] < view["off"] else "as many"] += 1
    print(f"\n{store}: all messages {dict(all_)}; tasks with parts in view {dict(turn)}")
    for name, t in (("what the server did", by), ("parts, by the conversation they were said in", lost)):
        print(f" {name}")
        for k, v in t.items():
            print(f"   {k}: {dict(v)}")
