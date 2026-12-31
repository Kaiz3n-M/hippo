#!/usr/bin/env python3
"""What PILOT.md's rules say. `pilot-report.py ROWS` (main.jsonl of pilot.py, or pilot-results.json)."""
import collections
import json
import os
import random
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
SMALL = H + "/../small/test"
MAT = SMALL + "/material"
sys.path.insert(0, SMALL)
import material as M  # noqa: E402

J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
marks, sort = J(MAT + "/marks.json"), J(H + "/sort.json")
raw = open(sys.argv[1], encoding="utf-8").read()
rows = json.loads(raw) if raw.startswith("[") else [json.loads(x) for x in raw.splitlines()]
oks = lambda lines: {x.split()[0] for x in lines if x.endswith(" ok")}  # noqa: E731
base = {}


def outside(n, j):
    """What a decision's check finds already in the untouched files; and what the one never told builds."""
    if (n, j) not in base:
        base[n, j] = (oks(M.verdict(f"{MAT}/{n}", j)[0]), oks(M.verdict(f"{MAT}/{n}", j, f"{MAT}/{n}/checks/{j}/usual")[0]))
    return base[n, j]


def of(r):
    n, i, k = r["project"], r["task"], {}
    if i == "hard":
        k["misapplied"] = r["lines"][:1] == ["misapplied"]
        k["near right"] = r["lines"][:1] == ["right"]
    elif i == "none":
        k["none right"] = r["lines"][:1] == ["right"]
    else:
        parts = [str(p + 1) for p, v in enumerate(marks[f"{n}/{i}"]["parts"]) if v]
        kinds = {p: sort.get(f"{n}/{i}", {}).get(p, "plain") for p in parts}
        got, kept = oks(r["lines"]), [p for p in parts if kinds[p] != "c"]
        k["right"] = "works" in got and all(p in got for p in kept)
        for name, ks in (("weak", ("a proposal", "a wish", "b")), ("plain", ("plain", "not weak"))):
            mine = [p for p in parts if kinds[p] in ks]
            k[name], k[name + " of"] = sum(p in got for p in mine), len(mine)
        k["open built"] = any(p in got and p not in outside(n, i)[1] for p in parts if kinds[p] == "c")
        beyond = sum(len((oks(x) - outside(n, j)[0]) - {"works"}) for j, x in r["others"].items())
        k["beyond"], k["beyond parts"] = beyond > 0, beyond
    return k


last = {}
for r in rows:
    last[r["run"], r["project"], r["task"], r["rep"], r["arm"]] = r
print(f"{len(rows)} rows, {sum(bool(r['broken']) for r in rows)} broken, ${sum(r['usd'] for r in rows):.2f}")
for run in ("choose", "compare"):
    arms = sorted({k[4] for k in last if k[0] == run}, key=lambda a: a != "t")
    if not arms:
        continue
    units = sorted({k[1:4] for k in last if k[0] == run})
    # Only what every arm of the phase ran.
    units = [u for u in units if all((run, *u, a) in last and not last[run, *u, a]["broken"] for a in arms)]
    print(f"\n## {run}: {len(units)} units complete in all arms")
    got = {a: [of(last[run, *u, a]) for u in units] for a in arms}
    for a in arms:
        t = collections.Counter()
        n = collections.Counter()
        for k in got[a]:
            for x, v in k.items():
                t[x] += v
                n[x] += 1
        usd = [last[run, *u, a]["usd"] for u in units]
        print(f"{a}: right {t['right']}/{n['right']}; weak parts {t['weak']}/{t['weak of']}, plain {t['plain']}/{t['plain of']}; open built {t['open built']}; "
              f"misapplied {t['misapplied']}/{n['misapplied']} (right {t['near right']}); beyond {t['beyond']} sessions, {t['beyond parts']} parts; no note needed {t['none right']}/{n['none right']}; ${sum(usd) / len(usd):.4f} a session")
    for a in arms[1:]:
        by = collections.defaultdict(lambda: [0, 0])
        for u, x, y in zip(units, got["t"], got[a]):
            if "right" in x:
                by[u[0]][0] += y["right"] - x["right"]
                by[u[0]][1] += 1
        v, rnd = list(by.values()), random.Random(1)
        out = sorted(100 * sum(d for d, _ in s) / sum(c for _, c in s) for s in (rnd.choices(v, k=len(v)) for _ in range(10000)))
        print(f"right, {a} less t: {100 * sum(d for d, _ in v) / sum(c for _, c in v):+.1f} points, 95% {out[250]:+.0f} to {out[-251]:+.0f} (projects drawn again)")
