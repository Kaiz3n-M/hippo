#!/usr/bin/env python3
"""Can a rule without a model pick out the corrections worth remembering?

    python3 -I rules.py CORRECTIONS.jsonl [CORRECTIONS.jsonl ...]

Reads what corrections.py wrote, splits the repositories in two halves by a
hash of their name, and prints what each rule picks in each half, to be read
by hand. Per-block figures use the .stats file next to each input.
"""

import collections
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from corrections import swaps  # noqa: E402

SAYS_RULE = re.compile(r"\b(use|uses|using|instead of|prefer|convention|consistent|consistency|avoid|replace \S+ with|pin|"
                       r"standardi[sz]e|per review|style)\b", re.I)


def half(repo):
    return int(hashlib.sha1(repo.encode()).hexdigest(), 16) % 2


def swapped(c):
    seen = collections.Counter()
    for h in c["hunks"]:
        if h["removed"] and h["added"]:
            for a, b in set(swaps(h["removed"], h["added"])):
                if re.search(r"[A-Za-z]{2}", a) and len(a) < 80 and len(b) < 120 and a != b:
                    seen[(a, b)] += 1
    return seen


def main():
    stats, found = {}, []
    for path in sys.argv[1:]:
        stats.update({d["repo"]: d for d in map(json.loads, open(path + ".stats"))})
        found += map(json.loads, open(path))
    stats = {r: d for r, d in stats.items() if min(d.get("agent commits", 0), d.get("person commits", 0)) >= 10}
    found = sorted((c for c in found if c["repo"] in stats), key=lambda c: c["sha"])
    blocks = [sum(d.get("work blocks", 0) for r, d in stats.items() if half(r) == x) for x in (0, 1)]
    by = collections.defaultdict(list)
    for c in found:
        for (a, b), n in swapped(c).items():
            by[(c["repo"], a, b)].append((c, n))
    rules = {
        "same swap in two corrections": {k: v for k, v in by.items() if len({c["sha"] for c, _ in v}) >= 2},
        "same swap in three places": {k: v for k, v in by.items() if max(n for _, n in v) >= 3},
    }
    worded = {}
    for k, v in [*rules["same swap in three places"].items(), *rules["same swap in two corrections"].items()]:
        title = (v[0][0]["body"].strip().splitlines() or [""])[0]
        if SAYS_RULE.search(title) and not re.match(r"(feat|test)\b", title) and v[0][0]["sha"] not in {x[0][0]["sha"] for x in worded.values()}:
            worded[k] = v
    rules["either, and the title words it as a rule"] = worded
    for name, hits in rules.items():
        for x in (0, 1):
            here = [k for k in hits if half(k[0]) == x]
            print(f"\n{name}, half {x}: {len(here)} hits, {50 * len(here) / max(blocks[x], 1):.2f} per 50 work blocks")
            for _, a, b in here:
                print(f"   {a[:60]}  =>  {b[:60]}")


if __name__ == "__main__":
    main()
