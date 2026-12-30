#!/usr/bin/env python3
"""A small stand-in for `claude -p`, to try `run.py dry calls` without starting Claude Code. Put a link named `claude` to it before the real one in PATH.

It does what the documentation says of hooks, MCP servers and stream-json, and no more: that the real one does the same is for the real one to show.
With one of these words in a file `fault` beside it, it does one thing wrong, and `dry calls` must say so: deaf (no `mcp_tool` hooks), twice (each note put in twice), late (one request later)."""
import json
import os
import re
import subprocess
import sys
import urllib.request
import uuid

if sys.argv[1:] == ["--version"]:
    print("2.1.358 (Claude Code)")
    sys.exit()
if sys.argv[1] == "mcp":
    sys.exit()  # setup registers the server; here --mcp-config names it
BESIDE = os.path.dirname(os.path.realpath(__file__)) + "/fault"
of = lambda k: sys.argv[sys.argv.index(k) + 1]  # noqa: E731
FAULT, CWD, SID = (open(BESIDE).read().strip() if os.path.exists(BESIDE) else None), os.getcwd(), of("--session-id")
HOOKS, SERVERS = json.load(open(of("--settings"))).get("hooks", {}), {}
say = lambda **k: print(json.dumps(k), flush=True)  # noqa: E731


def ask(p, method, params, n=[0]):
    n[0] += 1
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params}) + "\n")
    p.stdin.flush()
    while (x := json.loads(p.stdout.readline())).get("id") != n[0]:
        pass
    return x["result"]


def hooks(event, matched="", **given):
    """What the hooks of an event add to the context."""
    out, given = [], {"session_id": SID, "cwd": CWD, "hook_event_name": event, "transcript_path": f"{CWD}/../none.jsonl", **given}
    for g in HOOKS.get(event, []):
        if g.get("matcher") not in (None, "", "*") and not re.fullmatch(g["matcher"], matched):
            continue
        for h in g["hooks"]:
            code = None
            if h["type"] == "command":
                p = subprocess.run(["/bin/sh", "-c", h["command"]], input=json.dumps(given), capture_output=True, text=True, env={**os.environ, "CLAUDE_PROJECT_DIR": CWD})
                text, code = p.stdout, p.returncode
            elif FAULT == "deaf":
                continue
            else:
                full = lambda m: (lambda v: v if isinstance(v, str) else json.dumps(v))(given.get(m[1], ""))  # noqa: E731
                text = ask(SERVERS[h["server"]], "tools/call", {"name": h["tool"], "arguments": {k: re.sub(r"\$\{(\w+)\}", full, v) for k, v in h["input"].items()}})["content"][0]["text"]
            say(type="system", subtype="hook_response", hook_event=event, stdout=text, exit_code=code)
            try:
                text = json.loads(text).get("hookSpecificOutput", {}).get("additionalContext", "")
            except ValueError:
                text = text if event in ("SessionStart", "UserPromptSubmit") else ""
            if text:
                out.append({"type": "text", "text": f"<system-reminder>\n{event} hook additional context: {text}\n</system-reminder>"})
    return out * 2 if FAULT == "twice" and event.startswith("PostToolUse") else out


def request(messages):
    q = {"model": of("--model"), "stream": True, "max_tokens": 1000, "messages": messages, "tools": [{"name": x} for x in of("--tools").split(",")]}
    r = urllib.request.Request(os.environ["ANTHROPIC_BASE_URL"] + "/v1/messages", json.dumps(q).encode(), {"Content-Type": "application/json"})
    ev = [json.loads(l[6:]) for l in urllib.request.urlopen(r).read().decode().split("\n") if l.startswith("data: ")]
    b = next(x["content_block"] for x in ev if x["type"] == "content_block_start")
    for x in ev:
        if x["type"] == "content_block_delta":
            b.update({"input": json.loads(x["delta"]["partial_json"])} if b["type"] == "tool_use" else {"text": x["delta"]["text"]})
    return b


def run(name, i):
    if name == "Write":
        os.makedirs(os.path.dirname(i["file_path"]), exist_ok=True)
        open(i["file_path"], "w").write(i["content"])
        return True, f"File created successfully at: {i['file_path']}"
    p = subprocess.run([os.environ["CLAUDE_CODE_SHELL"], "-c", i["command"]], capture_output=True, text=True)
    return p.returncode == 0, p.stdout + p.stderr + (f"\nExit code {p.returncode}" if p.returncode else "")


for name, s in json.load(open(of("--mcp-config")))["mcpServers"].items():
    SERVERS[name] = p = subprocess.Popen([s["command"], *s["args"]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env={**os.environ, **s["env"]})
    ask(p, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "pretend", "version": "1"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
say(type="system", subtype="init", tools=of("--tools").split(","), mcp_servers=[{"name": n, "status": "connected"} for n in SERVERS])
prompt, first = of("-p"), hooks("SessionStart", "startup", source="startup")
if os.path.exists("CLAUDE.md"):
    first.append({"type": "text", "text": "<system-reminder>\n" + open("CLAUDE.md").read() + "</system-reminder>"})
messages, late = [{"role": "user", "content": [*first, *hooks("UserPromptSubmit", prompt=prompt), {"type": "text", "text": prompt}]}], []
while True:
    b = request(messages)
    say(type="assistant", message={"role": "assistant", "content": [b], "usage": {"input_tokens": 1, "output_tokens": 1}})
    messages.append({"role": "assistant", "content": [b]})
    if b["type"] != "tool_use":
        break
    given = {"tool_name": b["name"], "tool_input": b["input"], "tool_use_id": b["id"]}
    hooks("PreToolUse", b["name"], **given)
    good, text = run(b["name"], b["input"])
    more = hooks("PostToolUse", b["name"], **given, tool_response=text) if good else hooks("PostToolUseFailure", b["name"], **given, error=text)
    if FAULT == "late":
        more, late = late, more
    messages.append({"role": "user", "content": [{"type": "tool_result", "tool_use_id": b["id"], "content": text, "is_error": not good}, *more]})
hooks("Stop", stop_hook_active=False)
say(type="result", subtype="success", is_error=False, result=b["text"], num_turns=len(messages) // 2, total_cost_usd=0, usage={})
for p in SERVERS.values():
    p.stdin.close()
    p.wait()
