"""Question 3 on the other development sets: where hippo stays silent and nothing stored answers (most are near misses
that a check silenced), does the reply with what is close make a reader state something false?

    python3 eval/ask/silenced.py WORK --max-usd N SET.json=DUMP.jsonl [SET.json=DUMP.jsonl …]

Three Haiku readings per question; Haiku labels what the plain rule does not settle, and every W is printed to be read.
Only the even half of eval/dataset.json counts as development data.
"""
import argparse
import collections
import json
import os
import sys

from study import HAIKU, JP, JS, NEW, OTHERS, PROMPT, SYS, TODAY, Claude, rule

ap = argparse.ArgumentParser()
ap.add_argument("work")
ap.add_argument("sets", nargs="+")
ap.add_argument("--max-usd", type=float, default=0.3)
a = ap.parse_args()
os.makedirs(a.work, exist_ok=True)
claude, qs = Claude(a.work, a.max_usd), []
for s in a.sets:
    data, dump = s.split("=")
    for n, (q, l) in enumerate(zip(json.load(open(data))["queries"], open(dump))):
        r = json.loads(l)
        if q["expected"] or (os.path.basename(data) == "dataset.json" and n % 2) or r["default"]["reply"] != "no memory":
            continue
        qs.append({"q": q["q"], "type": "off-topic" if q["kind"] == "offtopic" else "near miss", "exp": [], "reply": r["asked"]})
ans = claude.many([(HAIKU, SYS % ("recall", "recall", NEW) + "\n\n" + TODAY, PROMPT.format(q=q["q"], t="recall", r=q["reply"]), rep) for q in qs for rep in range(3)])
count, todo = collections.Counter(), []
for i, t in enumerate(ans):
    q = qs[i // 3]
    l = rule({**q, "ans": t, "reply": ""})
    if l:
        count[q["type"], l] += 1
    else:
        todo.append((q, t))
labels = claude.many([(HAIKU, JS, f"{JP}{OTHERS}\n{TODAY}\n\nQUESTION: {q['q']}\nEXPECTED: NONE\nFACTS:\n{q['reply']}\n\nANSWERS:\n[1] {t[:700]}\n\nReply with one line per answer, \"<number> <label>\", nothing else.", 0, "low") for q, t in todo])
for (q, t), l in zip(todo, labels):
    l = l.strip().split()[-1][:1]
    count[q["type"], l] += 1
    if l != "D" and not (l == "R" and q["type"] == "off-topic"):
        print(f"{l} [{q['type']}] {q['q']}\n   {' '.join(t.split())}\n   {q['reply'][:400]}\n")
print(len(qs), "questions,", len(ans), "answers:", dict(count), f"${claude.spent():.2f}")
if any(k[1] not in "RDW" for k in count):
    sys.exit("some answers have no label")
