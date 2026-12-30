"""A line chosen on some projects and counted on the others: does the share hold?   cross.py KEEP WORK [SHOWN.json] [size=large]

For each measure: the line that wins most parts with at least AIM of the notes of the decision (tasks from conversations with several decisions) on all projects but one, counted on that one; the eight projects are then put together.
With it the 95% range of the parts in view, projects drawn again."""
import random
import sys
from collections import Counter

import rest
from rest import CASES, by, tell

PROJECTS = sorted({c["id"].split("-")[0] for c in CASES})


def line_for(cs, v, aim):
    best = (-1, None)
    for l in sorted({v(c, i) for c in cs for i in c["pool"] if v(c, i) > -8e8}):
        r = rest.marks(lambda c: tell(c, v, l), cs=cs)
        if r["told many"] and r["same many"] / r["told many"] >= aim and r["has"] > best[0]:
            best = (r["has"], l)
    return best[1]


if __name__ == "__main__":
    print(f"{rest.SIZE} store: parts {sum(len(c['parts']) for c in CASES)}\n\n| measure | aim | parts won | tasks with all parts | notes told | of the decision: several decisions | all | tells at tasks | characters | nothing decided | ordinary messages | parts in view, points more (95%, projects) | lines |\n|---|---|---|---|---:|---:|---:|---|---:|---|---|---|---|")
    nearer = lambda *w: lambda c, i: max(by(x, "encoders")(c, i) for x in w)  # noqa: E731
    for way, s, v in [(w, x, by(w, x)) for w, x in (("message", "encoders"), ("both", "encoders"), ("file", "encoders"), ("message", "both"), ("both", "both"))] + [("nearer of message and file", "encoders", nearer("message", "file"))]:
        for aim in (0.4, 0.45, 0.5):
            per, lines = {}, []
            for p in PROJECTS:
                l = line_for([c for c in CASES if not c["id"].startswith(p)], v, aim)
                lines.append(l if l is not None else 9e9)
                per[p] = rest.marks(lambda c: tell(c, v, lines[-1]), cs=[c for c in CASES if c["id"].startswith(p)])
            r = sum(per.values(), Counter())
            rnd, gains = random.Random(1), []
            for _ in range(5000):
                x = sum((per[rnd.choice(PROJECTS)] for _ in PROJECTS), Counter())
                gains.append(100 * (x["has"] - x["had"]) / x["parts"])
            gains.sort()
            print(f"| {way}, {s} | {aim:.0%} | {r['has'] - r['had']} of {r['parts'] - r['had']} | {r['all had']} -> {r['all has']} | {r['told']} | {r['same many']} of {r['told many']} = {r['same many'] / max(r['told many'], 1):.0%} | {r['same'] / max(r['told'], 1):.0%} | {r['speaks']} of {r['tasks']} | {r['characters'] / max(r['speaks'], 1):.0f} | {r['open told']} of {r['open']} | {r['small told']} of {r['small']} | {100 * (r['has'] - r['had']) / r['parts']:+.1f} ({gains[125]:+.1f} to {gains[4875]:+.1f}) | {min(lines):.3f} to {max(lines):.3f} |")
