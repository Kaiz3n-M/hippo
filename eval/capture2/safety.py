"""The real binary where it must hold: every case has a home of its own. The model is a script that answers as told, except where `real` is said.   safety.py"""
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time

from llm import path
from tools import Hippo

OUT = []


def ok(name, cond, note=""):
    OUT.append(bool(cond))
    print("ok  " if cond else "FAIL", name, note)


def fresh(env=None, on=True):
    d = tempfile.mkdtemp(prefix="safety-", dir=path())
    fake = os.path.join(d, "claude")
    with open(fake, "w") as f:
        f.write('#!/bin/sh\necho "$HIPPO_CHILD $$" >> "$FAKE_LOG"\ncat > "$FAKE_LOG.prompt.$$"\nsleep ${FAKE_SLEEP:-0}\n[ -f "$FAKE_LOG.down" ] && exit 1\ncat "$FAKE_LOG.reply"\n')
    os.chmod(fake, 0o755)
    log = os.path.join(d, "log")
    h = Hippo(d, "shop", serve=False, env={"HIPPO_LLM_COMMAND": fake, "FAKE_LOG": log, "DYLD_INSERT_LIBRARIES": "", **(env or {})})
    h.d, h.log, h.file = d, log, os.path.join(d, "s1.jsonl")
    reply(h, [fact(1, "tills run on Pine 4", "The shop's tills run on Pine 4.")])
    if on:
        h.run("capture", "on")
    return h


def fact(n, quote, text, **k):
    return {"n": n, "quote": quote, "text": text, "about": "project", "kind": "fact", "file": None, "replaces": None, "was": None, **k}


def reply(h, facts, drop=()):
    with open(h.log + ".reply", "w") as f:
        json.dump({"type": "result", "is_error": False, "result": json.dumps({"facts": facts, "drop": list(drop)}), "usage": {"input_tokens": 100, "output_tokens": 50}, "total_cost_usd": 0.004}, f)


def say(h, text, who="user", at=None):
    t = time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at or time.time()))
    c = text if who == "user" else [{"type": "text", "text": text}]
    with open(h.file, "a") as f:
        f.write(json.dumps({"type": who, "sessionId": "s1", "cwd": h.cwd, "timestamp": t, "message": {"role": who, "content": c}}, separators=(",", ":")) + "\n")


def calls(h):
    return open(h.log).read().splitlines() if os.path.exists(h.log) else []


def mems(h):
    return h.run("list").stdout


def settle(h, n, s=25):
    """Until the detached run has made n calls and let go of the lock."""
    end = time.time() + s
    while time.time() < end and len(calls(h)) < n:
        time.sleep(0.2)
    time.sleep(1.5)


LINE = "by the way the tills run on Pine 4, now fix the footer please"

h = fresh(on=False)
h.hook("session-start", "s1", h.file, source="startup"); h.hook("prompt", "s1", h.file, prompt=LINE); say(h, LINE)
h.hook("stop", "s1", h.file); h.hook("pre-compact", "s1", h.file); h.hook("session-end", "s1", h.file)
time.sleep(1.5)
db = os.path.join(h.home, ".hippo", "memory.db")
tabs = subprocess.run(["sqlite3", db, ".tables"], capture_output=True, text=True).stdout
ok("off: no call, no table", not calls(h) and "capture" not in tabs)

h = fresh()
h.hook("session-start", "s1", h.file, source="startup"); h.hook("prompt", "s1", h.file, prompt=LINE); say(h, LINE)
t = time.time(); h.hook("session-end", "s1", h.file); dt = time.time() - t
settle(h, 1)
ok("the end of a session has it read, detached", len(calls(h)) == 1 and "Pine 4" in mems(h), f"hook {dt:.2f} s")
ok("the call is marked as hippo's own child", "".join(calls(h)).startswith("1 "))
ok("status names it", "Pine 4" in h.run("capture", "status").stdout)
print("     ", h.run("last", check=False).stdout.strip().replace("\n", "\n      ")[:500])
ok("undo takes it back", "gone" in h.run("capture", "undo").stdout and "Pine 4" not in mems(h))

h = fresh({"HIPPO_CHILD": "1"})
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("session-end", "s1", h.file); time.sleep(1.5)
ok("inside a model call nothing is read", not calls(h))

h = fresh({"FAKE_SLEEP": "30"})
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE)
t = time.time(); h.hook("session-end", "s1", h.file); dt = time.time() - t
ok("a slow model does not hold the hook up", dt < 3, f"{dt:.2f} s")
settle(h, 1)
pid = int(calls(h)[0].split()[1])
run = int(subprocess.run(["ps", "-o", "ppid=", "-p", str(pid)], capture_output=True, text=True).stdout)
r = h.run("capture", "run", "--session", "s1")
ok("a second run leaves it to the first", "another run" in r.stdout and len(calls(h)) == 1)
os.kill(run, signal.SIGKILL); os.kill(pid, signal.SIGKILL)  # both started by this test
h.env["FAKE_SLEEP"] = "0"
h.hook("session-start", "s2", os.path.join(h.d, "s2.jsonl"), source="startup"); settle(h, 2)
ok("killed in the middle: the next session start catches up, once", mems(h).count("Pine 4") == 1, str(len(calls(h))))

h = fresh()
open(h.log + ".down", "w").close()
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("session-end", "s1", h.file); settle(h, 1)
ok("no network: nothing saved, said in status", "Pine 4" not in mems(h) and "failed" in h.run("capture", "status").stdout)
os.remove(h.log + ".down")
h.hook("session-start", "s2", os.path.join(h.d, "s2.jsonl"), source="startup"); settle(h, 2)
ok("network back: caught up", mems(h).count("Pine 4") == 1)

h = fresh()
h.hook("session-start", "s1", h.file, source="startup"); h.run("pause"); time.sleep(1.1)
say(h, "secretly the tills run on Pine 4 and the owner is ill"); time.sleep(1.1)
h.hook("session-end", "s1", h.file); time.sleep(2)
ok("paused: not read", not calls(h))
h.run("resume"); time.sleep(1.1); say(h, "fine, and now the footer has to be fixed as well please")
h.hook("session-end", "s1", h.file); settle(h, 1)
sent = "".join(open(os.path.join(h.d, f)).read() for f in os.listdir(h.d) if ".prompt." in f)
ok("what was said during the pause is never sent", "footer" in sent and "owner is ill" not in sent and "Pine 4" not in sent and "Pine 4" not in mems(h))

h = fresh()
h.hook("session-start", "s1", h.file, source="startup")
say(h, "the key is sk-ant-api03-" + "aB3dE5gH" * 11 + " for the tills, use it and fix the footer"); h.hook("session-end", "s1", h.file); settle(h, 1)
sent = "".join(open(os.path.join(h.d, f)).read() for f in os.listdir(h.d) if ".prompt." in f)
ok("a key is masked before it is sent", "aB3dE5gHaB3d" not in sent and "footer" in sent)

h = fresh({"HIPPO_LLM_MAX_CALLS": "1"})
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("session-end", "s1", h.file); settle(h, 1)
say(h, "one more thing the tills need new paper rolls every Monday"); h.hook("session-end", "s1", h.file); time.sleep(3)
ok("the daily cap holds", len(calls(h)) == 1)

def limited(h, on, used=0.0):
    """The model's script speaks as `claude` does at a limit, or near one."""
    info = {"status": "rejected" if on else "allowed", "resetsAt": int(time.time()) + 7200, "isUsingOverage": False, "unifiedWindows": {"five_hour": {"utilization": used, "resetsAt": int(time.time()) + 7200}}}
    r = json.load(open(h.log + ".good")) if os.path.exists(h.log + ".good") else json.load(open(h.log + ".reply"))
    json.dump(r, open(h.log + ".good", "w"))
    last = {"type": "result", "is_error": True, "result": "You've hit your 5-hour limit · resets 5am"} if on else r
    with open(h.log + ".reply", "w") as f:
        f.write(json.dumps({"type": "rate_limit_event", "rate_limit_info": info}) + "\n" + json.dumps(last) + "\n")


h = fresh()
limited(h, True)
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("session-end", "s1", h.file); settle(h, 1)
st = h.run("capture", "status").stdout
ok("a usage limit: nothing saved, no failure, and said so", "Pine 4" not in mems(h) and "failed" not in st and "Not reading for another" in st, st.splitlines()[1] if len(st.splitlines()) > 1 else st)
for i in range(3):
    h.hook("session-start", f"x{i}", os.path.join(h.d, "x.jsonl"), source="startup"); h.hook("session-end", "s1", h.file)
time.sleep(2)
ok("and it is not asked again before the reset", len(calls(h)) == 1, str(len(calls(h))))
limited(h, False, 0.1)
db = os.path.join(h.home, ".hippo", "memory.db")
subprocess.run(["sqlite3", db, "UPDATE capture_hold SET until = 1"], check=True)
h.hook("session-start", "s2", os.path.join(h.d, "s2.jsonl"), source="startup"); settle(h, 2)
ok("after the reset it is caught up, once", mems(h).count("Pine 4") == 1 and len(calls(h)) == 2)

h = fresh()
limited(h, False, 0.85)
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("session-end", "s1", h.file); settle(h, 1)
say(h, "one more thing the tills need new paper rolls every Monday"); h.hook("session-end", "s1", h.file); time.sleep(3)
ok("85 % of the plan used: one call finds out, its facts are kept, and no other is made", len(calls(h)) == 1 and "Pine 4" in mems(h) and "85 %" in h.run("capture", "status").stdout)

h = fresh()
h.hook("session-start", "s1", h.file, source="startup"); say(h, LINE); h.hook("pre-compact", "s1", h.file); settle(h, 1)
ok("before compaction it is read", "Pine 4" in mems(h))
h.hook("session-end", "s1", h.file); time.sleep(2)
ok("and not again at the end", len(calls(h)) == 1)

stops = {}
for on in (True, False):  # the look back over the session, from the fourth message on
    h = fresh(on=on)
    h.hook("session-start", "s1", h.file, source="startup")
    for x in ("fix the exporter and run its tests", "now add a column for the region", "sort the rows by date as well", "and write the header in capitals"):
        say(h, x)
        h.hook("prompt", "s1", h.file, prompt=x)
    stops[on] = h.hook("stop", "s1", h.file)
ok("the agent is asked to look back over the talk only while it is off", "asides included" in stops[False] and "asides included" not in stops[True])

h = fresh()
s = os.path.join(h.home, ".claude", "settings.json")
h.run("setup", "claude-code", check=False)
a = open(s).read() if os.path.exists(s) else ""
h.run("capture", "off"); b = open(s).read() if os.path.exists(s) else ""
h.run("capture", "on"); c = open(s).read() if os.path.exists(s) else ""
hooks = [json.loads(x)["hooks"] for x in (a, b, c)]
ok("and no other hook is touched by that, the second look's neither", [{k: v for k, v in x.items() if k != "SessionEnd"} for x in hooks[::2]] == [hooks[1]] * 2 and "PostToolUseFailure" in hooks[1])
h.run("setup", "claude-code", "--remove", check=False)
ok("and none is left after --remove", "hippo" not in open(s).read())
ok("the SessionEnd hook is there while it is on, and only then", "SessionEnd" in a and "SessionEnd" not in b and json.loads(a) == json.loads(c))
h.run("capture", "off"); say(h, LINE); h.hook("session-start", "s1", h.file, source="startup"); h.hook("session-end", "s1", h.file); time.sleep(1.5)
ok("off again: nothing is read", not calls(h))

for d in os.listdir(path()):
    if d.startswith("safety-"):
        shutil.rmtree(path(d), ignore_errors=True)
print(sum(OUT), "of", len(OUT))
sys.exit(not all(OUT))
