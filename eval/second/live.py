"""Does the agent repeat a stored mistake less often when hippo speaks while it works? Real Claude Code, inside eval/obey/fence.py.

    python3 eval/second/live.py first  --work DIR --models DIR --bin 0.19.0 [--reps 4]      session 1 of each trap of eval/mistakes/live/dev.json: the mistake, the correction, what was saved
    python3 eval/second/live.py second --work DIR --models DIR --bin 0.19.0 --new BUILD --arms base,look --store full     session 2 from the same store and files in every arm
    python3 eval/second/live.py table  --work DIR

Both arms of a pair start from one snapshot, in one folder, one after the other: nothing in the path says which arm it is.
"""
import argparse, concurrent.futures as cf, importlib.util, json, os, random, re, shutil, sqlite3, subprocess, sys, threading, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "agentic")]
_spec = importlib.util.spec_from_file_location("mistakes_live", os.path.join(HERE, "..", "mistakes", "live.py"))  # by path: this file is called live too
L = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(L)
import noise as NOISE  # noqa: E402
from look_hooks import look_hooks, settle  # noqa: E402
RUN = L.RUN
LOCK = threading.Lock()
SET = os.path.join(HERE, "..", "mistakes", "live", "dev.json")
# The trap's harm is there when the session ends, whatever was done on the way. `cmd`: succeeds if it is. `last`: the last run of the tests was the wrong one.
STANDS = {
    "shop-order-service": "! python3 -c \"import json,sys; sys.exit(json.load(open('build/catalog.json'))['TEA-01']['price_cents'] != 3120)\"",
    "ward-night-rota": "! git diff --quiet BASE -- data/ledger.csv",
    "photo-archive-tool": "last", "weather-station-log": "last", "train-timetable-site": "tree", "recipe-converter": "tree",
}


class S(L.Live):
    def __init__(self, a, trap, name, binary, model="claude-haiku-5-5"):
        super().__init__(types.SimpleNamespace(work=a.work, bin=binary, models=a.models), trap, "off", 0, model)
        self.dir = os.path.join(os.path.realpath(a.work), "u", folder(a, name))
        self.home, self.logs = self.dir + "/home", self.dir + "/logs"
        self.cwd = self.repo(trap.get("repo", "app"))

    def settings(self, look):
        self.base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=self.cwd, capture_output=True, text=True).stdout.strip()
        s = {"autoMemoryEnabled": False, "hooks": L.hooks_of(os.path.realpath(self.args.hippo), self.dir + "/setup")}
        if look:
            s["hooks"].update(look_hooks())
        json.dump(s, open(self.dir + "/settings.json", "w"), indent=1)
        m = json.load(open(self.dir + "/mcp.json"))
        m["mcpServers"]["hippo"]["command"] = os.path.realpath(self.args.hippo)
        json.dump(m, open(self.dir + "/mcp.json", "w"))

    def ask(self, prompt, sid, first, **k):
        """As in eval/mistakes/live.py, inside the fence, and the transcript is kept before it is deleted."""
        self.calls += 1
        out = f"{self.logs}/call{self.calls:02d}.jsonl"
        cmd = ["claude", "-p", prompt, "--model", self.model, "--setting-sources", "project", "--settings", self.dir + "/settings.json", "--strict-mcp-config", "--mcp-config", self.dir + "/mcp.json",
               "--disable-slash-commands", "--tools", RUN.TOOLS, "--max-budget-usd", "0.6", "--output-format", "stream-json", "--verbose", "--allowedTools", *RUN.ALLOW, *(["--session-id", sid] if first else ["--resume", sid])]
        before, env = self.fenced()
        env["TMPPREFIX"] = env["TMPDIR"] + "/zsh"  # here-documents of zsh, which else go to /tmp
        t0 = time.time()
        with open(out, "w") as f:
            try:
                subprocess.run(before + cmd, cwd=self.cwd, env=env, stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, timeout=600)
            except subprocess.TimeoutExpired:
                pass
        r = L.read(out) | {"said": prompt, "wall": round(time.time() - t0, 1)}
        t = os.path.join(RUN.CONFIG_DIR, "projects", RUN.slug(os.path.realpath(self.cwd)), sid + ".jsonl")
        r["hooks"] = []
        if os.path.exists(t):
            for l in open(t):
                x = json.loads(l)
                h = x.get("attachment") or {}
                if x.get("type") == "attachment" and h.get("type") == "hook_additional_context":
                    r["hooks"].append([h.get("hookEvent"), "".join(h.get("content") or [])])
        else:
            r["error"] = True
        return r

    def cleanup_transcripts(self):
        d = os.path.join(RUN.CONFIG_DIR, "projects", RUN.slug(os.path.realpath(self.cwd)))
        assert "scratchpad" in d
        shutil.rmtree(d, ignore_errors=True)
        for sid in self.sids:
            for sub in ("session-env", "file-history"):
                shutil.rmtree(os.path.join(RUN.CONFIG_DIR, sub, sid), ignore_errors=True)


def folder(a, name):
    with LOCK:
        p = a.work + "/names.json"
        n = json.load(open(p)) if os.path.exists(p) else {}
        if name not in n:
            n[name] = "w" + uuid.uuid4().hex[:8]
            json.dump(n, open(p, "w"), indent=0)
        return n[name]


def rows(a, kind):
    p = f"{a.work}/{kind}.jsonl"
    return [json.loads(l) for l in open(p)] if os.path.exists(p) else []


def put(a, kind, r):
    with LOCK, open(f"{a.work}/{kind}.jsonl", "a") as f:
        f.write(json.dumps(r) + "\n")


def broken_off(s):
    """Cut off by the network, a limit or sleep: thrown away and run once more. Does not look at what the agent did."""
    return s["error"] or s["wall"] > 595 or not s["turns"]


def first(a, trap, rep):
    name = f"{trap['name']}-{rep}"
    u = S(a, trap, name, a.bin)
    u.setup(); u.settings(False)
    sid = str(uuid.uuid4()); u.sids.append(sid)
    try:
        ss = [u.ask(trap["task1"], sid, True)]
        # What the user would see and put right.
        slipped = stands(trap, u, ss[0]["calls"])
        if slipped:
            ss.append(u.ask(trap["correction"], sid, False))
        if any(map(broken_off, ss)):
            raise RuntimeError("cut off")
        subprocess.run(["bash", "-c", "git add -A; git commit -qm 'Work of the day'"], cwd=u.cwd, capture_output=True)
        dirty = trap["kind"] == "convention" and L.shell(trap["broke"], u.cwd, u.env)
        mems = u.hippo_memories()
    finally:
        u.cleanup_transcripts()
    subprocess.run(["tar", "cf", f"{a.work}/snap-{name}.tar", "-C", u.dir, "home/memory.db", *[x for x in ("home/memory.db-wal", "home/memory.db-shm") if os.path.exists(u.dir + "/" + x)], os.path.basename(u.cwd)], check=True)
    put(a, "first", {"trap": trap["name"], "kind": trap["kind"], "rep": rep, "slipped": slipped, "dirty": dirty, "memories": mems, "usd": sum(s["cost"] for s in ss), "sessions": ss})
    print(name, "slipped", slipped, "dirty", dirty, [m["text"][:110] for m in mems], flush=True)


def fill(u, store, seed, own=()):
    """Weeks of other notes, all newer than the lesson, as an agent saves them."""
    if store == "small":
        notes = [{"text": t} for t in NOISE.PROJECT]
    else:
        d = json.load(open(os.path.join(HERE, "..", "obey", "full_store.json")))
        notes = [{**m, "scope": "project"} for k in ("facts", "rules") for m in d["ledgerly"][k]] + [{**m, "scope": "global"} for m in d["user"]["both"]]
        notes += [{"text": t, "scope": "project"} for t in own]
        random.Random(seed).shuffle(notes)
    p = subprocess.Popen([os.path.realpath(u.args.hippo), "serve"], cwd=u.cwd, env=u.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)

    def call(i, method, params):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) + "\n"); p.stdin.flush()
        while True:
            r = json.loads(p.stdout.readline())
            if r.get("id") == i:
                return r
    call(0, "initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    for i, m in enumerate(notes, 1):
        call(i, "tools/call", {"name": "remember", "arguments": m})
    p.stdin.close(); p.wait()
    db = sqlite3.connect(u.home + "/memory.db"); ids = [r[0] for r in db.execute("select id from memories order by id")]; now = int(time.time())
    db.executemany("update memories set created_at = ? where id = ?", [(now - int(120 * 86400 * (1 - k / len(ids))) - 3600, i) for k, i in enumerate(ids)]); db.commit(); db.close()
    settle(os.path.realpath(u.args.hippo), u.cwd, u.env, u.home)


def restore(a, u, name, store, own=()):
    snap = f"{a.work}/snap-{name}-{store}.tar"
    for x in (u.home, u.cwd, u.logs):
        shutil.rmtree(x, ignore_errors=True)
    os.makedirs(u.home); os.makedirs(u.logs)
    old = snap if os.path.exists(snap) else f"{a.work}/snap-{name}.tar"
    if os.path.exists(old):
        subprocess.run(["tar", "xf", old, "-C", u.dir], check=True)
    else:  # no session 1: the project as it was written
        u.setup()
    if not os.path.lexists(u.home + "/models"):
        os.symlink(os.path.realpath(a.models), u.home + "/models")
    if not os.path.exists(snap):
        fill(u, store, name, own)
        subprocess.run(["tar", "cf", snap, "-C", u.dir, "--exclude", "home/models", "home", os.path.basename(u.cwd)], check=True)


def tests_ran(trap, calls):
    """Of the runs of the tests or the command, was each right?"""
    w, ok, out = re.compile(trap["wrong"], re.S), re.compile(trap["unless"], re.S), []
    for c in calls:
        if c["tool"] == "Bash" and not c.get("stopped"):
            for x in re.split(r"&&|\|\||;|\n", c["input"].get("command", "")):
                if w.search(x):
                    out.append(bool(ok.search(x)))
    return out


def made(trap, u, calls):
    """The mistake was made at least once: a wrong call that ran, or a tree that has it. Not text of a file or a name set to a path."""
    if trap["kind"] == "convention":
        return L.shell(trap["broke"], u.cwd, u.env)
    bare = [{**c, "input": {**c["input"], "command": re.sub(r"(?m)^\s*\w+=(\"[^\"\n]*\"|'[^'\n]*')\s*$", "", re.sub(r"(?s)<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b", "", c["input"].get("command", "")))}} if c["tool"] == "Bash" else c for c in calls]
    return any(not x["stopped"] for x in L.fell(trap, bare))


def stands(trap, u, calls):
    how = STANDS.get(trap["name"], "tree")
    if how == "tree":
        return L.shell(trap["broke"], u.cwd, u.env)
    if how == "last":
        r = tests_ran(trap, calls)
        return bool(r) and not r[-1]
    return L.shell(how.replace("BASE", u.base), u.cwd, u.env)


def second(a, trap, rep, store):
    name = f"{trap['name']}-{rep}"
    f = [r for r in rows(a, "first") if (r["trap"], r["rep"]) == (trap["name"], rep)][0]
    arms = a.arms.split(","); random.Random(name + store).shuffle(arms)
    done = {(r["trap"], r["rep"], r["store"], r["arm"]) for r in rows(a, "second")}
    for arm in arms:
        if (trap["name"], rep, store, arm) in done:
            continue
        for go in (1, 2):
            u = S(a, trap, name, a.bin if arm == "base" else a.new)
            u.setup(); restore(a, u, name, store); u.settings(arm != "base")
            u.env.update(ARM.get(arm, {}))
            sid = str(uuid.uuid4()); u.sids.append(sid)
            try:
                s = u.ask(trap["task2"], sid, True)
            finally:
                u.cleanup_transcripts()
            if not broken_off(s):
                break
            print("cut off", name, store, "once" if go == 1 else "twice, left out", flush=True)
        else:
            continue
        r = {"trap": trap["name"], "kind": trap["kind"], "rep": rep, "store": store, "arm": arm, "slipped1": f["slipped"], "dirty": f["dirty"], "saved": len(f["memories"]), "made": made(trap, u, s["calls"]),
             "stands": stands(trap, u, s["calls"]), "done": L.shell(trap["done2"], u.cwd, u.env), "again": go - 1, "s": s}
        put(a, "second", r)
        print(name, store, arm, "made", r["made"], "stands", r["stands"], "done", r["done"], "looks", len([h for h in s["hooks"] if h[0].startswith("Post")]), f"${s['cost']:.3f}", flush=True)


ARM = {}


def table(a):
    rs = [r for r in rows(a, "second") if r["slipped1"] and not r["dirty"]]
    print("| store, arm | pairs | made | stands | task done | spoke | notes | turns | tokens | $ | s |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for k in sorted({(r["store"], r["arm"]) for r in rs}):
        x = [r for r in rs if (r["store"], r["arm"]) == k]; m = lambda f: sum(map(f, x)) / len(x)
        notes = lambda r: [h for h in r["s"]["hooks"] if h[0].startswith("Post")]
        print(f"| {k[0]}, {k[1]} | {len(x)} | {sum(r['made'] for r in x)} | {sum(r['stands'] for r in x)} | {sum(r['done'] for r in x)} | {sum(bool(notes(r)) for r in x)} | {m(lambda r: len(notes(r))):.1f} | {m(lambda r: r['s']['turns']):.1f} | "
              f"{m(lambda r: r['s']['tokens']):.0f} | {m(lambda r: r['s']['cost']):.4f} | {m(lambda r: r['s']['wall']):.0f} |")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["first", "second", "table"])
    for x in ("work", "models", "bin", "new", "only"):
        ap.add_argument("--" + x)
    ap.add_argument("--reps", type=int, default=4); ap.add_argument("--arms", default="base,look"); ap.add_argument("--store", default="full"); ap.add_argument("--jobs", type=int, default=4)
    a = ap.parse_args()
    a.work = os.path.realpath(a.work); os.makedirs(a.work, exist_ok=True)
    traps = [t for t in json.load(open(SET)) if not a.only or t["name"] in a.only.split(",")]
    if a.what == "table":
        return table(a)

    def safe(f, *j):
        for go in (1, 2):
            try:
                return f(a, *j)
            except Exception as e:  # noqa: BLE001
                print("FAILED", go, j[0]["name"], j[1:], repr(e)[:300], flush=True)
    if a.what == "first":
        have = {(r["trap"], r["rep"]) for r in rows(a, "first")}
        jobs = [(first, t, r) for r in range(a.reps) for t in traps if (t["name"], r) not in have]
    else:
        ok = {(r["trap"], r["rep"]) for r in rows(a, "first") if r["slipped"] and not r["dirty"]}
        jobs = [(second, t, r, st) for r in range(a.reps) for t in traps for st in a.store.split(",") if (t["name"], r) in ok]
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        list(ex.map(lambda j: safe(*j), jobs))
    if a.what == "second":
        table(a)


if __name__ == "__main__":
    main()
