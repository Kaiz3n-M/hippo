"""Is the build that ships, a mixture of A and B, row by row what was judged? python3 replay.py C.json JUDGED.json --old-hook ja,ru

C.json: run.py's output for the mixture (--bin c=PATH), same worlds and options. Rows of the --old-hook languages must be B's, all others A's.
"""
import json
import sys

c, judged, old = json.load(open(sys.argv[1], encoding="utf-8")), json.load(open(sys.argv[2], encoding="utf-8")), sys.argv[4].split(",")


def rows(r, b):
    return {(x["lang"], x["way"], x["kind"], n): {k: v for k, v in x.items() if k not in ("bin", "ms")}
            for n, x in enumerate(x for x in r if x["bin"] == b and x["kind"] != "saved")}


a, b, c = rows(judged, "a"), rows(judged, "b"), rows(c, "c")
assert a.keys() == b.keys() == c.keys()
bad = [k for k, v in c.items() if v != (b if k[0] in old else a)[k]]
print(f"{len(c)} rows compared, {len(bad)} different", bad[:5])
