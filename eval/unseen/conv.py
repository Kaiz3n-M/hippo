"""The rest of a conversation, told once the agent works: what it brings on the used-up sets of ../together.   conv.py KEEP replay-short.json"""
import json
import sqlite3
import sys

sys.path.append(sys.path[0] + "/../together")
from marks import MARKS, SECOND  # noqa: E402

K, R = sys.argv[1] + "/", json.load(open(sys.argv[2]))
for d, marks in (("together", MARKS), ("together2", SECOND)):
    c = sqlite3.connect(f"file:{K}{d}/small.db?mode=ro&immutable=1", uri=True)
    of = dict(c.execute("SELECT id, session FROM memory_origin WHERE session IS NOT NULL"))
    size = {i: len(t) + 40 for i, t in c.execute("SELECT id, text FROM memories")}
    qs = {q["id"]: q for q in json.load(open(f"{K}{d}/blind.json"))["queries"]}
    for least in (1, 2):
        for apart, most in ((99, 99), (3, 99), (3, 5)):
            parts = lost = won = told = same = chars = spoke = done0 = done1 = other = n_other = 0
            for g in R:
                q = qs.get(g["tag"].split(".", 1)[1])
                if not q or g["tag"].split(".")[0] not in (d, "ordinary"):
                    continue
                shown = set(g["shown"])
                n = {}
                for i in g["at prompt"]:
                    n[of.get(i)] = n.get(of.get(i), 0) + 1
                n.pop(None, None)
                best = max(n, key=n.get) if n else None
                more = [i for i, s in of.items() if s == best and i not in shown and any(abs(i - j) <= apart and of.get(j) == best for j in shown)] if best and n[best] >= least else []
                more = sorted(more, key=lambda i: min(abs(i - j) for j in shown if of.get(j) == best))[:most]
                if q["is"] != "task":
                    n_other += 1
                    other += bool(more)
                    continue
                p, own = marks[q["chat"]][q["decision"]]
                parts += len(p)
                a = [bool(set(x) & shown) for x in p]
                b = [bool(set(x) & (shown | set(more))) for x in p]
                lost += len(p) - sum(a)
                won += sum(b) - sum(a)
                done0 += all(a)
                done1 += all(b)
                told += len(more)
                same += len(set(more) & set(own))
                spoke += bool(more)
                chars += sum(size[i] for i in more)
            t = sum(q["is"] == "task" for q in qs.values())
            print(f"{d:9} {least} shown, within {apart:2}, most {most:2}: of {lost} parts not shown {won} ({won / lost:.0%}); all parts {done0} -> {done1} of {t} tasks; told at {spoke}, {told} notes, {same / max(told, 1):.0%} of the decision, {chars / max(spoke, 1):.0f} characters; at {other} of {n_other} ordinary messages")
