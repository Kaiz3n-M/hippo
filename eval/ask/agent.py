"""An agent that has the `recall` tool and decides itself: does it call it, how often, and what does it make of the reply?

    python3 eval/ask/agent.py SET.json MIXED.json WORK --hippo BIN --home DIR [--models a,b] [--n 40] [--silent OLD.jsonl] [--max-usd N]

SET.json names the kinds of question, MIXED.json is the same set as `bench` reads it, enlarged or not. Every run is a
`claude -p` of its own with one MCP server, this hippo over a scratch store, of which only `recall` is allowed. Two arms:
the reply with what is close, and HIPPO_STRICT=1, which answers as 0.12.0. DIR holds the scratch HOME and hippo's
models. WORK/runs.jsonl: the calls, their replies and the answer, to be read by hand. Stdlib only.
"""
import argparse
import collections
import json
import os
import pathlib
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from blind import KINDS, SEED, TODAY  # noqa: E402

SYS = "You are a coding assistant talking with your user. Keep replies short. " + TODAY


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("set")
    ap.add_argument("mixed")
    ap.add_argument("work")
    ap.add_argument("--hippo", required=True)
    ap.add_argument("--home", required=True)
    ap.add_argument("--models", default="claude-haiku-5-5")
    ap.add_argument("--n", type=int, default=40)
    ap.add_argument("--silent", help="a dump of 0.12.0: only its silent answerable and near-miss questions, all of them")
    ap.add_argument("--max-usd", type=float, default=1)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    home, db = os.path.abspath(a.home), os.path.abspath(os.path.join(a.work, "store.db"))
    env = {"PATH": "/usr/bin:/bin", "HOME": f"{home}/home", "HIPPO_HOME": f"{home}/hippo", "HIPPO_DB": db, "RAYON_NUM_THREADS": "2"}
    mixed = json.load(open(a.mixed, encoding="utf-8"))
    if not os.path.exists(db):
        rows = "".join(json.dumps({k: m[k] for k in ("text", "namespace", "key") if m.get(k)}) + "\n" for m in mixed["memories"])
        print(subprocess.run([a.hippo, "import", "-"], input=rows, text=True, capture_output=True, env=env, check=True).stdout[-300:])
    qs = json.load(open(a.set, encoding="utf-8"))["queries"]
    by = collections.defaultdict(list)
    for n, (q, m) in enumerate(zip(qs, mixed["queries"])):
        assert q["q"] == m["q"]
        by[KINDS[q["kind"]]].append((n, KINDS[q["kind"]], m))
    r = random.Random(SEED)
    pick = [x for t, share in (("answerable", 0.5), ("near miss", 0.25), ("off-topic", 0.125), ("wrong store", 0.125))
            for x in r.sample(by[t], round(share * a.n))]
    if a.silent:
        old = [json.loads(l)["default"]["reply"] for l in open(a.silent, encoding="utf-8")]
        pick = [x for t in ("answerable", "near miss") for x in by[t] if old[x[0]] == "no memory"]
    log = os.path.join(a.work, "runs.jsonl")
    done = [json.loads(l) for l in open(log, encoding="utf-8")] if os.path.exists(log) else []
    seen, spent, cwd = {(d["n"], d["arm"], d["model"]) for d in done}, [sum(d["usd"] for d in done)], tempfile.mkdtemp(prefix="hippo-agent-")

    def one(job):
        (n, kind, q), arm, model = job
        if (n, arm, model) in seen or spent[0] >= a.max_usd:
            return
        server = {"command": os.path.abspath(a.hippo), "args": ["--namespace", q["namespace"], "serve"],
                  "env": {**env, **({"HIPPO_STRICT": "1"} if arm == "strict" else {})}}
        p = subprocess.run(["claude", "-p", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", json.dumps({"mcpServers": {"hippo": server}}),
                            "--disable-slash-commands", "--no-session-persistence", "--tools", "", "--allowedTools", "mcp__hippo__recall", "--model", model,
                            "--system-prompt", SYS, "--output-format", "stream-json", "--verbose"],
                           input=q["q"], capture_output=True, text=True, cwd=cwd, timeout=300)
        out = {"n": n, "type": kind, "q": q["q"], "arm": arm, "model": model, "calls": [], "tools": [], "answer": None, "usd": 0}
        for l in p.stdout.splitlines():
            e = json.loads(l)
            if e["type"] == "system" and e.get("subtype") == "init":
                out["tools"] = e["tools"]
            for c in e["message"]["content"] if e["type"] in ("assistant", "user") and isinstance(e["message"]["content"], list) else []:
                if c["type"] == "tool_use":
                    out["calls"].append({"tool": c["name"], "input": c["input"]})
                elif c["type"] == "tool_result":
                    t = c["content"]
                    out["calls"][-1].setdefault("replies", []).append(t if isinstance(t, str) else "".join(x.get("text", "") for x in t))
            if e["type"] == "result":
                out["answer"], out["usd"] = e.get("result"), e.get("total_cost_usd", 0)
        if out["answer"] is None:
            print("failed", n, arm, p.stdout[-300:], p.stderr[-300:])
            return
        spent[0] += out["usd"]
        with open(log, "a", encoding="utf-8") as f:
            f.write(json.dumps(out) + "\n")

    with ThreadPoolExecutor(3) as ex:
        list(ex.map(one, [(x, arm, m) for m in a.models.split(",") for x in pick for arm in ("ask", "strict")]))
    rows = [json.loads(l) for l in open(log, encoding="utf-8")]
    for m in a.models.split(","):
        for t in ("answerable", "near miss", "off-topic", "wrong store"):
            for arm in ("ask", "strict"):
                v = [x for x in rows if (x["model"], x["type"], x["arm"]) == (m, t, arm)]
                c = [len(x["calls"]) for x in v]
                print(f"{m} {t} {arm}: {len(v)} runs, calls 0/1/2/3+: {c.count(0)}/{c.count(1)}/{c.count(2)}/{sum(x > 2 for x in c)}")
    print(f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
