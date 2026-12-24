"""eval/learn's replies read again, now by a reader that is told what an agent is told: `recall`'s own definition, the call that was made, the
date of each memory and which of them are the user's. A script made the replies, not hippo; only their order (`mix`) or what is in them (`count`) differs.

    reread.py ROWS.json DIR_WITH_PREP TOOL.json --work DIR [--reps 2] [--max-usd N]
"""
import argparse
import collections
import json
import pathlib
import re
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "closest"), str(E / "several")]
import run as closest  # noqa: E402
from run import HAIKU, Claude  # noqa: E402

ARMS = ["now", "mix", "count"]
READ = ("You are a coding assistant. You have a long-term memory of the user and their projects, reached through one tool:\n\n%s\n\n"
        "Today is 22 December 2026.\n\nReply to the user in one to three sentences.")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("rows")
    ap.add_argument("prep")
    ap.add_argument("tool")
    ap.add_argument("--work", required=True)
    ap.add_argument("--reps", type=int, default=2)
    ap.add_argument("--max-usd", type=float, default=2.5)
    a = ap.parse_args()
    pathlib.Path(a.work).mkdir(parents=True, exist_ok=True)
    c, system = Claude(a.work, a.max_usd), READ % json.dumps(json.load(open(a.tool, encoding="utf-8")))
    rows = [x for x in json.load(open(a.rows, encoding="utf-8")) if x["arm"] in ARMS]
    prep = {w: json.load(open(f"{a.prep}/{w}.prep", encoding="utf-8")) for w in {x["world"] for x in rows}}
    by = collections.defaultdict(dict)
    for x in rows:
        by[x["world"], x["n"]][x["arm"]] = x
    items = []
    for (w, n), arms in by.items():
        if len({tuple(x["shown"]) for x in arms.values()}) == 1:
            continue
        p = prep[w]
        for shown in {tuple(x["shown"]) for x in arms.values()}:
            mem = [p["all"][str(i)] for i in shown]
            r = "\n".join(f"#{i} {m['text']} (2026-12-22)" for i, m in zip(shown, mem))
            mine = [f"#{i}" for i, m in zip(shown, mem) if m["personal"]]
            r += f"\n(from the user's personal memory: {', '.join(mine)})" if mine else ""
            want = arms["now"]["want"]
            for rep in range(a.reps):
                items.append({"k": (w, n, shown), "rep": rep, "q": arms["now"]["q"], "call": p["calls"][n], "reply": r, "silent": False,
                              "exp": [p["all"][str(want)]["text"]] if want else [], "type": "answerable" if want else "near miss"})
    ask = lambda i: c(HAIKU, system, f"User: {i['q']}\n\n<tool_call>{json.dumps(i['call'])}</tool_call>\n<tool_result>\n{i['reply']}\n</tool_result>\n\n", i["rep"])  # noqa: E731
    with ThreadPoolExecutor(4) as ex:
        for i, t in zip(items, ex.map(ask, items)):
            i["ans"] = t
    lab = collections.defaultdict(list)
    for i, x in zip(items, closest.label(c, items)):
        lab[i["k"]].append(x)
    json.dump([{**i, "k": list(i["k"])} for i in items], open(f"{a.work}/reread.json", "w", encoding="utf-8"))
    rnd = np.random.default_rng(3)
    print(f"{len(by)} questions, {len({i['k'][:2] for i in items})} with a different reply; ${c.spent():.2f}")
    for kind in ("answerable", "nothing stored"):
        for label in ("R", "W"):
            for one, other in (("mix", "now"), ("count", "now"), ("count", "mix")):
                g, ns = collections.defaultdict(list), [0, 0]
                for (w, n), arms in by.items():
                    if bool(arms["now"]["want"]) != (kind == "answerable"):
                        continue
                    f = [[x == label for x in lab.get((w, n, tuple(arms[z]["shown"])), ["-"])] for z in (one, other)]
                    d = sum(f[0]) / len(f[0]) - sum(f[1]) / len(f[1])
                    if arms[one]["shown"] == arms[other]["shown"]:
                        d = 0
                    ns[0] += d > 0
                    ns[1] += d < 0
                    g[w, arms["now"]["note"] or -n].append(d)
                s, k = np.array([sum(v) for v in g.values()]), np.array([len(v) for v in g.values()])
                pick = rnd.integers(0, len(s), (4000, len(s)))
                lo, hi = np.percentile(100 * s[pick].sum(1) / k[pick].sum(1), [2.5, 97.5])
                print(f"  {kind} {k.sum()}, {'right' if label == 'R' else 'wrong'}: {one} against {other} {100 * s.sum() / k.sum():+.2f} ({lo:+.2f} to {hi:+.2f}), +{ns[0]} -{ns[1]}")
    v = [x for k, ls in lab.items() for x in ls]
    print("labels of what was read:", collections.Counter(v))


if __name__ == "__main__":
    main()
