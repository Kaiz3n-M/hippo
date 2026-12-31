#!/usr/bin/env python3
"""One project's store of the blind test (PLAN.md): its own notes and other projects' captured notes, and the check
that nothing a search could drop separates the two.

  mix.py try [SIZE]     the check on the used material of eval/small/test, and on the templated notes of eval/scale,
                        which it must refuse

A project is {"language": str, "notes": [[id, conversation, text]], "days": {conversation: day 0..80}}."""
import collections
import json
import os
import random
import re
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
# A way of dropping (or keeping) notes that needs no knowledge of the project: one feature that holds for at least
# MANY of one side and at most FEW of the other.
MANY, FEW, CHANCE = 0.10, 0.01, 0.001


def mix(name, host, pool, size, seed=1):
    """(day, project, conversation, place in it, text), in the order of the import. Whole conversations of the pool,
    those of the host's language first, until `size`. Each gets one of the host's own days, so the days say nothing."""
    rnd = random.Random(f"{seed}-{name}")
    out = [(host["days"][c], name, c, k, t) for k, (_, c, t) in enumerate(host["notes"])]
    talks = collections.defaultdict(list)
    for p, x in sorted(pool.items()):
        if p != name:
            for k, (_, c, t) in enumerate(x["notes"]):
                talks[p, c].append((k, t))
    order = rnd.sample(sorted(talks), len(talks))
    order.sort(key=lambda pc: pool[pc[0]]["language"] != host["language"])
    seen, days = {t for *_, t in out}, sorted(host["days"].values())
    for p, c in order:
        if len(out) >= size:
            break
        day = rnd.choice(days)
        new = [(day, p, c, k, t) for k, t in talks[p, c] if t not in seen]
        seen |= {x[-1] for x in new}
        out += new
    return sorted(out, key=lambda x: (x[0], rnd.random(), x[3]))


def features(text):
    words = text.split()
    low = [w.strip(".,:;()\"'`").lower() for w in words]
    out = {f"word {w}" for w in low if w}
    out |= {f"starts {' '.join(words[:n])}" for n in (1, 2)}
    out |= {f"ends in .{m}" for m in re.findall(r"\.([a-z]{1,4})\b(?=[\s,;:)]|$)", text) if m not in ("e", "g")}
    out |= {f"mark {m}" for m in re.findall(r"^[\[(#*>-]|^\w+:|#\w+", text)}
    out |= {f"long {min(len(text) // 100, 6)}"}
    return out


def giveaways(own, other):
    """The features that separate: (feature, share of own, share of the others)."""
    count = lambda ts: collections.Counter(f for t in ts for f in features(t))  # noqa: E731
    a, b = count(own), count(other)
    out = []
    for f in set(a) | set(b):
        x, y = a[f] / len(own), b[f] / len(other)
        # And not by chance: a host has few notes, and many words are tried.
        if y >= MANY and x <= FEW and (1 - y) ** len(own) < CHANCE or x >= 0.9 and y <= 0.10:
            out.append((f, round(x, 3), round(y, 3)))
    return sorted(out, key=lambda z: -max(z[1], z[2]))


if __name__ == "__main__":
    if sys.argv[1:2] != ["try"]:
        sys.exit(__doc__)
    size = int(sys.argv[2]) if sys.argv[2:] else 700
    stored = json.load(open(H + "/../../small/test/stored.json", encoding="utf-8"))
    pool = {}
    for n, x in stored.items():
        cs = sorted({c for _, c, _ in x["all"]})
        pool[n] = {"language": "any", "notes": x["all"], "days": {c: round(80 * i / max(1, len(cs) - 1)) for i, c in enumerate(cs)}}
    bad = 0
    for n in sorted(pool):
        got = mix(n, pool[n], pool, size)
        g = giveaways([t for _, p, _, _, t in got if p == n], [t for _, p, _, _, t in got if p != n])
        bad += bool(g)
        if g:
            print(n, g[:4])
    print(f"captured notes, {len(got)} a store: {bad} of {len(pool)} projects with a giveaway")
    sys.path.insert(0, H + "/../../scale")
    if os.path.exists(H + "/../../scale/scale.py"):
        import scale
        own = [t for _, _, t, (n, _) in scale.originals() if n == "pennant"]
        g = giveaways(own, [t for _, _, t, k in scale.notes(5000) if k is None])
        print(f"eval/scale's templated notes beside pennant's: {g[:4] or 'none found, THE CHECK IS TOO WEAK'}")
