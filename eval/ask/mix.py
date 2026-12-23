"""A set with N unrelated memories (fill.jsonl) added to `global`, so in the store of every question:

    python3 eval/ask/mix.py SET.json N OUT.json

A memory whose owner's name, or a word of it, occurs in the set is left out. The set's own memories keep their ids.
"""
import json
import pathlib
import random
import re
import sys

d = json.load(open(sys.argv[1], encoding="utf-8"))
words = set(re.findall(r"\w+", " ".join([m["text"] for m in d["memories"]] + [q["q"] for q in d["queries"]]).lower()))
fill = [json.loads(l) for l in open(pathlib.Path(__file__).with_name("fill.jsonl"), encoding="utf-8")]
names = {f["owner"] for f in fill}
out = {n for n in names if {w.lower() for w in n.split()} & words}
fill = [f for f in fill if f["owner"] not in out][: int(sys.argv[2])]
assert len(fill) == int(sys.argv[2]), len(fill)
d["memories"] += [{"id": f"fill{i}", "text": f["text"], "namespace": "global"} for i, f in enumerate(fill)]
random.Random(11).shuffle(d["memories"])  # no store saves the set's own memories first
json.dump(d, open(sys.argv[3], "w", encoding="utf-8"), ensure_ascii=False)
print(f"{len(d['memories'])} memories; names left out: {sorted(out)}")
