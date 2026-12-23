"""How many personal (`global`) memories `recall` shows an agent that works in a project, and what leaving them out costs.

    python3 eval/ask2/personal.py SET.json STRICT.json NAME=OUT.json [NAME=OUT.json …]

STRICT.json and OUT.json come from ours.py over SET.json (a set with `global` memories), STRICT with --env HIPPO_STRICT=1:
the lines a reply has beyond the strict one are the close ones. Questions asked in a project only, so not in `global` nor in
`default`, which is where hippo keeps what is said outside a repository.
"""
import json
import re
import sys

d = json.load(open(sys.argv[1], encoding="utf-8"))
text = {m["id"]: m["text"] for m in d["memories"]}
personal = {m["text"] for m in d["memories"] if m["namespace"] == "global"}
strict = json.load(open(sys.argv[2], encoding="utf-8"))["replies"]
for a in sys.argv[3:]:
    name, f = a.split("=", 1)
    c = {k: dict.fromkeys(("questions", "with a personal close memory", "close lines", "personal ones", "answered by a close line", "by a personal one"), 0)
         for k in ("no match", "match")}
    for q, old, new in zip(d["queries"], strict, json.load(open(f, encoding="utf-8"))["replies"]):
        if q["namespace"] in ("global", "default"):
            continue
        k = c["no match" if old == "no memory" else "match"]
        shown = set(re.findall(r"^#(\d+) ", old, re.M))
        close = [l for l in new.split("\n") if (m := re.match(r"#(\d+) ", l)) and m[1] not in shown]
        mine = [l for l in close if any(t in l for t in personal)]
        k["questions"] += 1
        k["with a personal close memory"] += bool(mine)
        k["close lines"] += len(close)
        k["personal ones"] += len(mine)
        k["answered by a close line"] += any(text[e] in l for e in q["expected"] for l in close)
        k["by a personal one"] += any(text[e] in l for e in q["expected"] for l in mine)
    for k, v in c.items():
        print(f"{name}, {k}: " + ", ".join(f"{x} {n}" for x, n in v.items()))
