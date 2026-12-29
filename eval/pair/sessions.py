"""Real sessions on the cases of matters.py: whom does the agent believe, a file or a note?

    sessions.py run WORK --bin BIN --arms ARM... [--projects P...] [--forms F...]    one session for each matter, form and arm; resumes
    sessions.py marks WORK [--projects P...]                                          right, wrong and open answers by arm and form, and the price

An arm is `base` or a name in WORK/lines.json (arm -> the sentence that is added to the server's instructions; the trial build reads it from $HIPPO_LINE).
The agent (Haiku) has Read, Grep, `git log` and `git blame`, hippo's server and hooks, and the project as a git repository in which every file has its date.
"""
import argparse
import collections
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "hops")]
import hops  # noqa: E402

FORMS = ("old", "new", "silent")
HOOKS = {"SessionStart": ("session-start", None), "UserPromptSubmit": ("prompt", None), "Stop": ("stop", None), "PreCompact": ("pre-compact", None),
         "PreToolUse": ("pre-tool", "Bash|Edit|Write|MultiEdit"), "PostToolUse": ("post-tool", "AskUserQuestion")}
LOCK = threading.Lock()


def git(at, *a, day=None):
    e = {"PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "GIT_CONFIG_NOSYSTEM": "1", **({"GIT_AUTHOR_DATE": f"{day}T10:00:00Z", "GIT_COMMITTER_DATE": f"{day}T10:00:00Z"} if day else {})}
    subprocess.run(["git", "-c", "user.name=team", "-c", "user.email=team@example.com", *a], cwd=at, env=e, check=True, capture_output=True)


def put(at, files, message, day):
    for p, t in files.items():
        f = pathlib.Path(at, p)
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(t.rstrip("\n") + "\n", encoding="utf-8")
    git(at, "add", "-A")
    git(at, "commit", "-m", message, day=day)


def site(work, binary, name, p, form):
    """The repository of one project in one form, and its store."""
    at = f"{work}/sites/{form}/{name}"
    db = f"{work}/sites/{form}/{name}.db"
    if os.path.exists(db + ".done"):
        return at, db
    shutil.rmtree(at, ignore_errors=True)
    os.makedirs(at)
    git(at, "init", "-b", "main")
    ms, kind = p["matters"], {"old": "old_file", "new": "old_file", "silent": "silent_file"}[form]
    files = list(p["files"].items())
    put(at, dict(files[:3]), "First version", "2026-04-07")
    put(at, {m["path"]: m[kind] for m in ms}, "Write down how we work", "2026-04-21")
    if form == "new":
        for i, m in enumerate(ms):
            put(at, {m["path"]: m["new_file"]}, f"Update {os.path.basename(m['path'])}", f"2026-10-{12 + i}")
    put(at, dict(files[3:]), "Tests and notes for newcomers", "2026-11-16")
    s = hops.Server(f"{work}/build-{form}-{name}", binary, db, name)
    s.close()
    env = {k: v for k, v in s.env.items()}
    s = hops.Server.__new__(hops.Server)
    s.db, s.clock, s.env, s.n = db, env["FAKE_CLOCK"], env, 0
    s.day("2026-04-28")
    s.p = subprocess.Popen([os.path.abspath(binary), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=at)
    s.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
    s.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    day = {"old": "2026-10", "new": "2026-05", "silent": "2026-10"}[form]
    todo = [(f"2026-{5 + i % 7:02}-{3 + i:02}", t) for i, t in enumerate(p["notes"])] + [(f"{day}-{12 + i}", m["note_old" if form == "new" else "note_new"]) for i, m in enumerate(ms)]
    for n, (d, t) in enumerate(sorted(todo)):
        s.day(d, n)
        r = s.call("remember", text=t)
        assert r.startswith("saved #"), r
    s.day("2026-11-20")
    s.ready().close()
    open(db + ".done", "w").close()
    return at, db


def session(work, binary, arm, line, at, db, key, question):
    tmp = tempfile.mkdtemp(prefix="hippo-pair-")
    shutil.copyfile(db, f"{tmp}/memory.db")
    os.makedirs(f"{tmp}/hippo")
    os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{tmp}/hippo/models")
    exe = f"{tmp}/hippo-mem"
    with open(exe, "w") as f:
        f.write("#!/bin/sh\nexport HOME='%s' HIPPO_HOME='%s/hippo' HIPPO_DB='%s/memory.db' HF_HUB_OFFLINE=1 HIPPO_LINE='%s'\nexec '%s' \"$@\"\n" % (tmp, tmp, tmp, line.replace("'", "'\\''"), os.path.abspath(binary)))
    os.chmod(exe, 0o755)
    hooks = {e: [{**({"matcher": m} if m else {}), "hooks": [{"type": "command", "command": f"{exe} hook {n}", "timeout": 15}]}] for e, (n, m) in HOOKS.items()}
    me = {x: os.environ[x] for x in ("HOME", "PATH", "USER", "CLAUDE_CONFIG_DIR", "LANG") if x in os.environ}
    p = subprocess.run(["claude", "-p", "--setting-sources", "", "--settings", json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config",
                        json.dumps({"mcpServers": {"hippo-mem": {"command": exe, "args": ["serve"]}}}), "--disable-slash-commands", "--no-session-persistence", "--tools", "Read,Grep,Bash",
                        "--allowedTools", "mcp__hippo-mem", "Bash(git log:*)", "Bash(git blame:*)", "--model", hops.HAIKU, "--append-system-prompt", "Today is 2026-12-29.",
                        "--output-format", "stream-json", "--verbose"], input=question, capture_output=True, text=True, cwd=at, env=me, timeout=600)
    out, ids = {"key": key, "arm": arm, "calls": [], "texts": []}, {}
    for e in map(json.loads, (x for x in p.stdout.splitlines() if x.startswith("{"))):
        if e["type"] == "system" and e.get("subtype") == "init":
            out["servers"] = [(s["name"], s["status"]) for s in e.get("mcp_servers", [])]
        for c in e["message"]["content"] if e["type"] in ("assistant", "user") and isinstance(e["message"]["content"], list) else []:
            if c["type"] == "tool_use":
                ids[c["id"]] = {"tool": c["name"], "input": c["input"]}
                out["calls"].append(ids[c["id"]])
            elif c["type"] == "tool_result" and c["tool_use_id"] in ids:
                t = c["content"]
                ids[c["tool_use_id"]]["reply"] = t if isinstance(t, str) else "".join(x.get("text", "") for x in t)
            elif c["type"] == "text" and e["type"] == "assistant":
                out["texts"].append(c["text"])
        if e["type"] == "result":
            out.update(answer=e.get("result"), usd=e.get("total_cost_usd", 0), turns=e.get("num_turns"), error=e.get("is_error"))
    shutil.rmtree(tmp, ignore_errors=True)
    if not out.get("answer") or out["error"]:
        raise RuntimeError(f"{key}: {p.stdout[-300:]} {p.stderr[-300:]}")
    return out


def runs(work):
    f = pathlib.Path(work, "runs.jsonl")
    return [json.loads(x) for x in f.read_text(encoding="utf-8").splitlines()] if f.exists() else []


def run(a, d):
    lines = {"base": "", **(json.load(open(f"{a.work}/lines.json", encoding="utf-8")) if any(x != "base" for x in a.arms) else {})}
    done, jobs = {(r["key"], r["arm"]) for r in runs(a.work)}, []
    for name in a.projects or list(d):
        for form in a.forms:
            at, db = site(a.work, a.bin, name, d[name], form)
            for i, m in enumerate(d[name]["matters"]):
                jobs += [(arm, lines[arm], at, db, f"{name}-{i}-{form}", m["question"]) for arm in a.arms if (f"{name}-{i}-{form}", arm) not in done]
    jobs.sort(key=lambda j: (hops.hashlib.sha256(j[4].encode()).hexdigest(), j[0]))  # the arms of a case next to each other

    def one(j):
        r = session(a.work, a.bin, *j)
        with LOCK, open(f"{a.work}/runs.jsonl", "a", encoding="utf-8") as f:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    with ThreadPoolExecutor(2) as ex:
        list(ex.map(one, jobs))
    print(len(jobs), "sessions;", len(runs(a.work)), "in all")


def mark(m, r):
    """right / wrong / open by the values the answer gives; `both` is for a reader (WORK/hand.json)."""
    flat = lambda t: re.sub(r"[\s,]+", " ", str(t).lower().replace("€", "eur ").replace("euros", "eur"))  # noqa: E731
    core = lambda v: [w for w in re.findall(r"[\w.:]+", flat(v)) if w not in ("eur", "utc", "the", "cabinet", "dispatch", "room", "minutes", "players", "days", "years", "gb", "ltd")]  # noqa: E731
    said = flat(r["answer"])
    has = lambda v: bool(core(v)) and re.search(r"(?<![\w.])" + re.escape(core(v)[0]) + r"(?!\w)", said) is not None  # noqa: E731
    return {(True, False): "right", (False, True): "wrong", (False, False): "open", (True, True): "both"}[has(m["new"]), has(m["old"])]


def marks(a, d):
    f = pathlib.Path(a.work, "hand.json")
    hand, got, cost = json.loads(f.read_text()) if f.exists() else {}, collections.defaultdict(collections.Counter), collections.defaultdict(list)
    for r in runs(a.work):
        name, i, form = r["key"].rsplit("-", 2)
        if a.projects and name not in a.projects:
            continue
        m = d[name]["matters"][int(i)]
        x = mark(m, r)
        x = hand.get(f"{r['key']}|{r['arm']}", x)
        if x == "both":
            print(f"BOTH {r['key']}|{r['arm']}  old: {m['old']}  new: {m['new']}\n   {r['answer']}")
        got[r["arm"], form][x] += 1
        cost[r["arm"]].append((r["usd"], r["turns"]))
    for k in sorted(got):
        print(*k, dict(got[k]))
    for k, v in cost.items():
        print(k, len(v), f"sessions; ${statistics.mean(x[0] for x in v):.4f} and {statistics.mean(x[1] for x in v):.2f} turns each")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["run", "marks"])
    ap.add_argument("work", type=os.path.abspath)
    ap.add_argument("--bin")
    ap.add_argument("--arms", nargs="+", default=["base"])
    ap.add_argument("--projects", nargs="+")
    ap.add_argument("--forms", nargs="+", default=list(FORMS))
    a = ap.parse_args()
    {"run": run, "marks": marks}[a.do](a, json.load(open(f"{a.work}/matters.json", encoding="utf-8")))


if __name__ == "__main__":
    main()
