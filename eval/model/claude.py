#!/usr/bin/env python3
"""Stands in for the `claude` command that hippo's model mode runs (HIPPO_LLM_COMMAND), so that a test's calls go through eval/closest/run.py:
isolated, kept on disk, under a spending cap. Reads PMODEL_WORK (the folder of calls.jsonl), PMODEL_USD (the cap), PMODEL_HOME and PMODEL_CONFIG
(where `claude` finds the plan's login) from the file named beside it, since hippo's server runs with a home of its own.
PMODEL_FAIL in that file makes every call fail ("error", "garbage") or hang ("slow"); "dump" keeps the prompts and asks nothing."""
import json
import os
import pathlib
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from run import Claude  # noqa: E402

started = time.time()
env = json.load(open(os.environ.get("PMODEL_ENV") or pathlib.Path(sys.argv[0]).with_suffix(".json"), encoding="utf-8"))
fail = env.get("PMODEL_FAIL")
if fail == "error":
    sys.exit(1)
if fail == "slow":
    time.sleep(120)
if fail == "garbage":
    print(json.dumps({"result": "I would rather not say.", "is_error": False}))
    sys.exit()
if fail == "dump":  # what the model would read, without asking it
    with open(env["PMODEL_WORK"] + "/prompts.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps(sys.stdin.read()) + "\n")
    print(json.dumps({"result": "none", "is_error": False}))
    sys.exit()
os.environ.update(HOME=env["PMODEL_HOME"], CLAUDE_CONFIG_DIR=env["PMODEL_CONFIG"], PATH=env["PATH"], USER=env["USER"])
arg = lambda name: sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None  # noqa: E731
c = Claude(env["PMODEL_WORK"], float(env["PMODEL_USD"]))
seen = set(c.cache)
text = c(arg("--model"), arg("--system-prompt"), sys.stdin.read(), 0, env.get("PMODEL_EFFORT") or arg("--effort"))
new = [r for k, r in c.cache.items() if r["text"] == text and k not in seen]
r = new[0] if new else next(r for r in c.cache.values() if r["text"] == text)
if env.get("PMODEL_REPLAY") and not new:  # a kept answer takes the time it took
    time.sleep(max(0, r.get("secs", 0) - (time.time() - started)))
print(json.dumps({"result": text, "is_error": False, "usage": r.get("usage", {}), "total_cost_usd": r["usd"]}))
