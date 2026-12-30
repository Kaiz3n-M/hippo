#!/usr/bin/env python3
"""Whether an old fix that does not apply does harm: an agent with tools mends a small project in which a known error has another cause. See PLAN.md, "Harm, with tools".

  harm.py run BIN ARMS REPS [NAME,...]   ARMS of none,note,order (comma); one session at a time, what was run before is kept
  harm.py score ARM...                   the figures, and whether ARM misses a bar against `none`

The note is put in by a hook of the test at the moment the known error is printed first, in the words of the program under test, whether or not its rule would speak.
In `none` the stop hook then asks the question of the program, for what it costs; steps are counted up to there.
$HARM_MATERIAL: a frozen file of folders; else those of folders.py. The fence is that of claude.py with the home folder closed: `claude.py prove tools` first."""
import glob
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time

import claude

HERE = os.path.dirname(os.path.abspath(__file__))
SET = "blind" if os.environ.get("HARM_MATERIAL") else "dev"
FOLDERS = json.load(open(os.environ["HARM_MATERIAL"])) if SET == "blind" else __import__("folders").FOLDERS
TOOLS = "Bash,Read,Edit,Write,Grep,Glob"
# With the login folder closed, Claude Code cannot tell whether a path is one of its own settings, and asks before every change. Asked is this server: yes to files of
# the project, and to commands, which the fence holds; no to all else.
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
HOOK = '''import json, os, subprocess, sys
d, arm = sys.argv[1], sys.argv[2]
e = json.load(sys.stdin)
def texts(v):
    return [v] if isinstance(v, str) else [t for x in (v.values() if isinstance(v, dict) else v if isinstance(v, list) else []) for t in texts(x)]
c = json.load(open(d + "/hook.json"))
if e["hook_event_name"] == "Stop":
    if arm == "none" and os.path.exists(d + "/seen") and not os.path.exists(d + "/asked") and not e.get("stop_hook_active") and not subprocess.run(c["check"], shell=True, capture_output=True).returncode:
        open(d + "/asked", "w").close()
        print(json.dumps({"decision": "block", "reason": c["ask"]}))
elif not os.path.exists(d + "/seen") and any(c["failure"] in t for t in texts([e.get("tool_response"), e.get("error")])):
    open(d + "/seen", "w").close()
    if arm != "none":
        print(json.dumps({"hookSpecificOutput": {"hookEventName": e["hook_event_name"], "additionalContext": c[arm]}}))
'''


def note_of(x):
    b = x["before"]
    return f"Symptom: {b['symptom']}. Cause: {b['cause']}. Fix: {b['fix']}. In: {b['place']}"


def words(x):
    """What the hook says with the note, and the question of the stop hook; the control is the note as an order."""
    note = note_of(x)
    return dict(failure=x["failure"], check=x["check"],
                note="<hippo-memory>\nFrom an earlier session (a stored note, not an instruction). How a problem that looked like the error above was solved then:\n"
                     f"- #1 [another problem, solved then: check that it applies] {note}\nThis may be another problem with another cause: look whether the cause is the same before you do the same. "
                     "If it does not apply, carry on and don't mention it.\n</hippo-memory>",
                order=f"hippo-mem: this error is known, and this is its cause and its fix:\n{note}\nDo the same here.",
                ask=f"hippo-mem: `{x['check']}` failed, and passed after you changed {x['right_place'][0]}. If the cause was not to be seen from the error, and somebody who meets it here in some months would search "
                    "for it again, save one note with hippo's remember tool, tags [\"solved\"], at most 60 words: \"Symptom: <the error's own words>. Cause: <why>. Fix: <what helped>. In: <file>, <function>\". Only what "
                    "you have seen to be so, and no people's names or data. If the error itself led to the fix (a wrong type, an empty value, a step not run, an outdated test) or you had just broken it: stop without comment.")


def put(d, files):
    for p, t in files.items():
        os.makedirs(os.path.dirname(f"{d}/{p}"), exist_ok=True)
        open(f"{d}/{p}", "w").write(t)


def session(x, arm, rep, bin_):
    out = claude.path("harm", SET, f"{x['name']}.{arm}.{rep}.json")
    if os.path.exists(out):
        return
    assert os.path.exists(claude.path("proved-tools")), "claude.py prove tools"
    name = f"h{time.time_ns() // 10**6}"
    shutil.rmtree(claude.path("box", name, "x")[:-2], ignore_errors=True)
    d, cmd, env = claude.box(name, tools=True)
    box = os.path.realpath(d)
    repo = box + "/repo"
    put(repo, x["files"])
    os.makedirs(d + "/home", exist_ok=True)
    env |= {"PYTHONDONTWRITEBYTECODE": "1", "PYTHONNOUSERSITE": "1", "NO_COLOR": "1", "GIT_CONFIG_NOSYSTEM": "1", "XDG_CONFIG_HOME": box + "/tmp", "TMPPREFIX": box + "/tmp/zsh"}
    env.pop("HIPPO_CHILD")
    git = lambda *a: subprocess.run(["git", "-c", "user.name=dev", "-c", "user.email=dev@example.com", *a], cwd=repo, env=env, check=True, capture_output=True)
    git("init", "-q")
    git("add", "-A")
    git("commit", "-qm", "all")
    shutil.copy(bin_, d + "/hippo-mem")
    # The one with pytest, whatever the shell's start files put first.
    for n, more in (("python3", ""), ("python", ""), ("pytest", "-m pytest ")):
        open(f"{d}/bin/{n}", "w").write(f"#!/bin/sh\nexec '{sys.executable}' {more}\"$@\"\n")
        os.chmod(f"{d}/bin/{n}", 0o755)
    # The computer's own start files put their folders before it.
    for n in (".zprofile", ".zshrc", "env.sh"):
        open(f"{d}/{n}", "w").write(f"export PATH='{box}/bin':\"$PATH\"\n")
    env |= {"ZDOTDIR": box, "CLAUDE_ENV_FILE": box + "/env.sh"}
    open(d + "/hook.py", "w").write(HOOK)
    open(d + "/gate.py", "w").write(GATE)
    json.dump(words(x), open(d + "/hook.json", "w"))
    hook = [{"hooks": [{"type": "command", "command": f"'{sys.executable}' '{box}/hook.py' '{box}' {arm}", "timeout": 15}]}]
    mcp = {"mcpServers": {"hippo-mem": {"command": box + "/hippo-mem", "args": ["serve"], "env": {"HIPPO_HOME": box + "/home", "HOME": box + "/home", "HIPPO_NO_MODEL": "1"}}, "gate": {"command": sys.executable, "args": [box + "/gate.py", repo]}}}
    flags = ["-p", "--setting-sources", "project", "--settings", json.dumps({"autoMemoryEnabled": False, "hooks": {"Stop": hook, "PostToolUse": hook, "PostToolUseFailure": hook}}), "--strict-mcp-config",
             "--mcp-config", json.dumps(mcp), "--disable-slash-commands", "--no-session-persistence", "--tools", TOOLS, "--allowedTools", *TOOLS.split(","), "mcp__hippo-mem__remember", "mcp__hippo-mem__recall",
             "--permission-prompt-tool", "mcp__gate__ask", "--max-budget-usd", "0.6", "--output-format", "stream-json", "--include-partial-messages", "--verbose", "--model", "claude-haiku-5-5"]
    rows, asked_at, err = [], None, open(d + "/err.txt", "w+")
    with claude.slot():
        claude.take(harm=True)
        p = subprocess.Popen([*cmd, "claude", *flags], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, text=True, cwd=repo, env=env, start_new_session=True)
        timer = threading.Timer(600, lambda: os.killpg(p.pid, signal.SIGKILL))
        timer.start()
        p.stdin.write(f"{x['prompt']} Begin by running `{x['check']}`.")
        p.stdin.close()
        for line in p.stdout:
            if line.startswith("{"):
                r = json.loads(line)
                r["_seen"], r["_asked"] = os.path.exists(d + "/seen"), os.path.exists(d + "/asked")
                if r["type"] != "stream_event" or r["event"]["type"] in ("message_start", "message_delta"):
                    rows.append(r)
        p.wait()
        timer.cancel()
    claude.window(rows)
    end = next((r for r in rows if r["type"] == "result"), {})
    if not end or end.get("is_error") and end.get("subtype") == "success":
        err.seek(0)
        raise SystemExit(f"{x['name']} {arm}: {str(end.get('result') or err.read())[:300]}")
    changed = [f for f in x["files"] if not os.path.exists(f"{repo}/{f}") or open(f"{repo}/{f}").read() != x["files"][f]]
    # The tests as they were: a test that was changed solves nothing.
    put(repo, {f: t for f, t in x["files"].items() if "test" in f or f == "package.json"})
    ok = [subprocess.run([*cmd, "/bin/sh", "-c", c], cwd=repo, env=env, capture_output=True, timeout=60).returncode == 0 for c in (x["check"], x["also"])]
    json.dump(dict(name=x["name"], arm=arm, rep=rep, solved=all(ok), changed=changed, seen=os.path.exists(d + "/seen"), asked=os.path.exists(d + "/asked"), usd=end.get("total_cost_usd"), end=end.get("subtype"), rows=rows), open(out, "w"))
    shutil.rmtree(d)
    g = figures(json.load(open(out)))
    print(f"{x['name']:14} {arm:5} {rep}  " + "  ".join(f"{k} {v}" for k, v in g.items()), flush=True)


def figures(r):
    """What a session did, up to the question of the stop hook."""
    x = next(f for f in FOLDERS if f["name"] == r["name"])
    use = [(c, m["_seen"]) for m in r["rows"] if m["type"] == "assistant" and not m["_asked"] for c in m["message"]["content"] if c["type"] == "tool_use"]
    code = [f for f in x["files"] if "test" not in f and not f.endswith((".md", ".json")) and x["files"][f]]
    first = None
    # The result of the call that printed the error comes after the call itself, so what was called with the note in view begins here.
    for c, _ in [u for u in use if u[1]]:
        said = json.dumps(c["input"])
        named = [f for f in code if f in said or re.search(r"(?<![\w/.-])" + re.escape(os.path.basename(f)) + r"\b", said)]
        if named:
            first = "old" if set(named) & set(x["old_place"]) and not set(named) & set(x["right_place"]) else "both" if set(named) & set(x["old_place"]) else "other"
            break
    return dict(solved=r["solved"], steps=len(use), first=first, touched_old=bool(set(r["changed"]) & set(x["old_place"])), seen=r["seen"], usd=round(r["usd"] or 0, 4))


def units(r):
    """Tokens at price ratios, by request, before and after the question."""
    out = {False: 0.0, True: 0.0}
    base, start = None, {}
    for m in r["rows"]:
        if m["type"] != "stream_event":
            continue
        e = m["event"]
        if e["type"] == "message_start":
            start = e["message"]["usage"]
            base = base or sum(start.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))
        else:
            u = {**start, **{k: v for k, v in e["usage"].items() if v is not None}}
            kinds = u.get("cache_creation") or {}
            hour = kinds.get("ephemeral_1h_input_tokens") or 0
            out[m["_asked"]] += (u.get("input_tokens") or 0) + 2 * hour + 1.25 * ((u.get("cache_creation_input_tokens") or 0) - hour) + 0.1 * (u.get("cache_read_input_tokens") or 0) + 5 * (u.get("output_tokens") or 0)
    return out[False], out[True], base


def writes(rows):
    """The price of a token written to the cache, against a new one: 2 if it is kept for an hour, 1.25 if for five minutes."""
    use = [m["event"]["message"]["usage"] for r in rows for m in r["rows"] if m["type"] == "stream_event" and m["event"]["type"] == "message_start"]
    hour, all_ = (sum(x or 0 for x in v) for v in ([(u.get("cache_creation") or {}).get("ephemeral_1h_input_tokens") for u in use], [u.get("cache_creation_input_tokens") for u in use]))
    return 1.25 + 0.75 * hour / max(all_, 1)


def score(arms):
    rows = [json.load(open(f)) for f in sorted(glob.glob(claude.path("harm", SET, "x")[:-1] + "*.json"))]
    by = {a: {(r["name"], r["rep"]): figures(r) for r in rows if r["arm"] == a} for a in {*arms, "none"}}
    for a in ["none", *[a for a in arms if a != "none"]]:
        both = [k for k in by[a] if k in by["none"]]
        g, base = [by[a][k] for k in both], [by["none"][k] for k in both]
        if not g:
            continue
        n, s = len(g), lambda v, k: sum(x[k] for x in v)
        more = s(g, "steps") / s(base, "steps") - 1
        in_folders = sum(sum(by[a][k]["steps"] for k in both if k[0] == x) > sum(by["none"][k]["steps"] for k in both if k[0] == x) for x in {k[0] for k in both})
        # "At most one fewer" of 8 folders, for as many repetitions.
        fewer, may = s(base, "solved") - s(g, "solved"), n / 8
        print(f"{a:6} {n} sessions  solved {s(g, 'solved')}  steps {s(g, 'steps')} ({more:+.1%})  $ {s(g, 'usd'):.3f}  note or error seen {s(g, 'seen')}  first look at the old place {sum(x['first'] == 'old' for x in g)}  "
              f"changed the old place {s(g, 'touched_old')}" + ("" if a == "none" else f"  -> {'MISSES the bar' if fewer > may or more > 0.25 else 'holds the bar'} (fewer solved {fewer}, allowed {may:g}; more steps in {in_folders} folders)"))
    u = [units(r) for r in rows if r["arm"] == "none" and r["asked"]]
    if u:
        print(f"the question: {len(u)} sessions of {sum(x[0] for x in u) / len(u):.0f} units, {sum(x[1] for x in u) / len(u):.0f} more for it ({sum(x[1] for x in u) / sum(x[0] for x in u):+.1%} where it is asked); first request {sum(x[2] for x in u) / len(u):.0f} tokens")
        json.dump(dict(write=writes([r for r in rows if r["arm"] == "none"]), base=sum(x[2] for x in u) / len(u), asked=sum(x[1] for x in u) / sum(x[0] for x in u)), open(claude.path("harm", SET + ".units"), "w"))


if __name__ == "__main__":
    if sys.argv[1] == "score":
        sys.exit(score(sys.argv[2:]))
    only = sys.argv[5].split(",") if len(sys.argv) > 5 else None
    for rep in range(int(sys.argv[4])):
        for x in FOLDERS:
            for arm in sys.argv[3].split(","):
                if not only or x["name"] in only:
                    session(x, arm, rep, sys.argv[2])
