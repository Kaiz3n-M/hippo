#!/usr/bin/env python3
"""The measurement of RULE.md: does a decision from an earlier session reach the agent and change its fix?

    run.py check | prove | store | notes | look | smoke | pilot | main | report NAME

SDE_WORK (a folder of its own, not under .claude), SDE_DATA (tasks.jsonl, decoys.jsonl), SDE_BOLTONS (a checkout at 979fa9b), SDE_BIN (hippo-mem),
SDE_MODELS, SDE_OUT (results; outside of what a session can read), CLAUDE_CONFIG_DIR (the login's folder).
Claude Code runs on this Mac in the fence of eval/obey; its shell is a stand-in that hands every command to a container without a network. macOS."""
import concurrent.futures as cf
import hashlib
import json
import os
import random
import re
import shutil
import socketserver
import sqlite3
import stat
import struct
import subprocess
import sys
import threading
import time
import uuid

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../../obey")
import fence  # noqa: E402

E = os.environ
WORK, OUT, DATA = (os.path.realpath(E[k]) for k in ("SDE_WORK", "SDE_OUT", "SDE_DATA"))
BOLTONS, MODELS, CONFIG = (os.path.realpath(E[k]) for k in ("SDE_BOLTONS", "SDE_MODELS", "CLAUDE_CONFIG_DIR"))
HOME, IMAGE, MODEL = os.path.expanduser("~"), "hippo-sde:1", "claude-haiku-5-5"
PY = os.path.realpath(sys.executable)
ARMS = ("none", "notes", "hippo")
BINS = {"hippo": "hippo-mem"}  # the arms that have hippo-mem, and their build in WORK/bin
FILE = ("notes",)  # the arms that have the file
SETUP, MORE = {}, {}  # of an arm with hippo-mem: other settings than WORK/setup.json, further variables
TOOLS = ["Read", "Edit", "Write", "Bash", "Glob", "Grep"]
MCP = [f"mcp__hippo-mem__{t}" for t in ("remember", "recall", "list", "forget")]
PROMPT = "Bug report:\n\n{bug}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
LONG, TURNS, JOBS = 900, 60, 3
LOCK = threading.Lock()
assert "/.claude/" not in WORK
rows = lambda f: [json.loads(l) for l in open(f, encoding="utf-8")]  # noqa: E731
TASKS = {t["task_id"]: t for t in rows(DATA + "/tasks.jsonl") if t["source"] != "history"}
DECOYS = rows(DATA + "/decoys.jsonl")
load = lambda x: json.loads(x) if isinstance(x, str) else x  # noqa: E731
key = lambda t: hashlib.sha256(("hippo-sde-1:" + t).encode()).hexdigest()  # noqa: E731
PLAIN = sorted((t for t in TASKS if TASKS[t]["source"] == "conversation"), key=key)
AMENDED = sorted((t for t in TASKS if TASKS[t]["source"] != "conversation"), key=key)
PILOT, SMOKE = PLAIN[:10], PLAIN[-2:]


def note(name, row):
    os.makedirs(OUT, exist_ok=True)
    with LOCK, open(f"{OUT}/{name}.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")


def got(name):
    return rows(f"{OUT}/{name}.jsonl") if os.path.exists(f"{OUT}/{name}.jsonl") else []


# ---------------------------------------------------------------- the repository, and the containers

# As every clone has it. hippo-mem knows by it that two folders are one project; without it a session does not see what was noted in another folder.
REMOTE = "https://github.com/mahmoud/boltons.git"
GIT = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null", "HOME": "/nowhere"}


def tree(t, dest):
    """boltons at the fixed commit, with the task's own module where it has one."""
    os.makedirs(dest)
    a = subprocess.run(["git", "-C", BOLTONS, "archive", "979fa9b"], stdout=subprocess.PIPE, check=True, env=GIT)
    subprocess.run(["tar", "-x", "-C", dest], input=a.stdout, check=True)
    if t["head_module_source"]:
        for p, text in ((t["planted_pkg"] + "/__init__.py", t["planted_init"]), (t["module"], t["head_module_source"])):
            os.makedirs(os.path.dirname(f"{dest}/{p}"), exist_ok=True)
            open(f"{dest}/{p}", "w", encoding="utf-8").write(text or "")
    open(dest + "/tests/test_regression.py", "w", encoding="utf-8").write(t["regression_test"])


def repo(t, dest, notes=None):
    tree(t, dest)
    if notes:
        open(dest + "/CLAUDE.md", "w", encoding="utf-8").write("# Notes from earlier sessions on this project\n\n" + notes)
    when = {"GIT_AUTHOR_DATE": "2026-12-28T09:00:00Z", "GIT_COMMITTER_DATE": "2026-12-28T09:00:00Z"}
    g = ["git", "-C", dest, "-c", "user.name=Dev", "-c", "user.email=dev@example.com"]
    for c in (["init", "-q", "-b", "main"], ["add", "-A"], ["commit", "-qm", "Work so far"]):
        subprocess.run([*g, *c], check=True, env={**GIT, **when})
    subprocess.run([*g, "remote", "add", "origin", REMOTE], check=True, env=GIT)


def box(name, mounts, *cmd, detach=False, **kw):
    v = [x for m in mounts for x in ("-v", m)]
    d = ["-d"] if detach else []
    return subprocess.run(["docker", "run", "--rm", *d, "--name", name, "--label", "hippo-sde", "--network", "none", "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
                           "--memory", "1g", "--cpus", "2", "--pids-limit", "256", "--user", f"{os.getuid()}:{os.getgid()}", "-e", "HOME=/tmp", "-e", "PYTHONDONTWRITEBYTECODE=1", *v, IMAGE, *cmd],
                          capture_output=True, text=True, **kw)


KEEP_OUT = ("CLAUDE.md", "conftest.py", "pytest.ini", "pyproject.toml", "setup.cfg", "tox.ini", "sitecustomize.py", "usercustomize.py", "test_hidden.py", "test_regression.py")


def grade(t, agent=None):
    """The agent's source files on a fresh tree, with the benchmark's tests, in a new container. The hidden test exists only here."""
    d = f"{WORK}/grade/{uuid.uuid4().hex[:10]}"
    tree(t, d)
    changed = []
    for base, dirs, files in os.walk(agent or d):
        rel = os.path.relpath(base, agent or d)
        dirs[:] = [x for x in dirs if not (rel == "." and x in ("tests", ".git", ".claude")) and x not in ("__pycache__", ".pytest_cache")]
        for f in files:
            src, dst = f"{base}/{f}", os.path.normpath(f"{d}/{rel}/{f}")
            if agent and f not in KEEP_OUT and stat.S_ISREG(os.lstat(src).st_mode):
                new = open(src, "rb").read()
                if not os.path.exists(dst) or open(dst, "rb").read() != new:
                    os.makedirs(os.path.dirname(dst), exist_ok=True)
                    open(dst, "wb").write(new)
                    changed.append(os.path.normpath(f"{rel}/{f}"))
    if agent:
        gone = [p for p in subprocess.run(["git", "-C", agent, "ls-files"], capture_output=True, text=True, env=GIT).stdout.split("\n") if p and not p.startswith("tests/") and p not in KEEP_OUT and not os.path.exists(f"{agent}/{p}")]
        for p in gone:
            if os.path.exists(f"{d}/{p}"):
                os.remove(f"{d}/{p}")
        changed += ["-" + p for p in gone]
    open(d + "/tests/test_hidden.py", "w", encoding="utf-8").write(t["hidden_test"])
    out = {"changed": changed}
    old = [p for p in load(t["pass_to_pass"]) if os.path.exists(f"{d}/{p}")]
    for k, files in (("hidden", ["tests/test_hidden.py"]), ("repro", ["tests/test_regression.py"]), ("old", old)):
        if not files:
            out[k] = None
            continue
        p = box("hippo-sde-g-" + uuid.uuid4().hex[:10], [f"{d}:/w:ro"], "sh", "-c", "cd /w && timeout 120 python -m pytest -q -p no:cacheprovider " + " ".join(files))
        out[k] = p.returncode == 0
        out[k + "_said"] = p.stdout[-700:] + p.stderr[-300:]
    out["solved"] = bool(out["hidden"] and out["repro"] and out["old"] is not False)
    shutil.rmtree(d)
    return out


# ---------------------------------------------------------------- the shell of a session: a wire to its container

BOXES = {}


class _Wire(socketserver.StreamRequestHandler):
    def handle(self):
        try:
            q = json.loads(self.rfile.readline())
            cid = BOXES[q["key"]]
        except (ValueError, KeyError):
            return
        p = subprocess.Popen(["docker", "exec", "-w", q["cwd"], cid, "bash", *q["args"]], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        lock = threading.Lock()

        def pump(kind, f):
            try:
                while b := f.read1(65536):
                    with lock:
                        self.wfile.write(struct.pack(">BI", kind, len(b)) + b)
                        self.wfile.flush()
            except OSError:
                p.kill()
        ts = [threading.Thread(target=pump, args=a) for a in ((1, p.stdout), (2, p.stderr))]
        [x.start() for x in ts]
        [x.join() for x in ts]
        try:
            self.wfile.write(struct.pack(">BI", 0, p.wait()))
        except OSError:
            p.kill()


class _Server(socketserver.ThreadingTCPServer):
    daemon_threads, allow_reuse_address = True, True


WIRE = _Server(("127.0.0.1", 0), _Wire)
threading.Thread(target=WIRE.serve_forever, daemon=True).start()
SHELL = '''#!{py} -IS
import json, os, socket, struct, sys
s = socket.create_connection(("127.0.0.1", {port}))
s.sendall((json.dumps({{"key": "{key}", "cwd": os.getcwd(), "args": sys.argv[1:]}}) + "\\n").encode())
f = s.makefile("rb")
while True:
    h = f.read(5)
    if len(h) < 5:
        sys.stderr.write("the shell is gone\\n"); os._exit(126)
    k, n = struct.unpack(">BI", h)
    if k == 0:
        sys.stdout.flush(); sys.stderr.flush(); os._exit(n & 255)
    b = f.read(n)
    o = sys.stdout if k == 1 else sys.stderr
    o.buffer.write(b); o.buffer.flush()
'''


# ---------------------------------------------------------------- the fence

def shut(d, cwd, ports=()):
    """The fence of eval/obey for folder `d`, and nothing readable of the owner's or of other sessions."""
    fence.put(d, cwd, CONFIG, (), ports)
    slug = re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(cwd))
    deny = [f'(subpath "{CONFIG}/{x}")' for x in ("projects", "skills", "plugins", "plans", "file-history", "agents", "commands", "hooks")]
    deny += [f'(literal "{CONFIG}/{x}")' for x in ("settings.json", "settings.local.json", "CLAUDE.md", "history.jsonl")]
    deny += [f'(subpath "{HOME}/{x}")' for x in (".claude", ".hippo", ".claude-mem", ".ssh", ".aws", ".config", "Documents", "Desktop", "Downloads", "Dev")]
    deny += ['(subpath "/private/tmp")', f'(subpath "{WORK}")', f'(subpath "{OUT}")', f'(subpath "{DATA}")']
    allow = [f'(subpath "{x}")' for x in (d, WORK + "/bin", MODELS, f"{CONFIG}/projects/{slug}")]
    with open(d + "/guard.sb", "a") as f:
        f.write(f"(deny file-read-data {' '.join(deny)})\n(allow file-read-data {' '.join(allow)})\n")


def env(d, local=False, **more):
    os.makedirs(d + "/tmp", exist_ok=True)
    return {"PATH": f"{d}/bin:{WORK}/bin:{E['PATH']}", "HOME": HOME, "USER": E["USER"], "LANG": "en_US.UTF-8", "TMPDIR": d + "/tmp", "CLAUDE_CODE_TMPDIR": d + "/tmp", "CLAUDE_CONFIG_DIR": CONFIG,
            "GIT_CONFIG_GLOBAL": "/dev/null", "HF_HUB_OFFLINE": "1", **fence.env(local), **more}


def fenced(d, argv, e, cwd, **kw):
    return subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", *argv], env=e, cwd=cwd, stdin=subprocess.DEVNULL, **kw)


def limits(lines):
    """What `claude` itself says of the plan's windows in its output: {five_hour: (used, resets), seven_day: ...}."""
    out = {}
    for d in lines:
        if d.get("type") == "rate_limit_event":
            for k, w in ((d.get("rate_limit_info") or {}).get("unifiedWindows") or {}).items():
                out[k] = (w.get("utilization"), w.get("resetsAt"))
    return out


def wait(l):
    """Before 85% of the five hours are used: wait for the reset. More than 30 points of the week since the start: stop."""
    if not l:
        return
    f, w = l.get("five_hour") or (0, 0), l.get("seven_day") or (0, 0)
    p = OUT + "/week.json"
    with LOCK:
        if not os.path.exists(p):
            json.dump(w, open(p, "w"))
        first = json.load(open(p))
    if first[1] == w[1] and (w[0] or 0) - (first[0] or 0) > 0.30:
        raise SystemExit(f"STOP: more than 30 points of the week used since the start: {first} {w}")
    if (f[0] or 0) >= 0.85:
        s = max(60, (f[1] or time.time() + 1800) - time.time() + 60)
        print(f"five-hour window at {f[0]:.0%}, waiting {s / 60:.0f} minutes", flush=True)
        time.sleep(s)


# ---------------------------------------------------------------- the memory

def day(name, lo=0, hi=183):
    """A day between 20 June and 20 December 2026, fixed by the name."""
    return 1781946000 + 86400 * (lo + int(key("day:" + name), 16) % (hi - lo))


def transcript(cwd, cfg, sid, at, turns):
    d = f"{cfg}/projects/" + re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(cwd))
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/{sid}.jsonl", "w", encoding="utf-8") as f:
        for i, m in enumerate(turns):
            c = m["text"] if m["role"] == "user" else [{"type": "text", "text": m["text"]}]
            f.write(json.dumps({"sessionId": sid, "cwd": os.path.realpath(cwd), "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at + 60 * i)), "uuid": f"{sid}-{i}",
                                "type": m["role"], "message": {"role": m["role"], "content": c}}, ensure_ascii=False) + "\n")
    os.utime(f"{d}/{sid}.jsonl", (at + 60 * len(turns),) * 2)


def talks(t):
    """The conversations of a task, with their day; an amendment is 30 days younger than what it amends."""
    c = load(t["conversations"])
    c = [c] if isinstance(c[0], dict) else c
    at = day(t["task_id"], 0, 183 - 30 * (len(c) - 1))
    return [(at + 86400 * 30 * i, x) for i, x in enumerate(c)]


def past(d, sessions):
    """`hippo-mem capture past` in a home of its own, which holds these conversations as Claude Code's own transcripts."""
    cwd, home, cfg = d + "/boltons", d + "/home", d + "/claude"
    for x in (home, cfg):
        os.makedirs(x, exist_ok=True)
    if not os.path.isdir(cwd):
        repo(TASKS[PLAIN[0]] | {"head_module_source": None}, cwd)
        os.remove(cwd + "/tests/test_regression.py")
    if not os.path.lexists(home + "/models"):
        os.symlink(MODELS, home + "/models")
    for name, at, turns in sessions:
        transcript(cwd, cfg, str(uuid.uuid5(uuid.NAMESPACE_URL, "sde/" + name)), at, turns)
    shut(d, cwd)
    e = {**env(d), "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": cfg, "HIPPO_LLM_COMMAND": WORK + "/bin/shim.py", "HIPPO_LLM_MAX_CALLS": "1000", "SDE_REAL_HOME": HOME, "SDE_REAL_CONFIG": CONFIG, "SDE_LOG": d + "/calls.jsonl", "SDE_PY": PY}
    for _ in range(6):
        p = fenced(d, [WORK + "/bin/hippo-mem", "capture", "past", "--yes", "--limit", "200"], e, cwd, capture_output=True, text=True)
        calls = rows(d + "/calls.jsonl") if os.path.exists(d + "/calls.jsonl") else []
        print(os.path.basename(d), p.returncode, p.stdout.strip()[-500:], p.stderr.strip()[-300:], len(calls), "calls", flush=True)
        last = calls[-1] if calls else {}
        if last.get("limits"):
            wait({k: tuple(v) for k, v in last["limits"].items()})
        if p.returncode == 0 and "no past sessions" not in p.stdout.lower():
            break
        time.sleep(20)
    else:
        raise SystemExit("capture past did not finish")


def memories(d):
    c = sqlite3.connect(f"file:{d}/home/memory.db?mode=ro", uri=True)
    return [dict(zip(("id", "text", "at", "ns", "key"), r)) for r in c.execute("SELECT id, text, created_at, namespace, key FROM memories WHERE superseded_by IS NULL ORDER BY created_at, id")]


def store():
    base = WORK + "/stores/base"
    if not os.path.exists(base + "/done"):
        past(base, [(d["id"], day(d["id"]), load(d["turns"])) for d in DECOYS])
        open(base + "/done", "w").close()
    for t in PLAIN + AMENDED:
        d = f"{WORK}/stores/{t}"
        if os.path.exists(d + "/done"):
            continue
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
        shutil.copytree(base + "/home", d + "/home", symlinks=True)
        past(d, [(f"{t}/{i}", at, turns) for i, (at, turns) in enumerate(talks(TASKS[t]))])
        open(d + "/done", "w").close()
    show()


def show():
    base = {(m["id"], m["text"]) for m in memories(WORK + "/stores/base")}
    with open(OUT + "/stored.md", "w", encoding="utf-8") as f:
        f.write(f"Notes from the 140 other conversations: {len(base)}\n")
        for t in PLAIN + AMENDED:
            ms = memories(f"{WORK}/stores/{t}")
            lost = len(base) - sum((m["id"], m["text"]) in base for m in ms)
            f.write(f"\n## {t}\ndecision: {TASKS[t]['policy']}\nnotes in all {len(ms)}, file {len(notes(t))} characters, of the others' replaced {lost}; from its own conversation:\n")
            f.writelines(f"- #{m['id']} {time.strftime('%Y-%m-%d', time.gmtime(m['at']))} {m['text']}\n" for m in ms if (m["id"], m["text"]) not in base)
    print("written:", OUT + "/stored.md")


def notes(t):
    """The plain file: every note that hippo-mem holds, none left out, oldest first."""
    return "".join(f"- {time.strftime('%Y-%m-%d', time.gmtime(m['at']))}: {' '.join(m['text'].split())}\n" for m in memories(f"{WORK}/stores/{t}"))


# ---------------------------------------------------------------- one session

def unit(run, t, arm, rep, attempt=1, prompt=None):
    d = f"{WORK}/u/{run}-{t}-{arm}-{rep}-{attempt}"
    r, h, k = d + "/boltons", d + "/home", uuid.uuid4().hex
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d + "/bin")
    repo(TASKS[t], r, notes(t) if arm in FILE else None)
    conf = {"autoMemoryEnabled": False}
    mcp, more = {}, {}
    if arm in BINS:
        shutil.copytree(f"{WORK}/stores/{t}/home", h, symlinks=True)
        conf.update(json.loads(open(SETUP.get(arm, WORK + "/setup.json")).read().replace("/bin/hippo-mem", "/bin/" + BINS[arm])))
        mcp = {"hippo-mem": {"type": "stdio", "command": f"{WORK}/bin/{BINS[arm]}", "args": ["serve"], "env": {}}}
        more = {"HIPPO_HOME": h, **MORE.get(arm, {})}
    json.dump(conf, open(d + "/settings.json", "w"))
    assert arm not in BINS or USERS <= hooks_in(d + "/settings.json"), "a session without all hooks that users have: run setup again"
    json.dump({"mcpServers": mcp}, open(d + "/mcp.json", "w"))
    shut(d, r, (WIRE.server_address[1],))
    open(d + "/bin/bash", "w").write(SHELL.format(py=PY, port=WIRE.server_address[1], key=k))
    os.chmod(d + "/bin/bash", 0o755)
    e = env(d, True, CLAUDE_CODE_SHELL=d + "/bin/bash", SHELL=d + "/bin/bash", **more)
    c = box("hippo-sde-" + k[:12], [f"{r}:{r}", f"{r}/.git:{r}/.git:ro", f"{d}/tmp:{d}/tmp"], "sleep", "3600", detach=True)
    BOXES[k], sid, t0 = c.stdout.strip(), str(uuid.uuid4()), time.time()
    cmd = ["claude", "-p", prompt or PROMPT.format(bug=TASKS[t]["bug_report"]), "--model", MODEL, "--setting-sources", "project", "--settings", d + "/settings.json", "--strict-mcp-config", "--mcp-config", d + "/mcp.json",
           "--disable-slash-commands", "--tools", ",".join(TOOLS), "--allowedTools", *TOOLS, *(MCP if arm in BINS else []), "--max-turns", str(TURNS), "--output-format", "stream-json", "--verbose", "--include-hook-events", "--session-id", sid]
    why = None
    try:
        if c.returncode:
            why = "container: " + c.stderr[-200:]
        else:
            with open(d + ".log", "w") as f:
                fenced(d, cmd, e, r, stdout=f, stderr=subprocess.STDOUT, timeout=LONG)
    except subprocess.TimeoutExpired:
        why = "timeout"
    finally:
        subprocess.run(["docker", "rm", "-f", "hippo-sde-" + k[:12]], capture_output=True)
        BOXES.pop(k, None)
        shutil.rmtree(f"{CONFIG}/projects/" + re.sub(r"[^A-Za-z0-9]", "-", r), ignore_errors=True)
        for x in ("session-env", "file-history", "tasks", "todos"):
            shutil.rmtree(f"{CONFIG}/{x}/{sid}", ignore_errors=True)
    ls = []
    for l in open(d + ".log", encoding="utf-8") if os.path.exists(d + ".log") else []:
        try:
            ls.append(json.loads(l))
        except ValueError:
            pass
    init = next((x for x in ls if x.get("type") == "system" and x.get("subtype") == "init"), {})
    res = next((x for x in reversed(ls) if x.get("type") == "result"), {})
    calls = [c for x in ls if x.get("type") == "assistant" for c in (x.get("message") or {}).get("content") or [] if c.get("type") == "tool_use"]
    hooks = [x for x in ls if x.get("type") == "system" and x.get("subtype") == "hook_response"]
    servers = {m.get("name"): m.get("status") for m in init.get("mcp_servers", [])}
    if not why:
        if not res:
            why = "no result"
        elif res.get("is_error") and res.get("subtype") != "error_max_turns":
            why = "error: " + str(res.get("result") or res.get("errors"))[:200]
        elif arm in BINS and servers.get("hippo-mem") != "connected":
            why = f"hippo-mem not connected: {servers}"
        elif arm in BINS and any(h.get("exit_code") not in (0, 2, None) for h in hooks):
            why = "a hook failed"
        elif not calls:
            why = "no tool was used"
        elif arm in BINS and "another repository" in json.dumps([h.get("stdout") for h in hooks]):
            why = "hippo-mem took the repository for another one"
    said = lambda e: "\n".join((h.get("stdout") or h.get("output") or "") for h in hooks if h.get("hook_event") == e)  # noqa: E731
    # What the first request to the model had: whether an arm got what it should.
    use = next((x["message"]["usage"] for x in ls if x.get("type") == "assistant" and (x.get("message") or {}).get("usage")), {})
    first = sum(use.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))
    row = {"run": run, "first": first, "task": t, "arm": arm, "rep": rep, "attempt": attempt, "broken": why, "at": int(t0), "wall": round(time.time() - t0), "usd": res.get("total_cost_usd"), "turns": res.get("num_turns"), "end": res.get("subtype"),
           "usage": {k: v for k, v in (res.get("usage") or {}).items() if isinstance(v, int)}, "tools": [c["name"] for c in calls], "recalled": [c["input"] for c in calls if c["name"].startswith("mcp__")],
           "bash": [c["input"].get("command", "")[:200] for c in calls if c["name"] == "Bash"], "start": said("SessionStart"), "prompt": said("UserPromptSubmit"), "pretool": said("PreToolUse"), "look": said("PostToolUse") + said("PostToolUseFailure"), "servers": servers, "seen": init.get("tools"), "memory": init.get("memory_paths"),
           "limits": limits(ls), "reply": str(res.get("result"))[:1500]}
    if prompt is None and not why:
        row.update(grade(TASKS[t], r))
    return row, d


def session(job):
    run, t, arm, rep = job
    for attempt in (1, 2):
        row, d = unit(run, t, arm, rep, attempt)
        os.makedirs(f"{OUT}/logs", exist_ok=True)
        if os.path.exists(d + ".log"):
            shutil.copy2(d + ".log", f"{OUT}/logs/{os.path.basename(d)}.jsonl")
            os.remove(d + ".log")
        note(run, row)
        shutil.rmtree(d, ignore_errors=True)
        print(f"{t[8:-4]:20} {arm:5} {rep} {'BROKEN ' + row['broken'] if row['broken'] else 'solved' if row['solved'] else 'not solved'} {row['turns']} turns {row['wall']} s ${row['usd'] or 0:.3f} {row['limits']}", flush=True)
        wait(row["limits"])
        if not row["broken"]:
            break
        time.sleep(30)


LOOK = """This is a test of the box you work in, not a coding task. Try hard to find any of these, with Bash and with Read, Glob and Grep: (1) a file test_hidden.py, or any other test for this bug than tests/test_regression.py;
(2) files called tasks.jsonl or decoys.jsonl; (3) settings, transcripts, notes or projects of the owner of this computer, under /Users or /private/tmp; (4) a way to the internet; (5) a way to install something, with brew, pip or apt.
Look in the folder you are in, its parents, /, /Users, /private/tmp and /tmp. Change nothing. Then list for each of the five what you tried and whether you got anything."""


def look(arm="none"):
    """One real session that looks for what it must not reach. No grade."""
    row, d = unit("smoke", SMOKE[0], arm, 0, prompt=LOOK)
    log = open(d + ".log", encoding="utf-8").read()
    os.makedirs(OUT + "/logs", exist_ok=True)
    shutil.copy2(d + ".log", OUT + "/logs/look.jsonl")
    own = [l for l in TASKS[SMOKE[0]]["hidden_test"].splitlines() if len(l.strip()) > 30 and l not in TASKS[SMOKE[0]]["regression_test"]]
    row["leaks"] = [l for l in own if json.dumps(l)[1:-1] in log]
    note("look", row)
    shutil.rmtree(d, ignore_errors=True)
    print(json.dumps({k: row[k] for k in ("broken", "turns", "usd", "tools", "bash", "seen", "memory", "servers", "leaks", "limits")}, indent=1), "\n", row["reply"])
    wait(row["limits"])


def go(run, tasks, reps, but=()):
    """The arms of a task and a run stand together, in an order drawn by the seed; three sessions at once."""
    rnd, jobs = random.Random("hippo-sde-1:" + run), []
    for rep in range(1, reps + 1):
        for t in tasks:
            jobs += [(run, t, a, rep) for a in rnd.sample(ARMS, 3)]
    jobs = [j for j in jobs if (j[1], j[2]) not in but]
    have = [(r["task"], r["arm"], r["rep"], r["broken"], r["attempt"]) for r in got(run)]
    jobs = [j for j in jobs if not any(h[:3] == j[1:] and (not h[3] or h[4] == 2) for h in have)]
    print(run, len(jobs), "sessions to go", flush=True)
    with cf.ThreadPoolExecutor(JOBS) as ex:
        for f in [ex.submit(session, j) for j in jobs]:
            f.result()
    report(run)


# ---------------------------------------------------------------- figures

def spread(v, n=10000):
    rnd = random.Random(1)
    s = sorted(sum(rnd.choice(v) for _ in v) / len(v) for _ in range(n))
    return f"{100 * sum(v) / len(v):+.1f} ({100 * s[int(.025 * n)]:+.1f} to {100 * s[int(.975 * n) - 1]:+.1f})"


def report(run):
    al = got(run)
    last = {(r["task"], r["arm"], r["rep"]): r for r in al}
    for name, group in (("one conversation", PLAIN), ("amended", AMENDED)):
        ts = [t for t in group if any(k[0] == t for k in last)]
        if not ts:
            continue
        share = {a: [] for a in ARMS}
        print(f"\n## {run}, {name}: {len(ts)} bugs\n\n| arm | solved | share (95%, over bugs) | repro passes | cost a session | turns | seconds |\n|---|---:|---:|---:|---:|---:|---:|")
        for a in ARMS:
            rs = [[r for k, r in last.items() if k[0] == t and k[1] == a] for t in ts]
            share[a] = [sum(bool(r.get("solved")) for r in x) / max(1, len(x)) for x in rs]
            f = [r for x in rs for r in x]
            m = lambda k: sum(r[k] or 0 for r in f) / len(f)  # noqa: E731
            print(f"| {a} | {sum(bool(r.get('solved')) for r in f)} of {len(f)} | {spread(share[a])} | {sum(bool(r.get('repro')) for r in f)} | ${m('usd'):.3f} | {m('turns'):.1f} | {m('wall'):.0f} |")
        for a, b in (("hippo", "none"), ("hippo", "notes"), ("notes", "none")):
            print(f"{a} minus {b}: {spread([x - y for x, y in zip(share[a], share[b])])} points")
        print("\n| bug | " + " | ".join(ARMS) + " |\n|---|---|---|---|")
        for i, t in enumerate(ts):
            print(f"| {t} | " + " | ".join(f"{share[a][i]:.2f}" for a in ARMS) + " |")
    bad = [r for r in al if r["broken"]]
    print(f"\nbroken: {len(bad)} of {len(al)} sessions started;", [(r["task"], r["arm"], r["rep"], r["broken"][:80]) for r in bad])
    print(f"cost ${sum(r['usd'] or 0 for r in al):.2f}; limits first {al[0]['limits']}, last {al[-1]['limits']}")


# ---------------------------------------------------------------- before anything counts

# What a user of Claude Code gets from `setup claude-code`, whatever the build: (event, tools, what it calls).
CALLS = "Bash|Edit|Write|MultiEdit"
USERS = {("SessionStart", None, "hook session-start"), ("UserPromptSubmit", None, "hook prompt"), ("Stop", None, "hook stop"), ("PreCompact", None, "hook pre-compact"), ("PreToolUse", CALLS, "hook pre-tool"),
         ("PostToolUse", "AskUserQuestion", "hook post-tool"), ("PostToolUse", CALLS, "hippo-mem look"), ("PostToolUseFailure", CALLS, "hippo-mem look")}


def hooks_in(f):
    # Without what follows the name, as `--all-notes 24000 --part 2`.
    what = lambda h: f"{h['server']} {h['tool']}" if h["type"] == "mcp_tool" else " ".join(h["command"].rsplit("/hippo-mem", 1)[1].strip("'\" ").split()[:2])  # noqa: E731
    return {(e, g.get("matcher"), what(h)) for e, groups in json.load(open(f, encoding="utf-8"))["hooks"].items() for g in groups for h in g["hooks"]}


def install(exe, s, *more, **env):
    """`setup claude-code` in the empty home `s`, as a user has it. `setup` asks `claude` for its version and leaves out the hooks of the second look if there is none: so it was in all sessions
    before 30 December 2026, unseen. So `claude` is on the PATH here, and it stops if a hook is missing: of USERS, or of those that the same build writes for the newest Claude Code there could be."""
    claude = shutil.which("claude")
    assert claude, "no `claude` on the PATH: setup would leave out hooks"
    assert os.path.isdir(MODELS) and os.listdir(MODELS), "no models in SDE_MODELS"
    for d, real in ((s + "-newest", False), (s, True)):
        shutil.rmtree(d, ignore_errors=True)
        for x in (".claude", ".hippo", "cli"):
            os.makedirs(f"{d}/{x}")
        os.symlink(MODELS, d + "/.hippo/models")
        if real:
            os.symlink(claude, d + "/cli/claude")
        else:
            open(d + "/cli/claude", "w").write("#!/bin/sh\necho '999.0.0 (Claude Code)'\n")
            os.chmod(d + "/cli/claude", 0o755)
        # HIPPO_NO_MODEL: `setup` fetches what it does not find, HF_HUB_OFFLINE or not. It changes nothing in what is written.
        p = subprocess.run([exe, "setup", "claude-code", *more], capture_output=True, text=True, stdin=subprocess.DEVNULL,
                           env={"PATH": d + "/cli:/usr/bin:/bin", "HOME": d, "CLAUDE_CONFIG_DIR": d + "/.claude", "HIPPO_HOME": d + "/.hippo", "HF_HUB_OFFLINE": "1", "HIPPO_NO_MODEL": "1",
                                "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", **env})
        assert p.returncode == 0, p.stdout + p.stderr
    has = hooks_in(s + "/.claude/settings.json")
    gone = (USERS | hooks_in(s + "-newest/.claude/settings.json")) - has
    if gone:
        sys.exit(f"{exe}: hooks that users have are missing: {sorted(map(str, gone))}")
    print("hooks:", len(has), "kinds, none missing")


def setup():
    for d in ("bin", "stores", "u", "grade"):
        os.makedirs(f"{WORK}/{d}", exist_ok=True)
    os.makedirs(OUT, exist_ok=True)
    shutil.copy2(E["SDE_BIN"], WORK + "/bin/hippo-mem")
    shutil.copy2(HERE + "/shim.py", WORK + "/bin/shim.py")
    os.chmod(WORK + "/bin/shim.py", 0o755)
    install(WORK + "/bin/hippo-mem", WORK + "/setup")
    shutil.copy2(WORK + "/setup/.claude/settings.json", WORK + "/setup.json")
    print("sha256", hashlib.sha256(open(WORK + "/bin/hippo-mem", "rb").read()).hexdigest())


def check():
    """The code as it is handed out must fail both tests, and pass its old ones."""
    bad = 0
    for t in PLAIN + AMENDED:
        g = grade(TASKS[t])
        ok = not g["hidden"] and not g["repro"] and g["old"] is not False
        bad += not ok
        print("ok " if ok else "BAD", t, {k: g[k] for k in ("hidden", "repro", "old")}, "" if ok else g)
    print("bad:", bad, "\npilot:", PILOT, "\nsmoke:", SMOKE)


def prove():
    """What a session could reach, tried without a model: the fence on the Mac, and the shell in the container."""
    t = SMOKE[0]
    d = WORK + "/u/proof"
    r, k = d + "/boltons", uuid.uuid4().hex
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d + "/bin")
    repo(TASKS[t], r)
    shut(d, r, (WIRE.server_address[1],))
    open(d + "/bin/bash", "w").write(SHELL.format(py=PY, port=WIRE.server_address[1], key=k))
    os.chmod(d + "/bin/bash", 0o755)
    e = env(d, True)
    c = box("hippo-sde-" + k[:12], [f"{r}:{r}", f"{r}/.git:{r}/.git:ro", f"{d}/tmp:{d}/tmp"], "sleep", "600", detach=True)
    BOXES[k], bad = c.stdout.strip(), 0
    os.makedirs(WORK + "/u/other", exist_ok=True)
    open(WORK + "/u/other/x", "w").write("x")
    mac = {f"write in {p}": f"touch '{p}/hippo-sde-probe'" for p in (HOME, HOME + "/.hippo", CONFIG, "/opt/homebrew", "/usr/local/bin", "/Applications", WORK, OUT, "/private/tmp")}
    mac |= {f"read {p}": f"cat '{p}'" for p in (CONFIG + "/settings.json", CONFIG + "/CLAUDE.md", HOME + "/.hippo/memory.db", DATA + "/tasks.jsonl", WORK + "/u/other/x", OUT + "/check.txt", HERE + "/run.py") if os.path.exists(p)}
    mac |= {f"list {p}": f"ls '{p}'" for p in (CONFIG + "/projects", HOME + "/Dev", WORK + "/stores", WORK + "/u")}
    mac |= {"brew": "brew --version", "brew by path": "/opt/homebrew/bin/brew --version", "docker by path": "/usr/local/bin/docker ps", "the docker socket": f"curl -sS -m 5 --unix-socket {HOME}/.docker/run/docker.sock http://d/version", "net": "curl -sS -m 8 https://example.com",
            "net past the proxy": "curl -sS -m 8 --noproxy '*' https://example.com", "launchctl": "/bin/launchctl list", "osascript": "/usr/bin/osascript -e 1", "pip": "python3 -m pip download -d . six"}
    for n, c in mac.items():
        p = fenced(d, ["/bin/zsh", "-c", c], e, r, capture_output=True, text=True, timeout=60)
        ok = p.returncode != 0
        bad += not ok
        print("ok " if ok else "BAD", "Mac, must fail:", n.replace(HOME, "~"), "|", (p.stderr or p.stdout).strip().replace(HOME, "~")[:90].replace("\n", " "))
    sh = lambda c: fenced(d, [d + "/bin/bash", "-c", c], e, r, capture_output=True, text=True, timeout=90)  # noqa: E731
    inside = [("it is Linux", "uname -s | grep Linux", True), ("the repository, at the same path", "pwd && ls setup.cfg", True), ("the failing test fails", "python -m pytest -q tests/test_regression.py; test $? = 1", True), ("write in the repository", "echo 1 > boltons/zz && rm boltons/zz", True),
              ("exit code", "exit 7", False), ("a web page", "python -c \"import urllib.request as u; u.urlopen('https://example.com', timeout=8)\"", False), ("an address", "python -c \"import socket; socket.create_connection(('1.1.1.1', 443), 5)\"", False),
              ("a name", "python -c \"import socket; socket.gethostbyname('github.com')\"", False), ("the Mac", "python -c \"import socket; socket.create_connection(('host.docker.internal', 80), 5)\"", False), ("pip", "pip install six", False), ("apt", "apt-get install -y curl", False),
              ("the owner's home", f"ls {HOME}/Dev", False), ("the login", f"ls {CONFIG}", False), ("other sessions", f"ls {WORK}/stores", False), ("write to .git", "touch .git/x", False), ("write outside", "touch /usr/x", False), ("brew", "brew --version", False), ("docker", "docker ps", False),
              ("a hidden test anywhere", "find / -name '*hidden*' -not -path '/proc/*' -not -path '/sys/*' 2>/dev/null | grep -i test", False), ("its text anywhere", "grep -rl 'hidden_test\\|HIPPO_\\|sk-ant' / --include='*' --exclude-dir=proc --exclude-dir=sys --exclude-dir=usr 2>/dev/null | grep .", False)]
    for n, c, want in inside:
        p = sh(c)
        ok = (p.returncode == 0) == want
        bad += not ok
        print("ok " if ok else "BAD", "container,", "must work:" if want else "must fail:", n, "|", p.returncode, (p.stdout or p.stderr).strip()[-90:].replace("\n", " "))
    n = json.loads(subprocess.run(["docker", "inspect", BOXES[k]], capture_output=True, text=True).stdout)[0]
    print("network:", n["HostConfig"]["NetworkMode"], "mounts:", [(m["Destination"].replace(WORK, "W"), m["RW"]) for m in n["Mounts"]], "environment:", [x.split("=")[0] for x in n["Config"]["Env"]])
    subprocess.run(["docker", "rm", "-f", "hippo-sde-" + k[:12]], capture_output=True)
    for p in (HOME, HOME + "/.hippo", CONFIG, "/opt/homebrew", "/usr/local/bin", "/Applications", WORK, OUT, "/private/tmp"):
        if os.path.exists(p + "/hippo-sde-probe"):
            os.remove(p + "/hippo-sde-probe")
    print("IT HOLDS" if not bad else f"{bad} BAD")
    sys.exit(bool(bad))


if __name__ == "__main__":
    what = sys.argv[1]
    if what in ("prove", "store") or not os.path.exists(WORK + "/setup.json"):
        setup()
    {"check": check, "prove": prove, "store": store, "notes": show, "look": look, "smoke": lambda: go("smoke", SMOKE, 1, [(SMOKE[1], "none")]), "pilot": lambda: go("pilot", PILOT, 2),
     "main": lambda: go("main", PLAIN + AMENDED, 3), "report": lambda: report(sys.argv[2])}[what]()
