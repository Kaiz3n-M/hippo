"""Counts for eval/premise: score.py MARKS.jsonl (the output of `replay_premises`).
Prints every mark for reading by hand, then the counts of rules 1 and 3."""
import collections
import json
import re
import sys


def series(v):
    m = re.search(r"\d+(?:\.\d+)*", v or "")
    if not m:
        return None
    p = m[0].split(".")
    return ".".join(p[:2]) if p[0] == "0" else p[0]


def main(path):
    n = collections.Counter()
    for line in open(path):
        r = json.loads(line)
        m = r["memory"]
        marks = [[x for x in at if x.endswith("recheck the reason")] for at in r["marks"]]
        n["other marks"] += any(x not in y for at, y in zip(r["marks"], marks) for x in at)
        old = series(m.get("said"))
        moved = [bool(v) and old is not None and series(v) not in (None, old) for v in m.get("version", [])]
        kind = "moved" if any(moved) else "still" if m["kind"] == "decision" else "ordinary"
        n[kind] += 1
        n[kind, "marked"] += any(marks)
        if any(marks):
            print(f"[{kind}] {r['repo']} | {m['text']}")
            for at, v, why in zip(marks, m.get("version", [None] * 3), m.get("reason", [None] * 3)):
                print("     ", at, "|", v, why)
            print("       package:", m.get("package"), "| why:", m.get("why"))
        elif kind == "moved":
            print(f"[missed] {r['repo']} | {m['text']} | {m['package']} {m['said']} {m['version']} {m['reason']}")
    for k, v in sorted(n.items(), key=str):
        print(k, v)


main(sys.argv[1])
