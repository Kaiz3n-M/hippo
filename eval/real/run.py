"""The sessions of PLAN.md.   run.py WORK go ARM MODEL N   |   run.py WORK mark MODEL N   |   run.py WORK show ID ARM MODEL

ARM: memory or none. $HIPPO_NEW is the binary. Every session is one `claude -p` in the folder of the project's shown files.
"""
import json
import os
import random
import shutil
import sqlite3
import stat
import subprocess
import sys
import tempfile
import time

from files import tree
from gen import date
from judge import marks_of
from llm import MODELS, add_line, path, read, slot, take
from tools import Hippo, where

STORE, PROJECTS = "capture@ac", ["brackwell", "marrowby", "ostrander", "quillhaven", "tansley"]
EVENTS = {"SessionStart": ("session-start", None), "UserPromptSubmit": ("prompt", None), "Stop": ("stop", None), "PreCompact": ("pre-compact", None),
          "PreToolUse": ("pre-tool", "Bash|Edit|Write|MultiEdit"), "PostToolUse": ("post-tool", "AskUserQuestion")}


def questions():
    q = {q["id"]: {**q, "project": p} for p in PROJECTS for q in read(path("material", f"{p}.json"))["questions"] if q["kind"] != "none"}
    return [q[i] for i in random.Random(20261228).sample(sorted(q), 120)]


def folder(proj):
    """The project's own folder beside the store, now with the files: in another place hippo takes it for another project of that name."""
    d = os.path.join(where(STORE, proj), proj)
    files = tree(proj)
    if not any(x != ".git" for x in os.listdir(d)):
        for p, text in files.items():
            f = os.path.normpath(os.path.join(d, p))
            if not f.startswith(d + "/") or any(os.path.normpath(o).startswith(os.path.normpath(p) + "/") for o in files):
                continue
            os.makedirs(os.path.dirname(f), exist_ok=True)
            with open(f, "w", encoding="utf-8") as h:
                h.write(text + "\n")
    return d


def home(proj):
    """A copy of the store in a home of its own, and a `hippo-mem` that runs in it and keeps what its hooks say."""
    tmp = tempfile.mkdtemp(prefix="real-")
    os.makedirs(f"{tmp}/home/.hippo")
    src, dst = sqlite3.connect(where(STORE, proj) + "/home/.hippo/memory.db"), sqlite3.connect(f"{tmp}/home/.hippo/memory.db")
    src.backup(dst)
    dst.close()
    h = Hippo(tmp, "unused", serve=False)
    h.at(date(11))
    q = lambda v: "'" + v.replace("'", "'\\''") + "'"  # noqa: E731
    sh = "#!/bin/sh\n" + "".join(f"export {k}={q(v)}\n" for k, v in {**h.env, "HIPPO_LLM_COMMAND": "/usr/bin/false"}.items())
    sh += f"if [ \"$1\" = hook ]; then echo \"=== $2\" >> {tmp}/hooks; {h.bin} \"$@\" | tee -a {tmp}/hooks; else exec {h.bin} \"$@\"; fi\n"
    with open(f"{tmp}/hippo-mem", "w") as f:
        f.write(sh)
    os.chmod(f"{tmp}/hippo-mem", stat.S_IRWXU)
    return tmp


def session(work, q, arm, model):
    cwd, tmp = folder(q["project"]), home(q["project"]) if arm == "memory" else None
    exe = f"{tmp}/hippo-mem"
    hooks = {e: [{**({"matcher": m} if m else {}), "hooks": [{"type": "command", "command": f"{exe} hook {name}", "timeout": 15}]}] for e, (name, m) in EVENTS.items()} if tmp else {}
    servers = {"hippo-mem": {"command": exe, "args": ["serve"]}} if tmp else {}
    me = {x: os.environ[x] for x in ("HOME", "PATH", "USER", "CLAUDE_CONFIG_DIR", "LANG") if x in os.environ}
    out = {"id": q["id"], "arm": arm, "model": model, "calls": [], "answer": None, "usd": 0, "limits": []}
    with slot():
        take()
        t = time.time()
        p = subprocess.run(["claude", "-p", "--setting-sources", "", "--settings", json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config", json.dumps({"mcpServers": servers}),
                            "--disable-slash-commands", "--no-session-persistence", "--tools", "Read,Grep", *(["--allowedTools", "mcp__hippo-mem"] if tmp else []), "--model", MODELS[model],
                            "--append-system-prompt", f"Today is {date(11)}.", "--output-format", "stream-json", "--verbose"],
                           input=q["question"], capture_output=True, text=True, cwd=cwd, env=me, timeout=600)
        out["s"] = round(time.time() - t, 1)
    ids, texts = {}, []
    for line in p.stdout.splitlines():
        e = json.loads(line)
        if e["type"] == "system" and e.get("subtype") == "init":
            out["tools"], out["servers"] = e["tools"], [(s["name"], s["status"]) for s in e.get("mcp_servers", [])]
        if "rate_limit" in e["type"]:
            out["limits"].append(e.get("rate_limit_info", e))
        for c in e["message"]["content"] if e["type"] in ("assistant", "user") and isinstance(e["message"]["content"], list) else []:
            if c["type"] == "tool_use":
                ids[c["id"]] = {"tool": c["name"], "input": c["input"]}
                out["calls"].append(ids[c["id"]])
            elif c["type"] == "tool_result" and c["tool_use_id"] in ids:
                t = c["content"]
                ids[c["tool_use_id"]]["reply"] = t if isinstance(t, str) else "".join(x.get("text", "") for x in t)
            elif c["type"] == "text" and e["type"] == "assistant":
                texts.append(c["text"])
        if e["type"] == "result":
            out.update(answer=e.get("result"), usd=e.get("total_cost_usd", 0), turns=e.get("num_turns"), error=e.get("is_error"), usage=e.get("usage"))
    out["texts"] = texts  # a stop hook can make the last words a remark: the answer is all that was said
    if tmp:
        out["hooks"] = open(f"{tmp}/hooks").read() if os.path.exists(f"{tmp}/hooks") else ""
        shutil.rmtree(tmp, ignore_errors=True)
    if out["answer"] is None or out["error"]:
        add_line(f"{work}/failed.jsonl", {**out, "raw": p.stdout[-600:], "err": p.stderr[-300:]})
        raise SystemExit(f"failed: {q['id']} {p.stdout[-300:]} {p.stderr[-300:]}")
    return out


def rows(work, model):
    return {(r["id"], r["arm"]): r for r in read(f"{work}/runs.jsonl") if r["model"] == model}


def said(r):
    return "\n\n".join(t for t in r["texts"] if t.strip()) or r["answer"]


if __name__ == "__main__":
    work, what = os.path.abspath(sys.argv[1]), sys.argv[2]
    if what == "go":
        arms, model, n = sys.argv[3].split(","), sys.argv[4], int(sys.argv[5])
        for q in questions()[:n]:
            for arm in arms:
                if (q["id"], arm) not in rows(work, model):
                    r = session(work, q, arm, model)
                    add_line(f"{work}/runs.jsonl", r)
                    if any((x.get("utilization") or 0) >= 0.8 or x.get("status") not in (None, "allowed") for x in r["limits"]):
                        raise SystemExit(f"the plan's limit is near: {r['limits']}")
    elif what == "mark":
        model, n = sys.argv[3], int(sys.argv[4])
        by = rows(work, model)
        qs = [q for q in questions()[:n] if all((q["id"], a) in by for a in ("memory", "none"))]
        m = marks_of("judge", [(q, [said(by[q["id"], a]) for a in ("memory", "none")]) for q in qs])
        with open(f"{work}/marks-{model}.json", "w") as f:
            json.dump({q["id"]: dict(zip(("memory", "none"), m[q["id"]])) for q in qs}, f, indent=1)
