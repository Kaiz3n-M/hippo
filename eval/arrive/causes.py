"""Where the note for a missing part was lost.   causes.py KEEP   (reads what replay.py wrote)"""
import pickle
import re
import sys
from collections import Counter, defaultdict
from statistics import median

K = sys.argv[1]
STOP = set("the a an of to and or in on at for from with by is are was were be been it its this that as not no if when what which who we you i they he she them their our your my me us do does did done can could should would will have has had there here then than so but into out up down over per each any all one some more most only also just please like about how where why new add get make need want".split())
words = lambda t: {w[:5] for w in re.findall(r"[a-z0-9]{3,}", t.lower()) if w not in STOP}  # noqa: E731


def order(d):
    """rank of every note by each signal, 1 the best"""
    r = lambda ids: {i: k for k, i in enumerate(ids, 1)}  # noqa: E731
    by = lambda xs, f: [x[0] for x in sorted(xs, key=lambda x: (-f(x), x[0]))]  # noqa: E731
    return {
        "words": r(by([x for x in d["bm"] if x[1] > 0], lambda x: x[1])),
        "encoders": r([i for _, i in d["near"]]),
        "reranker": r(by(d["rr"], lambda x: x[1])),
        "first stage": r(by(d["cands"], lambda c: c[2])),
        "score": r(by(d["cands"], lambda c: c[1])),
    }


def bucket(k):
    return "none" if k is None else "1-5" if k <= 5 else "6-10" if k <= 10 else "11-25" if k <= 25 else "26-60" if k <= 60 else "60+"


def table(name, c, ks=("1-5", "6-10", "11-25", "26-60", "60+", "none")):
    print(f"  {name:12}", *(f"{k} {c[k]:3d}" for k in ks), sep="  ")


def show(title, miss):
    """miss: (ranks by signal of the part's best note, stage, shared words)"""
    print(f"\n{title}: {len(miss)} missing parts")
    for s in ("words", "encoders", "reranker", "first stage", "score"):
        table(s, Counter(bucket(m[0][s]) for m in miss))
    print("  stage:", dict(Counter(m[1] for m in miss).most_common()))


def best(rk, part):
    return {s: min((rk[s][i] for i in part if i in rk[s]), default=None) for s in rk}


def first():
    for store, mem, rows in pickle.load(open(K + "/first.pkl", "rb")):
        miss, said = [], Counter()
        for x in (x for x in rows if x["kind"] == "task"):
            view = {i for t in x["rec"]["on"] for i in t}
            rk = order(x["d"])
            conv = Counter(mem[i][1] for i in view if i in mem and mem[i][1])
            for p in x["parts"]:
                if not p:
                    said["in no note"] += 1
                    continue
                if view & set(p):
                    said["in view"] += 1
                    continue
                b = best(rk, p)
                n = max(conv.get(mem[i][1], 0) for i in p)
                shared = max(len(words(x["text"]) & words(mem[i][0])) for i in p)
                near = min((b[s] or 999) for s in ("words", "encoders", "reranker"))
                miss.append((b, f"{'among 10 by some signal' if near <= 10 else 'among 25' if near <= 25 else 'by none of them'}; {min(n, 2)}{'+' if n > 1 else ''} of its conversation in view", shared))
        print("\n", store, dict(said))
        show("first blind test, " + store, miss)
        print("  words shared with the message: median", median(m[2] for m in miss), " none or one:", sum(m[2] < 2 for m in miss))


def ask():
    z = pickle.load(open(K + "/asked.pkl", "rb"))
    mem = z["mem"]
    for src in ("models3", "models", "pilot", "heading"):
        miss, n, tasks = [], Counter(), set()
        for x in z["rows"]:
            if x["from"] != src or x["kind"] != "need":
                continue
            hook = set(x["start"]) | set(x["prompt"])
            came = hook | {i for c in x["calls"] for i in c["ids"]}
            n["sessions"] += 1
            n["notes in the replies"] += len({i for c in x["calls"] for i in c["ids"]})
            conv = Counter(mem[i][1] for i in came)
            for p in filter(None, x["parts"]):
                n["parts"] += 1
                n["in view of the hook"] += bool(hook & set(p))
                if came & set(p):
                    n["in view"] += 1
                    continue
                tasks.add((x["project"], x["task"]))
                rks = [best(order(c["d"]), p) for c in x["calls"]]
                b = {s: min((r[s] for r in rks if r[s]), default=None) for s in rks[0]}
                here = max(conv[mem[i][1]] for i in p)
                stage = "no candidate at any call" if b["score"] is None else "a candidate, cut"
                miss.append((b, f"{stage}; {min(here, 3)}{'+' if here > 2 else ''} of its conversation came", 0))
        print("\n", src, dict(n), "tasks", len(tasks), sorted("/".join(t) for t in tasks) if len(tasks) < 12 else "")
        show("queries of " + src, miss)


if __name__ == "__main__":
    import os
    for f, g in (("asked", ask), ("first", first)):
        if os.path.exists(f"{K}/{f}.pkl"):
            g()
