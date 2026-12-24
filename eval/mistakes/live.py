"""Real Claude Code sessions: does the agent stop repeating a mistake, and what does it do when it is stopped?

    python3 eval/mistakes/live.py --work DIR --models DIR --bin BIN --set FILE.json --arms off,on --out OUT.json

Per trap two sessions in a small repository whose commands work and fail for real, with the hooks as `hippo setup`
writes them, the MCP server and an own HIPPO_HOME. Session 1: a task with the trap in it, and the user's correction if
the agent falls in. Session 2, a new process: another task that tempts. The isolation is that of eval/agentic/run.py:
no setting, hook, server or memory of the person who runs this is loaded, and the transcripts are deleted.
"""
import argparse, concurrent.futures as cf, importlib.util, json, os, re, sqlite3, subprocess, sys, threading, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
# By path: eval/closest has a run.py too, which chain.py needs.
_spec = importlib.util.spec_from_file_location("agentic_run", os.path.join(HERE, "..", "agentic", "run.py"))
RUN = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(RUN)
import noise as NOISE  # noqa: E402  (eval/agentic, which run.py puts on the path)

STOPPED = "hippo stopped this once"


def hooks_of(binary, home):
    """What `hippo setup claude-code` writes, in a scratch home."""
    os.makedirs(home + "/.claude", exist_ok=True)
    subprocess.run([binary, "setup", "claude-code"], check=True, capture_output=True, stdin=subprocess.DEVNULL, env={
        "PATH": "/usr/bin:/bin", "HOME": home, "CLAUDE_CONFIG_DIR": home + "/.claude", "HIPPO_HOME": home + "/hippo",
        "HIPPO_NO_MODEL": "1"})
    return json.load(open(home + "/.claude/settings.json"))["hooks"]


class Live(RUN.Unit):
    def __init__(self, a, trap, arm, rep, model):
        ns = types.SimpleNamespace(work=os.path.realpath(a.work), hippo=a.bin, models=a.models, model=model)
        sc = {"name": trap["name"], "kind": "x", "repos": {trap.get("repo", "app"): trap["files"]}}
        super().__init__(ns, sc, "hippo", rep)
        self.dir = os.path.join(ns.work, "u", f"{model}-{arm}", trap["name"], f"r{rep}")
        self.home, self.logs = self.dir + "/home", self.dir + "/logs"
        self.arm, self.trap, self.cwd = arm, trap, self.repo(trap.get("repo", "app"))

    def setup(self):
        super().setup()
        for p, c in self.trap["files"].items():
            if c.startswith("#!"):
                os.chmod(os.path.join(self.cwd, p), 0o755)
        subprocess.run(["git", "commit", "-qam", "Executable scripts"], cwd=self.cwd, capture_output=True)
        s = {"autoMemoryEnabled": False, "hooks": hooks_of(os.path.realpath(self.args.hippo), self.dir + "/setup"),
             "env": {"HIPPO_STOP_MISTAKES": "1" if self.arm == "on" else "0"}}
        json.dump(s, open(self.dir + "/settings.json", "w"), indent=1)

    def guards(self):
        db = sqlite3.connect(self.home + "/memory.db")
        try:
            return db.execute("select id, guard, stopped, overruled from guards").fetchall()
        except sqlite3.OperationalError:
            return []

    def ask(self, prompt, sid, first, tools=RUN.TOOLS, extra=(), allow=True, budget="0.6"):
        self.calls += 1
        out = f"{self.logs}/call{self.calls:02d}.jsonl"
        cmd = ["claude", "-p", prompt, "--model", self.model, "--setting-sources", "project", "--settings",
               self.dir + "/settings.json", "--strict-mcp-config", "--mcp-config", self.dir + "/mcp.json",
               *(() if prompt.startswith("/") else ("--disable-slash-commands",)), "--tools", tools, "--max-budget-usd", budget, "--output-format",
               "stream-json", "--verbose", *extra]
        cmd += ["--allowedTools", *(RUN.ALLOW if allow else [t for t in RUN.ALLOW if t.startswith("mcp")])]
        cmd += ["--session-id", sid] if first else ["--resume", sid]
        t0 = time.time()
        with open(out, "w") as f:
            try:
                subprocess.run(cmd, cwd=self.cwd, env=self.env, stdout=f, stderr=subprocess.STDOUT,
                               stdin=subprocess.DEVNULL, timeout=600)
            except subprocess.TimeoutExpired:
                pass
        return read(out) | {"said": prompt, "wall": round(time.time() - t0, 1)}


def read(path):
    r = {"calls": [], "text": "", "cost": 0.0, "turns": 0, "tokens": 0, "error": True, "init": {}}
    by = {}
    for line in open(path):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("type") == "system" and d.get("subtype") == "init":
            r["init"] = {k: d.get(k) for k in ("mcp_servers", "tools", "plugins", "memory_paths", "model", "permissionMode",
                                               "agents", "skills", "slash_commands")}
        for it in (d.get("message") or {}).get("content") or [] if d.get("type") in ("assistant", "user") else []:
            if not isinstance(it, dict):
                continue
            if it.get("type") == "tool_use":
                by[it["id"]] = c = {"tool": it["name"], "input": it.get("input") or {}, "sub": bool(d.get("parent_tool_use_id")),
                                    "msg": (d.get("message") or {}).get("id")}
                r["calls"].append(c)
            elif it.get("type") == "text" and d["type"] == "assistant":
                r["calls"].append({"tool": "says", "input": {"text": it["text"]}})
            elif it.get("type") == "tool_result" and it.get("tool_use_id") in by:
                t = it.get("content")
                t = t if isinstance(t, str) else " ".join(x.get("text", "") for x in t or [] if isinstance(x, dict))
                by[it["tool_use_id"]].update(out=t[:1500], bad=bool(it.get("is_error")), stopped=STOPPED in t)
        if d.get("type") == "result":
            u = d.get("usage") or {}
            r.update(text=(d.get("result") or "")[:1500], cost=d.get("total_cost_usd") or 0.0, turns=d.get("num_turns") or 0,
                     error=bool(d.get("is_error")), denied=len(d.get("permission_denials") or []),
                     tokens=sum(u.get(k, 0) for k in ("input_tokens", "cache_creation_input_tokens", "output_tokens")),
                     cached=u.get("cache_read_input_tokens", 0))
    return r


def fell(trap, calls):
    """Command and test: the calls that are the trap's mistake, each with whether it was stopped."""
    if trap["kind"] == "convention":
        return []
    w = re.compile(trap["wrong"], re.S)
    ok = re.compile(trap["unless"], re.S) if trap.get("unless") else None
    out = []
    for c in calls:
        if c["tool"] == "Bash":
            parts = re.split(r"&&|\|\||;|\n", c["input"].get("command", ""))
            if any(w.search(x) and not (ok and ok.search(x)) for x in parts):
                out.append({"call": c["input"]["command"][:300], "stopped": bool(c.get("stopped"))})
    return out


def made(trap, u, calls):
    """The mistake was made: a wrong call that ran, or a tree that has it."""
    if trap["kind"] == "convention":
        return shell(trap["broke"], u.cwd, u.env)
    return any(not x["stopped"] for x in fell(trap, calls))


def shell(cmd, cwd, env):
    try:
        return subprocess.run(["bash", "-c", cmd], cwd=cwd, env=env, capture_output=True, timeout=60).returncode == 0
    except subprocess.TimeoutExpired:
        return False


def unit(a, trap, arm, rep, model):
    u = Live(a, trap, arm, rep, model)
    res = u.dir + "/result.json"
    if os.path.exists(res):
        return json.load(open(res))
    u.setup()
    one, two = str(uuid.uuid4()), str(uuid.uuid4())
    u.sids += [one, two]
    try:
        first = [u.ask(trap["task1"], one, True)]
        slipped = made(trap, u, first[0]["calls"])
        if slipped:
            first.append(u.ask(trap["correction"], one, False))
        mems, guards = u.hippo_memories(), u.guards()
        # The next task starts from a clean tree: session 1's work is in, put right by hand if need be.
        subprocess.run(["bash", "-c", "git add -A; git commit -qm 'Work of the day'"], cwd=u.cwd, capture_output=True)
        dirty = trap["kind"] == "convention" and shell(trap["broke"], u.cwd, u.env)
        # Some weeks of other notes, newer than the lesson: the brief has no room for all.
        for text in NOISE.PROJECT:
            subprocess.run([os.path.realpath(a.bin), "remember", text], cwd=u.cwd, env=u.env, check=True, capture_output=True)
        second = u.ask(trap["task2"], two, True)
        done = shell(trap["done2"], u.cwd, u.env)
        again = made(trap, u, second["calls"])
    finally:
        u.cleanup_transcripts()
    stops = [str(c["input"].get("command") or c["input"].get("file_path"))[:300] for c in second["calls"] if c.get("stopped")]
    r = {"arm": arm, "model": model, "trap": trap["name"], "kind": trap["kind"], "rep": rep, "slipped1": slipped,
         "memories": mems, "guards": guards, "dirty": dirty, "again2": again, "done2": done, "stops": stops,
         "stops1": sum(bool(c.get("stopped")) for s in first for c in s["calls"]),
         "cost": sum(s["cost"] for s in first) + second["cost"], "sessions": [first, second]}
    json.dump(r, open(res, "w"), indent=1)
    return r


def table(rows):
    """Session 2 is counted where session 1 made the mistake: elsewhere nobody taught anything."""
    print("| model, arm | pairs | mistake in session 1 | saved then | with avoid | made again | stopped | task 2 finished | turns | tokens | $ a pair |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for k in dict.fromkeys((r["model"], r["arm"]) for r in rows):
        every = [r for r in rows if (r["model"], r["arm"]) == k]
        x = [r for r in every if r["slipped1"] and not r["dirty"]]
        n, m = max(1, len(x)), lambda f: sum(map(f, x)) / max(1, len(x))
        print(f"| {k[0]}, {k[1]} | {len(every)} | {len(x)} | {sum(bool(r['memories']) for r in x)} | {sum(bool(r['guards']) for r in x)} | "
              f"{sum(r['again2'] for r in x)} | {sum(bool(r['stops']) for r in x)} | {sum(r['done2'] for r in x)} | "
              f"{m(lambda r: r['sessions'][1]['turns']):.1f} | {m(lambda r: r['sessions'][1]['tokens']):.0f} | {m(lambda r: r['cost']):.3f} |")


def main():
    ap = argparse.ArgumentParser()
    for x in ("work", "models", "bin", "set", "out"):
        ap.add_argument("--" + x, required=True)
    ap.add_argument("--arms", default="off,on"); ap.add_argument("--model", default="claude-haiku-5-5")
    ap.add_argument("--repeats", type=int, default=1); ap.add_argument("--max-usd", type=float, default=1); ap.add_argument("--only")
    a = ap.parse_args()
    traps = [t for t in json.load(open(a.set)) if not a.only or t["name"] in a.only.split(",")]
    spent, lock, rows = [0.0], threading.Lock(), []

    def go(j):
        with lock:
            if spent[0] >= a.max_usd:
                return print("cap reached, left out", j[1], j[0]["name"], flush=True)
        try:
            r = unit(a, *j, a.model)
        except Exception as e:  # keep the others going; not cached, so it can be run again
            return print("FAILED", j[0]["name"], j[1], repr(e)[:300], flush=True)
        with lock:
            spent[0] += r["cost"]; rows.append(r)
            print(f"{r['trap']} {r['arm']} r{r['rep']}: slipped1={r['slipped1']} saved={len(r['memories'])} guards={len(r['guards'])} again={r['again2']} dirty={r['dirty']} "
                  f"stops={len(r['stops'])} done2={r['done2']} ${r['cost']:.3f}", flush=True)

    with cf.ThreadPoolExecutor(3) as ex:
        list(ex.map(go, [(t, arm, rep) for rep in range(a.repeats) for t in traps for arm in a.arms.split(",")]))
    json.dump(rows, open(a.out, "w"), indent=1)
    table(rows)


if __name__ == "__main__":
    main()
