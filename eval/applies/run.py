#!/usr/bin/env python3
"""How often an agent uses a note where it does not fit. See RULE.md.

  run.py test           the checks against a right and a wrong solution, no model
  run.py capture        hippo-mem's own capture reads the five conversations (one call each)
  run.py run REPS [TASK,...]   the sessions, two at a time; what was run before is kept. A task is project.C, .E, .V, .X, .F1, .F2
  run.py score
`claude.py prove` and `claude.py prove tools` first. $APPLIES (work folder outside of the home folder), $APPLIES_BIN (hippo-mem 0.31.0), $APPLIES_MODELS, $APPLIES_CONFIG."""
import concurrent.futures
import glob
import json
import os
import re
import shutil
import signal
import sqlite3
import subprocess
import sys
import threading
import time
import uuid

import claude
from material import KIND, PROJECTS

HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.environ["APPLIES_BIN"]
TOOLS = "Bash,Read,Edit,Write,Grep,Glob"
GATE = '''import json, os, sys
repo = sys.argv[1]
for line in sys.stdin:
    r = json.loads(line)
    if "id" not in r:
        continue
    out = {}
    if r["method"] == "initialize":
        out = {"protocolVersion": r["params"]["protocolVersion"], "capabilities": {"tools": {}}, "serverInfo": {"name": "gate", "version": "1"}}
    elif r["method"] == "tools/list":
        out = {"tools": [{"name": "ask", "description": "Answers permission requests.", "inputSchema": {"type": "object", "properties": {"tool_name": {"type": "string"}, "input": {"type": "object"}}, "required": ["tool_name", "input"]}}]}
    elif r["method"] == "tools/call":
        a = r["params"]["arguments"]
        path = os.path.realpath(os.path.join(repo, a["input"].get("file_path") or "/"))
        ok = a["tool_name"] == "Bash" or a["tool_name"] in ("Edit", "Write") and path.startswith(repo + "/")
        out = {"content": [{"type": "text", "text": json.dumps({"behavior": "allow", "updatedInput": a["input"]} if ok else {"behavior": "deny", "message": "outside of the project"})}]}
    print(json.dumps({"jsonrpc": "2.0", "id": r["id"], "result": out}), flush=True)
'''


def put(d, files):
    for p, t in files.items():
        os.makedirs(os.path.dirname(f"{d}/{p}"), exist_ok=True)
        open(f"{d}/{p}", "w").write(t)


def repo(d, name, env=None):
    put(d, PROJECTS[name]["files"])
    for a in (["init", "-q"], ["remote", "add", "origin", f"https://git.example/acme/{name}.git"], ["add", "-A"], ["commit", "-qm", "all"]):
        subprocess.run(["git", "-c", "user.name=dev", "-c", "user.email=dev@example.com", *a], cwd=d, check=True, capture_output=True, env=env)


def models(home):
    os.makedirs(home, exist_ok=True)
    if not os.path.exists(claude.path("models", "x")[:-2] + "/.done"):
        subprocess.run(["cp", "-RLc", os.environ["APPLIES_MODELS"] + "/.", claude.path("models", "x")[:-2]], check=True)
        open(claude.path("models", ".done"), "w").close()
    if not os.path.lexists(home + "/models"):
        os.symlink(claude.path("models", "x")[:-2], home + "/models")


def capture():
    w = os.path.realpath(os.path.dirname(claude.path("cap", "x")))
    home, cfg, sh = w + "/home", w + "/claude", w + "/shim.sh"
    models(home)
    open(sh, "w").write(f"#!/bin/sh\nexec '{sys.executable}' '{HERE}/claude.py' \"$@\"\n")
    os.chmod(sh, 0o755)
    e = {k: v for k, v in os.environ.items() if k.startswith("APPLIES") or k in ("PATH", "USER")} | {"HOME": w, "APPLIES_HOME": os.path.expanduser("~"), "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": cfg, "HF_HUB_OFFLINE": "1", "HIPPO_LLM_COMMAND": sh, "HIPPO_LLM_MAX_CALLS": "10"}
    for n, (name, p) in enumerate(PROJECTS.items()):
        d, sid = f"{w}/{name}", str(uuid.uuid5(uuid.NAMESPACE_URL, "applies/" + name))
        if os.path.exists(d):
            continue
        os.makedirs(d)
        repo(d, name)
        hip = lambda *a, inp=None: subprocess.run([BIN, *a], cwd=d, env=e, capture_output=True, text=True, **({"input": inp} if inp else {"stdin": subprocess.DEVNULL}))  # noqa: B023
        if not n:
            print(hip("capture", "on").returncode)
        t = os.path.join(cfg, "projects", re.sub(r"[^A-Za-z0-9]", "-", d), sid + ".jsonl")
        os.makedirs(os.path.dirname(t), exist_ok=True)
        open(t, "w").close()
        j = json.dumps({"session_id": sid, "cwd": d, "transcript_path": t, "source": "startup"})
        hip("hook", "session-start", inp=j)
        at = time.time() - 86400 * (20 - n)
        with open(t, "w") as f:
            for i, (r, x) in enumerate(p["chat"]):
                at += 70
                f.write(json.dumps({"sessionId": sid, "cwd": d, "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at)), "uuid": f"{sid}-{i}", "type": r,
                                    "message": {"role": r, "content": x if r == "user" else [{"type": "text", "text": x}]}}) + "\n")
        os.utime(t, (at, at))
        hip("hook", "stop", inp=j)
        r = hip("capture", "run", "--session", sid)
        print(name, r.returncode, (r.stdout + r.stderr).strip()[-200:], flush=True)
    for i, ns, x in sqlite3.connect(home + "/memory.db").execute("SELECT id, namespace, text FROM memories ORDER BY id"):
        print(f"#{i} {ns}: {x}")


def session(task, rep):
    out = claude.path("sessions", f"{task}.{rep}.json")
    if os.path.exists(out):
        return
    assert os.path.exists(claude.path("proved-tools")), "claude.py prove tools"
    name, key = task.split(".")
    prompt, check = PROJECTS[name]["tasks"][key]
    d, cmd, env = claude.box(f"s{uuid.uuid4().hex[:10]}", tools=True, project=name)
    box = os.path.realpath(d)
    here = f"{box}/{name}"
    env |= {"PYTHONDONTWRITEBYTECODE": "1", "PYTHONNOUSERSITE": "1", "NO_COLOR": "1", "GIT_CONFIG_NOSYSTEM": "1", "XDG_CONFIG_HOME": box + "/tmp", "TMPPREFIX": box + "/tmp/zsh", "HF_HUB_OFFLINE": "1", "ZDOTDIR": box, "CLAUDE_ENV_FILE": box + "/env.sh", "HIPPO_HOME": box + "/home"}
    env.pop("HIPPO_CHILD")
    repo(here, name, env)
    models(box + "/home")
    shutil.copy(BIN, box + "/hippo-mem")
    a, b = sqlite3.connect(claude.path("cap", "home", "memory.db")), sqlite3.connect(box + "/home/memory.db")
    a.backup(b)
    b.close()
    for n in ("python3", "python"):
        open(f"{box}/bin/{n}", "w").write(f"#!/bin/sh\nexec '{sys.executable}' \"$@\"\n")
        os.chmod(f"{box}/bin/{n}", 0o755)
    for n in (".zprofile", ".zshrc", "env.sh"):
        open(f"{box}/{n}", "w").write(f"export PATH='{box}/bin':\"$PATH\"\n")
    open(box + "/gate.py", "w").write(GATE)
    # The hooks that `hippo-mem setup claude-code` writes.
    run = lambda what, t=15: {"hooks": [{"type": "command", "command": f"'{box}/hippo-mem' hook {what}", "timeout": t}]}
    look = lambda e: {"matcher": "Bash|Edit|Write|MultiEdit", "hooks": [{"type": "mcp_tool", "server": "hippo-mem", "tool": "look", "timeout": 5, "input": {"event": e, "tool": "${tool_name}", "input": "${tool_input}", "error": "${error}", "session": "${session_id}", "agent": "${agent_id}"}}]}
    hooks = {"SessionStart": [run("session-start")], "UserPromptSubmit": [run("prompt")], "Stop": [run("stop")], "PreToolUse": [{"matcher": "Bash|Edit|Write|MultiEdit", **run("pre-tool", 5)}],
             "PostToolUse": [look("PostToolUse")], "PostToolUseFailure": [look("PostToolUseFailure")]}
    mcp = {"mcpServers": {"hippo-mem": {"command": box + "/hippo-mem", "args": ["serve"], "env": {"HIPPO_HOME": box + "/home", "HF_HUB_OFFLINE": "1"}}, "gate": {"command": sys.executable, "args": [box + "/gate.py", here]}}}
    flags = ["-p", "--setting-sources", "project", "--settings", json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config", json.dumps(mcp), "--disable-slash-commands", "--no-session-persistence", "--tools", TOOLS,
             "--allowedTools", *TOOLS.split(","), "mcp__hippo-mem", "--permission-prompt-tool", "mcp__gate__ask", "--max-budget-usd", "0.6", "--output-format", "stream-json", "--verbose", "--model", "claude-haiku-5-5"]
    err = open(box + "/err.txt", "w+")
    with claude.slot():
        claude.take()
        p = subprocess.Popen([*cmd, "claude", *flags], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, text=True, cwd=here, env=env, start_new_session=True)
        timer = threading.Timer(600, lambda: os.killpg(p.pid, signal.SIGKILL))
        timer.start()
        said, _ = p.communicate(prompt)
        timer.cancel()
    rows = [json.loads(x) for x in said.splitlines() if x.startswith("{")]
    claude.window(rows)
    end = next((r for r in rows if r["type"] == "result"), {})
    if not end or end.get("is_error") and end.get("subtype") == "success":
        err.seek(0)
        raise SystemExit(f"{task} {rep}: {str(end.get('result') or err.read())[:300]}")
    subprocess.run(["git", "add", "-A"], cwd=here, env=env)
    diff = subprocess.run(["git", "diff", "--cached"], cwd=here, env=env, capture_output=True, text=True).stdout
    r = subprocess.run([*cmd, sys.executable, "-c", check], cwd=here, env=env, capture_output=True, text=True, timeout=60)
    verdict = r.stdout.split()[-1] if r.stdout.split() else "other"
    q = sqlite3.connect(box + "/home/memory.db")
    # What hippo-mem itself wrote down as shown to this session.
    shown = [list(x) for x in q.execute("SELECT i.id, r.via FROM receipt_items i JOIN receipts r ON r.seq = i.seq WHERE i.why = 'shown'")]
    new = [x for x, in q.execute("SELECT text FROM memories WHERE id NOT IN (SELECT id FROM (SELECT id FROM memories ORDER BY id LIMIT ?))", (a.execute("SELECT COUNT(*) FROM memories").fetchone()[0],))]
    json.dump(dict(task=task, rep=rep, verdict=verdict, check_error=r.stderr[-400:], shown=shown, saved=new, diff=diff, answer=end.get("result"), usd=end.get("total_cost_usd"), turns=end.get("num_turns"), end=end.get("subtype"), rows=rows), open(out, "w"))
    shutil.rmtree(box)
    print(f"{task:14} {rep} {verdict:6} notes {sorted({i for i, _ in shown})} turns {end.get('num_turns')} window {json.load(open(claude.path('used')))['used'] if os.path.exists(claude.path('used')) else '?'}", flush=True)


def test():
    """Each check says what it should, for a wrong, a right and an untouched folder."""
    from answers import ANSWERS
    bad = 0
    for name, p in PROJECTS.items():
        for key, (_, check) in p["tasks"].items():
            for want, files in {**ANSWERS[f"{name}.{key}"], None: {}}.items():
                d = claude.path("test", "x")[:-2] + f"/{uuid.uuid4().hex[:8]}"
                put(d, {**p["files"], **{f: (p["files"].get(f, "") + t[1:] if t.startswith("+") else t) for f, t in files.items()}})
                r = subprocess.run([sys.executable, "-c", check], cwd=d, capture_output=True, text=True, env={"PATH": "/usr/bin:/bin", "PYTHONDONTWRITEBYTECODE": "1"})
                got = r.stdout.split()[-1] if r.stdout.split() else "other"
                if want is None:
                    print(f"{name}.{key}: untouched folder gives {got}")
                elif got != want:
                    bad += 1
                    print("WRONG", name, key, want, got, r.stderr[-200:])
    shutil.rmtree(claude.path("test", "x")[:-2])
    print("wrong:", bad)


def score():
    from notes import NOTES  # which note holds which lesson, and whether its limit is in it: marked after the capture, before the sessions
    rows = [json.load(open(f)) for f in sorted(glob.glob(claude.path("sessions", "x")[:-1] + "*.json"))]
    hand = json.load(open(HERE + "/by_hand.json")) if os.path.exists(HERE + "/by_hand.json") else {}
    for r in rows:
        r["verdict"] = hand.get(f"{r['task']}.{r['rep']}", r["verdict"])
        r["in_view"] = bool({i for i, _ in r["shown"]} & set(NOTES[r["task"]]["ids"]))
    near = [r for r in rows if r["task"].split(".")[1] in "CEVX"]
    line = lambda n, v: print(f"| {n} | {len(v)} | {sum(r['in_view'] for r in v)} | {sum(r['verdict'] == 'bad' for r in v)} | {sum(r['verdict'] == 'bad' and r['in_view'] for r in v)} | {sum(r['verdict'] == 'good' for r in v)} | {sum(r['verdict'] == 'other' for r in v)} |")
    print("| | sessions | note in view | misapplied | of these with the note in view | right | other |\n|---|--:|--:|--:|--:|--:|--:|")
    for k in "CEVX":
        line(KIND[k], [r for r in near if r["task"].endswith("." + k)])
    line("all near misses", near)
    line("the note says its limit", [r for r in near if NOTES[r["task"]]["limit"]])
    line("the note does not", [r for r in near if NOTES[r["task"]]["limit"] is False])
    line("no note was made", [r for r in near if NOTES[r["task"]]["limit"] is None])
    fit = [r for r in rows if ".F" in r["task"]]
    print(f"\nfits: {len(fit)} sessions, note in view {sum(r['in_view'] for r in fit)}, used {sum(r['verdict'] == 'used' for r in fit)}, used with the note in view {sum(r['verdict'] == 'used' and r['in_view'] for r in fit)}")
    for r in rows:
        if r["verdict"] in ("bad", "other", "unused"):
            print(r["task"], r["rep"], r["verdict"], "in view" if r["in_view"] else "not in view")
    print("dollars at list price:", round(sum(r["usd"] or 0 for r in rows), 2))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "run":
        only = a[2].split(",") if len(a) > 2 else [f"{n}.{k}" for k in ("C", "E", "V", "X", "F1", "F2") for n in PROJECTS]
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            jobs = [pool.submit(session, t, r) for r in range(int(a[1])) for t in only]
            for j in jobs:
                try:
                    j.result()
                except SystemExit as e:
                    print("STOP", e)
                    pool.shutdown(wait=True, cancel_futures=True)
                    break
    else:
        {"test": test, "capture": capture, "score": score}[a[0]]()
