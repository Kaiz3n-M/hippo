"""Idea 1 with a file to go by: which notes of the rest of a conversation to tell, and how many of them belong to the decision asked for.   rest.py KEEP WORK [SHOWN.json]

WORK has files.json (files.py). SHOWN.json is what replay.py wrote (`short`), which has the notes that session start and prompt hook showed. No model."""
import json
import sqlite3
import sys
from collections import Counter

sys.path.append(sys.path[0] + "/../together")
from marks import MARKS, SECOND  # noqa: E402

K, W = sys.argv[1] + "/", sys.argv[2]
SIZE = next((x[5:] for x in sys.argv if x.startswith("size=")), "small")
R = {g["tag"].split(".", 1)[1]: g for g in json.load(open(next((x for x in sys.argv[3:] if x.endswith(".json")), W + "/replay-short.json"))) if g["tag"].split(".")[0] in ("together", "together2", "ordinary")}
NEAR = json.load(open(W + "/files.json"))
SCORES = {"encoders": lambda f: f[4], "encoders above the rest": lambda f: f[0], "words": lambda f: f[1], "rare words": lambda f: f[3], "both": lambda f: f[0] * 7 + f[3], "second look": lambda f: sum(a * b for a, b in zip(f, (7.0593, -0.1967, 1.7852, 1.1667, -0.9189, 0.8849, 0.3242)))}


def cases():
    for d, marks in (("together", MARKS), ("together2", SECOND)):
        c = sqlite3.connect(f"file:{K}{d}/{SIZE}.db?mode=ro&immutable=1", uri=True)
        of = dict(c.execute("SELECT id, session FROM memory_origin WHERE session IS NOT NULL"))
        text = dict(c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL"))
        b = json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))
        many = {x["id"] for x in b["chats"] if len(x["decisions"]) > 1}
        for q in b["queries"]:
            g = R[q["id"]]
            shown = set(g["shown"])
            n = Counter(of[i] for i in g["at prompt"] if of.get(i))
            best = n.most_common(1)[0] if n else (None, 0)
            pool = [i for i, s in of.items() if s == best[0] and i not in shown and i in text and min(abs(i - j) for j in shown if of.get(j) == s) <= 3] if best[1] >= 2 else []
            parts, own = marks[q["chat"]][q["decision"]] if q["is"] == "task" else ([], [])
            place = {i: min(abs(i - j) for j in shown if of.get(j) == best[0]) for i in pool}
            yield {"set": d, "id": q["id"], "task": q["is"] == "task", "small": q["is"] == "small", "many": q.get("chat") in many, "shown": shown, "pool": pool, "place": place, "parts": [set(p) for p in parts], "own": set(own), "text": text,
                   "near": {w: {i: f for i, _, f in v} for w, v in NEAR[f"{SIZE}.{q['id']}"].items()}, "with": [j for j in g["at prompt"] if of.get(j) == best[0]]}


CASES = list(cases())


def tell(c, value, least=-9e9, most=5, room=1000):
    """The notes told: the best by `value` that reach `least`, whole, `most` at most and in `room` characters."""
    out = []
    for i in sorted(c["pool"], key=lambda i: (-value(c, i), i)):
        if value(c, i) < least or len(out) == most:
            break
        if len(c["text"][i]) + 14 <= room:
            room -= len(c["text"][i]) + 14
            out.append(i)
    return out


def marks(get, only=None, cs=None):
    r = Counter()
    for c in CASES if cs is None else cs:
        if only and c["set"] != only:
            continue
        t = get(c)
        if not c["task"]:
            r["small" if c["small"] else "open"] += 1
            r["small told" if c["small"] else "open told"] += bool(t)
            continue
        r["tasks"] += 1
        r["told"] += len(t)
        r["same"] += len(set(t) & c["own"])
        if c["many"]:
            r["told many"] += len(t)
            r["same many"] += len(set(t) & c["own"])
        r["speaks"] += bool(t)
        r["characters"] += sum(len(c["text"][i]) + 14 for i in t)
        a, b = ([bool(p & s) for p in c["parts"]] for s in (c["shown"], c["shown"] | set(t)))
        r["parts"] += len(a)
        r["had"] += sum(a)
        r["has"] += sum(b)
        r["all had"] += all(a)
        r["all has"] += all(b)
    return r


def line(name, get, only=None):
    r = marks(get, only)
    pc = lambda a, b: f"{100 * a / b:.0f}%" if b else "-"  # noqa: E731
    print(f"| {name} | {r['has'] - r['had']} of {r['parts'] - r['had']} | {r['all had']} -> {r['all has']} | {r['told']} | {pc(r['same'], r['told'])} | {pc(r['same many'], r['told many'])} | {r['speaks']} of {r['tasks']} | {r['characters'] / max(r['speaks'], 1):.0f} | {r['open told']} of {r['open']} | {r['small told']} of {r['small']} |")


def by(way, score):
    f = SCORES[score]
    return lambda c, i: f(c["near"][way][i]) if i in c["near"].get(way, ()) else -9e8


if __name__ == "__main__":
    HEAD = "\n| | parts won, of those not shown | tasks with all parts | notes told | of the decision | the same, several decisions | tells at tasks | characters | tells where nothing was decided | at ordinary messages |\n|---|---|---|---:|---:|---:|---|---:|---|---|"
    for only in (None, "together", "together2"):
        print(f"\n## {only or 'both sets'}, {SIZE} store" + HEAD)
        line("the whole pool", lambda c: c["pool"], only)
        line("only what belongs to the decision (not to be had)", lambda c: tell(c, lambda c, i: i in c["own"], 1), only)
        line("only what is needed (not to be had)", lambda c: tell(c, lambda c, i: any(i in p for p in c["parts"]), 1), only)
        line("nearest place", lambda c: tell(c, lambda c, i: -c["place"][i]), only)
        for way in ("message", "file", "both"):
            for s in SCORES:
                line(f"{way}, {s}", lambda c: tell(c, by(way, s)), only)
