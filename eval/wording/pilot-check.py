#!/usr/bin/env python3
"""The notes' part of PILOT.md's stop rule, from pilot-marks.json (made by one reader who saw the arm) and pilot-notes.json."""
import collections
import json
import os
import re

H = os.path.dirname(os.path.abspath(__file__))
L = lambda f: json.load(open(f"{H}/{f}", encoding="utf-8"))  # noqa: E731
marks, notes, sort = L("pilot-marks.json"), L("pilot-notes.json"), L("sort.json")
text = {a: {p: {i: t for i, _, t in v["all"]} for p, v in notes[a].items()} for a in "bn"}
WEAK = re.compile(r"(?i)\b(plan|planned|propos|wish|wants|maybe|not yet|some ?point)")


def reads(t):
    if t.startswith("Still open"):
        return "open"
    return "decided" if t.startswith("Decided") or not WEAK.search(t) else "not built"


def part(a, task, i):
    """How the part reads by the weakest of the arm's notes of it; None where no note holds it."""
    r = [reads(text[a][task.split("/")[0]][x]) for x in marks[task][a][i]]
    return next((w for w in ("open", "not built", "decided") if w in r), None)


c = collections.Counter()
for task, m in marks.items():
    for i in range(len(m["n"])):
        kind = sort.get(task, {}).get(str(i + 1), "plain")
        kind = {"a proposal": "a", "a wish": "a", "not weak": "plain"}.get(kind, kind)
        for a in "bn":
            c[a, kind, part(a, task, i)] += 1
        c["lost"] += bool(m["b"][i]) and not m["n"][i]
        c["gained"] += bool(m["n"][i]) and not m["b"][i]
for k in ("a", "b", "c", "d", "plain"):
    for a in "bn":
        print(k, a, {str(r): n for (x, y, r), n in ((q, v) for q, v in c.items() if len(q) == 3) if x == a and y == k})
held = sum(c["n", k, r] for k in "ab" for r in ("decided", "not built", "open"))
dec = sum(c["n", k, "decided"] for k in "ab")
tok = {a: sum(v["tokens"] for v in notes[a].values()) for a in "bn"}
print(f"settled parts read as decided in new: {dec}/{held}")
print(f"open parts read as decided in new: {c['n', 'c', 'decided']}")
print(f"parts lost: {c['lost']}, gained: {c['gained']}")
print(f"tokens: {tok['b']} -> {tok['n']} ({tok['n'] / tok['b'] - 1:+.1%}); notes: " + " -> ".join(str(sum(v["notes"] for v in notes[a].values())) for a in "bn"))
for a in "bn":
    ts = [t for v in notes[a].values() for _, _, t in v["all"]]
    print(a, "notes starting 'Decided, not built':", sum(t.startswith("Decided, not built") for t in ts), "'Decided:':", sum(t.startswith("Decided:") for t in ts), "'Still open':", sum(t.startswith("Still open") for t in ts))
