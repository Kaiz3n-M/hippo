"""Does the place of the right memory in a reply matter to the answer? From the graded answers of earlier runs (eval/ask2/study.py, eval/also).

    place.py ANSWERS.json ...
"""
import json
import re
import sys

pairs = []
for path in sys.argv[1:]:
    d = [x for x in json.load(open(path, encoding="utf-8")) if x["exp"]]
    for store in d[0]["replies"]:
        by, last = {}, None
        for x in d:
            label, places = dict(zip(x["order"], x["labels"]["Sonnet 5.5"])), []
            for arm, r in x["replies"][store].items():
                if "mcp" in arm:
                    continue
                lines = [z for z in r.split("\n") if re.match(r"(\[flagged.*?\] )?#\d+ ", z)]
                p = next((i for i, z in enumerate(lines) if any(e[:50] in z for e in x["exp"])), None)
                got = [label[t] for t in x["answers"][store][arm] if label.get(t)]
                if got:
                    places.append((p, sum(z == "R" for z in got) / len(got)))
                    last = arm
            if places:
                k = "none" if places[-1][0] is None else "first" if places[-1][0] == 0 else "later"
                by.setdefault(k, []).append(places[-1][1])
            pairs += [(a - b) if p == 0 else (b - a) for i, (p, a) in enumerate(places) for q, b in places[:i] if None not in (p, q) and (p == 0) != (q == 0)]
        n, later = sum(map(len, by.values())), by.get("later", [0])
        print(f"{path.split('/')[-2]} {store} {last}: " + ", ".join(f"{k} {len(v)}, right {100 * sum(v) / len(v):.1f}" for k, v in sorted(by.items()))
              + f"; at most {100 * (len(later) - sum(later)) / n:.1f} points to gain from order")
print(f"the same question, right memory first in one build and later in another: {len(pairs)} pairs, {100 * sum(pairs) / len(pairs):+.1f} points when first")
