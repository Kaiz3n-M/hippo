#!/usr/bin/env python3
"""What hippo calls as `claude` in this study (HIPPO_LLM_COMMAND): the same call to the real `claude`, counted, logged, and answered from the
log if it was made before. $CAP2_FAIL makes it fail: `down` (as without a network), `junk`, `hang`."""
import hashlib
import json
import os
import subprocess
import sys
import time

for k in [k for k in os.environ if k.startswith("DYLD_")] + ["FAKE_CLOCK"]:
    os.environ.pop(k, None)
fail = os.environ.get("CAP2_FAIL")
if fail == "down":
    sys.exit(1)
if fail == "junk":
    print(json.dumps({"result": "I could not do that.", "usage": {}, "total_cost_usd": 0}))
    sys.exit(0)
if fail == "hang":
    time.sleep(3600)
os.environ["HOME"] = os.environ["CAP2_HOME"]
os.environ["CLAUDE_CONFIG_DIR"] = os.environ["CAP2_CLAUDE"]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from llm import add_line, path, read, slot, take  # noqa: E402

text = sys.stdin.read()
k = hashlib.sha256(json.dumps([sys.argv[1:], text, os.environ.get("CAP2_REP", "0")]).encode()).hexdigest()[:24]
name = path("shim", k + ".json")
if not os.path.exists(name):
    with slot():
        take()
        t = time.time()
        p = subprocess.run(["claude", *sys.argv[1:]], input=text, capture_output=True, text=True)
    out = {"out": p.stdout, "code": p.returncode, "s": round(time.time() - t, 1), "prompt": text}
    good = '"is_error":false' in p.stdout.replace(" ", "")
    add_line(path("shim.jsonl"), {"k": k, "s": out["s"], "ok": good, "usd": json.loads(p.stdout.strip().splitlines()[-1]).get("total_cost_usd") if good else None})
    if not good:
        sys.stdout.write(p.stdout)
        sys.exit(p.returncode or 1)
    with open(name + ".tmp", "w") as f:
        json.dump(out, f)
    os.replace(name + ".tmp", name)
d = read(name)
sys.stdout.write(d["out"])
sys.exit(d["code"])
