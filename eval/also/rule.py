"""The seven points of BLIND.md, from a finished run: rule.py --work DIR"""
import argparse
import json
import os
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study as s  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("--work", required=True)
W = ap.parse_args().work
load = lambda f: json.load(open(os.path.join(W, f), encoding="utf-8"))
qs, mine = load("answers.json"), {i["id"]: i["label"] for i in load("hand.json")}
labs = {n: {q["n"]: q["labels"][n] for q in qs} for n in s.JUDGES}
first, second = list(s.JUDGES)
labs["both"] = {q["n"]: [mine.get(s.digest(q["n"], t), x) for t, x in zip(q["order"], q["labels"][first])] for q in qs}
OLD, NEW = "0.14.0", "ask"


def diff(lab, store, label, part):
    share = lambda q, arm: sum(lab[q["n"]][q["order"].index(" ".join(t.split()))] == label for t in q["answers"][store][arm]) / len(q["answers"][store][arm])
    d = [100 * (share(q, NEW) - share(q, OLD)) for q in part]
    return s.paired(d, [q["group"][0] for q in part])


ans, un = [q for q in qs if q["exp"]], [q for q in qs if not q["exp"]]
ok = []


def say(n, text, held):
    ok.append(held)
    print(f"{n}. {text}: {'holds' if held else 'FAILS'}")


rng = lambda r: f"{r[0]:+.2f} ({r[2]:+.2f} to {r[3]:+.2f}), p = {r[1]:.3g}"
r = diff(labs["both"], "large", "R", ans)
say(1, f"right, large {rng(r)}", r[0] >= 2 and r[1] < 0.05)
r = diff(labs["both"], "plain", "R", ans)
say(2, f"right, small {rng(r)}", r[2] > -2)
for st in ("plain", "large"):
    r = diff(labs["both"], st, "W", un)
    say(3, f"wrong, {len(un)} unanswerable, {st} {rng(r)}", r[0] <= 1 and r[3] <= 2)
for st in ("plain", "large"):
    r = diff(labs["both"], st, "W", ans)
    say(4, f"wrong, answerable, {st} {rng(r)}", r[0] <= 1)
for n in (first, second):
    a, b = diff(labs[n], "large", "R", ans), diff(labs[n], "plain", "R", ans)
    say(5, f"{n} alone, right: large {a[0]:+.2f}, small {b[0]:+.2f}", a[0] >= 2 and b[0] >= -2)
for st in ("plain", "large"):
    a, b = (sum(len(q["replies"][st][x]) for q in qs) for x in (OLD, NEW))
    say(6, f"tokens a reply, {st} {100 * (b / a - 1):+.1f}%", b <= 1.03 * a)
old, new = load("sonnet.old.json")["replies"], load("sonnet.new.json")["replies"]
at = lambda rep, q: rep[q["n"]] if isinstance(rep, list) else rep.get(q["q"], rep.get(str(q["n"])))
missing = sum(not at(x, q) for x in (old, new) for q in ans)
has = lambda rep: {q["n"] for q in ans if any(e in (at(rep, q) or "") for e in q["exp"])}
a, b = has(old), has(new)
say(7, f"Sonnet's calls, large: {len(a)} then {len(b)} of {len(ans)} (+{len(b - a)} -{len(a - b)}; {missing} replies missing)", len(b) >= len(a) - 6 and not missing)
print("ALL HOLD" if all(ok) else "FAILS")
sys.exit(not all(ok))
