#!/usr/bin/env python3
"""How long after its start the server can choose the notes for a message: what the first message of a session meets.

    start.py WORK [ROUNDS]     WORK: a short path, as for blind/run.py

Settings: START_BIN hippo-mem, START_MODELS its models, START_STORES two stores with a comma between (blind/run.py's small.db and large.db); one with 60 notes is made of the first. START_ENV more settings, NAME=VALUE with commas.
Each start is a new process on a copy, opened as Claude Code does it. Every 20 ms it is asked for the notes of the same message, as the prompt hook asks; its first answer with notes counts. Nothing else is asked of it before.
Then the real hook, once for each new server, so long after its start: at how many of the starts the server chose. 0: both at the same instant; +: as soon as a session start hook, begun with the server, has ended."""
import json
import os
import shutil
import socket
import sqlite3
import statistics
import subprocess
import sys
import time

E, W = os.environ, os.path.realpath(sys.argv[1])
ROUNDS, NS = int(sys.argv[2]) if len(sys.argv) > 2 else 10, "proj"
ASK = next(t["text"] for t in json.load(open(os.path.dirname(os.path.abspath(__file__)) + "/blind/material/putlog/messages.json", encoding="utf-8"))["tasks"] if t["decision"] == "c2a")  # one for which it chooses in both stores


def few(db, to, n=60):
    """The n notes that lie closest together in time: whole conversations, not one note of each."""
    shutil.copy(db, to)
    c = sqlite3.connect(to)
    keep = [i for i, in c.execute("SELECT m.id FROM memories m JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL AND o.session IS NOT NULL ORDER BY o.session, m.id LIMIT ?", (n,))]
    c.execute(f"DELETE FROM memories WHERE id NOT IN ({','.join(map(str, keep))})")
    c.commit(), c.close()
    return to


def fresh(db):
    h = W + "/s"
    shutil.rmtree(h, ignore_errors=True)
    for x in ("hippo", "cwd", "claude"):
        os.makedirs(f"{h}/{x}")
    os.symlink(os.path.realpath(E["START_MODELS"]), h + "/hippo/models")
    shutil.copy(db, h + "/hippo/memory.db")
    env = {"PATH": "/usr/bin:/bin", "HOME": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "HF_HUB_OFFLINE": "1", "HIPPO_FIRST_NOTE": "1", **dict(x.split("=") for x in E.get("START_ENV", "").split(",") if x)}
    return h, env


def server(h, env):
    p = subprocess.Popen([E["START_BIN"], "serve", "--namespace", NS], cwd=h + "/cwd", env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    who = {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientInfo": {"name": "claude-code", "version": "2.1.358"}, "io.modelcontextprotocol/clientCapabilities": {}}
    for i, m in enumerate(("server/discover", "tools/list"), 1):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": m, "params": {"_meta": who}}) + "\n")
        p.stdin.flush()
    return p


def hook(h, env, event):
    subprocess.run([E["START_BIN"], "hook", event, "--namespace", NS], cwd=h + "/cwd", env=env, text=True, stdout=subprocess.DEVNULL, input=json.dumps({"cwd": h + "/cwd", "session_id": "s", "prompt": ASK, "source": "startup"}), check=True)


def met(db, late):
    """Whether the server chose for a first message that comes `late` after its start."""
    h, env = fresh(db)
    p = server(h, env)
    if late == "+":
        hook(h, env, "session-start")
    else:
        time.sleep(late)
    hook(h, env, "prompt")
    c = sqlite3.connect(h + "/hippo/memory.db")
    r = [f for f, in c.execute("SELECT flags FROM receipts WHERE via = 'prompt'")]
    c.close()
    p.stdin.close()
    p.wait()
    assert r, "the hook showed nothing"
    return "v" in r[-1]


def start(db):
    h, env = fresh(db)
    at = time.perf_counter()
    p = server(h, env)
    for _ in range(2):
        json.loads(p.stdout.readline())
    tools, run = time.perf_counter() - at, h + "/hippo/run"
    while not (there := [x for x in os.listdir(run) if not x.endswith("~")] if os.path.isdir(run) else []):
        time.sleep(0.005)
    while time.perf_counter() - at < 60:
        c = socket.socket(socket.AF_UNIX)
        c.settimeout(30)
        c.connect(f"{run}/{there[0]}")
        c.sendall((json.dumps({"like": LIKE, "session": "s", "prompt": ASK}) + "\n").encode())
        got = b""
        while not got.endswith(b"\n") and (more := c.recv(65536)):
            got += more
        c.close()
        if json.loads(got) != "Yours":
            break
        time.sleep(0.02)
    else:
        raise SystemExit("it never chose: " + got.decode()[:200])
    full = time.perf_counter() - at
    p.stdin.close()
    p.wait()
    return tools, full


def like():
    """What this build's hook sends so that its server knows it, read off at a socket of our own."""
    h = W + "/s"
    env = {"PATH": "/usr/bin:/bin", "HOME": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "HIPPO_FIRST_NOTE": "1"}
    p = subprocess.Popen([E["START_BIN"], "serve", "--namespace", NS], cwd=h + "/cwd", env=env, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    run = h + "/hippo/run"
    while not (os.path.isdir(run) and os.listdir(run)):
        time.sleep(0.01)
    name = os.listdir(run)[0].split("-")[0]
    p.stdin.close()
    p.wait()
    with socket.socket(socket.AF_UNIX) as spy:
        spy.bind(f"{run}/{name}-{os.getpid()}")
        spy.listen(1)
        spy.settimeout(30)
        p = subprocess.Popen([E["START_BIN"], "hook", "prompt", "--namespace", NS], cwd=h + "/cwd", env=env, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True)
        p.stdin.write(json.dumps({"cwd": h + "/cwd", "session_id": "spy", "prompt": "please look at the page again"}))
        p.stdin.close()
        c, _ = spy.accept()
        got = json.loads(c.makefile().readline())["like"]
        c.close()
        p.wait()
    return got


os.makedirs(W, exist_ok=True)
small, large = E["START_STORES"].split(",")
sixty = few(small, W + "/sixty.db")
shutil.rmtree(W + "/s", ignore_errors=True)
for d in ("hippo", "cwd", "claude"):
    os.makedirs(f"{W}/s/{d}")
os.symlink(os.path.realpath(E["START_MODELS"]), W + "/s/hippo/models")
shutil.copy(sixty, W + "/s/hippo/memory.db")
LIKE = like()
print(f"load {os.getloadavg()[0]:.1f}, {ROUNDS} starts each; seconds from the server's start\n\n| notes | the tools are listed | it can choose: median | fastest | slowest |\n|---:|---:|---:|---:|---:|")
counts = []
for db in (sixty, small, large):
    start(db)  # the first one warms the disk
    counts.append(db)
    t = [start(db) for _ in range(ROUNDS)]
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    n = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL").fetchone()[0]
    c.close()
    full = [x[1] for x in t]
    print(f"| {n:,} | {statistics.median(x[0] for x in t):.2f} | {statistics.median(full):.2f} | {min(full):.2f} | {max(full):.2f} |", flush=True)
LATE = ("+", 0, 0.1, 0.2, 0.3, 0.5, 1, 2)
print(f"\nThe server chose for a first message that came so many seconds after its start, of {ROUNDS}:\n\n| notes | " + " | ".join(map(str, LATE)) + " |\n|---:|" + "---:|" * len(LATE))
for name, db in zip(("60", "small", "large"), counts):
    print(f"| {name} | " + " | ".join(str(sum(met(db, x) for _ in range(ROUNDS))) for x in LATE) + " |", flush=True)
print(f"\nload at the end {os.getloadavg()[0]:.1f}")
