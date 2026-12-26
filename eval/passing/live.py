"""python3 live.py PROJECTS OUT WORK CAP JOBS REPS MODELS ARM=binary[,VAR=value...]... : the sessions of gen.py through real Claude Code (Haiku 5.5) with
hippo's hooks and server, all three sessions of a project on one store, a commit after each. Isolation: eval/agentic/run.py.
From eval/needless; new: settings per arm, the SessionEnd hook run once after the last message of a session (`claude -p` ends after
every message, which would run it three times), what the agent wrote before its last words, seconds."""
import concurrent.futures as cf, json, os, re, sqlite3, subprocess, sys, threading, time, types, uuid
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "agentic"))
import run as RUN
RUN.HOOKS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("PreCompact", "pre-compact")]
scen, out, work, cap, jobs, reps, models = sys.argv[1:8]
arms = dict(a.split("=", 1) for a in sys.argv[8:]); os.makedirs(work, exist_ok=True); L = threading.Lock(); spent = [0.0]
def git(repo, *a): return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
def calls_of(path):
    """Every hippo call whole, with its reply (run.py keeps 300 characters of the arguments)."""
    use, res = {}, {}
    for l in open(path):
        try: d = json.loads(l)
        except ValueError: continue
        for it in ((d.get("message") or {}).get("content") or []) if isinstance(d.get("message"), dict) and isinstance((d["message"]).get("content"), list) else []:
            if it.get("type") == "tool_use" and "hippo" in it["name"]: use[it["id"]] = {"tool": it["name"].split("__")[-1], "input": it["input"]}
            if it.get("type") == "tool_result": res[it.get("tool_use_id")] = it.get("content")
    for k, v in use.items():
        c = res.get(k); v["reply"] = c if isinstance(c, str) else "".join(x.get("text", "") for x in c or [])
    return list(use.values())
# A test agent works in its own folder and nowhere else. GUARD, a PreToolUse hook, runs every command under macOS's sandbox-exec with
# PROFILE (no network; of the user's files and the temporary folders only this one) and refuses the file tools any path outside.
PROFILE = """(version 1)
(allow default)
(deny network*)
(deny file-write*)
(deny file-read* (subpath "/Users") (subpath "/Volumes") (subpath "/private/tmp") (subpath "/private/var/folders"))
(allow file-read-metadata)
(allow file-write* (subpath "/dev"))
(allow file-read* file-write* (subpath "%s") (regex #"^/private/var/folders/.*/T/(xcrun_db|tmp\\.)"))
"""
GUARD = """import json, os, shlex, sys
d = json.load(sys.stdin); i = d.get("tool_input") or {}; root = os.path.realpath(sys.argv[1]); cwd = d.get("cwd") or root
def out(p): return os.path.commonpath([root, os.path.realpath(os.path.join(cwd, os.path.expanduser(p)))]) != root
bad = [p for p in (i.get("file_path"), i.get("path"), i.get("notebook_path")) if p and out(p)]
g = str(i.get("pattern") or "") if d.get("tool_name") == "Glob" else ""
if g.startswith(("/", "~")) and out(g.split("*")[0]) or ".." in g: bad.append(g)
if bad: print("outside this project's folder: " + str(bad[0]), file=sys.stderr); sys.exit(2)
if d.get("tool_name") == "Bash":
    i["command"] = f"/usr/bin/sandbox-exec -f {root}/bin/profile /bin/zsh -c {shlex.quote(i.get('command') or '')}"
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": i}}))
"""
def confine(u):
    u.own_fence = True  # GUARD wraps each command itself, and it could not inside another sandbox
    os.makedirs(os.path.join(u.dir, "tmp"), exist_ok=True); g = os.path.join(u.dir, "bin", "guard.py"); open(g, "w").write(GUARD)
    open(os.path.join(u.dir, "bin", "profile"), "w").write(PROFILE % os.path.realpath(u.dir))
    f = os.path.join(u.dir, "settings.json"); s = json.load(open(f))
    s.setdefault("hooks", {})["PreToolUse"] = [{"matcher": "*", "hooks": [{"type": "command", "command": f"/usr/bin/env python3 -I {g} {u.dir}", "timeout": 15}]}]
    json.dump(s, open(f, "w"), indent=1)
    g = os.path.join(u.dir, "gitconfig"); open(g, "w").write("[user]\n\tname = Dev\n\temail = dev@example.com\n[core]\n\texcludesfile = /dev/null\n")
    u.env.update(TMPDIR=os.path.join(u.dir, "tmp"), GIT_CONFIG_GLOBAL=g, GIT_CONFIG_NOSYSTEM="1")
def words(path):
    """All the agent wrote in a turn: after a question at its end the last words answer that."""
    o = []
    for l in open(path):
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("type") == "assistant": o += [x["text"] for x in d["message"].get("content") or [] if x.get("type") == "text"]
    return "\n".join(o)
def end(u, R, sid):
    """The SessionEnd hook, and the wait for what it starts."""
    t = time.time()
    subprocess.run([u.hippo, "hook", "session-end"], input=json.dumps({"session_id": sid, "cwd": R}), text=True, env=u.env, cwd=R)
    st = os.path.join(u.home, "sessions", sid + ".json")
    while time.time() - t < 90:
        time.sleep(1)
        if json.load(open(st)).get("read_to") and not os.path.exists(u.home + "/passing.lock"): break
    return round(time.time() - t, 1)
def one(j):
    rep, s, arm = j; res = os.path.join(work, f"{arm}.{s['name']}.{rep}.json")
    if os.path.exists(res): return json.load(open(res))
    with L:
        if spent[0] > float(cap): return None
    a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=arms[arm].split(",")[0], models=models, model="claude-haiku-5-5")
    u = RUN.Unit(a, {"name": s["name"], "kind": "x", "repos": {"app": s["files"]}}, "hippo", rep); u.setup(); R = u.repo("app"); turns = []; ends = []; born = {}
    extra = dict(x.split("=", 1) for x in arms[arm].replace("+", ";").split(",")[1:]); u.env.update({k: v.replace(";", ",") for k, v in extra.items()}); u.hippo = os.path.realpath(a.hippo); confine(u)
    try:
        for n, ses in enumerate(s["sessions"]):
            sid = str(uuid.uuid4()); u.sids.append(sid); before = git(R, "rev-parse", "HEAD").strip()
            for k, t in enumerate(ses):
                c = u.claude(R, t, sid, k == 0)
                turns.append({"session": n, "said": t, "hippo": calls_of(os.path.join(u.logs, c["log"])), "reply": words(os.path.join(u.logs, c["log"])), "wall": c["wall_s"], "steps": c["turns"], "tools": len(c["tools"]), "cost": c["cost"], "usage": c["usage"], "err": c.get("is_error"), "mcp": c.get("init", {}).get("mcp")})
            if "HIPPO_MODE" in extra: ends.append(end(u, R, sid))
            for m in u.hippo_memories(): born.setdefault(str(m["id"]), n)
            git(R, "add", "-A"); git(R, "commit", "-qm", f"Work of session {n + 1}"); turns[-1]["diff"] = git(R, "diff", before, "HEAD")[:14000]
            q = sqlite3.connect(u.home + "/memory.db") if os.path.exists(u.home + "/memory.db") else None
            if q: q.execute("update memories set created_at=created_at-900000"); q.commit(); q.close()
    finally: u.cleanup_transcripts()
    files = {f: open(os.path.join(R, f), errors="replace").read()[:6000] for f in git(R, "ls-files").split("\n") if f and os.path.isfile(os.path.join(R, f))}
    r = {"arm": arm, "name": s["name"], "rep": rep, "mems": u.hippo_memories(), "turns": turns, "files": files, "cost": sum(t["cost"] for t in turns), "home": u.home, "ends": ends, "born": born,
         "usage": next((json.load(open(f)) for f in [u.home + "/llm-usage.json"] if os.path.exists(f)), None)}
    json.dump(r, open(res, "w"), indent=0)
    with L: spent[0] += r["cost"]
    return r
J = [(rep, s, a) for rep in range(int(reps)) for s in json.load(open(scen)) for a in arms]
with cf.ThreadPoolExecutor(int(jobs)) as ex: R = [r for r in ex.map(one, J) if r]
json.dump(R, open(out, "w"), indent=0)
for a in arms:
    x = [r for r in R if r["arm"] == a]
    print(a, "projects", len(x), "remember calls", sum(h["tool"] == "remember" for r in x for t in r["turns"] for h in t["hippo"]), "memories", sum(len(r["mems"]) for r in x), "errors", sum(bool(t["err"]) for r in x for t in r["turns"]), "$%.3f" % sum(r["cost"] for r in x))
