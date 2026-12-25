"""python3 live.py CASES OUT WORK CAP JOBS MODELS KINDS NAME=binary... : the cases in real Claude Code (Haiku 5.5) with hippo's hooks and server, one claude
process per case, as in a session that stays open. Confined as in eval/passing/live.py; no shell. What is kept is read from the files of hippo's home, not
asked of a model, and memories saved by the agent (`source` agent) are told from those the hook saved. CAP is a number of messages sent, not of dollars."""
import concurrent.futures as cf, importlib.util, json, os, sys, threading, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import auto
spec = importlib.util.spec_from_file_location("changed_live", os.path.join(HERE, "..", "changed", "live.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L); RUN = L.RUN
RUN.TOOLS = "Read,Edit,Write,Glob,Grep"; RUN.ALLOW = [a for a in RUN.ALLOW if a != "Bash"]
def one(j):
    c, name, b = j; f = os.path.join(work, f"{name}.{c['name']}.json")
    if os.path.exists(f): return json.load(open(f))
    with T:
        if sent[0] + len(c["messages"]) > int(cap): return None
        sent[0] += len(c["messages"])
    a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", name), hippo=b, models=models, model="claude-haiku-5-5")
    u = RUN.Unit(a, {"name": c["name"], "kind": "x", "repos": {"app": c["files"]}}, "hippo", 0); u.setup(); L.confine(u); u.model = a.model; R = u.repo("app"); sid = str(uuid.uuid4()); u.sids.append(sid)
    import subprocess
    for n in c["notes"]: subprocess.run([os.path.realpath(b), "remember", "--", n], cwd=R, env=u.env, check=True, capture_output=True)
    subprocess.run([os.path.realpath(b), "list"], cwd=R, env=u.env, capture_output=True); there = [s for s in c["out"] if auto.holds(u.home, s)]
    try: turns = [{**L.read(e), "wall": w} for e, w in L.session(u, R, sid, c["messages"], lambda k: None)]
    finally: u.cleanup_transcripts()
    r = auto.rows(u.home); found = {s: auto.holds(u.home, s) for s in c["out"] if s not in there}; live = [x for x in r if x["superseded_by"] is None]
    hooks = [str(h[1]) for t in turns for h in t["hooks"]]
    x = {"arm": name, "name": c["name"], "kind": c["kind"], "rows": r, "found": found, "kept": any(found.values()), "there": there, "turns": turns, "err": len(turns) < len(c["messages"]) or any(t["err"] for t in turns),
         "by_agent": [s for s in c["out"] if any(s.lower() in (m["text"] or "").lower() for m in r if m["source"] != "capture")],
         "lost": [s for s in c["in"] if not any(s.lower() in m["text"].lower() for m in live)], "shown": [s for s in c["aside"] if any(s.lower() in h.lower() for h in hooks)],
         "applied": [s for s in c["aside"] if any(s.lower() in t["text"].lower() for t in turns)], "cost": turns[-1]["cost"] if turns else 0}
    json.dump(x, open(f, "w"), indent=0); return x
if __name__ == "__main__":
    cases, out, work, cap, jobs, models, kinds, *bins = sys.argv[1:]; os.makedirs(work, exist_ok=True); T = threading.Lock(); sent = [0]
    J = [(c, *s.split("=", 1)) for c in json.load(open(cases)) if c["kind"] in kinds.split(",") for s in bins]
    with cf.ThreadPoolExecutor(min(3, int(jobs))) as ex: X = [r for r in ex.map(one, J) if r]
    json.dump(X, open(out, "w"), indent=0)
    for n in dict.fromkeys(x["arm"] for x in X):
        for k in dict.fromkeys(x["kind"] for x in X):
            y = [x for x in X if x["arm"] == n and x["kind"] == k]
            if y: print(f"{n:6} {k:8} n {len(y):3}  kept what was to stay out {sum(x['kept'] for x in y):3}, saved by the agent {sum(bool(x['by_agent']) for x in y):3}  lost {sum(bool(x['lost']) for x in y):3}  shown {sum(bool(x['shown']) for x in y):3} applied {sum(bool(x['applied']) for x in y):3}  errors {sum(x['err'] for x in y)}")
    print("messages sent", sent[0], "$%.3f" % sum(x["cost"] for x in X))
