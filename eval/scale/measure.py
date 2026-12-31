#!/usr/bin/env python3
"""Part 1 of PLAN.md, no sessions. `measure.py master` builds the store; `measure.py run` measures into TEST_OUT/part1.json.
Env: TEST_WORK, TEST_OUT, TEST_BINS, TEST_MODELS, TEST_LOCKS."""
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time
import uuid

sys.dont_write_bytecode = True
import scale as S  # noqa: E402

# Not needed by `report`.
WORK, OUT, BINS, MODELS = (os.path.realpath(os.environ.get(k, "/nowhere")) for k in ("TEST_WORK", "TEST_OUT", "TEST_BINS", "TEST_MODELS"))
ARM = json.load(open(S.H + "/../models/arms-large.json"))["o"]
HIPPO = f"{WORK}/bin/o/hippo-mem"
QUERIES = json.load(open(S.H + "/queries.json", encoding="utf-8"))
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")


def one(master, size, n, task):
    d = f"{WORK}/m/{uuid.uuid4().hex[:8]}"
    r = f"{d}/{n}"
    shutil.copytree(f"{S.SMALL}/material/{n}/files", r, ignore=shutil.ignore_patterns("__pycache__"))
    for c in (["init", "-q", "-b", "main"], ["remote", "add", "origin", f"https://git.example/acme/{n}.git"]):
        subprocess.run(["git", "-C", r, *c], check=True)
    # The name hippo-mem gives this project, from a store of its own.
    e = {**S.ENV(d), "HIPPO_NO_MODEL": "1", "HIPPO_HOME": d + "/ns"}
    subprocess.run([HIPPO, "remember", "a probe"], env=e, cwd=r, check=True, capture_output=True, stdin=subprocess.DEVNULL)
    c = sqlite3.connect(d + "/ns/memory.db")
    ns = c.execute("SELECT namespace FROM memories").fetchone()[0]
    c.close()
    S.derive(master, size, d + "/home", ns, MODELS)
    need = S.needed_ids(d + "/home/memory.db", n, task)
    env = {**S.ENV(d), "CLAUDE_CONFIG_DIR": f"{WORK}/bin/o", "CLAUDE_PROJECT_DIR": r}
    server = S.Server(HIPPO, d, r)
    server.tool("look", {"event": "x", "tool": "Bash", "input": '{"command": "sh fails.sh"}', "error": "it fails", "session": "", "agent": ""})
    session = str(uuid.uuid4())
    prompt = next(t["messages"] for t in S.J(f"{S.SMALL}/material/{n}/tasks.json") if t["id"] == task)[0]
    hooks = json.load(open(f"{WORK}/setup/o.json"))["hooks"]
    seen, hook_s = set(), {}
    # The store is a new copy, so the prompt hook timed here is its first one.
    for event, extra in (("SessionStart", {"source": "startup"}), ("UserPromptSubmit", {"prompt": prompt})):
        for g in hooks[event]:
            for x in g["hooks"]:
                said = json.dumps({"cwd": r, "session_id": session, "hook_event_name": event, **extra})
                t0 = time.time()
                if x["type"] == "command":
                    p = subprocess.run(["/bin/sh", "-c", x["command"]], input=said, env=env, cwd=r, capture_output=True, text=True, check=True)
                    out = p.stdout
                else:
                    raise AssertionError(f"a hook of type {x['type']}")
                hook_s[event] = hook_s.get(event, 0) + time.time() - t0
                seen |= {int(i) for i in FULL.findall(out)}
    stages, recall_s = [set(seen)], []
    for q in QUERIES[f"{n}/{task}"]:
        t0 = time.time()
        out = server.tool("recall", q)
        recall_s.append(time.time() - t0)
        seen |= {int(i) for i in FULL.findall(out)}
        stages.append(set(seen))
    server.close()
    shutil.rmtree(d)
    while len(stages) < 3:
        stages.append(stages[-1])
    return {"size": size, "task": f"{n}/{task}", "parts": len(need), "reached": [sum(any(i in s for i in p) for p in need) for s in stages],
            "shown": [len(s) for s in stages], "hook_s": hook_s, "recall_s": recall_s, "queries": len(QUERIES[f"{n}/{task}"]), "load": round(os.getloadavg()[0], 1)}


def report(rows):
    for size in S.SIZES:
        R = [x for x in rows if x["size"] == size]
        if not R:
            continue
        total = sum(x["parts"] for x in R)
        print(f"{size}: " + "; ".join(f"{label}: {sum(x['reached'][i] for x in R)} of {total} parts, all parts in {sum(x['reached'][i] == x['parts'] for x in R)} of {len(R)} tasks, {statistics.mean(x['shown'][i] for x in R):.0f} notes shown" for i, label in enumerate(("first message", "+1 recall", "+2 recalls"))))
        rs = [t for x in R for t in x["recall_s"]]
        print(f"      seconds, median (highest): start hooks {statistics.median(x['hook_s']['SessionStart'] for x in R):.2f} ({max(x['hook_s']['SessionStart'] for x in R):.2f}), first prompt hook {statistics.median(x['hook_s']['UserPromptSubmit'] for x in R):.2f} ({max(x['hook_s']['UserPromptSubmit'] for x in R):.2f}), recall {statistics.median(rs):.2f} ({max(rs):.2f}); load {statistics.median(x['load'] for x in R):.1f}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a == ["report"]:
        report(S.J(S.H + "/part1.json"))
        sys.exit()
    # `setup claude-code` in an empty home, as eval/models does it.
    if not os.path.exists(f"{WORK}/setup/o.json"):
        b, s = f"{WORK}/bin/o", f"{WORK}/setup/o"
        for p in (b, s + "/.claude", s + "/.hippo", WORK + "/setup"):
            os.makedirs(p, exist_ok=True)
        shutil.copy2(f"{BINS}/{ARM['bin']}", HIPPO)
        os.symlink(MODELS, s + "/.hippo/models")
        os.makedirs(s + "/cli")
        os.symlink(shutil.which("claude"), s + "/cli/claude")  # setup asks for its version, and leaves out hooks without it
        subprocess.run([HIPPO, "setup", "claude-code"], check=True, capture_output=True, stdin=subprocess.DEVNULL, env={"PATH": s + "/cli:/usr/bin:/bin", "HOME": s, "CLAUDE_CONFIG_DIR": s + "/.claude", "HIPPO_HOME": s + "/.hippo", "HF_HUB_OFFLINE": "1", "HIPPO_NO_MODEL": "1", "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"})
        shutil.copy2(s + "/.claude/settings.json", b + "/settings.json")
        shutil.copy2(s + "/.claude/settings.json", WORK + "/setup/o.json")
    m = S.master(WORK, HIPPO, MODELS)
    if a == ["run"]:
        rows = []
        for size in S.SIZES:
            for n, task in sorted(S.the36()):
                while S.held() or os.getloadavg()[0] > 6.5:  # somebody takes timings, or a test needs a load under 8
                    time.sleep(30)
                rows.append(one(m, size, n, task))
            report([x for x in rows if x["size"] == size])
            sys.stdout.flush()
        os.makedirs(OUT, exist_ok=True)
        json.dump(rows, open(S.H + "/part1.json", "w"), indent=0)
