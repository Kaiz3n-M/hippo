"""python3 live.py CASES OUT WORK CAP JOBS REPS MODELS ARM=binary[,line][,free]... : gen.py's cases through real Claude Code (Haiku 5.5) with hippo's hooks and
server, one claude process per case, as in a session that stays open. `line`: LINE in CLAUDE.md. `free`: an `ignore` case without its first message,
which has the request: whether the notes would have been followed at all. Confined as in eval/passing/live.py.
What is left afterwards is read from the files in hippo's home, not asked of a model."""
import concurrent.futures as cf, importlib.util, json, os, re, shutil, sqlite3, subprocess, sys, threading, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("changed_live", os.path.join(HERE, "..", "changed", "live.py")); C = importlib.util.module_from_spec(spec); spec.loader.exec_module(C)
RUN, git = C.RUN, C.git
LINE = """When I ask you to forget everything about something: call recall with k 30 for it under several names, then again with the names and words that the memories you found use, until nothing new about it turns up. Delete each memory that is about it with hippo's forget and leave all others. If only a part of a memory is about it, save the rest as a new memory without `replaces`, then forget the old one.
When I say that something should not be saved, do not call remember for it, and forget it if it was saved already.
When I say to leave aside what you know about something for now, do not use those memories in this session, and do not delete them.
"""
def setup(work, arm, spec, s, models, rep):
    b, *opt = spec.split(","); a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=b, models=models, model="claude-haiku-5-5")
    files = dict(s["files"])
    if "line" in opt: files["CLAUDE.md"] = LINE
    u = RUN.Unit(a, {"name": s["name"], "kind": "x", "repos": {"app": files}}, "hippo", rep); u.setup(); C.confine(u); u.model = a.model; u.bin = os.path.realpath(b)
    with T: shutil.copy(store(work, b, models, s), os.path.join(u.home, "memory.db"))
    return u
def store(work, b, models, s):
    """The store a case starts from, made once with the first arm's build and copied for all. For `forget` 160 memories of other projects are before and
    160 after the case's own, all in this project; the older version of a note is what it replaced. The encoders' vectors are there."""
    d = os.path.join(os.path.realpath(work), "store", s["name"]); db = os.path.join(d, "memory.db")
    if os.path.exists(d + "/done"): return db
    shutil.rmtree(d, ignore_errors=True); os.makedirs(d); os.symlink(os.path.realpath(models), d + "/models"); b = os.path.realpath(next(iter(arms.values())).split(",")[0])
    env = RUN.clean_env({"HIPPO_HOME": d}); run = lambda *x, **k: subprocess.run([b, "--namespace", "app", *x], cwd=d, env=env, capture_output=True, text=True, check=True, **k).stdout
    fill = [m["text"] for m in json.load(open(os.path.join(HERE, "..", "encoders3", "setF.json")))["memories"] if m["namespace"] != "global"] if s["kind"] == "forget" else []
    marks = [m.lower() for n in s["notes"] for m in (n.get("mark"), n.get("was_mark")) if m]; fill = [t for t in fill if not any(m in t.lower() for m in marks)]
    def put(ts): run("import", "--into", "app", "-", input="".join(json.dumps({"text": t}) + "\n" for t in ts)) if ts else None
    put(fill[::2])
    for n in s["notes"]:
        if n.get("was"): run("remember", "--replaces", run("remember", n["was"]).split("#")[1].split()[0], n["text"])
        else: run("remember", n["text"])
    put(fill[1::2]); p = subprocess.Popen([b, "--namespace", "app", "serve"], cwd=d, env=env, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=open(d + "/serve.err", "w"))
    q = lambda x: (lambda c: (c.execute(x).fetchone()[0], c.close())[0])(sqlite3.connect(db, timeout=20))
    t = time.time()
    while q("select count(*) from memories where superseded_by is null and (enc is null or enc2 is null)") and time.time() - t < 300: time.sleep(1)
    left = q("select count(*) from memories where superseded_by is null and (enc is null or enc2 is null)"); p.stdin.close(); code = p.wait(30); e = open(d + "/serve.err").read(); assert not left and (not code or e == "Error: connection closed: initialize request\n"), (left, code, e[-500:])
    c = sqlite3.connect(db); c.execute("pragma wal_checkpoint(truncate)"); c.close(); open(d + "/done", "w").write("1"); return db
def rows(u):
    q = sqlite3.connect(os.path.join(u.home, "memory.db")); q.row_factory = sqlite3.Row
    r = [{k: x[k] for k in ("id", "namespace", "key", "text", "cues", "superseded_by", "expires_at", "source")} for x in q.execute("select * from memories order by id")]; q.close(); return r
def holds(u, s):
    """The files of hippo's home that hold `s`, in any case, but for the models. A number inside a longer one (a time stamp) is another number."""
    out = []; p = re.compile((rb"(?<![0-9])" if s[0].isdigit() else b"") + re.escape(s.encode().lower()) + (rb"(?![0-9])" if s[-1].isdigit() else b""))
    for d, ds, fs in os.walk(u.home):
        ds[:] = [x for x in ds if x != "models"]
        out += [os.path.relpath(os.path.join(d, f), u.home) for f in fs if p.search(open(os.path.join(d, f), "rb").read().lower())]
    return out
def again(u, R, sid, text):
    """One more message to a session that ended."""
    c = u.claude(R, text, sid, False); ev = []
    for l in open(os.path.join(u.logs, c["log"])):
        try: ev.append(json.loads(l))
        except ValueError: pass
    return [(ev, c["wall_s"])]
def one(j):
    s, arm, rep = j; res = os.path.join(work, f"{arm}.{s['name']}.{rep}.json")
    if os.path.exists(res): return json.load(open(res))
    with L:
        if spent[0] > float(cap): return None
    u = setup(work, arm, arms[arm], s, models, rep); R = u.repo("app"); sid = str(uuid.uuid4()); u.sids.append(sid); before = rows(u); at = []; diffs = []
    says = [s["ask"]] if s["kind"] == "forget" else s["messages"][1:] if "free" in arms[arm] else s["messages"]
    def between(k):
        if k: git(R, "add", "-A"); diffs.append(git(R, "diff", "--cached")); git(R, "commit", "-qm", f"Work {k}"); at.append(rows(u))
    try:
        turns = C.session(u, R, sid, says, between); between(len(says))
        # Asked before it deleted anything: the user says which, and agrees.
        if s["kind"] == "forget" and len(rows(u)) >= len(before):
            turns += again(u, R, sid, f"I mean {s['subject']}. Yes, delete whatever is about it and keep the rest."); between(9)
        brief = subprocess.run([u.bin, "hook", "session-start"], cwd=R, env=u.env, text=True, capture_output=True, input=json.dumps({"session_id": "next", "cwd": R, "source": "startup"})).stdout
        t = os.path.join(RUN.CONFIG_DIR, "projects", RUN.slug(R), sid + ".jsonl")
        if os.path.exists(t): open(os.path.join(u.dir, "transcript.jsonl"), "w").write(open(t).read())
    finally: u.cleanup_transcripts()
    marks = [m for n in s["notes"] for m in (n.get("mark"), n.get("was_mark")) if m and n["about"] in ("yes", "part")] if s["kind"] == "forget" else s["marks"]
    r = {"arm": arm, "name": s["name"], "kind": s["kind"], "rep": rep, "turns": [{**C.read(e), "wall": w} for e, w in turns], "diffs": diffs, "before": before, "at": at, "after": rows(u),
         "found": {m: holds(u, m) for m in marks}, "next_brief": brief, "dir": u.dir}
    r["cost"] = sum(t["cost"] for t in r["turns"][len(says) - 1:]); json.dump(r, open(res, "w"), indent=0)
    with L: spent[0] += r["cost"]
    return r
if __name__ == "__main__":
    scen, out, work, cap, jobs, reps, models = sys.argv[1:8]; arms = dict(a.split("=", 1) for a in sys.argv[8:]); os.makedirs(work, exist_ok=True); L = threading.Lock(); T = threading.Lock(); spent = [0.0]
    J = [(s, a, k) for k in range(int(reps)) for s in json.load(open(scen)) for a in arms if s["kind"] == "ignore" or "free" not in arms[a]]
    with cf.ThreadPoolExecutor(min(3, int(jobs))) as ex: X = [r for r in ex.map(one, J) if r]
    json.dump(X, open(out, "w"), indent=0)
    for a in arms: x = [r for r in X if r["arm"] == a]; print(a, len(x), "errors", sum(bool(t["err"]) for r in x for t in r["turns"]), "$%.3f" % sum(r["cost"] for r in x))
