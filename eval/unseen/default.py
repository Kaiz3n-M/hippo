"""How many of a bug's own notes stand before the agent by default, with the related notes and without: the 27 bugs of sde-bench, session start and bug report, no agent.   default.py KEEP WORK      Settings as in blind/run.py.

Development: the bugs are used up. "Needed" are the points that a session of the finished runs had missed and that a note holds (needs.py).
With names behind WORK: only those bugs."""
import json
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE + "/blind", HERE]
K, W = sys.argv[1] + "/sdebench/", os.path.realpath(sys.argv[2])
only = sys.argv[3:]
sys.argv[1:] = ["run", HERE + "/blind/example", W]
import run as R  # noqa: E402
from needs import NEEDS  # noqa: E402

R.NS = "boltons"
flat = lambda t: " ".join(t.split())  # noqa: E731
SAID = {s.split("\n")[0]: {int(i): flat(x) for i, x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s)} for s in re.split(r"(?m)^## ", open(K + "live/stored.md", encoding="utf-8").read())[1:]}
ASK = "Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
exe, n, sums = os.environ["BLIND_BIN"], 0, [0] * 7
for t in map(json.loads, open(K + "data/tasks.jsonl", encoding="utf-8")):
    b = t["task_id"].removeprefix("boltons-")
    if t["source"] != "conversation" or only and b not in only:
        continue
    h = R.home("sde", f"{K}stores/{t['task_id']}.plain.db")
    s = R.Server(h).ready()
    at = {flat(x): i for i, x in sqlite3.connect(h + "/hippo/memory.db").execute("SELECT id, text FROM memories")}
    own = {i: at[x] for i, x in SAID[t["task_id"]].items()}
    q = ASK.format(t["bug_report"])
    shown = {i for x in (R.hook(exe, h, "session-start", "s"), R.hook(exe, h, "prompt", "s", q)) for i in R.ids(x)}
    told = s.asked("s", q)
    s.close()
    more = set(R.ids(told))
    asks = [(x, {own[i] for i in p}) for x, p in NEEDS.get(b, []) if p]
    need = [p for _, p in asks]
    r = [len(own), len(shown & set(own.values())), len((shown | more) & set(own.values())), len(need), sum(bool(p & shown) for p in need), sum(bool(p & (shown | more)) for p in need), len(told)]
    sums, n = [x + y for x, y in zip(sums, r)], n + 1
    print(f"{b:20} own {r[0]:2}: {r[1]:2} -> {r[2]:2}   needed {r[3]}: {r[4]} -> {r[5]}   {r[6]} characters" + "".join(f"\n    never shown: {x}" for x, p in asks if not p & (shown | more)) + "".join(f"\n    now shown: {x}" for x, p in asks if p & more and not p & shown), flush=True)
print(f"{n} bugs, a mean of {sums[0] / n:.2f} own notes: {sums[1] / n:.2f} without, {sums[2] / n:.2f} with; needed points {sums[3]}: {sums[4]} -> {sums[5]}; {sums[6] / n:.0f} characters more")
