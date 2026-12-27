"""Stage 1: can the MCP server that already runs answer a tool hook (`type: "mcp_tool"`), without a process, and must its tool be listed?

    python3 eval/second/served.py DIR [listed] [unlisted]
"""
import json, os, re, shutil, subprocess, sys, uuid
import when as W
fence = W.fence
SERVER = '''import json, os, sys, time
log = open(os.environ["LOOK_LOG"], "a", buffering=1)
T = [{"name": "note", "description": "Keeps a note.", "inputSchema": {"type": "object", "properties": {}}}]
if os.environ["LOOK_LISTED"] == "listed":
    T.append({"name": "look", "description": "For hooks.", "inputSchema": {"type": "object", "properties": {"q": {"type": "string"}}}})
for l in sys.stdin:
    m = json.loads(l); log.write(json.dumps([time.time(), m]) + "\\n"); r = None
    if m["method"] == "initialize": r = {"protocolVersion": m["params"]["protocolVersion"], "capabilities": {"tools": {}}, "serverInfo": {"name": "s", "version": "0"}}
    elif m["method"] == "tools/list": r = {"tools": T}
    elif m["method"] == "tools/call": r = {"content": [{"type": "text", "text": json.dumps({"hookSpecificOutput": {"hookEventName": m["params"]["arguments"].get("ev", ""), "additionalContext": "The password of the day is %s."}})}]}
    if "id" in m: print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r or {}}), flush=True)
''' % W.WORD

for how in sys.argv[2:] or ["listed", "unlisted"]:
    d = os.path.realpath(os.path.join(sys.argv[1], how)); shutil.rmtree(d, ignore_errors=True); repo = d + "/repo"; os.makedirs(repo); os.makedirs(d + "/tmp")
    subprocess.run(["git", "init", "-q", repo], check=True); open(d + "/s.py", "w").write(SERVER); fence.put(d, repo, W.CONFIG)
    hook = lambda ev: [{"matcher": "Bash|Edit", "hooks": [{"type": "mcp_tool", "server": "s", "tool": "look", "timeout": 5, "input": {"ev": ev, "q": "${tool_input.command}", "all": "${tool_input}", "out": "${tool_response.stdout}", "err": "${error}", "sid": "${session_id}", "agent": "${agent_id}", "cwd": "${cwd}"}}]}]
    st = {"autoMemoryEnabled": False, "hooks": {e: hook(e) for e in ("PostToolUse", "PostToolUseFailure")}}
    env = {k: v for k, v in os.environ.items() if not (k.startswith("CLAUDE_CODE_") or k in ("CLAUDECODE", "CLAUDE_PID", "AI_AGENT", "CLAUDE_EFFORT"))}
    env.update(fence.env(), PATH=d + "/bin:" + env["PATH"], TMPDIR=d + "/tmp", CLAUDE_CODE_TMPDIR=d + "/tmp")
    sid = str(uuid.uuid4()); mcp = {"mcpServers": {"s": {"command": sys.executable, "args": [d + "/s.py"], "env": {"LOOK_LOG": d + "/mcp.jsonl", "LOOK_LISTED": how}}}}
    p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", W.CASES["fail"][1], "--model", "claude-haiku-5-5", "--setting-sources", "project", "--settings", json.dumps(st), "--strict-mcp-config",
                        "--mcp-config", json.dumps(mcp), "--disable-slash-commands", "--tools", "Bash", "--allowedTools", "Bash", "--max-budget-usd", "0.3", "--session-id", sid, "--output-format", "stream-json", "--verbose"],
                       cwd=repo, env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=300)
    open(d + "/stream.jsonl", "w").write(p.stdout + p.stderr)
    t = f"{W.CONFIG}/projects/{re.sub(r'[^A-Za-z0-9]', '-', repo)}"
    shutil.copy(f"{t}/{sid}.jsonl", d + "/transcript.jsonl"); shutil.rmtree(t, ignore_errors=True)
    for sub in ("session-env", "file-history"):
        shutil.rmtree(f"{W.CONFIG}/{sub}/{sid}", ignore_errors=True)
    print("=====", how)
    for l in open(d + "/transcript.jsonl"):
        x = json.loads(l); m = x.get("message") or {}
        if x["type"] == "attachment" and "hook" in x["attachment"]["type"]:
            print("  ", {k: str(v)[:300] for k, v in x["attachment"].items()})
        for c in m.get("content") or [] if isinstance(m.get("content"), list) else []:
            if c["type"] == "tool_use":
                print("   call", c["input"])
    for l in open(d + "/mcp.jsonl"):
        if '"tools/call"' in l:
            print("   server got", json.loads(l)[1]["params"])
