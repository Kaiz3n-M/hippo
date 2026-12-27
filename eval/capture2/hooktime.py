"""Hook times: the build before, this one with capture off, this one with it on; alternating, on one store; medians.   hooktime.py BASE_BINARY [ROUNDS]"""
import os
import shutil
import statistics
import sys
import time

import tools
from gen import read
from llm import path
from tools import Hippo, lines
import json

tools.BIN["base"] = sys.argv[1]
n = int(sys.argv[2]) if len(sys.argv) > 2 else 60
arms = {}
for name, which in (("base", "base"), ("off", "new"), ("on", "new")):
    w = path("time", name)
    shutil.rmtree(w, ignore_errors=True)
    os.makedirs(w)
    src = path("stores", "agent-marrowby", "home", ".hippo", "memory.db")
    h = Hippo(w, "marrowby", which, serve=False, env={"HIPPO_LLM_COMMAND": "/usr/bin/false"})
    shutil.copy(src, os.path.join(h.home, ".hippo", "memory.db"))
    h.at("2026-08-04")
    if name == "on":
        h.run("capture", "on")
    f = os.path.join(w, "s.jsonl")
    s = read(path("material", "marrowby.json"))["sessions"][0]
    open(f, "w").write("".join(json.dumps(x, separators=(",", ":")) + "\n" for _, x in lines(s, "s", h.cwd, h.t)))
    arms[name] = (h, f)
t = {}
for i in range(n + 3):
    for name in list(arms)[i % 3:] + list(arms)[:i % 3]:
        h, f = arms[name]
        for ev, more in (("session-start", {"source": "startup"}), ("prompt", {"prompt": "how many staff logins may the Salt Museum have?"}), ("stop", {}), ("pre-tool", {"tool_name": "Bash", "tool_input": {"command": "ls"}}), ("pre-compact", {}), ("session-end", {})):
            if ev == "session-end" and name == "base":
                continue
            a = time.perf_counter()
            h.hook(ev, f"s{i}", f, **more)
            if i >= 3:
                t.setdefault((ev, name), []).append(1000 * (time.perf_counter() - a))
print("load", os.getloadavg(), "rounds", n)
for ev in ("session-start", "prompt", "stop", "pre-tool", "pre-compact", "session-end"):
    print(f"{ev:14}" + "  ".join(f"{a} {statistics.median(t[ev, a]):6.1f} ms" for a in arms if (ev, a) in t))
