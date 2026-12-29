#!/usr/bin/env python3
"""What hippo calls as `claude` here (HIPPO_LLM_COMMAND): the same call to the real `claude` with the login's own config folder, counted against
the cap, logged with its usage, and answered from the log if it was made before. PAST_FAKE: no model, a made-up reply."""
import fcntl
import hashlib
import json
import os
import re
import subprocess
import sys
import time

work, tag = os.environ["PAST_WORK"], os.environ["PAST_TAG"]
text = sys.stdin.read()
if os.environ.get("PAST_FAKE"):
    m = re.search(r'<entry n="(\d+)" who="developer">(.*?)</entry>', text, re.S)
    facts = [{"n": int(m[1]), "quote": m[2], "text": m[2], "about": "project", "kind": "fact", "file": None, "replaces": None, "was": None}] if m else []
    print(json.dumps({"type": "result", "is_error": False, "result": json.dumps({"facts": facts, "drop": []}), "usage": {}, "total_cost_usd": 0}))
    sys.exit(0)
key = hashlib.sha256(json.dumps([tag, sys.argv[1:], text]).encode()).hexdigest()[:24]
name = f"{work}/shim/{key}.json"
if not os.path.exists(name):
    env = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE|ANTHROPIC|AI_AGENT$|HIPPO_|DYLD_|FAKE_CLOCK", k) or k in ("CLAUDE_CODE_TMPDIR", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC")}
    env.update(HOME=os.environ["PAST_HOME"], CLAUDE_CONFIG_DIR=os.environ["PAST_CLAUDE"], HIPPO_CHILD="1")
    with open(f"{work}/count", "a+") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        n = int(f.read() or 0)
        if n >= int(os.environ["PAST_MAX"]):
            sys.exit("call limit reached")
        f.seek(0)
        f.truncate()
        f.write(str(n + 1))
    t = time.time()
    p = subprocess.run(["claude", *sys.argv[1:]], input=text, capture_output=True, text=True, env=env)
    d = {}
    for line in p.stdout.splitlines():
        try:
            o = json.loads(line)
        except ValueError:
            continue
        if o.get("type") == "result":
            d = o
    u = d.get("usage") or {}
    good = bool(d) and not d.get("is_error")
    row = {"k": key, "tag": tag, "ok": good, "s": round(time.time() - t, 1), "usd": d.get("total_cost_usd"), "out": u.get("output_tokens"),
           "in": sum(u.get(x) or 0 for x in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")), "sent_chars": len(text), "reply": d.get("result"), "err": None if good else (p.stdout + p.stderr)[-400:]}
    with open(f"{work}/shim.jsonl", "a") as f:
        f.write(json.dumps(row) + "\n")
    if not good:
        sys.stdout.write(p.stdout)
        sys.exit(p.returncode or 1)
    with open(name, "w") as f:
        json.dump({"out": p.stdout, "prompt": text}, f)
with open(name) as f:
    sys.stdout.write(json.load(f)["out"])
