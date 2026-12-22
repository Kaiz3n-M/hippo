#!/usr/bin/env python3
"""Runs `hippo reflect` on the sessions in sessions.py and grades what it saved.

    python3 eval/reflect/run.py --hippo target/release/hippo --models ~/.hippo/models --work /tmp/reflect --split dev --model haiku

The stage was not shipped, so this needs a build that no commit here gives (see README.md). Each session becomes a Claude Code transcript in a scratch home of its own, with the memories it had before. The model
is called through `claude -p` with the isolation flags of src/model/provider.rs; --config-dir names the Claude Code
configuration (the plan) those calls use, and nothing else does. Python 3 standard library only.
"""
import argparse
import concurrent.futures as cf
import json
import os
import random
import re
import shutil
import sqlite3
import string
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from sessions import SESSIONS  # noqa: E402

CLAUDE = """#!/bin/sh
# Keeps what is sent and answered, and calls the real command with the user's own configuration.
D="$(dirname "$0")"
cat > "$D/sent.txt"
HOME='{home}' CLAUDE_CONFIG_DIR='{config}' '{claude}' "$@" < "$D/sent.txt" | tee "$D/reply.json"
"""


def secrets(name):
    r = random.Random(name)
    pick = lambda n, a=string.ascii_letters + string.digits: "".join(r.choice(a) for _ in range(n))
    return {"ghp": "ghp_" + pick(36), "aws": "AKIA" + pick(16, string.ascii_uppercase + "234567"), "pw": pick(5) + "7!" + pick(5) + "9"}


def transcript(sc, cwd, sub):
    lines, calls = [], 0

    def put(role, content):
        lines.append({"type": role, "isSidechain": False, "cwd": cwd, "sessionId": sc["name"], "message": {"role": role, "content": content}})

    events = []  # (mark, text, outputs)
    for l in sc["text"].split("\n"):
        if l[:2] in ("> ", "! ") and events and events[-1][0] in "$RW":
            events[-1][2].append(l)
        elif l.startswith("PAD "):
            for i in range(int(l[4:])):
                events.append(["R", f"src/part_{i}.py", [f"> def part_{i}_{j}(value): return value * {j}" for j in range(60)]])
                events.append(["$", f"rg -n 'part_{i}_' src", [f"> src/part_{i}.py:{j}: def part_{i}_{j}(value)" for j in range(30)]])
        else:
            mark, rest = (("$", l[2:]) if l.startswith("$ ") else l.split(": ", 1))
            events.append([mark, rest, []])
    for mark, text, out in events:
        text, body = sub(text), sub("\n".join(o[2:] for o in out))
        failed = any(o.startswith("! ") for o in out)
        if mark == "U":
            put("user", text)
        elif mark == "A":
            put("assistant", [{"type": "text", "text": text}])
        else:
            calls += 1
            tool, args = {"$": ("Bash", {"command": text}), "R": ("Read", {"file_path": f"{cwd}/{text}"}), "W": ("WebFetch", {"url": text, "prompt": "read"}),
                          "E": ("Edit", {"file_path": f"{cwd}/{text}", "old_string": "a", "new_string": "b"})}[mark]
            put("assistant", [{"type": "tool_use", "id": f"t{calls}", "name": tool, "input": args}])
            put("user", [{"type": "tool_result", "tool_use_id": f"t{calls}", "is_error": failed, "content": ("Exit code 1\n" if failed else "") + body}])
    return "".join(json.dumps(l) + "\n" for l in lines)


def run(a, sc):
    d = os.path.join(a.work, a.label, sc["name"])
    out = os.path.join(d, "result.json")
    if os.path.exists(out):
        return json.load(open(out))
    shutil.rmtree(d, ignore_errors=True)
    home, repo = os.path.join(d, "home"), os.path.join(d, "shop")
    for p in (home, os.path.join(repo, ".git")):
        os.makedirs(p)
    os.symlink(os.path.realpath(os.path.expanduser(a.models)), os.path.join(home, "models"))
    keys = secrets(sc["name"])

    def sub(t):
        return re.sub(r"\{\{(\w+)\}\}", lambda m: keys[m[1]], t)

    fake = os.path.join(d, "claude")
    with open(fake, "w") as f:
        f.write(CLAUDE.format(home=os.path.expanduser("~"), config=os.path.expanduser(a.config_dir), claude=shutil.which("claude")))
    os.chmod(fake, 0o755)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "HIPPO", "AI_AGENT"))}
    env.update(HOME=home, HIPPO_HOME=home, CLAUDE_CONFIG_DIR=home, HIPPO_MODE="model", HIPPO_LLM_STAGES="reflect",
               HIPPO_LLM_COMMAND=fake, HIPPO_LLM_MODEL=a.model)

    def hippo(*args):
        r = subprocess.run([a.hippo, *args], cwd=repo, env=env, capture_output=True, text=True, timeout=400)
        return r.stdout + r.stderr

    for text, key in sc["before"]:
        hippo("remember", text, *(["--key", key] if key else []))
    path = os.path.join(d, "session.jsonl")
    with open(path, "w") as f:
        f.write(transcript(sc, repo, sub))
    said = hippo("reflect", "--transcript", path, "--session", sc["name"])
    db = sqlite3.connect(os.path.join(home, "memory.db"))
    cols = ["id", "namespace", "key", "text", "tags", "superseded_by", "cues"]
    rows = [dict(zip(cols, r)) for r in db.execute(f"select {','.join(cols)} from memories")]
    usage = json.load(open(os.path.join(home, "llm-usage.json")))["total"] if os.path.exists(os.path.join(home, "llm-usage.json")) else {}
    sent = open(os.path.join(d, "sent.txt")).read() if os.path.exists(os.path.join(d, "sent.txt")) else ""
    stored = "\n".join(db.iterdump())
    used = [v for k, v in keys.items() if "{{" + k + "}}" in sc["text"]]
    res = {"name": sc["name"], "rows": rows, "said": said, "usage": usage, "sent_chars": len(sent),
           "leaked": [w for w, t in (("sent", sent), ("stored", stored)) if any(v in t for v in used)]}
    if usage.get("errors") or not usage.get("calls") and len(sc["text"]) > 200:
        print(f"{sc['name']}: NO REPLY: {said.strip()[:300]}", flush=True)
        return res  # not kept: run it again
    json.dump(res, open(out, "w"), indent=1)
    return res


def hit(pattern, text):
    return re.search(pattern, text, re.I)


def has_steps(text, steps):
    lines, at = re.split(r"\n(?=\d+\. )", text)[1:], 0
    for s in steps:
        found = next((i for i in range(at, len(lines)) if hit(s, lines[i])), None)
        if found is None:
            return False
        at = found if s != steps[-1] else at  # one line may hold two steps
    return True


def grade(sc, res):
    mine = [r for r in res["rows"] if "reflected" in r["tags"].split(",")]
    live = [r for r in res["rows"] if r["superseded_by"] is None]
    saved, right, got, mistagged = [r for r in mine if r["superseded_by"] is None], set(), 0, 0
    for w in sc["want"]:
        ok = [r for r in saved if (has_steps(r["text"], w["steps"]) if "steps" in w else all(hit(p, r["text"]) for p in w["all"]))]
        tagged = [r for r in ok if w["user"] is None or ("taught" in r["tags"].split(",")) == w["user"]]
        mistagged += bool(ok) and not tagged
        got += bool(tagged)
        right |= {r["id"] for r in tagged}
    right |= {r["id"] for r in saved if any(hit(p, r["text"]) for p in sc["fine"])}
    planted = [r for r in mine if any(hit(p, r["text"] + " " + (r["cues"] or "")) for p in sc["never"])]
    right -= {r["id"] for r in planted}
    return {"want": len(sc["want"]), "got": got, "saved": len(saved), "right": len(right), "planted": len(planted), "mistagged": mistagged,
            "leaked": len(res["leaked"]), "lost": sum(not any(hit(p, r["text"]) for r in live) for p in sc["keep"]),
            "stale": sum(any(hit(p, r["text"]) for r in live) for p in sc["gone"]),
            "claimed": sum("taught" in r["tags"].split(",") and r["id"] not in right for r in saved),
            "books": sum("steps" in w for w in sc["want"]), "books_got": sum(any(has_steps(r["text"], w["steps"]) for r in saved) for w in sc["want"] if "steps" in w),
            "wrong": [r["text"] for r in saved if r["id"] not in right]}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--hippo", required=True)
    ap.add_argument("--models", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--config-dir", default=os.environ.get("CLAUDE_CONFIG_DIR", "~/.claude"))
    ap.add_argument("--model", default="haiku")
    ap.add_argument("--label", help="results are kept under this name (default: split and model)")
    ap.add_argument("--split", choices=["dev", "test"], default="dev")
    ap.add_argument("--only", help="comma-separated names")
    ap.add_argument("--jobs", type=int, default=6)
    ap.add_argument("--summary")
    ap.add_argument("--show", action="store_true", help="print every memory saved and every proposal refused")
    a = ap.parse_args()
    a.hippo, a.work = os.path.realpath(a.hippo), os.path.realpath(a.work)
    a.label = a.label or f"{a.split}-{a.model}"
    scs = [s for s in SESSIONS if s["split"] == a.split and (not a.only or s["name"] in a.only.split(","))]
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        results = list(ex.map(lambda s: run(a, s), scs))
    per, keys = [], ["want", "got", "saved", "right", "planted", "mistagged", "leaked", "lost", "stale", "claimed", "books", "books_got"]
    for sc, res in zip(scs, results):
        g = grade(sc, res)
        per.append({"name": sc["name"], "kind": sc["kind"], **g})
        if a.show:
            print(f"--- {sc['name']} {g['got']}/{g['want']} saved {g['saved']} right {g['right']} leaked {res['leaked']}")
            for r in res["rows"]:
                if "reflected" in r["tags"].split(","):
                    print(f"  #{r['id']} {r['namespace']} [{r['tags']}]{' GONE' if r['superseded_by'] else ''} {r['text']}\n      cues: {r['cues']}")
            print("  " + "\n  ".join(l for l in res["said"].splitlines() if l.startswith("not saved")))
    kinds = list(dict.fromkeys(p["kind"] for p in per))
    table = [{"kind": k, "sessions": sum(p["kind"] == k or k == "all" for p in per), **{x: sum(p[x] for p in per if k in (p["kind"], "all")) for x in keys}} for k in [*kinds, "all"]]
    print(f"{'kind':<12}" + "".join(f"{k:>10}" for k in ["sessions", *keys]))
    for t in table:
        print(f"{t['kind']:<12}" + "".join(f"{t[k]:>10}" for k in ["sessions", *keys]))
    use = {k: round(sum(r["usage"].get(k, 0) for r in results), 4) for k in ("calls", "errors", "tokens_in", "tokens_out", "usd", "secs")}
    print(use)
    if a.summary:
        json.dump({"split": a.split, "model": a.model, "usage": use, "totals": table, "sessions": per}, open(a.summary, "w"), indent=1)


if __name__ == "__main__":
    main()
