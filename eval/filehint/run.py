"""The sessions of PLAN.md.   run.py WORK pilot|main ARM MODEL   (then)   run.py WORK marks pilot|main ARM:MODEL...

WORK/q.json has the questions (a copy of questions.json). ARM is `today` or a name in WORK/arms.json: {name: the sentence}, given to the build as HIPPO_FILE_HINT (no such build was made: the pilot stopped the study).
Every session: `claude -p` with its own system prompt, hippo over a fresh copy of the store, Read and Grep, in the folder of the shown files.
"""
import collections
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time

from files import tree  # noqa: I001
from gen import date
from judge import marks_of
from llm import MODELS, add_line, read, slot, take
from tools import Hippo, where

ARM_STORE = "capture@ac"


def sets(work):
    """The pilot and main sets, by the lot of make.py; Sonnet's third is the first of each kind in main."""
    q, take_ = read(f"{work}/q.json"), {"pilot": {"file": 9, "memory": 3, "unknown": 3}, "main": {"file": 30, "memory": 15, "unknown": 15}}
    out, by = {}, collections.defaultdict(list)
    for x in q:
        by[x["kind"]].append(x)
    at = collections.Counter()
    for s, n in take_.items():
        out[s] = []
        for k in n:
            out[s] += by[k][at[k]:at[k] + n[k]]
            at[k] += n[k]
    out["third"] = [x for k, n in (("file", 10), ("memory", 5), ("unknown", 5)) for x in [y for y in out["main"] if y["kind"] == k][:n]]
    return out


def folder(work, proj):
    d = os.path.join(work, "tree", proj)
    if not os.path.exists(d):
        for p, text in tree(proj).items():
            f = os.path.normpath(os.path.join(d, p))
            if not f.startswith(d) or any(o.startswith(os.path.normpath(p) + "/") for o in tree(proj)):
                continue
            os.makedirs(os.path.dirname(f), exist_ok=True)
            with open(f, "w", encoding="utf-8") as h:
                h.write(text + "\n")
        subprocess.run(["git", "init", "-q", d], check=True)
    return d


def session(work, q, arm, model):
    cwd, tmp = folder(work, q["project"]), tempfile.mkdtemp(prefix="hint-")
    os.makedirs(f"{tmp}/home/.hippo")
    src, dst = sqlite3.connect(where(ARM_STORE, q["project"]) + "/home/.hippo/memory.db"), sqlite3.connect(f"{tmp}/home/.hippo/memory.db")
    src.backup(dst)
    dst.execute("DELETE FROM project_dirs")  # the same project in another place
    dst.execute("DELETE FROM project_names")
    dst.commit()
    dst.close()
    h = Hippo(tmp, "unused", serve=False)
    h.at(date(11))
    env = {**h.env, **({"HIPPO_FILE_HINT": read(f"{work}/arms.json")[arm]} if arm != "today" else {})}
    server = {"command": h.bin, "args": ["--namespace", q["project"], "serve"], "env": env}
    me = {x: os.environ[x] for x in ("HOME", "PATH", "USER", "CLAUDE_CONFIG_DIR", "LANG") if x in os.environ}
    out = {"id": q["id"], "kind": q["kind"], "arm": arm, "model": model, "calls": [], "answer": None, "usd": 0}
    with slot():
        take()
        t = time.time()
        p = subprocess.run(["claude", "-p", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", json.dumps({"mcpServers": {"hippo": server}}), "--disable-slash-commands", "--no-session-persistence",
                            "--tools", "Read,Grep", "--allowedTools", "mcp__hippo__recall,mcp__hippo__list", "--model", MODELS[model], "--append-system-prompt", f"Today is {date(11)}.", "--output-format", "stream-json", "--verbose"],
                           input=q["question"], capture_output=True, text=True, cwd=cwd, env=me, timeout=400)
        out["s"] = round(time.time() - t, 1)
    ids = {}
    for line in p.stdout.splitlines():
        e = json.loads(line)
        if e["type"] == "system" and e.get("subtype") == "init":
            out["tools"], out["servers"] = e["tools"], e.get("mcp_servers")
        for c in e["message"]["content"] if e["type"] in ("assistant", "user") and isinstance(e["message"]["content"], list) else []:
            if c["type"] == "tool_use":
                ids[c["id"]] = {"tool": c["name"], "input": c["input"]}
                out["calls"].append(ids[c["id"]])
            elif c["type"] == "tool_result":
                t = c["content"]
                ids[c["tool_use_id"]]["reply"] = t if isinstance(t, str) else "".join(x.get("text", "") for x in t)
        if e["type"] == "result":
            out["answer"], out["usd"], out["turns"], out["error"] = e.get("result"), e.get("total_cost_usd", 0), e.get("num_turns"), e.get("is_error")
    shutil.rmtree(tmp)
    if out["answer"] is None or out["error"]:
        raise SystemExit(f"failed: {q['id']} {p.stdout[-400:]} {p.stderr[-300:]}")
    return out


if __name__ == "__main__":
    work, what = os.path.abspath(sys.argv[1]), sys.argv[2]
    log = f"{work}/runs.jsonl"
    if what in ("pilot", "main"):
        arm, model = sys.argv[3:5]
        done = {(r["id"], r["arm"], r["model"]) for r in read(log)}
        for q in sets(work)["third" if model == "sonnet" and what == "main" else what]:
            if (q["id"], arm, model) not in done:
                add_line(log, session(work, q, arm, model))
    else:
        which, arms = sys.argv[3], [x.split(":") for x in sys.argv[4:]]
        by = {(r["id"], r["arm"], r["model"]): r for r in read(log)}
        qs = [q for q in sets(work)[which] if all((q["id"], a, m) in by for a, m in arms)]
        ask_ = [{**q, "kind": "none" if q["kind"] == "unknown" else q["kind"], "notes": [f"({q['source']}) {q['quote']}"]} for q in qs]
        marks = marks_of("judge", [(q, [by[q["id"], a, m]["answer"] for a, m in arms]) for q in ask_])
        for i, (a, m) in enumerate(arms):
            rows = [(q, by[q["id"], a, m]) for q in qs]
            print(f"== {a} {m}: $ {sum(r['usd'] for _, r in rows) / len(rows):.4f} a question, {sum(r['turns'] for _, r in rows) / len(rows):.1f} turns")
            for k in ("file", "memory", "unknown"):
                x = [(marks[q["id"]][i], r) for q, r in rows if q["kind"] == k]
                opened = sum(any(c["tool"] in ("Read", "Grep") for c in r["calls"]) for _, r in x)
                asked = sum(any("recall" in c["tool"] for c in r["calls"]) for _, r in x)
                print(f"   {k:8} right {sum(v == 'right' for v, _ in x)} of {len(x)}, wrong {sum(v == 'wrong' for v, _ in x)}, not known {sum(v == 'not stored' for v, _ in x)} | asked recall {asked}, opened files {opened}")
        for q in qs:
            print(q["id"], [(marks[q["id"]][i], "+".join(c["tool"].replace("mcp__hippo__", "") for c in by[q["id"], a, m]["calls"])) for i, (a, m) in enumerate(arms)])
