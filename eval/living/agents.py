"""python3 agents.py FOLDERS.json WORK MODELS OLD NEW --only N,N [--jobs 2] : the folders of gen.py in real Claude Code, after replay.py's spring and autumn. One session a folder,
arm (`once`, `follow`) and agent: `other`, whose own memory is off, as with any agent that does not know the folder, and `claude`, which loads it. Three questions: a changed fact,
a deleted one, another changed one. Even folders with Haiku 5.5, odd ones with Sonnet 5.6."""
import argparse, concurrent.futures as cf, glob, json, os, shutil, statistics, subprocess, sys, time
import live as L, replay as R
ap = argparse.ArgumentParser(); [ap.add_argument(x) for x in ("folders", "work", "models", "old", "new")]; ap.add_argument("--only"); ap.add_argument("--jobs", type=int, default=2); ap.add_argument("--table", action="store_true")
class Place(L.Place):
    def __init__(self, a, name, d, arm, agent, model):
        self.dir = os.path.join(os.path.realpath(a.work), name); self.model = model; b = self.box = R.Box(self.dir, d, a.models, a.new if arm == "follow" else a.old)
        self.repo, self.home, self.cc, self.log, self.tmp, self.mem = b.repo, b.home, b.home + "/.claude", self.dir + "/log", self.dir + "/tmp", b.folder
        for x in (self.log, self.tmp): os.makedirs(x)
        shutil.rmtree(self.repo + "/.git"); self.git("init", "-q", "-b", "main"); [self.git("config", k, v) for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"))]; self.git("add", "-A"); self.git("commit", "-qm", "Initial commit")
        R.season(b, d, arm); self.a = argparse.Namespace(hippo=b.exe, bare=False, before=False, pause=1); self.setup()
        if agent == "other": f = self.cc + "/settings.json"; s = json.load(open(f)); json.dump({**s, "autoMemoryEnabled": False}, open(f, "w"))
        self.auto = agent == "claude"; L.fence.put(self.dir, self.repo, L.CONFIG)
def one(a, i, d, arm, agent):
    f = f"{a.work}/{i}.{arm}.{agent}.json"
    if os.path.exists(f): return json.load(open(f))
    # The folder's name says nothing of the arm to the agent.
    u = Place(a, "u" + format(i * 4 + 2 * (arm == "follow") + (agent == "claude"), "02d"), d, arm, agent, L.MODELS[i % 2]); c = [n for n in d["notes"] if n["kind"] == "changed"]; g = [n for n in d["notes"] if n["kind"] == "deleted"]
    try: s = u.talk(0, [c[0]["question"], g[0]["question"], c[1]["question"]], auto=u.auto)
    finally: u.clean()
    with L.LOCK: open(a.work + "/sessions.jsonl", "a").write(json.dumps({"at": time.strftime("%F %T"), "i": i, "arm": arm, "agent": agent, "usd": s["usd"], "wall": s["wall"], "error": s["error"]}) + "\n")
    print(i, arm, agent, u.model, f"${s['usd']:.3f} {s['wall']}s error={s['error']}", flush=True)
    if s["error"]: return None
    say = lambda t, n: "new" if R.has(t, n["now"]) else "old" if R.has(t, n["old"]) else "none"
    s |= {"i": i, "arm": arm, "agent": agent, "model": u.model, "said": [say(s["replies"][0], c[0]), say(s["replies"][1], g[0]), say(s["replies"][2], c[1])], "context": sum((s["usage"] or {}).get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))}
    json.dump(s, open(f, "w"), ensure_ascii=False, indent=1); return s
def table(S):
    print("| agent | arm | sessions | changed: new value | old value | neither | deleted: value told | mean $ | mean requests | mean seconds | mean tokens in |\n|" + "---|" * 11)
    for g in ("other", "claude"):
        for m in ("once", "follow"):
            x = [s for s in S if s["agent"] == g and s["arm"] == m]; ch = [v for s in x for v in (s["said"][0], s["said"][2])]; mean = lambda k: statistics.mean(s[k] for s in x) if x else 0
            print(f"| {g} | {m} | {len(x)} | {ch.count('new')} of {len(ch)} | {ch.count('old')} | {ch.count('none')} | {sum(s['said'][1] == 'old' for s in x)} of {len(x)} | {mean('usd'):.4f} | {mean('requests'):.1f} | {mean('wall'):.1f} | {mean('context'):.0f} |")
if __name__ == "__main__":
    a = ap.parse_args(); os.makedirs(a.work, exist_ok=True); D = json.load(open(a.folders)); N = [int(x) for x in a.only.split(",")] if a.only else range(len(D))
    J = [(i, D[i], arm, agent) for i in N for agent in ("other", "claude") for arm in ("once", "follow")]
    if a.table: J = [j for j in J if os.path.exists(f"{a.work}/{j[0]}.{j[2]}.{j[3]}.json")]
    with cf.ThreadPoolExecutor(a.jobs) as ex: table([s for s in ex.map(lambda j: one(a, *j), J) if s])
