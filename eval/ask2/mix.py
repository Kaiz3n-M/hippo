"""The two stores of a blind set, as ours.py and theirs.py read them:

    python3 eval/ask2/mix.py SET.json FILL.jsonl N OUT.json

N unrelated memories first (ids `fill…`), then the set's own, both in the order of their files: every tool saves them in
that order and is told no date, so a later memory is newer for all alike. An unrelated memory whose owner's name, or a word
of it, occurs in the set is left out. If fewer than N are left, all of them are used, and the number is printed.
"""
import json
import random
import re
import sys

d = json.load(open(sys.argv[1], encoding="utf-8"))
words = set(re.findall(r"\w+", " ".join([m["text"] for m in d["memories"]] + [q["q"] for q in d["queries"]]).lower()))
fill = [json.loads(l) for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
out = {f["owner"] for f in fill if {w.lower() for w in f["owner"].split()} & words}
fill = [f for f in fill if f["owner"] not in out]
random.Random(11).shuffle(fill)  # a file sorted by owner would give few owners
fill = fill[: int(sys.argv[3])]
d["memories"] = [{"id": f"fill{i}", "text": f["text"]} for i, f in enumerate(fill)] + d["memories"]
json.dump(d, open(sys.argv[4], "w", encoding="utf-8"), ensure_ascii=False)
print(f"{len(fill)} unrelated and {len(d['memories']) - len(fill)} own memories; names left out: {sorted(out)}")
