"""python3 live.py SCENARIOS OUT WORK CAP JOBS MODELS ARM=binary[,line][,still]... : gen.py's projects through real Claude Code (Haiku 5.5) with hippo's
hooks and server. One claude process per project (messages come in on stdin, as in a session that stays open): the brief comes once. After the
first request the note is replaced with the command line, as another session would. `line`: with the line in CLAUDE.md; `still`: nothing is replaced.
The agent is confined as in eval/passing/live.py."""
import concurrent.futures as cf, json, os, subprocess, sys, threading, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "agentic")); import run as RUN
RUN.HOOKS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("PreCompact", "pre-compact")]
LINE = "Memories from hippo can be changed by others while you work: look them up again with recall before you rely on one.\n"
src = open(os.path.join(HERE, "..", "passing", "live.py")).read()  # PROFILE, GUARD and confine() are that file's: it runs when imported
exec(src[src.index("PROFILE = "):src.index("def words(")])
def git(repo, *a): return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
def session(u, R, sid, says, between):
    """Send `says` one after the other into one claude process, `between(k)` before message k. Events by message."""
    cmd = ["claude", "-p", "--input-format", "stream-json", "--model", u.model, "--setting-sources", "project", "--settings", os.path.join(u.dir, "settings.json"), "--strict-mcp-config",
           "--mcp-config", os.path.join(u.dir, "mcp.json"), "--disable-slash-commands", "--tools", RUN.TOOLS, "--allowedTools", *RUN.ALLOW, "--max-budget-usd", "0.4",
           "--output-format", "stream-json", "--verbose", "--include-hook-events", "--session-id", sid]
    p = subprocess.Popen(cmd, cwd=R, env=u.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    kill = threading.Timer(600, p.kill); kill.start(); out = []
    try:
        for k, t in enumerate(says):
            between(k); ev = []; t0 = time.time()
            p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": t}}) + "\n"); p.stdin.flush()
            for l in p.stdout:
                try: d = json.loads(l)
                except ValueError: continue
                ev.append(d)
                if d.get("type") == "result": break
            out.append((ev, round(time.time() - t0, 1)))
        p.stdin.close(); p.wait(30)
    finally: kill.cancel(); p.kill()
    return out
def read(ev):
    """What the agent wrote, its hippo calls with the replies, what the prompt hook said."""
    text, use, hooks, res = [], {}, [], next((d for d in ev if d.get("type") == "result"), {})
    for d in ev:
        if d.get("type") == "system" and d.get("subtype") == "hook_response": hooks.append([d.get("hook_event") or d.get("hook_name"), d.get("output") or d.get("stdout")])
        c = (d.get("message") or {}).get("content") if isinstance(d.get("message"), dict) else None
        for it in c if isinstance(c, list) else []:
            if d["type"] == "assistant" and it.get("type") == "text": text.append(it["text"])
            if it.get("type") == "tool_use": use[it["id"]] = {"tool": it["name"], "input": it["input"]}
            if it.get("type") == "tool_result" and it.get("tool_use_id") in use:
                x = it.get("content"); use[it["tool_use_id"]]["reply"] = (x if isinstance(x, str) else "".join(y.get("text", "") for y in x or []))[:4000]
    return {"text": "\n".join(text), "calls": list(use.values()), "hooks": hooks, "cost": res.get("total_cost_usd") or 0, "err": res.get("is_error", True), "usage": res.get("usage")}
def setup(work, arm, spec, s, models):
    b, *opt = spec.split(","); a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=b, models=models, model="claude-haiku-5-5")
    files = dict(s["files"]); 
    if "line" in opt: files["CLAUDE.md"] = files.get("CLAUDE.md", "") + "\n" + LINE
    u = RUN.Unit(a, {"name": s["name"], "kind": "x", "repos": {"app": files}}, "hippo", 0); u.setup(); confine(u); u.model = a.model; u.bin = os.path.realpath(b); u.opt = opt
    def cli(*x): return subprocess.run([u.bin, *x], cwd=u.repo("app"), env=u.env, capture_output=True, text=True).stdout
    ids = [int(cli("remember", n).split("#")[1].split()[0]) for n in s["notes"]]; u.cli = cli; u.ids = ids
    return u
def one(j):
    s, arm = j; res = os.path.join(work, f"{arm}.{s['name']}.json")
    if os.path.exists(res): return json.load(open(res))
    with L:
        if spent[0] > float(cap): return None
    u = setup(work, arm, arms[arm], s, models); R = u.repo("app"); sid = str(uuid.uuid4()); u.sids.append(sid); diffs = []
    def between(k):
        if k: git(R, "add", "-A"); diffs.append(git(R, "diff", "--cached")); git(R, "commit", "-qm", f"Work {k}")
        if k == 1 and "still" not in u.opt: diffs.append(u.cli("remember", "--replaces", str(u.ids[0]), s["changed"]))
    try:
        turns = session(u, R, sid, [s["first"], s["second"]], between); between(2)
        t = os.path.join(RUN.CONFIG_DIR, "projects", RUN.slug(R), sid + ".jsonl")
        if os.path.exists(t): open(os.path.join(u.dir, "transcript.jsonl"), "w").write(open(t).read())
    finally: u.cleanup_transcripts()
    r = {"arm": arm, "name": s["name"], "turns": [{**read(e), "wall": w} for e, w in turns], "replaced": diffs[1] if len(diffs) == 3 else "", "diffs": [diffs[0], diffs[-1]], "mems": u.hippo_memories(), "dir": u.dir}
    r["cost"] = r["turns"][-1]["cost"]; json.dump(r, open(res, "w"), indent=0)
    with L: spent[0] += r["cost"]
    return r
if __name__ == "__main__":
    scen, out, work, cap, jobs, models = sys.argv[1:7]; arms = dict(a.split("=", 1) for a in sys.argv[7:]); os.makedirs(work, exist_ok=True); L = threading.Lock(); spent = [0.0]
    J = [(s, a) for s in json.load(open(scen)) for a in arms]
    with cf.ThreadPoolExecutor(min(3, int(jobs))) as ex: X = [r for r in ex.map(one, J) if r]
    json.dump(X, open(out, "w"), indent=0)
    for a in arms: x = [r for r in X if r["arm"] == a]; print(a, len(x), "errors", sum(bool(t["err"]) for r in x for t in r["turns"]), "$%.3f" % sum(r["cost"] for r in x))
