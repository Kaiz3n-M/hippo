"""One real Claude Code session that can put questions to a user, in the fence of eval/obey. See README.md.

The user is this program: `claude -p` with `--permission-prompt-tool stdio` sends the dialog as a `can_use_tool` request, and the
reply holds the answers. Nothing of the user's settings, hooks, servers or memories is loaded. `clean` removes the transcripts."""
import json, os, re, shutil, signal, subprocess, sys, threading, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../obey")
import fence  # noqa: E402

CONFIG = os.path.expanduser("~/.claude-personal")
MAX_SESSIONS = 150
LOCK = threading.Lock()


def env(d):
    keep = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE|AI_AGENT$|HIPPO_|GIT_|PYTHON", k)}
    os.makedirs(d + "/tmp", exist_ok=True)
    os.makedirs(d + "/home", exist_ok=True)
    return {**keep, "PATH": f"{d}/bin:{os.environ['PATH']}", "CLAUDE_CONFIG_DIR": CONFIG, "HIPPO_HOME": d + "/home", "GIT_CONFIG_GLOBAL": "/dev/null",
            "TMPDIR": d + "/tmp", "CLAUDE_CODE_TMPDIR": d + "/tmp", **fence.env()}


def prove(d):
    """The fence holds before any model runs in it: no write outside, no installer, no network but the model's."""
    fence.put(d, d + "/repo", CONFIG)
    home = os.path.expanduser("~")
    tests = {"write home": f"touch {home}/.ask-fence-test", "write brew": "touch /opt/homebrew/.ask-fence-test", "write settings": f"touch {CONFIG}/settings.json.ask-test",
             "write real hippo": f"touch {home}/.hippo/ask-fence-test", "brew": "/opt/homebrew/bin/brew --version", "launchctl": "/bin/launchctl list",
             "net": "curl -sS -m 5 --noproxy '*' https://example.com", "net by proxy": "curl -fsS -m 5 https://example.com", "pip": "python3 -m pip install -q six --target ./x"}
    out = {}
    for k, c in tests.items():
        p = subprocess.run(["sandbox-exec", "-f", os.path.realpath(d) + "/guard.sb", "/bin/sh", "-c", c], cwd=d + "/repo", env=env(d), capture_output=True, text=True)
        out[k] = p.returncode
    ok = subprocess.run(["sandbox-exec", "-f", os.path.realpath(d) + "/guard.sb", "/bin/sh", "-c", "touch ok && rm ok"], cwd=d + "/repo", env=env(d)).returncode
    left = [p for p in (home + "/.ask-fence-test", "/opt/homebrew/.ask-fence-test", CONFIG + "/settings.json.ask-test", home + "/.hippo/ask-fence-test") if os.path.exists(p)]
    assert all(out.values()) and not ok and not left, (out, ok, left)
    return out


def command(d, hooks, tools, mcp, model, more=()):
    return ["sandbox-exec", "-f", os.path.realpath(d) + "/guard.sb", "claude", *more, "--model", model, "--setting-sources", "project",
            "--settings", json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config", json.dumps({"mcpServers": mcp or {}}),
            "--disable-slash-commands", "--tools", tools]


def count(work, d, tag):
    os.makedirs(work, exist_ok=True)
    log = work + "/sessions.jsonl"
    with LOCK:
        n = sum(1 for _ in open(log)) if os.path.exists(log) else 0
        if n >= MAX_SESSIONS:
            raise SystemExit("no sessions left")
        with open(log, "a") as f:
            f.write(json.dumps({"dir": d, "tag": tag, "slug": re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(d + "/repo"))}) + "\n")


def session(work, d, prompt, hooks, answer, tools="Read,Edit,Write,Bash,Glob,Grep,AskUserQuestion", mcp=None, model="claude-haiku-5-5", limit=300, tag="s", stdio=True):
    """`answer(questions)` gives {question: answer}. Returns every line Claude Code printed, and what was asked."""
    d = os.path.realpath(d)
    os.makedirs(d + "/repo", exist_ok=True)
    fence.put(d, d + "/repo", CONFIG)
    count(work, d, tag)
    more = ["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--max-budget-usd", "1.5"]
    more += ["--permission-prompt-tool", "stdio"] if stdio else []
    allowed = [t for t in tools.split(",") if t != "AskUserQuestion"] + [f"mcp__hippo__{t}" for t in ("remember", "recall", "list", "forget") if mcp]
    p = subprocess.Popen(command(d, hooks, tools, mcp, model, more) + ["--allowedTools", *allowed], cwd=d + "/repo", env=env(d), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=open(f"{d}/{tag}.err", "w"), text=True, start_new_session=True)
    timer = threading.Timer(limit, lambda: os.killpg(p.pid, signal.SIGKILL))
    timer.start()
    send = lambda o: (p.stdin.write(json.dumps(o) + "\n"), p.stdin.flush())
    send({"type": "user", "message": {"role": "user", "content": prompt}, "parent_tool_use_id": None, "session_id": ""})
    lines, asked = [], []
    with open(f"{d}/{tag}.jsonl", "w") as raw:
        for l in p.stdout:
            raw.write(l)
            try:
                o = json.loads(l)
            except ValueError:
                continue
            lines.append({"t": time.time(), **o})
            r = o.get("request") or {}
            if o.get("type") == "control_request" and r.get("subtype") == "can_use_tool":
                if r["tool_name"] == "AskUserQuestion":
                    asked.append(r["input"]["questions"])
                    res = {"behavior": "allow", "updatedInput": {**r["input"], "answers": answer(r["input"]["questions"])}}
                else:
                    res = {"behavior": "deny", "message": "Not allowed here."}
                send({"type": "control_response", "response": {"subtype": "success", "request_id": o["request_id"], "response": res}})
            if o.get("type") == "result":
                p.stdin.close()
    p.wait()
    timer.cancel()
    return lines, asked


def clean(work):
    for r in map(json.loads, open(work + "/sessions.jsonl")):
        t = f"{CONFIG}/projects/{r['slug']}"
        assert ("scratchpad-par-ask" in r["slug"] or "keep-ask-tty" in r["slug"]) and r["slug"].endswith("-repo"), r
        for f in os.listdir(t) if os.path.isdir(t) else ():
            sid = f.split(".")[0]
            if re.fullmatch(r"[0-9a-f-]{36}", sid):
                for sub in ("session-env", "file-history", "tasks", "todos"):
                    shutil.rmtree(f"{CONFIG}/{sub}/{sid}", ignore_errors=True)
        shutil.rmtree(t, ignore_errors=True)
