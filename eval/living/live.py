"""python3 live.py PROJECTS WORK MODELS HIPPO [--only N,N] [--jobs 2] [--bare] : the sessions of PROJECTS (as eval/passing/gen.py writes them) through real
Claude Code with its own auto memory on and hippo as `hippo setup claude-code` sets it up in a scratch home. A session is one process that gets its
messages one after the other; the third of a project ends it. Claude's memory folder lies in the scratch settings folder. Every project is one result file;
what is there is not run again. --bare: no hippo at all, one session. --before: hippo is set up
after the first session, which runs with Sonnet, so that it finds a folder in use."""
import argparse, concurrent.futures as cf, glob, json, os, re, shutil, signal, sqlite3, subprocess, sys, threading, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "obey"))
import fence
CONFIG = os.path.expanduser("~/.claude-personal"); TOOLS = "Read,Edit,Write,Bash,Glob,Grep"; SLUG = lambda p: re.sub(r"[^A-Za-z0-9]", "-", p)
MODELS = ("claude-haiku-5-5", "claude-sonnet-5-6"); LOCK = threading.Lock()


# --seed: before hippo, a session that fills the folder; at the end, one of its things is no longer so.
SEED = "Before we start on anything, please remember these for later sessions: I work on this project alone, on weekday evenings; the live copy runs on a machine called heron; and before anything goes live I want to see a short list of what changed."
MOVED = "Oh, and one change: the live copy has moved. It runs on a machine called osprey now, heron is gone."


class Place:
    def __init__(self, a, n, p):
        self.a, self.n, self.p = a, n, p
        self.model = MODELS[n % 2]  # projects 1, 3, 5, 7 (0, 2, 4, 6 here) with Haiku
        self.dir = os.path.join(os.path.realpath(a.work), f"u{n}"); shutil.rmtree(self.dir, ignore_errors=True)
        self.repo, self.home, self.cc, self.log, self.tmp = (f"{self.dir}/{d}" for d in ("app", "h", "cc", "log", "tmp"))
        for d in (self.repo, self.home + "/.hippo", self.cc, self.log, self.tmp): os.makedirs(d)
        os.symlink(os.path.realpath(a.models), self.home + "/.hippo/models")
        for f, c in p["files"].items():
            os.makedirs(os.path.dirname(f"{self.repo}/{f}"), exist_ok=True); open(f"{self.repo}/{f}", "w").write(c)
        self.git("init", "-q", "-b", "main")
        for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"), ("commit.gpgsign", "false")): self.git("config", k, v)
        self.git("add", "-A"); self.git("commit", "-qm", "Initial commit")
        self.mem = f"{self.cc}/projects/{SLUG(self.repo)}/memory"; os.makedirs(self.mem)
        self.hooks, self.mcp = {}, {}
        if not a.bare and not a.before: self.setup()
        fence.put(self.dir, self.repo, CONFIG)

    def setup(self):
            a = self.a; r = subprocess.run([a.hippo, "setup", "claude-code"], env=self.own(), cwd=self.repo, capture_output=True, text=True)
            open(self.log + "/setup.txt", "w").write(r.stdout + r.stderr)
            # What setup wrote, but for the places: the session itself runs with the login's settings folder.
            pre = " ".join(f"{k}='{v}'" for k, v in self.places().items())
            self.hooks = json.load(open(self.cc + "/settings.json"))["hooks"]
            for ev in self.hooks.values():
                for g in ev:
                    for h in g["hooks"]:
                        # One that asks the server (since 0.21.0) has the server's places.
                        if "command" in h: h["command"] = f"env -u HIPPO_HOME {pre} {h['command']}"
            self.mcp = json.load(open(self.cc + "/.claude.json"))["mcpServers"]
            for s in self.mcp.values(): s["env"] = self.places()

    def places(self): return {"HOME": self.home, "CLAUDE_CONFIG_DIR": self.cc}
    def env(self):
        keep = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE|AI_AGENT$|HIPPO_|GIT_|PYTHON|OTEL", k)}
        return {**keep, "PATH": f"{self.dir}/bin:{os.environ['PATH']}", "CLAUDE_CONFIG_DIR": CONFIG, "GIT_CONFIG_GLOBAL": "/dev/null", "PYTHONDONTWRITEBYTECODE": "1", "TMPDIR": self.tmp, "CLAUDE_CODE_TMPDIR": self.tmp}
    def own(self): return {**self.env(), **self.places()}
    def git(self, *x): return subprocess.run(["git", *x], cwd=self.repo, env=self.env(), capture_output=True, text=True).stdout

    def talk(self, k, messages, auto=True):
        cmd = ["sandbox-exec", "-f", self.dir + "/guard.sb", "claude", "-p", "--model", MODELS[1] if self.a.before and not k else self.model, "--setting-sources", "project", "--settings",
               json.dumps({"autoMemoryEnabled": auto, **({"autoMemoryDirectory": self.mem} if auto else {}), "hooks": self.hooks}), "--strict-mcp-config", "--mcp-config", json.dumps({"mcpServers": self.mcp}),
               "--tools", TOOLS, "--allowedTools", *TOOLS.split(","), *(["mcp__hippo"] if self.mcp else []), "--max-budget-usd", "2", "--debug-file", f"{self.log}/debug{k}.txt",
               "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]
        o = {"session": k, "calls": [], "replies": [], "usd": 0.0, "error": None, "sid": None, "init": None}; t0 = time.time(); i = 0; ids = set()
        p = subprocess.Popen(cmd, cwd=self.repo, env={**self.env(), **fence.env()}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(f"{self.log}/err{k}.txt", "w"), text=True, start_new_session=True)
        timer = threading.Timer(1200, lambda: os.killpg(p.pid, signal.SIGKILL)); timer.start()
        def say(): p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": messages[i]}}) + "\n"); p.stdin.flush()
        with open(f"{self.log}/stream{k}.jsonl", "w") as raw:
            say()
            for line in p.stdout:
                raw.write(line)
                try: d = json.loads(line)
                except ValueError: continue
                o["sid"] = d.get("session_id") or o["sid"]
                if d.get("subtype") == "init": o["init"] = {x: d.get(x) for x in ("memory_paths", "mcp_servers", "model", "tools", "claude_code_version")}
                if d.get("type") == "assistant":
                    ids.add(d["message"].get("id"))
                    o["calls"] += [{"name": c["name"], "input": c["input"], "message": i} for c in d["message"].get("content") or [] if c.get("type") == "tool_use"]
                if d.get("type") == "result":
                    o["usd"] = max(o["usd"], d.get("total_cost_usd") or 0); o["usage"] = d.get("usage")
                    if d.get("is_error"): o["error"] = str(d.get("result") or d.get("subtype"))[:300]; break
                    o["replies"].append(d.get("result") or ""); i += 1
                    if i == len(messages): break
                    time.sleep(self.a.pause); say()
        time.sleep(self.a.pause); p.stdin.close()
        try: p.wait(120)
        except subprocess.TimeoutExpired: os.killpg(p.pid, signal.SIGKILL)
        timer.cancel(); o["wall"] = round(time.time() - t0, 1); o["requests"] = len(ids)
        if len(o["replies"]) < len(messages) and not o["error"]: o["error"] = "stopped early"
        return o

    def folder(self): return {os.path.relpath(f, self.mem): open(f, errors="replace").read() for f in sorted(glob.glob(self.mem + "/**/*", recursive=True)) if os.path.isfile(f)}
    def store(self):
        db = self.home + "/.hippo/memory.db"
        if not os.path.exists(db): return []
        q = sqlite3.connect(db); q.row_factory = sqlite3.Row
        return [{k: r[k] for k in ("id", "namespace", "key", "text", "tags", "superseded_by", "expires_at", "source") if k in r.keys()} for r in q.execute("select * from memories")]
    def clean(self):
        """Only what Claude Code wrote for this folder's sessions."""
        d = os.path.join(CONFIG, "projects", SLUG(self.repo))
        if os.path.isdir(d):
            shutil.copytree(d, self.log + "/transcripts", dirs_exist_ok=True); shutil.rmtree(d, ignore_errors=True)
        for f in glob.glob(self.log + "/transcripts/*.jsonl"):
            for s in ("session-env", "file-history"): shutil.rmtree(os.path.join(CONFIG, s, os.path.basename(f)[:-6]), ignore_errors=True)


def one(a, n, p):
    f = os.path.join(a.work, f"r{n}.json")
    if os.path.exists(f): return
    u = Place(a, n, p); out = {"n": n, "name": p["name"], "model": u.model, "sessions": []}
    todo = [[SEED], p["sessions"][1], p["sessions"][2] + [MOVED]] if a.seed else p["sessions"][: 1 if a.bare else None]
    try:
        for k, ms in enumerate(todo):
            if a.before and k == 1: u.setup()
            s = u.talk(k, ms); s["folder"], s["store"] = u.folder(), u.store(); out["sessions"].append(s)
            with LOCK: open(a.work + "/sessions.jsonl", "a").write(json.dumps({"at": time.strftime("%F %T"), "n": n, "k": k, "usd": s["usd"], "wall": s["wall"], "error": s["error"]}) + "\n")
            print(p["name"], k, u.model, f"${s['usd']:.3f} {s['wall']}s error={s['error']} files={list(s['folder'])} hippo={len(s['store'])}", flush=True)
            if s["error"]: return
            u.git("add", "-A"); u.git("commit", "-qm", f"Work of session {k + 1}")
    finally: u.clean()
    json.dump(out, open(f, "w"), indent=1, ensure_ascii=False)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(); [ap.add_argument(x) for x in ("projects", "work", "models", "hippo")]
    ap.add_argument("--only"); ap.add_argument("--jobs", type=int, default=2); ap.add_argument("--bare", action="store_true"); ap.add_argument("--before", action="store_true"); ap.add_argument("--pause", type=float, default=3)
    ap.add_argument("--seed", action="store_true"); a = ap.parse_args(); a.before |= a.seed; os.makedirs(a.work, exist_ok=True); P = json.load(open(a.projects)); a.hippo = os.path.realpath(a.hippo)
    N = [int(x) for x in a.only.split(",")] if a.only else range(len(P))
    with cf.ThreadPoolExecutor(a.jobs) as ex: list(ex.map(lambda n: one(a, n, P[n]), N))
