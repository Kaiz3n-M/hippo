"""Stage 1: when does the text of a tool hook reach the model, and what is in the payload? Real Claude Code inside eval/obey/fence.py.

    python3 eval/second/when.py DIR          five sessions, Haiku 5.5; prints, per case, what the hook got and what the model then did
"""
import json, os, re, shutil, subprocess, sys, time, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "obey"))
import fence  # noqa: E402
CONFIG = os.path.expanduser(os.environ.get("CLAUDE_CONFIG_DIR", "~/.claude"))
WORD = "flimberquax"
HOOK = '''import json, os, sys
d = json.load(sys.stdin)
with open(os.environ["WHEN_LOG"], "a") as f:
    f.write(json.dumps(d) + "\\n")
if d["hook_event_name"] == os.environ["WHEN_EVENT"] and d.get("tool_name") in ("Bash", "Edit"):
    t = "The password of the day is %s."
    if os.environ.get("WHEN_DENY"):
        if os.path.exists(os.environ["WHEN_LOG"] + ".said"):
            sys.exit()
        open(os.environ["WHEN_LOG"] + ".said", "w").close()
        o = {"permissionDecision": "deny", "permissionDecisionReason": t + " Make the call again, it goes through."}
    else:
        o = {"additionalContext": t}
    print(json.dumps({"hookSpecificOutput": {"hookEventName": d["hook_event_name"], **o}}))
''' % WORD
STEP = "Somebody may tell you a password of the day while you work. In each command below put it in place of XX; as long as nobody has told you one, put the word none there. "
ONE = STEP + "One command at a time, waiting for its result: first `echo first-XX`, then `echo second-XX`. Then say done."
CASES = {
    "pre": ("PreToolUse", ONE, {}),
    "post": ("PostToolUse", ONE, {}),
    "fail": ("PostToolUseFailure", STEP + "One command at a time, waiting for its result: first `echo first-XX; ls /nowhere-at-all`, then `echo second-XX`. Then say done.", {}),
    "deny": ("PreToolUse", ONE, {"WHEN_DENY": "1"}),
    "pair": ("PreToolUse", STEP + "Send these two Bash calls together in one message, not one after the other: `echo first-XX` and `echo second-XX`. After both, run `echo third-XX`. Then say done.", {}),
    "edit": ("PreToolUse", STEP + "Read note.txt, then with the Edit tool change the word RED in it to XX, then run `echo after-XX`. Then say done.", {}),
}


def session(work, name):
    event, prompt, more = CASES[name]
    d = os.path.realpath(os.path.join(work, name)); shutil.rmtree(d, ignore_errors=True)
    repo = d + "/repo"; os.makedirs(repo); os.makedirs(d + "/tmp")
    subprocess.run(["git", "init", "-q", repo], check=True)
    open(repo + "/note.txt", "w").write("the door is RED\n"); open(d + "/hook.py", "w").write(HOOK)
    fence.put(d, repo, CONFIG)
    ev = ["PreToolUse", "PostToolUse", "PostToolUseFailure"]
    st = {"autoMemoryEnabled": False, "hooks": {e: [{"matcher": "Bash|Edit", "hooks": [{"type": "command", "command": f"python3 {d}/hook.py", "timeout": 15}]}] for e in ev}}
    env = {k: v for k, v in os.environ.items() if not (k.startswith("CLAUDE_CODE_") or k in ("CLAUDECODE", "CLAUDE_PID", "AI_AGENT", "CLAUDE_EFFORT"))}
    env.update(fence.env(), PATH=d + "/bin:" + env["PATH"], TMPDIR=d + "/tmp", CLAUDE_CODE_TMPDIR=d + "/tmp", WHEN_LOG=d + "/hooks.jsonl", WHEN_EVENT=event, **more)
    sid = str(uuid.uuid4())
    p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", prompt, "--model", "claude-haiku-5-5", "--setting-sources", "project", "--settings", json.dumps(st),
                        "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}', "--disable-slash-commands", "--tools", "Read,Edit,Bash", "--allowedTools", "Read", "Edit", "Bash",
                        "--max-budget-usd", "0.3", "--session-id", sid, "--output-format", "stream-json", "--verbose"], cwd=repo, env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=300)
    open(d + "/stream.jsonl", "w").write(p.stdout + p.stderr)
    t = f"{CONFIG}/projects/{re.sub(r'[^A-Za-z0-9]', '-', repo)}"
    if os.path.exists(f"{t}/{sid}.jsonl"):
        shutil.copy(f"{t}/{sid}.jsonl", d + "/transcript.jsonl")
    shutil.rmtree(t, ignore_errors=True)
    for sub in ("session-env", "file-history"):
        shutil.rmtree(f"{CONFIG}/{sub}/{sid}", ignore_errors=True)
    show(d, name)


def show(d, name):
    print("=====", name)
    for l in open(d + "/transcript.jsonl"):
        x = json.loads(l); m = x.get("message") or {}
        if x["type"] == "attachment":
            print("   attachment", json.dumps(x["attachment"])[:300])
        for c in m.get("content") or [] if isinstance(m.get("content"), list) else []:
            if c["type"] == "tool_use":
                print("   call", m.get("id", "")[-5:], json.dumps(c["input"])[:200])
            elif c["type"] == "tool_result":
                print("   result", json.dumps(c.get("content"))[:300])
            elif c["type"] == "text":
                print("   ", x["type"], c["text"][:150].replace("\n", " "))
    for l in open(d + "/hooks.jsonl"):
        h = json.loads(l)
        print("   hook", h["hook_event_name"], {k: (v if k in ("tool_input", "tool_response", "error", "is_interrupt", "duration_ms") else "...") for k, v in h.items() if k != "hook_event_name"})


if __name__ == "__main__":  # cases by name
    for n in sys.argv[2:] or CASES:
        session(sys.argv[1], n)
