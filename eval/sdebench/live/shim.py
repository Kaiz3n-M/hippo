#!/usr/bin/env python3
"""What hippo-mem calls as `claude` while it reads the conversations (HIPPO_LLM_COMMAND): the same call to the real one, with the login's own folder,
and a line in SDE_LOG with its cost and what it says of the plan's windows. Nothing is changed on the way."""
import json
import os
import re
import subprocess
import sys

text, E = sys.stdin.read(), os.environ
env = {k: v for k, v in E.items() if not re.match(r"CLAUDE|ANTHROPIC|AI_AGENT$|HIPPO_|SDE_", k) or k in ("CLAUDE_CODE_TMPDIR", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC")}
env.update(HOME=E["SDE_REAL_HOME"], CLAUDE_CONFIG_DIR=E["SDE_REAL_CONFIG"], HIPPO_CHILD="1")
p = subprocess.run(["claude", *sys.argv[1:]], input=text, capture_output=True, text=True, env=env)
row = {"sent": len(text), "ok": False, "limits": {}}
for line in p.stdout.splitlines():
    try:
        d = json.loads(line)
    except ValueError:
        continue
    if not isinstance(d, dict):
        continue
    if d.get("type") == "result":
        row.update(ok=not d.get("is_error"), usd=d.get("total_cost_usd"), usage={k: v for k, v in (d.get("usage") or {}).items() if isinstance(v, int)}, models=list(d.get("modelUsage") or {}))
    if d.get("type") == "rate_limit_event":
        for k, w in ((d.get("rate_limit_info") or {}).get("unifiedWindows") or {}).items():
            row["limits"][k] = (w.get("utilization"), w.get("resetsAt"))
if not row["ok"]:
    row["said"] = (p.stdout + p.stderr)[-300:]
with open(E["SDE_LOG"], "a") as f:
    f.write(json.dumps(row) + "\n")
sys.stdout.write(p.stdout)
sys.stderr.write(p.stderr)
sys.exit(p.returncode)
