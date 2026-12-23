"""The range of the difference in wrong answers to questions nothing stored answers, which study.py's report leaves out, and the questions behind it.

    python3 eval/whose/wrong.py WORK      (after `study.py hand` and labelling)
"""
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study as s  # noqa: E402

s.ARMS = ["one encoder", "ask", "mcp-memory-service"]
work = pathlib.Path(sys.argv[1])
qs = json.loads((work / "answers.json").read_text())
mine = {i["id"]: i["label"] for i in json.loads((work / "hand.json").read_text())}
lab = {q["n"]: [p or (x if x == y else mine.get(s.digest(q["n"], t)) or y) for t, p, x, y in zip(q["order"], q["plain"], *q["labels"].values())] for q in qs}
sh = s.shares(qs, lab)
un = [q for q in qs if q["type"] != "answerable"]
for store in qs[0]["answers"]:
    for other in s.ARMS[::2]:
        d = [sh[q["n"], store, "ask"]["W"] - sh[q["n"], store, other]["W"] for q in un]
        m, p, lo, hi = s.paired(d, [q["group"][0] for q in un])
        print(f"{store}, wrong on {len(un)} unanswerable, ask against {other}: {100 * m:+.2f} ({100 * lo:+.2f} to {100 * hi:+.2f}), p = {p:.2g}; {sum(x != 0 for x in d)} questions differ")
    for arm in s.ARMS:
        print(f"  {arm}: {round(sum(3 * sh[q['n'], store, arm]['W'] for q in un))} of {3 * len(un)} readings, on {sum(sh[q['n'], store, arm]['W'] > 0 for q in un)} questions")
    for q in un:
        w = [round(3 * sh[q["n"], store, a]["W"]) for a in s.ARMS]
        if any(w[:2]):
            print("   ", w, q["type"], "|", q["q"])
