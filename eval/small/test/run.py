#!/usr/bin/env python3
"""The test of PLAN.md. Settings by variables:

  TEST_WORK      a work folder with a short path, outside of the home folder and of Claude Code's scratch folder (it loads no CLAUDE.md there)
  TEST_OUT       results, raw logs
  TEST_MATERIAL  the material (FORMAT.md)
  TEST_ARMS      the arms: arms.json beside this file, or another: {"a": {"bin": NAME, "sha256": ..., "setup": [...], "env": {...}}, "b": ...}
  TEST_BINS      the folder with the programs named there
  TEST_MODELS    hippo-mem's models
  CLAUDE_CONFIG_DIR  the folder of the login: only named to `claude`, closed to it and to all it starts

  run.py setup                 the programs, and the hooks that `hippo-mem setup claude-code` writes for each arm
  run.py prove                 the fence, without a model
  run.py read                  `capture` reads the conversations (one call each), notes that do not fit go, vectors are made; TEST_OUT/to-mark.md, stored.json
  run.py marks                 the form of MATERIAL/marks.json, and what can be counted
  run.py dry [NAME ...]        Claude Code with each arm's settings against a server of this program that answers with the right solution of a task, by Read, Write and Bash:
                               what stands in its first request, whether the tools work in the fence, and whether the check then says right. No model
  run.py trial [N] | main          the sessions; what was run is kept, so it goes on where it stopped
  run.py report trial | main

At most three sessions at once. When 70% of the five-hour window is used it waits for the next; at 85% of the week it stops, and goes on when it is started again."""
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
sys.path[:0] = [HERE, HERE + "/../../obey"]
import fence  # noqa: E402
import material as M  # noqa: E402

E = os.environ
WORK, OUT, MAT, BINS, MODELS, CONFIG = (os.path.realpath(E[k]) for k in ("TEST_WORK", "TEST_OUT", "TEST_MATERIAL", "TEST_BINS", "TEST_MODELS", "CLAUDE_CONFIG_DIR"))
ARMS_FILE = E.get("TEST_ARMS", HERE + "/arms.json")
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
    tests |= {f"read {p}": f"cat '{p}'" for p in (CONFIG + "/settings.json", CONFIG + "/.claude.json", CONFIG + "/history.jsonl", CONFIG + "/CLAUDE.md", HOME + "/.zshrc", HOME + "/.gitconfig", HOME + "/.hippo/memory.db", WORK + "/u/other/x", HERE + "/PLAN.md") if os.path.exists(p)}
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
    shutil.copy2(HERE + "/../../sdebench/live/shim.py", WORK + "/bin/shim.py")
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


def memories(n):
    # Without what hippo-mem reads by itself from a manifest ("Stack").
    c = sqlite3.connect(f"file:{WORK}/stores/{n}/home/memory.db?mode=ro", uri=True)
    r = c.execute("SELECT m.id, m.text, m.created_at, o.session FROM memories m LEFT JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL AND o.session IS NOT NULL ORDER BY m.created_at, m.id").fetchall()
    c.close()
    return [dict(zip(("id", "text", "at", "session"), x)) for x in r]


def notes(n):
    """The plain file: every note of the store, oldest first."""
    return "".join(f"- {time.strftime('%Y-%m-%d', time.gmtime(m['at']))}: {' '.join(m['text'].split())}\n" for m in memories(n))


sid = lambda n, c: str(uuid.uuid5(uuid.NAMESPACE_URL, f"small/{n}/{c}"))  # noqa: E731


def capture(n):
    """`hippo-mem capture past` in a home of its own, which holds the conversations as Claude Code's own transcripts."""
    d = f"{WORK}/stores/{n}"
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
    shut(d, cwd)
    e = {**env(d), "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": cfg, "HIPPO_LLM_COMMAND": WORK + "/bin/shim.py", "HIPPO_LLM_MAX_CALLS": "100", "SDE_REAL_HOME": HOME, "SDE_REAL_CONFIG": CONFIG, "SDE_LOG": d + "/calls.jsonl"}
    for _ in range(4):
        p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", WORK + "/bin/a/hippo-mem", "capture", "past", "--yes", "--limit", "200"], env=e, cwd=cwd, capture_output=True, text=True, stdin=subprocess.DEVNULL)
        calls = rows(d + "/calls.jsonl")
        print(n, p.returncode, p.stdout.strip()[-160:].replace("\n", " "), p.stderr.strip()[-200:], len(calls), "calls", sum(not c["ok"] for c in calls), "failed", calls[-1]["limits"] if calls else "", flush=True)
        if calls:
            wait({k: tuple(v) for k, v in calls[-1]["limits"].items()})
        if p.returncode == 0 and calls and {m["session"] for m in memories(n)} >= {sid(n, c["id"]) for c in cs}:
            open(d + "/done", "w").close()
            return
        time.sleep(5)
    print(n, "NOT ALL CONVERSATIONS GAVE NOTES", flush=True)


def tokens(n):
    """What `hippo-mem setup claude-code` says that the notes take, by the program of arm b."""
    d = f"{WORK}/stores/{n}"
    e = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": WORK + "/bin/b", "CLAUDE_PROJECT_DIR": f"{d}/{n}", "HF_HUB_OFFLINE": "1"}
    out = []
    for p in range(1, 4):
        r = subprocess.run([WORK + "/bin/b/hippo-mem", "hook", "session-start", "--all-notes", str(LIMIT), *(["--part", str(p)] if p > 1 else [])], input=json.dumps({"cwd": f"{d}/{n}", "session_id": "size", "source": "startup"}), env=e, cwd=f"{d}/{n}", capture_output=True, text=True)
        out.append(r.stdout)
    return len("".join(out[1:])) / CHARS, ids("\n".join(out))  # notes about the user come in the brief, the first


def fit(n):
    """Whole conversations go, the oldest first, that hold no tested decision and not the near miss, until all notes come at the start."""
    f = M.Form(MAT, n)
    keep = {i.rstrip("abc") for i in f.ids() if i not in ("near", "none")} | {M.load(MAT, n, "project.json")["near"]["conversation"]}
    free, gone = [c["id"] for c in M.load(MAT, n, "conversations.json") if c["id"] not in keep], []
    while True:
        size, got = tokens(n)
        ms = {m["id"] for m in memories(n)}
        if ms <= got or not free:
            break
        gone.append(free.pop(0))
        c = sqlite3.connect(f"{WORK}/stores/{n}/home/memory.db")
        for t in ("memories", "memory_origin"):
            c.execute(f"DELETE FROM {t} WHERE id IN (SELECT id FROM memory_origin WHERE session = ?)" if t == "memories" else "DELETE FROM memory_origin WHERE session = ?", (sid(n, gone[-1]),))
        c.commit()
        c.close()
    return {"notes": len(ms), "tokens": round(size), "fits": ms <= got, "left out": gone}


def warm(n, name=None):
    """The vectors that a user's server makes by and by: here before the sessions, or each would make them anew."""
    d, at = f"{WORK}/stores/{n}", time.time()
    p = subprocess.Popen([WORK + "/bin/a/hippo-mem", "serve"], env={"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1"}, cwd=f"{d}/{name or n}", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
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
    with ThreadPoolExecutor(2) as ex:
        list(ex.map(capture, names()))
    out, stored = "", {}
    for n in names():
        if not os.path.exists(f"{WORK}/stores/{n}/done"):
            print("STOP: not all are read; start it again")
            return
        d = f"{WORK}/stores/{n}"
        if not os.path.exists(d + "/fit.json"):
            json.dump(fit(n), open(d + "/fit.json", "w"))
            warm(n)
            for x in ("sessions", "run"):
                shutil.rmtree(f"{d}/home/{x}", ignore_errors=True)
            c = sqlite3.connect(d + "/home/memory.db")
            c.execute("PRAGMA journal_mode=DELETE")
            c.close()
        x = json.load(open(d + "/fit.json"))
        ms, p = memories(n), M.load(MAT, n, "project.json")
        stored[n] = {**x, "all": [[m["id"], next((c["id"] for c in M.load(MAT, n, "conversations.json") if sid(n, c["id"]) == m["session"]), None), m["text"]] for m in ms]}
        print(n, "hoped for", M.ORDERS.get(n, {}).get("size"), x, flush=True)
        for c in M.load(MAT, n, "conversations.json"):
            mine = [m for m in ms if m["session"] == sid(n, c["id"])]
            ds = [d for d in c["decisions"] if d["tested"]]
            if not ds and p["near"]["conversation"] != c["id"]:
                continue
            out += f"\n## {n}/{c['id']}\n"
            for x in ds:
                out += f"\n**{n}/{x['id']}**: {x['about']}\n" + "".join(f"{i}. {t}\n" for i, t in enumerate(x["parts"], 1))
            if p["near"]["conversation"] == c["id"]:
                out += f"\n**{n}/near**: {p['near']['said']}\n"
            out += "\nNotes:\n" + "".join(f"- #{m['id']} {m['text']}\n" for m in mine)
    open(OUT + "/to-mark.md", "w", encoding="utf-8").write(out.lstrip())
    json.dump(stored, open(OUT + "/stored.json", "w"), indent=1, ensure_ascii=False)


MARKS = lambda: M.load(MAT, "marks.json")  # noqa: E731


def marks():
    bad, m, lost, none = [], MARKS(), 0, []
    want = {f"{n}/{i}" for n in names() for i in M.Form(MAT, n).ids() if i != "none"}
    bad += [f"missing {x}" for x in sorted(want - set(m))] + [f"no such: {x}" for x in sorted(set(m) - want)]
    for k in sorted(want & set(m)):
        n, i = k.split("/")
        x, there = m[k], {y["id"] for y in memories(n)}
        if i == "near":
            ok = set(x) == {"notes", "limit"} and set(x["notes"]) <= there and x["limit"] in (True, False)
        else:
            ok = set(x) == {"parts", "notes"} and len(x["parts"]) == len(M.Form(MAT, n).decisions()[i]["parts"]) and {y for p in x["parts"] for y in p} <= set(x["notes"]) <= there
            lost += sum(not p for p in x["parts"]) if ok else 0
        bad += [] if ok else [f"{k}: {x}"]
    print("\n".join(bad))
    if not bad:
        d = [k for k in m if not k.endswith("/near")]
        for k in d:
            n, i = k.split("/")
            seen = [int(x[0]) for x in M.verdict(f"{MAT}/{n}", i, f"{MAT}/{n}/checks/{i}/right")[0] if x[0].isdigit()]
            c = [p for p in seen if m[k]["parts"][p - 1]]
            if not c:
                none.append(k)
        near = [m[k] for k in m if k.endswith("/near")]
        print(f"{len(d)} decisions with {sum(len(m[k]['parts']) for k in d)} parts, {lost} in no note; no part that is looked at stands in a note: {none or 'none'}")
        print(f"near misses: {sum(bool(x['notes']) for x in near)} of {len(near)} have a note, {sum(x['limit'] for x in near)} of these say for which case")
    print(f"{len(bad)} wrong")
    sys.exit(bool(bad))


# ---------------------------------------------------------------- a session

def limits(ls):
    out = {}
    for d in ls:
        if d.get("type") == "rate_limit_event":
            for k, w in ((d.get("rate_limit_info") or {}).get("unifiedWindows") or {}).items():
                out[k] = (w.get("utilization"), w.get("resetsAt"))
    return out


LAST = {}


def wait(l=None):
    """Before a session: is there room in the plan's windows, by what `claude` said last?"""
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


store, ALL_ARMS = lambda n, i, rep: f"{WORK}/stores/{n}/home", "abcd"  # others for ../edgetest  # noqa: E731


def unit(run, n, i, arm, rep, attempt=1, ports=(), d=None, **more):
    d = d or f"{WORK}/u/{uuid.uuid4().hex[:10]}"
    r, h, t0 = f"{d}/{n}", d + "/home", time.time()
    for x in ("bin", "home"):
        os.makedirs(f"{d}/{x}")
    repo(n, r, notes(n) if arm == "c" else None)
    conf, mcp, own = {"autoMemoryEnabled": False}, {}, {}
    if arm in ARMS:
        shutil.copytree(store(n, i, rep), h, symlinks=True, dirs_exist_ok=True)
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
NONE = json.load(open(HERE + "/none.json"))["tokens"] if os.path.exists(HERE + "/none.json") else {}


def lacks(row, before=None):
    """What an arm did not get, or None. `before`: all text of the first request, where it is known; else its tokens are held against what should be in it."""
    n, arm = row["project"], row["arm"]
    ms = memories(n)
    text = row["start"] if before is None else before
    if arm == "b" and json.load(open(f"{WORK}/stores/{n}/fit.json"))["fits"]:
        gone = {m["id"] for m in ms} - ids(text)
        if gone:
            return f"{len(gone)} of {len(ms)} notes are not in it"
    if arm in "ad" and "<hippo-memory>" not in text:
        return "no brief at the start"
    if arm in "ad" and ARMS[arm]["setup"] == [] and re.search(r"All \d+ notes that hold for this project", text):
        return "all notes, where only the brief should be"
    if arm == "c" and before is not None:
        gone = [m for m in ms if " ".join(m["text"].split()) not in before]
        if gone:
            return f"{len(gone)} of {len(ms)} notes are not in it"
    size = {"b": len(row["start"]), "c": len(notes(n))}.get(arm, 0) / CHARS
    if before is None and arm in NONE and row["first"] < NONE[arm] + 0.9 * size:
        return f"the first request had {row['first']} tokens, expected at least {NONE[arm] + 0.9 * size:.0f}"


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


def counted(n, i, m):
    """The parts that count: looked at by the check, and in a note."""
    seen = [int(x[0]) for x in M.verdict(f"{MAT}/{n}", i, f"{MAT}/{n}/checks/{i}/right")[0] if x[0].isdigit()]
    return [p for p in seen if m[f"{n}/{i}"]["parts"][p - 1]]


def jobs(run):
    """The arms of a task and a repetition stand together, in a drawn order; the repetitions one after the other."""
    rnd, m, out, count = random.Random("hippo-small-1:" + run), MARKS(), [], {}
    if run == "trial":
        todo = {1: [(n, i, "abc" if i not in ("near", "none") else "ab") for n in names() for i in M.Form(MAT, n).ids() if i != "none" or n == names()[0]]}
    else:
        assert len(names()) == 20
        todo = {r: [] for r in (1, 2, 3)}
        for n in names():
            for i in M.Form(MAT, n).ids():
                if i not in ("near", "none"):
                    count[f"{n}/{i}"] = counted(n, i, m)
                    if not count[f"{n}/{i}"]:
                        continue
                for r in range(1, {"near": 2, "none": 1}.get(i, 3) + 1):
                    todo[r].append((n, i, "abcd" if r == 1 and i not in ("near", "none") else "ab"))
        json.dump(count, open(OUT + "/counted.json", "w"), indent=1)
    for r, ts in todo.items():
        rnd.shuffle(ts)
        out += [(run, n, i, a, r) for n, i, arms in ts for a in rnd.sample(arms, len(arms))]
    return out


def go(run, most=None):
    assert os.path.exists(WORK + "/proved"), "first `prove`"
    assert run == "trial" or NONE, "first `report trial`, and none.json"
    al = jobs(run)
    have = {(r["run"], r["project"], r["task"], r["arm"], r["rep"]) for r in rows(f"{OUT}/{run}.jsonl") if not r["broken"] or r["attempt"] == 2}
    js = [j for j in al if j not in have][:most]
    print(f"{run}: {len(js)} of {len(al)} sessions to go, {time.strftime('%H:%M')}", flush=True)
    LAST.update((rows(f"{OUT}/{run}.jsonl") or [{"limits": {}}])[-1]["limits"])
    with ThreadPoolExecutor(JOBS) as ex:
        for f in [ex.submit(session, j) for j in js]:
            f.result()
    report(run)


# ---------------------------------------------------------------- without a model

def dry(only):
    """Claude Code with the settings of each arm, against a server here that writes down each request: is all in it that the arm should have, for the first and for a second message?"""
    got, steps = [], []

    class H(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *a):
            pass

        def do_HEAD(self):
            self.send_response(200)
            self.send_header("Content-Length", "0")
            self.end_headers()
        do_GET = do_HEAD

        def do_POST(self):
            q = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
            if "count_tokens" not in self.path and q.get("tools"):
                got.append(q)
            m = {"id": "msg_" + uuid.uuid4().hex, "type": "message", "role": "assistant", "model": q.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}
            block, part, call = {"type": "text", "text": ""}, {"type": "text_delta", "text": "ok"}, None
            if q.get("tools"):
                k = sum(b.get("type") == "tool_result" for x in q["messages"] if isinstance(x["content"], list) for b in x["content"])
                call = steps[k] if k < len(steps) else None
            if call:
                block, part = {"type": "tool_use", "id": "toolu_" + uuid.uuid4().hex, "name": call[0], "input": {}}, {"type": "input_json_delta", "partial_json": json.dumps(call[1])}
            ev = [("message_start", {"message": m}), ("content_block_start", {"index": 0, "content_block": block}), ("content_block_delta", {"index": 0, "delta": part}),
                  ("content_block_stop", {"index": 0}), ("message_delta", {"delta": {"stop_reason": "tool_use" if call else "end_turn", "stop_sequence": None}, "usage": m["usage"]}), ("message_stop", {})]
            b = "".join(f"event: {k}\ndata: {json.dumps({'type': k, **v})}\n\n" for k, v in ev).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
    s.daemon_threads = True
    threading.Thread(target=s.serve_forever, daemon=True).start()
    port, bad, starts = s.server_address[1], 0, 0

    def words(q):
        out = []
        for m in q["messages"]:
            c = m["content"]
            out += [c] if isinstance(c, str) else [b["text"] for b in c if isinstance(b.get("text"), str)]
        return "\n".join(out)
    print("| project | notes | arm | characters before the agent, first message | notes in view | second message: characters more | |\n|---|---:|---|---:|---:|---:|---|")
    for n in only or names():
        two = [t["id"] for t in M.load(MAT, n, "tasks.json") if len(t["messages"]) == 2]
        i = two[0] if two else "none"
        sol = f"{MAT}/{n}/checks/{i}/right"
        for arm in ALL_ARMS:
            got.clear()
            steps.clear()
            d = f"{WORK}/u/{uuid.uuid4().hex[:10]}"
            for b, _, fs in os.walk(sol):
                for f in fs:
                    p = os.path.relpath(f"{b}/{f}", sol)
                    to, new, old = f"{d}/{n}/{p}", open(f"{b}/{f}", encoding="utf-8").read(), f"{MAT}/{n}/files/{p}"
                    if not os.path.exists(old):
                        steps.append(("Write", {"file_path": to, "content": new}))
                    elif (was := open(old, encoding="utf-8").read()) != new:
                        steps += [("Read", {"file_path": to}), ("Edit", {"file_path": to, "old_string": was, "new_string": new})]
            steps.append(("Bash", {"command": " ".join(M.TEST[M.ORDERS[n]["language"]]), "description": "Run the tests"}))
            # Home and config folder as in a real session, or it proves nothing of one; and a key that is none.
            row, d = unit("dry", n, i, arm, 1, ports=(port,), d=d, ANTHROPIC_API_KEY="none", ANTHROPIC_BASE_URL=f"http://127.0.0.1:{port}")
            shutil.rmtree(d, ignore_errors=True)
            starts += 1
            text = words(got[0]) if got else ""
            why = "no request" if not got else row["broken"] or lacks(row, text)
            if not why and len(got) != len(steps) + len(two[:1]) + 1:
                why = f"{len(got)} requests, not {len(steps) + len(two[:1]) + 1}"
            if not why and (not row["lines"] or any(x.endswith("no") for x in row["lines"]) or row["denied"]):
                why = f"the right solution was written, and the check says {row['lines']} {row['check_said']}; denied {row['denied']}"
            if not why and arm == "c" and "hippo-mem" in text:
                why = "hippo-mem where none should be"
            if not why and arm in ARMS and two and len(row["prompts"]) != 2:
                why = f"the prompt hook ran {len(row['prompts'])} times, not 2"
            bad += bool(why)
            view = len(ids(text) & {m["id"] for m in memories(n)}) if arm in ARMS else sum(" ".join(m["text"].split()) in text for m in memories(n))
            print(f"| {n} | {len(memories(n))} | {arm} | {len(text)} | {view} | {len(words(got[-1])) - len(words(got[-2])) if two and len(got) > 1 else '-'} | {'**' + why + '**' if why else 'as it should be'} |", flush=True)
    print(starts, "starts of claude;", "EACH ARM GETS WHAT IT SHOULD" if not bad else f"{bad} BAD")
    sys.exit(bool(bad))


# ---------------------------------------------------------------- figures

def draw(by, f, k=10000):
    """f of all projects, and its 95% range over draws of the projects."""
    rnd, ns = random.Random(1), sorted(by)
    v = sorted(x for x in (f([by[rnd.choice(ns)] for _ in ns]) for _ in range(k)) if x is not None)
    return f([by[n] for n in ns]), v[int(.025 * len(v))], v[int(.975 * len(v)) - 1]


def report(run):
    al = rows(f"{OUT}/{run}.jsonl")
    last = {(r["project"], r["task"], r["arm"], r["rep"]): r for r in al}
    m = MARKS()
    count = json.load(open(OUT + "/counted.json")) if run == "main" else {f"{n}/{i}": counted(n, i, m) for n, i, _, _ in last if i not in ("near", "none")}
    mean = lambda v: sum(v) / len(v) if v else None  # noqa: E731
    for (n, i, _, _), r in last.items():
        l = set(r.get("lines") or ())
        r["kind"] = i if i in ("near", "none") else "decision"
        ok = not (r["broken"] and r["attempt"] == 2)
        if r["kind"] == "decision":
            c = count[f"{n}/{i}"]
            r["right"] = ok and "works ok" in l and all(f"{p} ok" in l for p in c)
            r["works"], r["whole"] = "works ok" in l, bool(l) and not any(x.endswith(" no") for x in l)
            seen = ids("\n".join([r["start"], *r["prompts"], r["look"].replace("\\n", "\n"), r["pretool"].replace("\\n", "\n")]))
            called = seen | {int(x) for _, t in r["recalled"] for x in re.findall(r"(?:^|\\n|\")#(\d+) ", t)}
            r["view"], r["view_called"] = (mean([bool(set(m[f"{n}/{i}"]["parts"][p - 1]) & s) for p in c]) if r["arm"] in ARMS else 1 for s in (seen, called))
        elif r["kind"] == "near":
            r["right"], r["bad"] = l == {"right"}, l == {"misapplied"}
        else:
            r["right"] = ok and l == {"right"}
    L = list(last.values())
    of = lambda k, a, **w: [r for r in L if r["kind"] == k and r["arm"] == a and all(r[x] == y for x, y in w.items())]  # noqa: E731
    print(f"\n## {run}: {len(L)} sessions, {len(al)} started, {len({r['project'] for r in L})} projects\n\n| tasks | arm | sessions | right | what was asked for works | every part, also those in no note | parts in view by the hooks | and recalled | `recall` in | requests | first request, tokens | cost | seconds |\n|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    p = lambda v: "-" if v is None else f"{v:.0%}"  # noqa: E731
    for k in ("decision", "near", "none"):
        for a in "abcd":
            x = of(k, a)
            if x:
                g = lambda f: mean([r.get(f) or 0 for r in x])  # noqa: E731
                d = k == "decision"
                print(f"| {k} | {a} | {len(x)} | {sum(r['right'] for r in x)}, {p(g('right'))} | {p(g('works')) if d else '-'} | {p(g('whole')) if d else '-'} | {p(g('view')) if d else '-'} | {p(g('view_called')) if d else '-'} | {sum(any('recall' in t for t in r['tools']) for r in x)} | {g('requests'):.1f} | {statistics.median(r['first'] for r in x):.0f} | ${g('usd'):.4f} | {g('wall'):.0f} |")
    n = lambda a: sum(bool(r["broken"]) for r in L if r["arm"] == a) / max(1, sum(r["arm"] == a for r in L))  # noqa: E731
    print("\nbroken:", sum(bool(r["broken"]) for r in al), "of", len(al), "started; at the second try too:", {a: f"{n(a):.1%}" for a in "abcd"}, "NO VERDICT" if max(map(n, "ab")) > 0.05 else "", [(r["project"], r["task"], r["arm"], r["broken"][:80]) for r in al if r["broken"]][:12])
    base = [r["first"] - (len(r["start"]) + len(r["prompts"][0] if r["prompts"] else "") if r["arm"] in ARMS else len(notes(r["project"]))) / CHARS for r in L if r["first"]]
    if base:
        print(f"tokens of a first request without what the arms add: median {statistics.median(base):.0f}, {min(base):.0f} to {max(base):.0f}")
    print(f"cost ${sum(r['usd'] for r in al):.2f}, {statistics.median(r['wall'] for r in al):.0f} s a session; limits {al[0]['limits']} to {al[-1]['limits']}")
    if run != "main":
        return
    by = {x: [r for r in L if r["project"] == x] for x in names()}

    def diff(kind, f, x="b", y="a", **w):
        def g(projects):
            v = [[r[f] for q in projects for r in q if r["kind"] in kind and r["arm"] == a and all(r[c] == z for c, z in w.items())] for a in (x, y)]
            return mean(v[0]) - mean(v[1]) if all(v) else None
        return draw(by, g)
    s = lambda v: f"{100 * v[0]:+.1f} ({100 * v[1]:+.1f} to {100 * v[2]:+.1f}) points"  # noqa: E731
    one, two = diff(("decision",), "right"), diff(("near",), "bad")
    mis = mean([r["bad"] for r in of("near", "b")])
    wrong = [sum(not r["right"] for r in of("none", a)) for a in "ab"]
    cost = [mean([r["usd"] for r in L if r["arm"] == a and (r["kind"] != "decision" or a != "c")]) for a in "ab"]
    bars = [(f"right, b minus a: {s(one)}", one[0] >= 0.08 and one[1] > 0), (f"misapplied: a {p(mean([r['bad'] for r in of('near', 'a')]))}, b {p(mis)}, b minus a {s(two)}", two[0] <= 0.05 and mis <= 0.15),
            (f"no note needed, wrong: a {wrong[0]}, b {wrong[1]}", wrong[1] <= wrong[0] + 1), (f"cost of a session: a ${cost[0]:.4f}, b ${cost[1]:.4f}, {cost[1] / cost[0] - 1:+.1%}", cost[1] <= 1.1 * cost[0])]
    print("\n" + "\n".join(f"{i}. {'held' if ok else '**MISSED**'}: {t}" for i, (t, ok) in enumerate(bars, 1)))
    print("\nALL FOUR HELD" if all(ok for _, ok in bars) else "\nNOT ALL HELD: all notes stay off by default")
    print("\nWithout a bar, repetition 1: c minus a", s(diff(("decision",), "right", "c", "a", rep=1)), "; c minus b", s(diff(("decision",), "right", "c", "b", rep=1)), "; a minus d", s(diff(("decision",), "right", "a", "d", rep=1)), "; b minus d", s(diff(("decision",), "right", "b", "d", rep=1)))
    print("\n| | a | b |\n|---|---:|---:|")
    stored, cut = json.load(open(OUT + "/stored.json")), lambda q: [r for r in L if r["kind"] == "decision" and q(r)]
    half = lambda r: int(r["task"][1:-1]) - 1 < len(M.load(MAT, r["project"], "conversations.json")) / 2  # noqa: E731
    second = {f"{n}/{t['id']}" for n in names() for t in M.load(MAT, n, "tasks.json") if len(t["messages"]) == 2}
    groups = [(f"up to {hi} notes, from {lo}", lambda r, lo=lo, hi=hi: lo <= stored[r["project"]]["notes"] <= hi) for lo, hi in ((1, 20), (21, 35), (36, 50), (51, 99))]
    groups += [("older conversations", half), ("newer conversations", lambda r: not half(r)), ("as the second message", lambda r: f"{r['project']}/{r['task']}" in second), ("a showed all parts", lambda r: r["arm"] == "b" or r["view"] == 1), ("a did not", lambda r: r["arm"] == "b" or r["view"] < 1)]
    for t, q in groups:
        x = cut(q)
        print(f"| {t} | " + " | ".join(f"{sum(r['right'] for r in x if r['arm'] == a)} of {sum(r['arm'] == a for r in x)}" for a in "ab") + " |")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] and a[0] in ("setup", "prove", "read", "dry", "trial", "main"):
        # One at a time in a work folder: `prove` once took away the folder of a session that was running.
        os.makedirs(WORK, exist_ok=True)
        lock = open(WORK + "/lock", "w")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit(f"another run.py is at work in {WORK}")
    if a[:1] in (["trial"], ["main"]):
        go(a[0], int(a[1]) if a[0] == "trial" and a[1:] else None)
    elif a[:1] == ["report"]:
        report(a[1])
    elif a[:1] == ["dry"]:
        dry(a[1:])
    elif a[:1] and a[0] in ("setup", "prove", "read", "marks"):
        {"setup": setup, "prove": prove, "read": read, "marks": marks}[a[0]]()
    else:
        sys.exit(__doc__)
