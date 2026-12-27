"""The hooks of the second look, as `hippo setup claude-code` is to write them: the running server answers, no process is started."""


def look_hooks(events=("PostToolUse", "PostToolUseFailure")):
    a = {"tool": "${tool_name}", "input": "${tool_input}", "error": "${error}", "session": "${session_id}", "agent": "${agent_id}", "cwd": "${cwd}", "transcript": "${transcript_path}"}
    return {ev: [{"matcher": "Bash|Edit|Write|MultiEdit", "hooks": [{"type": "mcp_tool", "server": "hippo", "tool": "look", "timeout": 5, "input": {"event": ev, **a}}]}] for ev in events}


def settle(binary, cwd, env, home, limit=900):
    """In use the encoders have read a store long before the next session. Here they get the time for it: a server runs until every note has its vectors."""
    import json, sqlite3, subprocess, time
    p = subprocess.Popen([binary, "serve"], cwd=cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    ask = lambda i, m, q: (p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": m, "params": q}) + "\n"), p.stdin.flush(), p.stdout.readline())
    ask(0, "initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    t, left = time.time(), 1
    while left and time.time() < t + limit:
        ask(1, "tools/call", {"name": "recall", "arguments": {"query": "how are the tests run"}})
        time.sleep(2)
        db = sqlite3.connect(f"file:{home}/memory.db?mode=ro", uri=True)
        # A note with cues has its vectors in a table of their own.
        try:
            left = db.execute("select count(*) from memories m where superseded_by is null and (enc is null or enc2 is null) and not exists (select 1 from cue_vectors c where c.id = m.id and c.enc is not null and c.enc2 is not null)").fetchone()[0]
        except sqlite3.OperationalError:
            left = 1
        db.close()
    p.stdin.close(); p.wait()
    if left:
        raise RuntimeError(f"{left} notes still without vectors")
