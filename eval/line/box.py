"""One message to real Claude Code in a locked-down place: all of it, hooks and hippo's server included, runs inside the fence of eval/obey
(fence.py, unchanged): writes only in the unit's folder and the few places `claude -p` needs, network only to the model. On top of that,
other projects, documents, ~/.hippo and keys cannot be read, file tools work only in the repository, HOME is a scratch folder for commands, and the
environment is built from nothing."""
import json, os, re, shutil, signal, subprocess, sys, time, uuid
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import fence
CONFIG = os.path.expanduser(os.environ.get("CLAUDE_CONFIG_DIR", "~/.claude")); REAL = os.path.expanduser("~")
NODE = os.path.realpath(os.path.dirname(os.path.realpath(shutil.which("node") or "/usr/bin/true")) + "/..")
HOOKS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("PreCompact", "pre-compact")]
STUBS = "brew docker sudo ssh scp gh kubectl terraform cargo gem gradle java npm npx pnpm yarn pip pip3 uv curl wget open osascript launchctl crontab".split()
CLOSED = "Dev Documents Desktop Downloads Pictures .hippo .ssh .aws .gnupg .kube .docker .config/gh .config/gcloud .gitconfig .netrc .npmrc .zsh_history".split()  # below the home folder: not readable
FILE_TOOLS = "Read,Edit,Write,Bash,Glob,Grep"

def slug(p): return re.sub(r"[^A-Za-z0-9]", "-", p)

def settings(app, tmp, hook, deny=()):
    return {"autoMemoryEnabled": False, "env": {"HOME": tmp + "/home"},
            "hooks": {ev: [{"hooks": [{"type": "command", "command": f"{hook} {a}", "timeout": 15}]}] for ev, a in HOOKS},
            "permissions": {"defaultMode": "dontAsk",
                            "allow": ["Bash", f"Edit(/{app}/**)", f"Read(/{app}/**)", "Glob", "Grep", *(f"mcp__hippo__{t}" for t in ("remember", "recall", "list", "forget"))],
                            "deny": [f"Read(/{REAL}/.ssh/**)", f"Read(/{REAL}/.hippo/**)", "WebFetch", "WebSearch", *deny]}}


def guard(unit, app, binary):
    """The fence, and reads closed: every project but this one, the user's memories and keys."""
    fence.put(unit, app, CONFIG); p = unit + "/guard.sb"
    with open(p, "a") as f:
        f.write("(deny file-read-data " + " ".join(f'(subpath "{REAL}/{d}")' for d in CLOSED) + ")\n"
                f'(allow file-read-data (subpath "{unit}") (literal "{os.path.realpath(binary)}"))\n')
    return p

def run(unit, app, home, binary, prompt, model="claude-haiku-5-5", env=None, limit=900):
    """unit: a new folder for logs and settings. Returns the log's path, seconds, and the session's id."""
    unit = os.path.realpath(unit); logs, tmp = unit + "/logs", unit + "/t"; [os.makedirs(d) for d in (logs, tmp + "/home", unit + "/bin")]; guard(unit, app, binary)
    for t in STUBS:
        with open(f"{unit}/bin/{t}", "w") as f: f.write(f"#!/bin/sh\necho '{t}: not available here' >&2\nexit 127\n")
        os.chmod(f"{unit}/bin/{t}", 0o755)
    own = {**(env or {}), "HIPPO_HOME": home, "HOME": tmp + "/home"}; hook = unit + "/hook.sh"
    with open(hook, "w") as f:
        f.write("#!/bin/zsh\nzmodload zsh/datetime\n" + "".join(f"export {k}='{v}'\n" for k, v in own.items()) + f"""t=$EPOCHREALTIME
"{binary}" hook $1 > "{logs}/out.$1" 2>> "{logs}/err.$1"; r=$?
print -r -- "$1 $(( (EPOCHREALTIME - t) * 1000 ))" >> "{logs}/times"
cat "{logs}/out.$1" | tee -a "{logs}/all.$1"; print >> "{logs}/all.$1"; exit $r
""")
    os.chmod(hook, 0o755); sid = str(uuid.uuid4())
    json.dump(settings(app, tmp, hook), open(unit + "/settings.json", "w"), indent=1)
    json.dump({"mcpServers": {"hippo": {"command": binary, "args": ["serve"], "env": own}}}, open(unit + "/mcp.json", "w"), indent=1)
    e = {k: os.environ[k] for k in ("USER", "LOGNAME", "LANG", "TERM", "SHELL") if k in os.environ}
    e.update(PATH=f"{unit}/bin:{NODE}/bin:{os.path.dirname(shutil.which('python3'))}:/usr/bin:/bin:/usr/sbin:/sbin", HOME=REAL, CLAUDE_CONFIG_DIR=CONFIG, HIPPO_HOME=home,
             GIT_CONFIG_GLOBAL="/dev/null", PYTHONDONTWRITEBYTECODE="1", TMPDIR=tmp, CLAUDE_CODE_TMPDIR=tmp, **fence.env())
    cmd = ["/usr/bin/sandbox-exec", "-f", unit + "/guard.sb", shutil.which("claude"), "-p", prompt, "--model", model, "--setting-sources", "project", "--settings", unit + "/settings.json", "--strict-mcp-config", "--mcp-config", unit + "/mcp.json",
           "--disable-slash-commands", "--tools", FILE_TOOLS, "--max-budget-usd", "1", "--output-format", "stream-json", "--verbose", "--session-id", sid]
    t0 = time.time(); log = logs + "/call.jsonl"
    with open(log, "w") as f:
        p = subprocess.Popen(cmd, cwd=app, env=e, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT, start_new_session=True)
    while p.poll() is None:
        time.sleep(1); t = time.time() - t0
        ended = os.path.getsize(log) and '"type":"result"' in open(log, errors="replace").read()[-30000:]
        if t > limit or (ended and time.time() - os.path.getmtime(log) > 30): os.killpg(p.pid, signal.SIGTERM); p.wait(); break
    src = os.path.join(CONFIG, "projects", slug(app)); s = os.path.join(src, sid + ".jsonl")
    if os.path.exists(s): shutil.copy(s, logs + "/transcript.jsonl")
    assert "hippo-books-test" in src; shutil.rmtree(src, ignore_errors=True)
    for sub in ("session-env", "file-history", "todos", "tasks"): shutil.rmtree(os.path.join(CONFIG, sub, sid), ignore_errors=True)
    return log, round(time.time() - t0, 1), sid

def calls(log):
    """Every tool call with its reply, in order."""
    use, res = {}, {}
    for l in open(log, errors="replace"):
        try: d = json.loads(l)
        except ValueError: continue
        m = d.get("message"); c = m.get("content") if isinstance(m, dict) else None
        for it in c if isinstance(c, list) else []:
            if it.get("type") == "tool_use": use[it["id"]] = {"tool": it["name"].split("__")[-1], "input": it["input"], "side": bool(d.get("parent_tool_use_id"))}
            if it.get("type") == "tool_result": res[it.get("tool_use_id")] = (it.get("content"), it.get("is_error"))
    for k, v in use.items():
        c, bad = res.get(k, ("", None)); v["reply"] = (c if isinstance(c, str) else "".join(x.get("text", "") for x in c or []))[:4000]; v["bad"] = bool(bad)
    return list(use.values())

def result(log):
    r, init = {}, None
    for l in open(log, errors="replace"):
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("type") == "result": r = d
        if d.get("subtype") == "init": init = {"mcp": d.get("mcp_servers"), "tools": d.get("tools"), "mode": d.get("permissionMode")}
    return {**r, "init": init}
