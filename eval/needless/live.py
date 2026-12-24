"""python3 live.py PROJECTS OUT WORK CAP JOBS REPS MODELS ARM=binary... : the sessions of gen.py through real Claude Code (Haiku 5.5) with
hippo's hooks and server, all three sessions of a project on one store, a commit after each. Isolation: eval/agentic/run.py."""
import concurrent.futures as cf, json, os, sqlite3, subprocess, sys, threading, types, uuid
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
def one(j):
    rep, s, arm = j; res = os.path.join(work, f"{arm}.{s['name']}.{rep}.json")
    if os.path.exists(res): return json.load(open(res))
    with L:
        if spent[0] > float(cap): return None
    a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=arms[arm], models=models, model="claude-haiku-5-5")
    u = RUN.Unit(a, {"name": s["name"], "kind": "x", "repos": {"app": s["files"]}}, "hippo", rep); u.setup(); R = u.repo("app"); turns = []
    try:
        for n, ses in enumerate(s["sessions"]):
            sid = str(uuid.uuid4()); u.sids.append(sid); before = git(R, "rev-parse", "HEAD").strip()
            for k, t in enumerate(ses):
                c = u.claude(R, t, sid, k == 0)
                turns.append({"session": n, "said": t, "hippo": calls_of(os.path.join(u.logs, c["log"])), "reply": c["result"], "tools": len(c["tools"]), "cost": c["cost"], "usage": c["usage"], "err": c.get("is_error"), "mcp": c.get("init", {}).get("mcp")})
            git(R, "add", "-A"); git(R, "commit", "-qm", f"Work of session {n + 1}"); turns[-1]["diff"] = git(R, "diff", before, "HEAD")[:6000]
            q = sqlite3.connect(u.home + "/memory.db") if os.path.exists(u.home + "/memory.db") else None
            if q: q.execute("update memories set created_at=created_at-900000"); q.commit(); q.close()
    finally: u.cleanup_transcripts()
    files = {f: open(os.path.join(R, f), errors="replace").read()[:6000] for f in git(R, "ls-files").split("\n") if f and os.path.isfile(os.path.join(R, f))}
    r = {"arm": arm, "name": s["name"], "rep": rep, "mems": u.hippo_memories(), "turns": turns, "files": files, "cost": sum(t["cost"] for t in turns), "home": u.home}
    json.dump(r, open(res, "w"), indent=0)
    with L: spent[0] += r["cost"]
    return r
J = [(rep, s, a) for rep in range(int(reps)) for s in json.load(open(scen)) for a in arms]
with cf.ThreadPoolExecutor(int(jobs)) as ex: R = [r for r in ex.map(one, J) if r]
json.dump(R, open(out, "w"), indent=0)
for a in arms:
    x = [r for r in R if r["arm"] == a]
    print(a, "projects", len(x), "remember calls", sum(h["tool"] == "remember" for r in x for t in r["turns"] for h in t["hippo"]), "memories", sum(len(r["mems"]) for r in x), "errors", sum(bool(t["err"]) for r in x for t in r["turns"]), "$%.3f" % sum(r["cost"] for r in x))
