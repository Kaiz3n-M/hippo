#!/usr/bin/env python3
"""Per project and size, what the replays of eval/arrive (branch p-arrive) say of today's `recall` and of its rule, for
power.py. `fromreplay.py KEEP ARRIVE_DIR`: KEEP holds their dumps (scale700.pkl ..), ARRIVE_DIR is their eval/arrive,
only read. Writes replay.json: counts only, no text."""
import collections
import json
import os
import sys

sys.dont_write_bytecode = True
keep, theirs = sys.argv[1], sys.argv[2]
sys.path.insert(0, theirs)
sys.argv = [sys.argv[0], keep]  # phrases.py reads it on import
from phrases import count, kin, load, ways  # noqa: E402

way = ways()["the same; first 3 stay, 10"]
out = {}
for size in (700, 2000, 5000):
    z = load(size)
    talk = kin(z["mem"])
    out[size] = {}
    for p in sorted({x["project"] for x in z["rows"]}):
        rows = [x for x in z["rows"] if x["project"] == p]
        new, old = count(rows, z["mem"], way, True, talk), count(rows, z["mem"], ways()["today"], True, None)
        out[size][p] = {k: [old[k], new[k]] for k in ("n", "all", "view", "parts")} | {"lost": new["lost"], "won": new["won"]}
    t = collections.Counter()
    for v in out[size].values():
        t.update({k: v[k][0] for k in ("n", "all", "view", "parts")} | {k + "_new": v[k][1] for k in ("all", "view")})
    print(size, dict(t), flush=True)
json.dump(out, open(os.path.dirname(os.path.abspath(__file__)) + "/replay.json", "w"), indent=0)
