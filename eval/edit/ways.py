"""The ways of PLAN.md on what read.py wrote: `ways.py RAW-BLIND RAW-ORDINARY [--show]`.

First how high each way puts the note that an edit made outdated; then a gate for each way, a logistic regression that is fitted without the repository it is tried on, at several scores; last the
weights for all of it together, as they stand in src/edit.rs. Ordinary edits count a twentieth in the fit: there are 30 times as many. Needs numpy.
"""
import collections
import glob
import json
import os
import sys

import numpy as np

also = json.load(open(f"{os.path.dirname(os.path.abspath(__file__))}/also.json", encoding="utf-8"))
blind, plain = ([json.load(open(f, encoding="utf-8")) for f in sorted(glob.glob(f"{p}/*.json"))] for p in sys.argv[1:3])
# The gate of the second look as it is (src/look.rs).
GATE, BASE = [7.0593, -0.1967, 1.7852, 1.1667, -0.9189, 0.8849, 0.3242], -2.3366 - 1.75
WAYS = {"A together": ["all"], "B apart": ["was", "alone", "less"], "C in pairs": ["r_was", "r_alone", "r_less"], "B and C": ["was", "alone", "r_was", "r_alone", "r_less"]}


def right(d, cm, n):
    return n.get("by") == cm["commit"] or n["n"] in also.get(d["repo"], {}).get(cm["commit"][:5], [])


def near(e, line, way):
    """The first two notes near a line, with what the gates go by."""
    order = e["together"] if way[0] == "A" else line["o"]
    for i in sorted((i for i in line["read"] if i in order), key=lambda i: -order[i])[:2]:
        was, now, alone, _ = line["read"][i]
        yield int(i), {"all": e["together"][i], "was": line["o"][i], "alone": line["bare"][i], "less": line["o"][i] - line["n"][i], "r_was": was, "r_alone": alone, "r_less": was - now}


def edits(ds):
    return ((d, cm, e) for d in ds for cm in d["commits"] for e in cm["edits"] if not e["moved"])


def fit(ds, way):
    x, y, w = [], [], []
    for d, cm, e in edits(ds):
        best = {}
        for line in e["lines"]:
            for i, f in near(e, line, way):
                if i not in best or f["was"] + f["r_alone"] / 50 > best[i]["was"] + best[i]["r_alone"] / 50:
                    best[i] = f
        by = {n["n"]: n for n in d["notes"]}
        for i, f in best.items():
            x.append([f[k] for k in WAYS[way]])
            y.append(right(d, cm, by[i]))
            w.append(1 if any("truth" in n for n in d["notes"]) else 0.05)
    x, y, w = np.array(x), np.array(y, float), np.array(w) / sum(w)
    m, s = x.mean(0), x.std(0) + 1e-9
    z, b = np.c_[(x - m) / s, np.ones(len(x))], np.zeros(x.shape[1] + 1)
    for _ in range(4000):
        g = z.T @ (w * (1 / (1 + np.exp(-z @ b)) - y))
        g[:-1] += 0.01 * b[:-1]
        b -= g
    return b[:-1] / s, b[-1] - (b[:-1] / s * m).sum()


def count(ds, way, gates, th, show=False):
    c, found = collections.Counter(), set()
    for d in ds:
        by, (w, base) = {n["n"]: n for n in d["notes"]}, gates[d["repo"]]
        for cm in d["commits"]:
            asked, bad = set(), 0
            c["commits"] += 1
            for e in cm["edits"]:
                if e["moved"]:
                    continue
                c["edits"] += 1
                best = {}
                for line in e["lines"]:
                    for i, f in near(e, line, way):
                        s = float(sum(a * f[k] for a, k in zip(w, WAYS[way])) + base)
                        if s > best.get(i, (-99,))[0]:
                            best[i] = (s, line)
                wrong = 0
                for i, (s, line) in sorted(best.items(), key=lambda x: -x[1][0])[:2]:
                    if s <= th or i in asked or len(asked) == 3:
                        continue
                    asked.add(i)
                    c["named"] += 1
                    if right(d, cm, by[i]):
                        found |= {(d["repo"], i)} if by[i].get("truth") == "outdated" else set()
                    else:
                        wrong += 1
                        if show:
                            print(f"  {d['repo']} {cm['commit'][:7]} {e['path']} #{i} {by[i]['text']}\n    - {line['old'][:120]}\n    + {line['new'][:120]}")
                c["needless"] += wrong
                c["bad edits"] += wrong > 0
                bad += wrong
            c["bad commits"] += bad > 0
    c["found"] = len(found)
    return c


def order():
    ways = {"T, today's search": None, "A, together": lambda e, x: e["together"], "B, old line and place": lambda e, x: x["o"], "B, old line alone": lambda e, x: x["bare"], "new line and place": lambda e, x: x["n"], "C, old line in pairs": lambda e, x: {i: r[2] for i, r in x["read"].items()}}
    for name, f in ways.items():
        ranks = {}
        for d, cm, e in edits(blind):
            for n in d["notes"]:
                if n.get("by") != cm["commit"] or n["truth"] != "outdated":
                    continue
                lists = [[i for i, *_ in e["today"] or []]] if f is None else [sorted(map(int, v), key=lambda i, v=v: -v[str(i)]) for v in (f(e, x) for x in e["lines"])]
                for v in lists:
                    if n["n"] in v:
                        k = (d["repo"], n["n"])
                        ranks[k] = min(ranks.get(k, 99), v.index(n["n"]))
        print(f"{name}: first {sum(r == 0 for r in ranks.values())}, first or second {sum(r < 2 for r in ranks.values())} of 80")


def today(ds):
    c = collections.Counter()
    for d in ds:
        by = {n["n"]: n for n in d["notes"]}
        for cm in d["commits"]:
            told = set()
            for e in cm["edits"]:
                if e["moved"]:
                    continue
                c["edits"] += 1
                s = [(sum(a * b for a, b in zip(f, GATE)) + BASE, i) for i, f, kept in e["today"] or [] if not kept and i not in told]
                if s and max(s)[0] > 0 and len(told) < 5:
                    told.add(max(s)[1])
                    c["told"] += 1
                    c["told, though this edit made it outdated"] += right(d, cm, by[max(s)[1]])
            c["commits"] += 1
            c["commits told something"] += bool(told)
    return dict(c)


order()
print("\nthe second look today:", today(blind), today(plain), sep="\n")
for way in WAYS:
    everything = blind + plain
    gates = {d["repo"]: fit([x for x in everything if x is not d], way) for d in everything}
    print(f"\n{way}: asked about of 80 | named, needless, edits with one of 116 | ordinary edits, commits")
    for th in (-1, -0.75, -0.5, -0.4, -0.3, -0.2, -0.1, 0, 0.25):
        a, b = count(blind, way, gates, th), count(plain, way, gates, th)
        ok = a["found"] >= 40 and 2 * a["needless"] <= a["named"] and 10 * a["needless"] <= a["edits"] and b["bad edits"] <= 0.03 * b["edits"] and b["bad commits"] <= 0.1 * b["commits"]
        print(f"  {th:5}: {a['found']} | {a['named']}, {a['needless']}, {a['bad edits']} | {b['bad edits']} of {b['edits']}, {b['bad commits']} of {b['commits']}{'  bars 1 to 3' if ok else ''}")
if "--show" in sys.argv:
    count(blind, way, gates, 0, True)
    count(plain, way, gates, 0, True)
w, base = fit(blind + plain, "B and C")
print("\nfor all of it:", dict(zip(WAYS["B and C"], w.round(4).tolist())), "base:", round(float(base), 3))
