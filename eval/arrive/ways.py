"""What each remedy would bring and cost, worked out on what replay.py wrote.   ways.py KEEP [half]
Marked =: the reply gets no longer; what is added takes the place of notes the session has seen already, then of the last ones, never of the first 5.
With `half`, each set apart for the projects of either half (by hash)."""
import hashlib
import os
import pickle
import sqlite3
import sys
from collections import Counter, defaultdict

import numpy as np

from causes import order

K = sys.argv[1]
KEEP = 5
SPREAD = (0.0218, 0.0567, 0.0722)  # src/sentence.rs
F = SPREAD[0] / SPREAD[1] + SPREAD[0] / SPREAD[2]
half = lambda n: int(hashlib.sha256(n.encode()).hexdigest(), 16) % 2  # noqa: E731


def kin(mem):
    c = defaultdict(list)
    for i in sorted(mem):
        if mem[i][1]:
            c[mem[i][1]].append(i)
    return c


def vectors(db, mem):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    ids, a, b = [], [], []
    for i, x, y in c.execute("SELECT id, enc, enc2 FROM memories"):
        if i in mem:
            ids.append(i), a.append(np.frombuffer(x, np.int8)), b.append(np.frombuffer(y, np.int8))
    one = lambda v: (v := np.array(v, float)) / np.linalg.norm(v, axis=1, keepdims=True)  # noqa: E731
    return np.array(ids), one(a), one(b)


def phrases(d, vec):
    """the notes by nearness to each wording alone, and to all by the best of them"""
    ids, a, b = vec
    s = [(a @ np.array(o) + F * (b @ np.array(f))) / 3 for o, f in d["each"]]
    mean, want = sum(s) / len(s), {i: x for x, i in d["near"]}
    assert np.median([abs(x - want[i]) for i, x in zip(ids, mean) if i in want]) < 0.01
    by = lambda x: [int(i) for i in ids[np.argsort(-x, kind="stable")]]  # noqa: E731
    return [by(x) for x in s], by(np.max(s, axis=0))


def turns(lists):
    """the best of each list, the second of each, and so on"""
    return list(dict.fromkeys(i for row in zip(*lists) for i in row))


def rest(ids, had, mem, c, rk, least, most, talks):
    """Of the conversations with `least` or more notes in the reply, those with most first: up to `most` notes that the session has not seen, the nearest to the question first"""
    n, top = Counter(mem[i][1] for i in ids if mem[i][1]), {}
    for k, i in enumerate(ids):
        top.setdefault(mem[i][1], k)
    add = []
    for s in sorted((s for s in n if n[s] >= least), key=lambda s: (-n[s], top[s]))[:talks]:
        add += sorted((i for i in c[s] if i not in ids and i not in had), key=lambda i: rk["encoders"].get(i, 9999))[:most]
    return add


def swap(ids, add, had, keep=KEEP):
    old = [i for i in ids[keep:][::-1] if i in had] + [i for i in ids[keep:][::-1] if i not in had]
    out = set(old[: len(add)])
    return [i for i in ids if i not in out] + add[: len(out)]


def fresh(ids, had, lst):
    """for each note seen before, behind the first few, the next of `lst` that was not"""
    return swap(ids, [i for i in lst if i not in ids and i not in had][: sum(i in had for i in ids[KEEP:])], had)


def ways(mem):
    c = kin(mem)
    enc = lambda k: sorted(k["encoders"], key=k["encoders"].get)  # noqa: E731
    sco = lambda k: sorted(k["score"], key=k["score"].get)  # noqa: E731
    more = lambda ids, lst, m: ids + [i for i in lst if i not in ids][:m]  # noqa: E731
    new5 = lambda ids, lst: more(ids[:KEEP], lst, len(ids) - KEEP) if len(ids) > KEEP else ids  # noqa: E731
    r = lambda l, m, t: lambda ids, had, k: rest(ids, had, mem, c, k, l, m, t)  # noqa: E731, E741
    w = {
        "as it is": lambda ids, had, k: ids,
        "+ 10 more by the score": lambda ids, had, k: more(ids, sco(k), 10),
        "+ 10 more by the encoders": lambda ids, had, k: more(ids, enc(k), 10),
        "+ 20 more by the encoders": lambda ids, had, k: more(ids, enc(k), 20),
        "= all by the encoders": lambda ids, had, k: enc(k)[: len(ids)],
        "= first 5, then each wording in turn": lambda ids, had, k: new5(ids, turns(k["each"])),
        "= first 5, then by the best wording": lambda ids, had, k: new5(ids, k["best"]),
        "= repeats out, encoders": lambda ids, had, k: fresh(ids, had, enc(k)),
        "= repeats out, each wording in turn": lambda ids, had, k: fresh(ids, had, turns(k["each"])),
    }
    for l, m, t in ((2, 3, 1), (3, 2, 1), (3, 3, 1), (3, 5, 1), (4, 3, 1), (3, 2, 2), (3, 3, 2), (3, 3, 3)):  # noqa: E741
        w[f"+ rest: {l} of it, {m} most, {t} talks"] = lambda ids, had, k, f=r(l, m, t): ids + f(ids, had, k)
        w[f"= rest: {l} of it, {m} most, {t} talks"] = lambda ids, had, k, f=r(l, m, t): swap(ids, f(ids, had, k), had)
    f = r(3, 3, 1)
    w["= rest 3, 3, 1; then repeats out, encoders"] = lambda ids, had, k: fresh(swap(ids, f(ids, had, k), had), had, enc(k))
    w["= rest 3, 3, 1; then repeats out, wordings"] = lambda ids, had, k: fresh(swap(ids, f(ids, had, k), had), had, turns(k["each"]))
    w["= wordings in turn, and rest 3, 3, 1"] = lambda ids, had, k: (lambda x: swap(x, f(x, had, k), had))(new5(ids, turns(k["each"])))
    return w


def tried(rows, mem, f, need=True):
    r = Counter(n=0)
    for x in rows:
        if (x["kind"] == "need") != need:
            continue
        hook, had, was = set(x["start"]) | set(x["prompt"]), set(), set()
        for c in x["calls"]:
            new = f(c["ids"], hook | had, c["rk"]) if c["ids"] and c["rk"] else c["ids"]
            had |= set(new)
            was |= set(c["ids"])
            r["notes"] += len(new)
            r["chars"] += sum(len(mem[i][0]) + 20 for i in new)
        p = [set(q) for q in x["parts"] if q]
        got = [bool(q & (hook | had)) for q in p]
        r["n"] += 1
        r["lost"] += sum(bool(q & (hook | was)) and not g for q, g in zip(p, got))
        r["parts"] += len(p)
        r["view"] += sum(got)
        r["all"] += all(got)
    return r


def sets():
    for f, db in (("asked", "all"), ("scale700", "master"), ("scale2000", "master"), ("scale5000", "master"), ("scale10000", "master")):
        if not os.path.exists(f"{K}/{f}.pkl"):
            continue
        z = pickle.load(open(f"{K}/{f}.pkl", "rb"))
        vec = vectors(f"{K}/{db}.db", z["mem"])
        mem = {i: z["mem"][i] for i in map(int, vec[0])}
        for x in z["rows"]:
            for c in x["calls"]:
                c["ids"], c["rk"] = [i for i in c["ids"] if i in mem], None
                if c["d"]:
                    c["rk"] = {k: {i: r for i, r in v.items() if i in mem} for k, v in order(c["d"]).items()}
                    c["rk"]["each"], c["rk"]["best"] = phrases(c["d"], vec)
        for src, name in ((("models3",), "eval/models' third part"), (("models", "pilot", "heading"), "the other sessions"), (("scale",), "eval/scale's sessions")):
            rows = [x for x in z["rows"] if x["from"] in src]
            if rows:
                yield f"{name}, asked of {len(mem)} notes", rows, mem


if __name__ == "__main__":
    for name, rows, mem in sets():
        for h in (0, 1) if sys.argv[2:] else (None,):
            some = [x for x in rows if h is None or half(x["project"]) == h]
            print(f"\n{name}{'' if h is None else f', half {h}'}")
            for w, f in ways(mem).items():
                a, b = tried(some, mem, f), tried(some, mem, f, False)
                n, m = max(a["n"], 1), max(b["n"], 1)
                print(f"  {w:44} parts {a['view']:3d}/{a['parts']} all {a['all']:3d}/{a['n']} lost {a['lost']:2d} notes {a['notes'] / n:5.1f} chars {a['chars'] / n:6.0f} | not stored ({b['n']}): notes {b['notes'] / m:5.1f} chars {b['chars'] / m:6.0f}")
