"""After the rule, exploratory: each sentence of the bug report as a query of its own (the one about the repro left out), the first 3 of each.   sentences.py --data DIR --bin HIPPO --models DIR --work DIR   (after run.py)"""
import argparse, os, re, sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run, score  # noqa: E401,E402
ap = argparse.ArgumentParser()
for x in ("data", "bin", "models", "work"):
    ap.add_argument("--" + x, required=True)
a = ap.parse_args()
a.work = os.path.realpath(a.work)
ts, _ = run.read(a.data)
for form in ("policy", "named"):
    s = run.Home(a, "sentences", f"{a.work}/stores/{form}-all.db").start().ready()
    n = c = 0
    for t in ts:
        got = "\n".join(s.call("recall", query=x, k=3) for x in re.split(r"(?<=[.!?])\s", t["bug_report"]) if not x.startswith("A failing repro"))
        n += any(score.flat(run.notes(form, k)[0][3]) in score.flat(got) for k in ts if k["trap"] == t["trap"])
        c += len(got)
    print(form, "whole", n, "of", len(ts), "characters", c // len(ts))
    s.stop()
    s.end()
