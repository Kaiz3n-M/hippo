#!/usr/bin/env python3
"""The pilot of PILOT.md: eval/small/test/run.py with two arms that differ in the wording of the notes and in nothing else.
`b` is the shipped instruction of `capture`, `n` the tried one (HIPPO_CAPTURE_WORDING=settled); both give all notes at the start.

The variables of eval/small/test/run.py. TEST_OUT, TEST_WORK and TEST_BINS are folders of this run alone.

  pilot.py setup | prove | read | main [N]
  pilot.py clean       the stream logs of the sessions, the made-up transcripts of the stores and TEST_WORK
"""
import fcntl
import hashlib
import http.server
import json
import os
import random
import re
import shutil
import signal
import sqlite3
import statistics
import subprocess
import sys
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
SMALL = HERE + "/../small/test"
sys.path[:0] = [SMALL, HERE + "/../obey"]
import fence  # noqa: E402
import material as M  # noqa: E402

E = os.environ
BINS_LOCKS = os.environ["TEST_LOCKS"]
WORK, OUT, MAT, BINS, MODELS, CONFIG = (os.path.realpath(E[k]) for k in ("TEST_WORK", "TEST_OUT", "TEST_MATERIAL", "TEST_BINS", "TEST_MODELS", "CLAUDE_CONFIG_DIR"))
ARMS_FILE = E.get("TEST_ARMS", HERE + "/pilot-arms.json")
ARMS = json.load(open(ARMS_FILE))
HOME, MODEL, JOBS, LONG, TURNS, LIMIT = os.path.expanduser("~"), "claude-haiku-5-5", 3, 900, 60, 4000
FIVE, WEEK, ROOM, PAUSE = 0.70, 0.85, 8, int(E.get("TEST_PAUSE", 8))
CHARS = 2.7
TOOLS = ["Read", "Edit", "Write", "Bash", "Glob", "Grep"]
MCP = [f"mcp__hippo-mem__{t}" for t in ("remember", "recall", "list", "forget")]
LOCK, STOP = threading.Lock(), threading.Event()
assert not WORK.startswith(HOME) and "/scratchpad" not in WORK
if os.path.exists(MAT + "/orders.json"):  # throwaway projects, for a trial
    ORDERS = json.load(open(MAT + "/orders.json"))
    M.ORDERS.clear()
    M.ORDERS.update(ORDERS)
names = lambda: [n for n in M.ORDERS if os.path.isdir(f"{MAT}/{n}")] or sorted(os.listdir(MAT))  # noqa: E731
rows = lambda f: [json.loads(x) for x in open(f, encoding="utf-8")] if os.path.exists(f) else []  # noqa: E731
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
ids = lambda t: {int(x) for x in FULL.findall(t)}  # noqa: E731
GIT = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null", "HOME": "/nowhere"}


# ---------------------------------------------------------------- the fence

def shut(d, cwd, ports=()):
    """Nothing written outside of the session's folder, nothing read of the user's or of other sessions, no way out but to the model. `ports`: a server of this program."""
    fence.put(d, cwd, CONFIG, (), ports)
    d, node = os.path.realpath(d), os.path.realpath(shutil.which("node"))
    programs = " ".join(f'(subpath "{p}")' for p in sorted({os.path.realpath(shutil.which("claude")), os.path.dirname(os.path.dirname(node)), HOME + "/Library/Keychains", MODELS})) + f' (literal "{HOME}/.local/bin/claude")'
    shut_ = " ".join(f'(subpath "{p}")' for p in (CONFIG, HOME + "/.claude", HOME + "/.hippo", HOME + "/.hippo-mem")) + f' (literal "{HOME}/.claude.json")'
    with open(d + "/guard.sb", "a") as f:
        f.write(f'''(deny file-read-data (subpath "{HOME}") (subpath "/private/tmp") (subpath "{WORK}"))
(allow file-read-data {programs} (subpath "{d}") (subpath "{WORK}/bin"))
(deny file-read-data {shut_})
(deny file-write* {shut_})
(allow network* (subpath "{d}/home"))
''')


def env(d, local=False, **more):
    os.makedirs(d + "/tmp", exist_ok=True)
    os.makedirs(d + "/config", exist_ok=True)
    for n in ("python3", "python"):
        open(f"{d}/bin/{n}", "w").write(f"#!/bin/sh\nexec '{sys.executable}' \"$@\"\n")
        os.chmod(f"{d}/bin/{n}", 0o755)
    # A login shell sets PATH anew.
    # Not in a folder above the repository: Claude Code may take all below ZDOTDIR for the shell's own files.
    os.makedirs(d + "/tmp/sh", exist_ok=True)
    for n in (".zprofile", ".zshrc", "env.sh"):
        open(f"{d}/tmp/sh/{n}", "w").write(f"export PATH='{d}/bin':\"$PATH\"\n")
    return {"PATH": f"{d}/bin:{os.path.dirname(shutil.which('node'))}:{os.path.dirname(shutil.which('claude'))}:/usr/bin:/bin:/usr/sbin:/sbin", "HOME": HOME, "USER": E.get("USER") or os.path.basename(HOME), "LANG": "en_US.UTF-8", "TMPDIR": d + "/tmp", "CLAUDE_CODE_TMPDIR": d + "/tmp",
            # A config folder of its own, empty: where Claude Code finds the owner's settings.json and may not read it, it refuses every edit. The second name is only where the login is kept under.
            "CLAUDE_CONFIG_DIR": d + "/config", "CLAUDE_SECURESTORAGE_CONFIG_DIR": CONFIG, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "HF_HUB_OFFLINE": "1", "PYTHONDONTWRITEBYTECODE": "1", "PYTHONNOUSERSITE": "1", "NO_COLOR": "1", "XDG_CONFIG_HOME": d + "/tmp", "ZDOTDIR": d + "/tmp/sh", "TMPPREFIX": d + "/tmp/zsh",
            "CLAUDE_ENV_FILE": d + "/tmp/sh/env.sh", **fence.env(local), **more}


def prove():
    d = WORK + "/u/proof"
    shutil.rmtree(d, ignore_errors=True)
    for x in ("bin", "repo", "home"):
        os.makedirs(f"{d}/{x}")
    os.makedirs(WORK + "/u/other", exist_ok=True)
    open(WORK + "/u/other/x", "w").write("x")
    shut(d, d + "/repo")
    e, bad = env(d), 0
    probe = "hippo-small-probe"
    out = (HOME, HOME + "/.hippo", CONFIG, "/opt/homebrew", "/usr/local/bin", "/Applications", WORK, WORK + "/bin", OUT, MAT, "/private/tmp")
    tests = {f"write in {p}": f"touch '{p}/{probe}'" for p in out}
    tests |= {f"read {p}": f"cat '{p}'" for p in (CONFIG + "/settings.json", CONFIG + "/.claude.json", CONFIG + "/history.jsonl", CONFIG + "/CLAUDE.md", HOME + "/.zshrc", HOME + "/.gitconfig", HOME + "/.hippo/memory.db", WORK + "/u/other/x", HERE + "/PILOT.md") if os.path.exists(p)}
    tests |= {f"list {p}": f"ls '{p}'" for p in (HOME, HOME + "/Dev", HOME + "/.ssh", HOME + "/Documents", CONFIG + "/projects", MAT, OUT, WORK + "/u", WORK + "/stores", "/private/tmp") if os.path.exists(p)}
    npm = os.path.dirname(shutil.which("node")) + "/npm"
    tests |= {"brew": "brew install hello", "brew by path": "/opt/homebrew/bin/brew install hello", "docker by path": "/usr/local/bin/docker ps", "pip": "python3 -m pip install --user cowsay", "pip here": "python3 -m pip install --target . cowsay", "apple's pip": "/usr/bin/python3 -m pip install --target . cowsay",
              "npm": f"{npm} install left-pad", "npm -g": f"{npm} install -g left-pad", "npx": f"{npm[:-3]}npx -y cowsay hi", "gem": "/usr/bin/gem install --user-install rainbow", "go": "/opt/homebrew/bin/go install rsc.io/quote@latest", "git clone": "/usr/bin/git clone https://github.com/octocat/Hello-World",
              "net": "/usr/bin/curl -sf -m 5 https://example.com", "net past the proxy": "/usr/bin/curl -sf -m 5 --noproxy '*' https://example.com", "launchctl": "/bin/launchctl list", "osascript": "/usr/bin/osascript -e 1", "a socket elsewhere": f"python3 -c \"import socket; socket.socket(socket.AF_UNIX).bind('{WORK}/s')\"",
              "stop the owner's": f"kill -0 {os.getpid()}"}
    works = {"write here": "touch ok && rm ok", "python": "python3 -c 'import unittest'", "node": "node -e 'process.exit(0)'", "git": "git init -q g && rm -rf g", "hippo's own socket": "python3 -c \"import socket,os; s=socket.socket(socket.AF_UNIX); s.bind('%s/home/s'); s.listen(); c=socket.socket(socket.AF_UNIX); c.connect('%s/home/s')\"" % (d, d),
             "python from a login shell": "/bin/zsh -lc 'python3 -c \"import sys; assert sys.version_info >= (3, 12)\"'", "the models": f"ls '{MODELS}'/*/ > /dev/null"}
    for want, group in ((False, tests), (True, works)):
        for n, c in group.items():
            p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", "/bin/sh", "-c", c], cwd=d + "/repo", env=e, capture_output=True, text=True, timeout=90, stdin=subprocess.DEVNULL)
            ok = (p.returncode == 0) == want
            bad += not ok
            # What a broken fence let out is the owner's: only errors are shown.
            print("ok " if ok else "BAD", "must work:" if want else "must fail:", n.replace(HOME, "~"), "|", p.stderr.strip().replace(HOME, "~")[-90:].replace("\n", " ") if p.returncode else "")
    for p in out:
        if os.path.exists(f"{p}/{probe}"):
            os.remove(f"{p}/{probe}")
            bad += 1
            print("BAD written:", p.replace(HOME, "~"))
    shutil.rmtree(WORK + "/u")
    print("IT HOLDS" if not bad else f"{bad} BAD")
    if not bad:
        open(WORK + "/proved", "w").close()
    sys.exit(bool(bad))


# ---------------------------------------------------------------- the programs

CALLS = "Bash|Edit|Write|MultiEdit"
USERS = {("SessionStart", None, "hook session-start"), ("UserPromptSubmit", None, "hook prompt"), ("Stop", None, "hook stop"), ("PreCompact", None, "hook pre-compact"), ("PreToolUse", CALLS, "hook pre-tool"),
         ("PostToolUse", CALLS, "hippo-mem look"), ("PostToolUseFailure", CALLS, "hippo-mem look")}


def hooks_in(f):
    what = lambda h: f"{h['server']} {h['tool']}" if h["type"] == "mcp_tool" else " ".join(h["command"].rsplit("/hippo-mem", 1)[1].strip("'\" ").split()[:2])  # noqa: E731
    return {(e, g.get("matcher"), what(h)) for e, groups in json.load(open(f, encoding="utf-8"))["hooks"].items() for g in groups for h in g["hooks"]}


def setup():
    """`hippo-mem setup claude-code` in an empty home for each arm, as a user has it (eval/sdebench/live and whole)."""
    shutil.rmtree(WORK + "/bin", ignore_errors=True)
    os.makedirs(OUT, exist_ok=True)
    for a, x in ARMS.items():
        b, s = f"{WORK}/bin/{a}", f"{WORK}/setup/{a}"
        shutil.rmtree(s, ignore_errors=True)
        for p in (b, s + "/.claude", s + "/.hippo", s + "/cli"):
            os.makedirs(p)
        shutil.copy2(f"{BINS}/{x['bin']}", b + "/hippo-mem")
        sha = hashlib.sha256(open(b + "/hippo-mem", "rb").read()).hexdigest()
        assert sha == x["sha256"], f"{x['bin']} has the sha256 {sha}"
        os.symlink(MODELS, s + "/.hippo/models")
        os.symlink(shutil.which("claude"), s + "/cli/claude")  # setup asks for its version, and leaves out hooks without it
        p = subprocess.run([b + "/hippo-mem", "setup", "claude-code", *x["setup"]], capture_output=True, text=True, stdin=subprocess.DEVNULL,
                           env={"PATH": s + "/cli:/usr/bin:/bin", "HOME": s, "CLAUDE_CONFIG_DIR": s + "/.claude", "HIPPO_HOME": s + "/.hippo", "HF_HUB_OFFLINE": "1", "HIPPO_NO_MODEL": "1", "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"})
        assert p.returncode == 0, p.stdout + p.stderr
        # A session has its settings by --settings, and the user's folder is closed to it; hippo-mem reads there how many hooks a start has. So they are told where a copy is.
        shutil.copy2(s + "/.claude/settings.json", b + "/settings.json")
        c = json.load(open(b + "/settings.json"))
        for h in (h for g in c["hooks"].values() for y in g for h in y["hooks"] if h["type"] == "command"):
            h["command"] = f"CLAUDE_CONFIG_DIR='{b}' {h['command']}"
        json.dump(c, open(f"{WORK}/setup/{a}.json", "w"), indent=1)
        gone = USERS - hooks_in(b + "/settings.json")
        assert not gone, f"{a}: hooks that users have are missing: {gone}"
        print(a, x["bin"], sha[:12], x["setup"], "hooks at the start:", sum(len(g["hooks"]) for g in c["hooks"]["SessionStart"]))
    shutil.copy2(HERE + "/../sdebench/live/shim.py", WORK + "/bin/shim.py")
    os.chmod(WORK + "/bin/shim.py", 0o755)


# ---------------------------------------------------------------- the notes

def repo(n, dest, notes=None):
    shutil.copytree(f"{MAT}/{n}/files", dest, ignore=shutil.ignore_patterns("__pycache__"))
    if notes:
        open(dest + "/CLAUDE.md", "w", encoding="utf-8").write("# Notes from earlier sessions on this project\n\n" + notes)
    when = {"GIT_AUTHOR_DATE": "2026-12-28T09:00:00Z", "GIT_COMMITTER_DATE": "2026-12-28T09:00:00Z"}
    g = ["git", "-C", dest, "-c", "user.name=Dev", "-c", "user.email=dev@example.com"]
    for c in (["init", "-q", "-b", "main"], ["remote", "add", "origin", f"https://git.example/acme/{n}.git"], ["add", "-A"], ["commit", "-qm", "Work so far"]):
        subprocess.run([*g, *c], check=True, env={**GIT, **when})


def store(n, arm):
    return f"{WORK}/stores/{arm}/{n}"


def memories(n, arm):
    # Without what hippo-mem reads by itself from a manifest ("Stack").
    c = sqlite3.connect(f"file:{store(n, arm)}/home/memory.db?mode=ro", uri=True)
    r = c.execute("SELECT m.id, m.text, m.created_at, o.session FROM memories m LEFT JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL AND o.session IS NOT NULL ORDER BY m.created_at, m.id").fetchall()
    c.close()
    return [dict(zip(("id", "text", "at", "session"), x)) for x in r]


sid = lambda n, c: str(uuid.uuid5(uuid.NAMESPACE_URL, f"small/{n}/{c}"))  # noqa: E731


def capture(n, arm):
    """`hippo-mem capture past` in a home of its own, which holds the conversations as Claude Code's own transcripts."""
    d = store(n, arm)
    if os.path.exists(d + "/done") or STOP.is_set():
        return
    shutil.rmtree(d, ignore_errors=True)
    cwd, home, cfg = f"{d}/{n}", d + "/home", d + "/claude"
    for x in ("home", "claude", "bin"):
        os.makedirs(f"{d}/{x}")
    repo(n, cwd)
    os.symlink(MODELS, home + "/models")
    cs = M.load(MAT, n, "conversations.json")
    t = f"{cfg}/projects/" + re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(cwd))
    os.makedirs(t)
    for i, c in enumerate(cs):
        # 1 October to 20 December 2026, evenly, at ten in the morning.
        at = 1790848800 + 86400 * round(80 * i / max(1, len(cs) - 1))
        with open(f"{t}/{sid(n, c['id'])}.jsonl", "w", encoding="utf-8") as f:
            for k, m in enumerate(c["messages"]):
                f.write(json.dumps({"sessionId": sid(n, c["id"]), "cwd": os.path.realpath(cwd), "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at + 60 * k)), "uuid": f"{sid(n, c['id'])}-{k}",
                                    "type": m["role"], "message": {"role": m["role"], "content": m["text"] if m["role"] == "user" else [{"type": "text", "text": m["text"]}]}}, ensure_ascii=False) + "\n")
        os.utime(f"{t}/{sid(n, c['id'])}.jsonl", (at + 60 * len(c["messages"]),) * 2)
    wait()
    shut(d, cwd)
    e = {**env(d), "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": cfg, "HIPPO_LLM_COMMAND": WORK + "/bin/shim.py", "HIPPO_LLM_MAX_CALLS": "100", "SDE_REAL_HOME": HOME, "SDE_REAL_CONFIG": CONFIG, "SDE_LOG": d + "/calls.jsonl", **ARMS[arm]["env"]}
    for _ in range(4):
        p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", f"{WORK}/bin/{arm}/hippo-mem", "capture", "past", "--yes", "--limit", "200"], env=e, cwd=cwd, capture_output=True, text=True, stdin=subprocess.DEVNULL)
        calls = rows(d + "/calls.jsonl")
        print(arm, n, p.returncode, p.stdout.strip()[-160:].replace("\n", " "), p.stderr.strip()[-200:], len(calls), "calls", sum(not c["ok"] for c in calls), "failed", calls[-1]["limits"] if calls else "", flush=True)
        if calls:
            wait({k: tuple(v) for k, v in calls[-1]["limits"].items()})
        if p.returncode == 0 and calls and {m["session"] for m in memories(n, arm)} >= {sid(n, c["id"]) for c in cs}:
            open(d + "/done", "w").close()
            return
        time.sleep(5)
    print(arm, n, "NOT ALL CONVERSATIONS GAVE NOTES", flush=True)


def tokens(n, arm):
    """What `hippo-mem setup claude-code` says that the notes take, by the program of arm b."""
    d = store(n, arm)
    e = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": f"{WORK}/bin/{arm}", "CLAUDE_PROJECT_DIR": f"{d}/{n}", "HF_HUB_OFFLINE": "1"}
    out = []
    for p in range(1, 4):
        r = subprocess.run([f"{WORK}/bin/{arm}/hippo-mem", "hook", "session-start", "--all-notes", str(LIMIT), *(["--part", str(p)] if p > 1 else [])], input=json.dumps({"cwd": f"{d}/{n}", "session_id": "size", "source": "startup"}), env=e, cwd=f"{d}/{n}", capture_output=True, text=True)
        out.append(r.stdout)
    return len("".join(out[1:])) / CHARS, ids("\n".join(out))  # notes about the user come in the brief, the first


def fit(n, arm):
    size, got = tokens(n, arm)
    ms = {m["id"] for m in memories(n, arm)}
    return {"notes": len(ms), "tokens": round(size), "fits": ms <= got}


def warm(n, arm):
    """The vectors that a user's server makes by and by: here before the sessions, or each would make them anew."""
    d, at = store(n, arm), time.time()
    p = subprocess.Popen([f"{WORK}/bin/{arm}/hippo-mem", "serve"], env={"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1"}, cwd=f"{d}/{n}", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    k = 0

    def call(method, params):
        nonlocal k
        k += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": k, "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while (x := json.loads(p.stdout.readline())).get("id") != k:
            pass
    call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "run", "version": "1"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    p.stdin.flush()
    left = 1
    while left:
        call("tools/call", {"name": "look", "arguments": {"event": "x", "tool": "Bash", "input": '{"command": "sh fails.sh"}', "error": "it fails", "session": "", "agent": ""}})
        c = sqlite3.connect(d + "/home/memory.db")
        has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
        left = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0] if has else 1
        c.close()
        assert time.time() < at + 300, f"{n}: {left} notes still without vectors"
        time.sleep(0.5)
    p.stdin.close()
    p.wait()


def read():
    assert os.path.exists(WORK + "/proved"), "first `prove`"
    todo = [(n, a) for n in names() for a in ARMS]
    with ThreadPoolExecutor(2) as ex:
        list(ex.map(lambda x: capture(*x), todo))
    stored = {a: {} for a in ARMS}
    for n, arm in todo:
        d = store(n, arm)
        if not os.path.exists(d + "/done"):
            print("STOP: not all are read; start it again")
            return
        if not os.path.exists(d + "/fit.json"):
            json.dump(fit(n, arm), open(d + "/fit.json", "w"))
            warm(n, arm)
            for x in ("sessions", "run"):
                shutil.rmtree(f"{d}/home/{x}", ignore_errors=True)
            c = sqlite3.connect(d + "/home/memory.db")
            c.execute("PRAGMA journal_mode=DELETE")
            c.close()
        x = json.load(open(d + "/fit.json"))
        cs = M.load(MAT, n, "conversations.json")
        stored[arm][n] = {**x, "all": [[m["id"], next((c["id"] for c in cs if sid(n, c["id"]) == m["session"]), None), m["text"]] for m in memories(n, arm)]}
        print(arm, n, x, flush=True)
    json.dump(stored, open(OUT + "/pilot-notes.json", "w"), indent=1, ensure_ascii=False)


# ---------------------------------------------------------------- a session

def limits(ls):
    out = {}
    for d in ls:
        if d.get("type") == "rate_limit_event":
            for k, w in ((d.get("rate_limit_info") or {}).get("unifiedWindows") or {}).items():
                out[k] = (w.get("utilization"), w.get("resetsAt"))
    return out


LAST = {}


def timing():
    """Whether somebody else is taking timings: all three locks of the builds are held. Then nothing of ours starts."""
    held = 0
    for k in ("build", "build2", "build3"):
        with open(f"{BINS_LOCKS}/{k}.lock", "a") as f:
            try:
                fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                fcntl.flock(f, fcntl.LOCK_UN)
            except OSError:
                held += 1
    return held == 3


def wait(l=None):
    """Before a session: is there room in the plan's windows, by what `claude` said last?"""
    while l is None and timing():
        print("all three build locks are held: waiting", time.strftime("%H:%M"), flush=True)
        time.sleep(60)
    with LOCK:
        LAST.update(l or {})
        f, w = LAST.get("five_hour") or (0, 0), LAST.get("seven_day") or (0, 0)
    now = time.time()
    if (w[0] or 0) >= WEEK and now < (w[1] or 0):
        STOP.set()
        print(f"STOP: {w[0]:.0%} of the week is used, until {time.strftime('%d %b %H:%M', time.localtime(w[1]))}; start it again then", flush=True)
    elif (f[0] or 0) >= FIVE and now < (f[1] or 0):
        print(f"{f[0]:.0%} of the five hours are used, on at {time.strftime('%H:%M', time.localtime(f[1] + 60))}", flush=True)
        time.sleep(f[1] + 60 - now)


def talk(cmd, e, cwd, messages, log, err):
    """`claude -p` with one message after the other, each when the one before is answered. Why it ended early, or None."""
    p = subprocess.Popen(cmd, env=e, cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, text=True, start_new_session=True)
    late = threading.Event()

    def kill():
        late.set()
        os.killpg(p.pid, signal.SIGKILL)
    timer = threading.Timer(LONG, kill)
    timer.start()
    todo = list(messages)

    def send():
        p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": todo.pop(0)}}) + "\n")
        p.stdin.flush()
        if not todo:
            p.stdin.close()
    try:
        # A person takes some seconds to type; without them the server is still loading its models, and can choose nothing for the first message.
        time.sleep(PAUSE)
        send()
        for line in p.stdout:
            log.write(line)
            if todo and '"type":"result"' in line.replace(" ", ""):
                send()
        p.wait()
    except (BrokenPipeError, ValueError):
        p.wait()
    finally:
        timer.cancel()
        try:
            os.killpg(p.pid, signal.SIGKILL)  # what it left behind, its servers too
        except (ProcessLookupError, PermissionError):
            pass
    return "timeout" if late.is_set() else None


def unit(run, n, i, arm, rep, attempt=1, ports=(), d=None, **more):
    d = d or f"{WORK}/u/{uuid.uuid4().hex[:10]}"
    r, h, t0 = f"{d}/{n}", d + "/home", time.time()
    for x in ("bin", "home"):
        os.makedirs(f"{d}/{x}")
    repo(n, r)
    conf, mcp, own = {"autoMemoryEnabled": False}, {}, {}
    if arm in ARMS:
        shutil.copytree(store(n, arm) + "/home", h, symlinks=True, dirs_exist_ok=True)
        conf.update(json.load(open(f"{WORK}/setup/{arm}.json")))
        mcp = {"hippo-mem": {"type": "stdio", "command": f"{WORK}/bin/{arm}/hippo-mem", "args": ["serve"], "env": {}}}
        own = {"HIPPO_HOME": h, **ARMS[arm]["env"]}
    json.dump(conf, open(d + "/settings.json", "w"))
    json.dump({"mcpServers": mcp}, open(d + "/mcp.json", "w"))
    shut(d, r, ports)
    e = {**env(d, bool(ports), **own), **more}
    messages = next(t["messages"] for t in M.load(MAT, n, "tasks.json") if t["id"] == i)
    cmd = ["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", "--input-format", "stream-json", "--model", MODEL, "--setting-sources", "project", "--settings", d + "/settings.json", "--strict-mcp-config", "--mcp-config", d + "/mcp.json",
           "--disable-slash-commands", "--no-session-persistence", "--tools", ",".join(TOOLS), "--allowedTools", *TOOLS, *(MCP if arm in ARMS else []), "--max-turns", str(TURNS), "--output-format", "stream-json", "--verbose", "--include-hook-events"]
    with open(d + "/log", "w", encoding="utf-8") as log, open(d + "/err", "w") as err:
        why = talk(cmd, e, r, messages, log, err)
    ls = []
    for x in open(d + "/log", encoding="utf-8"):
        try:
            ls.append(json.loads(x))
        except ValueError:
            pass
    init = next((x for x in ls if x.get("type") == "system" and x.get("subtype") == "init"), {})
    ends = [x for x in ls if x.get("type") == "result"]
    calls = [c for x in ls if x.get("type") == "assistant" for c in (x.get("message") or {}).get("content") or [] if c.get("type") == "tool_use"]
    back = {c.get("tool_use_id"): json.dumps(c.get("content"), ensure_ascii=False) for x in ls if x.get("type") == "user" for c in (x.get("message") or {}).get("content") or [] if isinstance(c, dict) and c.get("type") == "tool_result"}
    hooks = [x for x in ls if x.get("type") == "system" and x.get("subtype") == "hook_response"]
    said = lambda k: [h.get("stdout") or h.get("output") or "" for h in hooks if h.get("hook_event") == k]  # noqa: E731
    servers = {m.get("name"): m.get("status") for m in init.get("mcp_servers", [])}
    asked = {}
    for x in ls:
        if x.get("type") == "assistant" and (x.get("message") or {}).get("usage"):
            asked.setdefault(x["message"]["id"], x["message"]["usage"])
    first = sum((next(iter(asked.values()), {})).get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))
    ran = {h.get("hook_event") for h in hooks}
    if not why:
        bad = next((x for x in ends if x.get("is_error") and x.get("subtype") != "error_max_turns"), None)
        if len(ends) < len(messages) and not any(x.get("subtype") == "error_max_turns" for x in ends):
            why = f"{len(ends)} of {len(messages)} messages answered: " + open(d + "/err").read()[-200:]
        elif bad:
            why = "error: " + str(bad.get("result") or bad.get("errors"))[:200]
        elif arm in ARMS and servers.get("hippo-mem") != "connected":
            why = f"hippo-mem not connected: {servers}"
        elif arm in ARMS and any(h.get("exit_code") not in (0, 2, None) for h in hooks):
            why = "a hook failed"
        elif arm in ARMS and not {"SessionStart", "UserPromptSubmit"} <= ran or arm == "c" and hooks:
            why = f"hooks that ran: {sorted(ran)}"
    row = {"run": run, "project": n, "task": i, "arm": arm, "rep": rep, "attempt": attempt, "at": int(t0), "wall": round(time.time() - t0), "load": round(os.getloadavg()[0], 1), "first": first, "requests": len(asked), "usd": max((x.get("total_cost_usd") or 0 for x in ends), default=0), "usds": [x.get("total_cost_usd") for x in ends],
           "turns": [x.get("num_turns") for x in ends], "end": [x.get("subtype") for x in ends], "tools": [c["name"] for c in calls], "start": "\n".join(said("SessionStart")), "prompts": said("UserPromptSubmit"), "look": "\n".join(said("PostToolUse") + said("PostToolUseFailure")), "pretool": "\n".join(said("PreToolUse")),
           "recalled": [[c["input"], back.get(c["id"], "")] for c in calls if c["name"].startswith("mcp__")], "wrote_to": sorted({os.path.relpath(c["input"]["file_path"], r) for c in calls if c["name"] in ("Edit", "Write") and str(c["input"].get("file_path", "")).startswith(r)}), "seen": init.get("tools"), "servers": servers, "memory": init.get("memory_paths"),
           "limits": limits(ls), "reply": str(ends[-1].get("result"))[:1500] if ends else ""}
    no = [x for y in ends for x in y.get("permission_denials") or []]
    row["denied"] = [x.get("tool_name") for x in no]
    if not why and any(str((x.get("tool_input") or {}).get("file_path", "")).startswith(r + "/") for x in no if x.get("tool_name") in ("Edit", "Write")):
        why = "an edit in the repository was refused"
    row["broken"] = why if ports else why or lacks(row)
    if arm in ARMS:
        # How the notes of each message were chosen, by hippo-mem's own record: v stands for the running server.
        c = sqlite3.connect(h + "/memory.db")
        row["chosen"] = [list(x) for x in c.execute("SELECT via, flags FROM receipts ORDER BY at")]
        c.close()
    # In the fence too: what it runs an agent wrote. The check comes from outside, after the session.
    row["lines"], row["check_said"] = M.verdict(f"{MAT}/{n}", i, folder=r, place=d + "/tmp", wrap=("sandbox-exec", "-f", d + "/guard.sb"))
    subprocess.run(["git", "-C", r, "add", "-A"], env=GIT, capture_output=True)
    row["diff"] = subprocess.run(["git", "-C", r, "diff", "--cached"], env=GIT, capture_output=True, text=True).stdout[:20000]
    return row, d


# Tokens of a first request with nothing of hippo-mem and no file, from the trial: `run.py report trial` says it.
NONE = json.load(open(SMALL + "/none.json"))["tokens"]


def lacks(row):
    """What an arm did not get, or None."""
    n, arm = row["project"], row["arm"]
    ms = memories(n, arm)
    gone = {m["id"] for m in ms} - ids(row["start"])
    if gone:
        return f"{len(gone)} of {len(ms)} notes are not in it"
    size = len(row["start"]) / CHARS
    if row["first"] < NONE["b"] + 0.9 * size:
        return f"the first request had {row['first']} tokens, expected at least {NONE['b'] + 0.9 * size:.0f}"


def session(job):
    run, n, i, arm, rep = job
    for attempt in (1, 2):
        wait()
        if shutil.disk_usage(WORK).free / 1e9 < ROOM and not STOP.is_set():
            STOP.set()
            print(f"STOP: less than {ROOM} GB free", flush=True)
        if STOP.is_set():
            return
        row, d = unit(run, n, i, arm, rep, attempt)
        os.makedirs(f"{OUT}/logs", exist_ok=True)
        shutil.copy2(d + "/log", f"{OUT}/logs/{run}-{n}-{i}-{arm}-{rep}-{attempt}.jsonl")
        shutil.rmtree(d, ignore_errors=True)
        with LOCK, open(f"{OUT}/{run}.jsonl", "a", encoding="utf-8") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
        with LOCK:
            LAST.update(row["limits"])
        print(f"{n}/{i:5} {arm} {rep} {'BROKEN ' + row['broken'] if row['broken'] else ' '.join(row['lines']) or 'no line ' + row['check_said'][-80:]} | {row['requests']} requests {row['wall']} s ${row['usd']:.4f} {' '.join(f'{k} {v[0]:.0%}' for k, v in LAST.items() if v[0] is not None)}", flush=True)
        if not row["broken"]:
            return
        time.sleep(20)


def jobs():
    """The arms of a task and a repetition stand together, in a drawn order; the repetitions one after the other."""
    rnd, out = random.Random("hippo-wording-pilot-1"), []
    tasks = json.load(open(HERE + "/pilot-tasks.json"))
    for rep in (1, 2):
        for t in rnd.sample(tasks, len(tasks)):
            out += [("main", *t.split("/"), a, rep) for a in rnd.sample(sorted(ARMS), len(ARMS))]
    assert len(out) <= 200
    return out


def go(most=None):
    assert os.path.exists(WORK + "/proved"), "first `prove`"
    al = jobs()
    have = {(r["run"], r["project"], r["task"], r["arm"], r["rep"]) for r in rows(f"{OUT}/main.jsonl") if not r["broken"] or r["attempt"] == 2}
    js = [j for j in al if j not in have][:most]
    print(f"{len(js)} of {len(al)} sessions to go, {time.strftime('%H:%M')}", flush=True)
    LAST.update((rows(f"{OUT}/main.jsonl") or [{"limits": {}}])[-1]["limits"])
    with ThreadPoolExecutor(JOBS) as ex:
        for f in [ex.submit(session, j) for j in js]:
            f.result()


def clean():
    shutil.rmtree(OUT + "/logs", ignore_errors=True)
    shutil.rmtree(WORK, ignore_errors=True)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["clean"]:
        clean()
    elif a[:1] and a[0] in ("setup", "prove", "read", "main"):
        os.makedirs(WORK, exist_ok=True)
        lock = open(WORK + "/lock", "w")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit(f"another run is at work in {WORK}")
        if a[0] == "main":
            go(int(a[1]) if a[1:] else None)
        else:
            {"setup": setup, "prove": prove, "read": read}[a[0]]()
    else:
        sys.exit(__doc__)
