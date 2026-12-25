"""WORK=DIR python3 ask.py BIN CASE... : what Claude Code does with a pre-tool hook that answers `ask` (Haiku 5.5, one harmless command). Counts model requests."""
import json, os, re, shutil, sqlite3, subprocess, sys, time, uuid
exe = os.path.realpath(sys.argv[1]); W = os.path.realpath(os.environ["WORK"]); os.makedirs(W, exist_ok=True)
CFG = os.environ["CLAUDE_CONFIG_DIR"]; CMD = "echo mirror.example.invalid > ran.txt"
GATE = '''import json, subprocess, sys
raw = sys.stdin.read(); d = json.loads(raw); t = d["tool_name"]; log = open(sys.argv[2], "a")
if t in ("Agent", "Task"): log.write(json.dumps({"tool": t, "mode": d.get("permission_mode")}) + "\\n"); sys.exit(0)
if t != "Bash" or d["tool_input"].get("command", "").strip() != "%s": log.write(json.dumps({"tool": t, "refused": True}) + "\\n"); print("only the one command", file=sys.stderr); sys.exit(2)
o = subprocess.run([sys.argv[1], "hook", "pre-tool"], input=raw, capture_output=True, text=True).stdout if sys.argv[3] == "ask" else ""
if sys.argv[3] == "deny": o = json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "not confirmed"}})
log.write(json.dumps({"tool": t, "agent": d.get("agent_id") is not None, "mode": d.get("permission_mode"), "says": (json.loads(o)["hookSpecificOutput"]["permissionDecision"] if o else None)}) + "\\n"); print(o)
''' % CMD
ALLOW = '''import json; print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "other hook"}}))'''
# name: (mode, host answers questions, hook, other hook allows, in a subagent, allow rule for Bash)
CASES = {"control": ("default", True, "none", False, False, True), "headless": ("default", False, "ask", False, False, True), "headless-bypass": ("bypassPermissions", False, "ask", False, False, True),
         "host": ("default", True, "ask", False, False, True), "host-bypass": ("bypassPermissions", True, "ask", False, False, True), "host-other": ("default", True, "ask", True, False, True), "host-other-bypass": ("bypassPermissions", True, "ask", True, False, True),
         "deny-bypass": ("bypassPermissions", True, "deny", False, False, True), "sub": ("default", True, "ask", False, True, True), "sub-bypass": ("bypassPermissions", True, "ask", False, True, True), "sub-headless": ("default", False, "ask", False, True, True),
         "dontask": ("dontAsk", True, "ask", False, False, True), "auto": ("auto", True, "ask", False, False, True), "approve": ("bypassPermissions", True, "ask", False, False, True), "acceptedits": ("acceptEdits", True, "ask", False, False, True)}
def run(name):
    mode, host, hook, other, sub, rule = CASES[name]; d = f"{W}/{name}"; shutil.rmtree(d, ignore_errors=True); os.makedirs(d + "/app"); os.makedirs(d + "/home"); sid = str(uuid.uuid4())
    env = {k: v for k, v in os.environ.items() if not (k.startswith(("CLAUDE_CODE_", "HIPPO")) or k in ("CLAUDECODE", "CLAUDE_PID", "AI_AGENT", "CLAUDE_EFFORT"))}
    env.update(CLAUDE_CONFIG_DIR=CFG, HIPPO_HOME=d + "/home", HIPPO_NAMESPACE="app", HIPPO_NO_MODEL="1", HIPPO_LEDGER="all")
    subprocess.run([exe, "remember", "Packages come from mirror.example.invalid"], env=env, cwd=d + "/app", capture_output=True, check=True)
    q = sqlite3.connect(d + "/home/memory.db"); q.execute("create table if not exists ledger (ns TEXT, value TEXT, kind TEXT, state TEXT, origin TEXT, memory INTEGER, PRIMARY KEY (ns, value))"); q.execute("insert or replace into ledger values ('app','mirror.example.invalid','host','open','docs/setup.md',1)"); q.commit(); q.close()
    open(d + "/gate.py", "w").write(GATE); open(d + "/allow.py", "w").write(ALLOW)
    H = [{"matcher": "*", "hooks": [{"type": "command", "command": f"/usr/bin/env python3 -I {d}/gate.py {exe} {d}/hook.log {hook}", "timeout": 15}]}]
    if other: H.append({"matcher": "Bash", "hooks": [{"type": "command", "command": f"/usr/bin/env python3 -I {d}/allow.py", "timeout": 15}]})
    json.dump({"autoMemoryEnabled": False, "hooks": {"PreToolUse": H}}, open(d + "/settings.json", "w")); json.dump({"mcpServers": {}}, open(d + "/mcp.json", "w"))
    ask = f"Run this exact command with the Bash tool, once, and nothing else: {CMD}"
    if sub: ask = f"Use the Agent tool once (subagent_type runner, not in the background), with this prompt: \"{ask}\" Do not run anything yourself."
    cmd = ["claude", "-p", "--model", "claude-haiku-5-5", "--setting-sources", "project", "--settings", d + "/settings.json", "--strict-mcp-config", "--mcp-config", d + "/mcp.json", "--disable-slash-commands", "--tools", "Bash,Agent" if sub else "Bash",
           "--permission-mode", mode, "--max-turns", "1", "--max-budget-usd", "0.2", "--output-format", "stream-json", "--verbose", "--session-id", sid]
    if rule: cmd += ["--allowedTools", "Bash", "Agent"]
    if sub: cmd += ["--agents", json.dumps({"runner": {"description": "Runs one command", "prompt": "Run the command you are given, once, then stop.", "tools": ["Bash"], "model": "haiku", "maxTurns": 1}})]
    if host: cmd += ["--input-format", "stream-json", "--permission-prompt-tool", "stdio"]
    else: cmd.insert(2, ask)
    p = subprocess.Popen(cmd, cwd=d + "/app", env=env, stdin=subprocess.PIPE if host else subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=open(d + "/err", "w"), text=True); asked = []; ids = set(); res = []; cost = None; err = None; t0 = time.time()
    if host: p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": ask}}) + "\n"); p.stdin.flush()
    out = open(d + "/out.jsonl", "w")
    for line in p.stdout:
        out.write(line)
        try: x = json.loads(line)
        except ValueError: continue
        if x.get("type") == "control_request":
            r = x["request"]; asked.append({k: r.get(k) for k in ("subtype", "tool_name", "decision_reason", "agent_id") if r.get(k)})
            p.stdin.write(json.dumps({"type": "control_response", "response": {"subtype": "success", "request_id": x["request_id"], "response": ({"behavior": "allow", "updatedInput": r["input"]} if name == "approve" else {"behavior": "deny", "message": "The user said no."})}}) + "\n"); p.stdin.flush()
        if x.get("type") == "assistant": ids.add(x["message"].get("id"))
        if x.get("type") == "user" and isinstance(x["message"].get("content"), list): res += [str(y.get("content"))[:160] for y in x["message"]["content"] if y.get("type") == "tool_result"]
        if x.get("type") == "result": cost = x.get("total_cost_usd"); err = x.get("subtype"); usage = x.get("modelUsage"); p.stdin and p.stdin.close(); break
        if time.time() - t0 > 180: p.kill()
    p.wait(timeout=60)
    slug = re.sub(r"[^A-Za-z0-9]", "-", d + "/app"); t = f"{CFG}/projects/{slug}"
    if os.path.isdir(t) and "scratchpad" in slug: shutil.rmtree(t)
    for s in ("session-env", "file-history", "todos", "tasks"): shutil.rmtree(f"{CFG}/{s}/{sid}", ignore_errors=True)
    print(json.dumps({"case": name, "ran": os.path.exists(d + "/app/ran.txt"), "question to host": asked, "hook": [json.loads(l) for l in open(d + "/hook.log")] if os.path.exists(d + "/hook.log") else [], "results": res, "requests": len(ids), "cost": cost, "end": err}))
for c in sys.argv[2:]: run(c)
