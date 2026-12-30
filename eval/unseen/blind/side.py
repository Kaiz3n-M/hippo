"""Beside the result, written after the run: the same report with the five marks left out that the marker called debatable, and examples.

    side.py MATERIAL WORK      settings as for run.py"""
import random
import sys

sys.argv.insert(1, "report")
sys.dont_write_bytecode = True
import run as R  # noqa: E402

DROP = {"touchline/c2a": [2], "touchline/c6a": [3], "kerbside/c1a": [1, 2], "kerbside/c2a": [1]}
whole, text = R.marks(), {i: " ".join(t.split()) for i, t, _ in R.mems(f"{R.W}/small.db")}
rows = R.load(R.W, "run.json")
said = {(n, x["id"]): x for n in R.NAMES for x in rows if x["store"] == "small" and x["is"] == "task" and x["id"].startswith(n + "/")}
asks = {i: t[0] for i, kind, t in R.cases() if kind == "task"}
yes, no = [], []
for (_, i), x in said.items():
    for n in R.ids(x["told"][0]):
        (yes if n in whole[i]["notes"] else no).append((i, n))
for name, v in (("belonged", yes), ("did not belong", no)):
    print(f"\n### {len(v)} told notes at tasks, small store, {name}; five drawn by a fixed seed\n")
    for i, n in random.Random(7).sample(v, min(5, len(v))):
        print(f"- {i}. Asked: \"{' '.join(asks[i].split())[:260]}\"\n  Told: #{n} {text[n]}")
print("\n### The bars with five marks left out\n")
less = {i: {"parts": [[] if k + 1 in DROP.get(i, ()) else p for k, p in enumerate(x["parts"])], "notes": x["notes"]} for i, x in whole.items()}
R.marks = lambda: less
R.report()
