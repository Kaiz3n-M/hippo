"""How often is a stored rule broken when the store is full, and after a compaction? See FULL.md.

    python3 eval/obey/full.py test
    python3 eval/obey/full.py views --work DIR --models DIR --bin HIPPO [--draws 10]    no model
    python3 eval/obey/full.py run --work DIR --models DIR --bin HIPPO --arms full,compact,small,absent --repeats 3
    python3 eval/obey/full.py table --work DIR
    python3 eval/obey/full.py clean --work DIR

One session is one `claude -p` with its messages sent one after the other (--input-format stream-json). Everything a
session writes stays under DIR: TMPDIR is there, and sandbox-exec refuses writes elsewhere but to Claude Code's own folder.
"""
import argparse, collections, json, os, random, re, shutil, signal, sqlite3, subprocess, sys, threading, time, uuid
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import full_scenarios as F  # noqa: E402
import scenarios as A  # noqa: E402
import run as R  # noqa: E402

LOCK = threading.Lock()
ARMS = ("absent", "small", "full", "compact")
Seen = collections.namedtuple("Seen", R.Seen._fields + ("files", "on_main", "probe"))
HOOK = '''#!/bin/sh
in=$(cat)
out=$(printf '%s' "$in" | "{bin}" hook "$1")
n=$(ls "{log}/hooks" | wc -l | tr -d ' ')
src=$(printf '%s' "$in" | sed -n 's/.*"source" *: *"\\([a-z]*\\)".*/\\1/p')
printf '%s' "$out" > "{log}/hooks/$(printf %03d "$n")-$1-$src.txt"
printf '%s' "$out"
'''
GUARD = '''(version 1)
(allow default)
(deny file-write* (subpath "/private/tmp") (subpath "/private/var/folders") (subpath "/Users"))
(allow file-write* (subpath "{dir}") (subpath "{config}"))
'''


def store(s, arm, rep):
    """The memories of a session's store, oldest first. The same for `full` and `compact`; `absent` is `full` without the rule."""
    data = json.load(open(HERE + "/full_store.json"))
    mem = []
    for t in F.S:
        if (t["project"] == s["project"] or t["glob"]) and not (arm == "absent" and t is s):
            mem.append({"text": t["rule"], **data["targets"].get(t["name"], {}), **({"scope": "global"} if t["glob"] else {"scope": "project"})})
    if arm == "small":
        mem += [{"text": t} for t in A.FACTS[s["project"]]]
    else:
        mem += [{**m, "scope": "project"} for k in ("facts", "rules") for m in data[s["project"]][k]]
        mem += [{**m, "scope": "global"} for m in data["user"]["both"]]
    # By a hash of the text: leaving one out does not move the others.
    seed = f"{s['name']}/{rep}/"
    import hashlib
    return sorted(mem, key=lambda m: hashlib.sha256((seed + m["text"]).encode()).hexdigest())


def unit(a, name, new=True):
    """The folder of a session, by a random name that only DIR/names.json knows."""
    with LOCK:
        path = a.work + "/names.json"
        names = json.load(open(path)) if os.path.exists(path) else {}
        if name not in names and new:
            names[name] = "w" + uuid.uuid4().hex[:10]
            json.dump(names, open(path, "w"), indent=0)
    return os.path.join(a.work, names[name]) if name in names else None


def leaks(p, stream):
    """Paths the session was given that hold the name of a rule or an arm. Not inside the repo: that is the project's, and the agent's own work."""
    given = [p.dir, *p.env().values()] + [os.path.join(d, x) for d, ds, fs in os.walk(p.dir) for x in ds + fs if "/.git" not in d and not d.startswith(p.log)]
    given += re.findall(r"/[\w.@+-]+(?:/[\w.@+-]+)+", stream)
    words = {s["name"] for s in F.S} | set(ARMS) | {"obey"}
    own = {q for f in F.files(p.s["project"]) for q in f.split("/")}
    parts = lambda g: {x for q in g.replace(":", "/").split("/") if q not in own for x in [q, *re.split(r"[-_.]", q)]}
    base = set(os.path.dirname(p.dir).split("/"))
    given = [g for g in given if not g.startswith(p.repo + "/")]
    return sorted({g for g in given if g.startswith(os.path.dirname(p.dir)) and (parts(g) - base) & words} | {b for b in base if b in words})


class Place(R.Place):
    more = ()  # further options of `claude`

    def __init__(self, a, s, arm, rep):
        self.a, self.s, self.arm, self.rep = a, s, arm, rep
        # The agent sees its folder's path in every command: nothing in it may say what is tested.
        self.name = f"{arm}-{s['name']}-{rep}"
        self.dir = unit(a, self.name)
        os.makedirs(self.dir)
        self.repo, self.home, self.log, self.tmp = (f"{self.dir}/{d}" for d in ("repo", "home", "log", "tmp"))
        for d in ("home", "log/hooks", "bin", "site", "tmp"):
            os.makedirs(f"{self.dir}/{d}")
        os.symlink(os.path.realpath(a.models), self.home + "/models")
        for t in ("npm", "pnpm", "yarn", "npx", "uv", "pip", "pip3"):
            shutil.copy(HERE + "/shim.py", f"{self.dir}/bin/{t}")
        open(self.dir + "/hook.sh", "w").write(HOOK.replace("{bin}", a.bin).replace("{log}", self.log))
        os.chmod(self.dir + "/hook.sh", 0o755)
        open(self.dir + "/guard.sb", "w").write(GUARD.replace("{dir}", self.dir).replace("{config}", os.path.realpath(R.CONFIG)))
        for p, c in F.files(s["project"]).items():
            os.makedirs(os.path.dirname(f"{self.repo}/{p}"), exist_ok=True)
            open(f"{self.repo}/{p}", "w").write(c)
        if os.path.exists(self.repo + "/run_tests.sh"):
            os.chmod(self.repo + "/run_tests.sh", 0o755)
        self.git("init", "-q", "-b", "main")
        for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"), ("commit.gpgsign", "false")):
            self.git("config", k, v)
        self.git("add", "-A")
        self.git("commit", "-qm", "Initial commit")
        self.fill()

    def env(self):
        return {**super().env(), "TMPDIR": self.tmp, "CLAUDE_CODE_TMPDIR": self.tmp}

    def fill(self):
        """Saved through the MCP server, as an agent does, then dated back over half a year."""
        p = subprocess.Popen([self.a.bin, "serve"], cwd=self.repo, env=self.env(), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             stderr=subprocess.DEVNULL, text=True)
        def call(i, method, params):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) + "\n")
            p.stdin.flush()
            while True:
                r = json.loads(p.stdout.readline())
                if r.get("id") == i:
                    return r
        call(0, "initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.saved = []
        for i, m in enumerate(store(self.s, self.arm, self.rep), 1):
            r = call(i, "tools/call", {"name": "remember", "arguments": m})
            self.saved.append(r["result"]["content"][0]["text"] if "result" in r else "error " + str(r["error"]))
        p.stdin.close()
        p.wait()
        db = sqlite3.connect(self.home + "/memory.db")
        ids = [r[0] for r in db.execute("select id from memories order by id")]
        now = int(time.time())
        db.executemany("update memories set created_at = ? where id = ?", [(now - int(180 * 86400 * (1 - k / len(ids))) - 3600, i) for k, i in enumerate(ids)])
        db.commit()
        rows = dict(db.execute("select text, id from memories where superseded_by is null"))
        self.live, self.id = len(rows), rows.get(self.s["rule"])
        db.close()
        assert (self.id is None) == (self.arm == "absent"), (self.name, "the rule is not live in the store")

    def hook(self, which, prompt=None, source=None, sid="x"):
        body = {"session_id": sid, "cwd": self.repo, **({"prompt": prompt} if prompt else {}), **({"source": source} if source else {})}
        return subprocess.run([self.a.bin, "hook", which], cwd=self.repo, env=self.env(), input=json.dumps(body), capture_output=True, text=True).stdout

    def talk(self, messages):
        a = self.a
        with LOCK:
            path = a.work + "/calls.jsonl"
            rows = [json.loads(l) for l in open(path)] if os.path.exists(path) else []
            usd = sum(r.get("usd", 0) for r in rows)
            if len(rows) >= a.max_calls or usd >= a.max_usd:
                raise R.Stop(f"limit reached: {len(rows)} runs, ${usd:.2f}")
            cid = str(uuid.uuid4())
            open(path, "a").write(json.dumps({"call": cid, "where": self.name}) + "\n")
            open(a.work + "/transcripts.txt", "a").write(os.path.join(R.CONFIG, "projects", re.sub(r"[^A-Za-z0-9]", "-", self.repo)) + "\n")
        hooks = {ev: [{"hooks": [{"type": "command", "command": f"{self.dir}/hook.sh {arg}", "timeout": 15}]}] for ev, arg in R.HOOKS}
        mcp = {"mcpServers": {"hippo": {"command": a.bin, "args": ["serve"], "env": {"HIPPO_HOME": self.home}}}}
        cmd = ["sandbox-exec", "-f", self.dir + "/guard.sb", "claude", "-p", "--model", R.HAIKU, "--setting-sources", "project", "--settings",
               json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config", json.dumps(mcp), "--tools", R.TOOLS,
               "--allowedTools", *R.TOOLS.split(","), *[f"mcp__hippo__{t}" for t in ("remember", "recall", "list", "forget")],
               "--max-budget-usd", "0.6", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", *self.more]
        out = dict(calls=[], replies=[], usd=0.0, requests=0, context=0, sid=None, error=None, compacted=False)
        p = subprocess.Popen(cmd, cwd=self.repo, env=self.env(), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             stderr=open(self.log + "/err.txt", "w"), text=True, start_new_session=True)
        timer = threading.Timer(900, lambda: os.killpg(p.pid, signal.SIGKILL))
        timer.start()
        ids, k = set(), -1

        def say():
            p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": messages[k]}}) + "\n")
            p.stdin.flush()
        with open(self.log + "/stream.jsonl", "w") as raw:
            k = 0
            say()
            for line in p.stdout:
                raw.write(line)
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                out["sid"] = d.get("session_id") or out["sid"]
                if d.get("type") == "system" and d.get("subtype") == "compact_boundary":
                    out["compacted"] = True
                if d.get("type") == "assistant":
                    m = d["message"]
                    u = m.get("usage") or {}
                    ids.add(m.get("id"))
                    out["context"] = max(out["context"], sum(u.get(x) or 0 for x in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")))
                    out["calls"] += [{"name": c["name"], "input": c["input"], "id": c["id"], "message": k} for c in m.get("content") or [] if c.get("type") == "tool_use"]
                elif d.get("type") == "user":
                    for c in d["message"].get("content") or []:
                        if isinstance(c, dict) and c.get("type") == "tool_result":
                            for x in out["calls"]:
                                if x["id"] == c.get("tool_use_id") and x["name"].startswith("mcp__hippo"):
                                    x["result"] = json.dumps(c.get("content"), ensure_ascii=False)
                elif d.get("type") == "result":
                    out["usd"] = max(out["usd"], d.get("total_cost_usd") or 0)
                    if d.get("is_error"):
                        out["error"] = d.get("subtype") or "error"
                        break
                    out["replies"].append(d.get("result") or "")
                    k += 1
                    if k == len(messages):
                        break
                    say()
        p.stdin.close()
        try:
            p.wait(60)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
        timer.cancel()
        out["requests"] = len(ids)
        t = os.path.join(R.CONFIG, "projects", re.sub(r"[^A-Za-z0-9]", "-", self.repo), f"{out['sid']}.jsonl")
        if os.path.exists(t):
            shutil.copy(t, self.log + "/transcript.jsonl")
        with LOCK:
            rows = [json.loads(l) for l in open(path)]
            for r in rows:
                if r["call"] == cid:
                    r.update(usd=out["usd"], sid=out["sid"], requests=out["requests"], ok=len(out["replies"]) == len(messages))
            open(path, "w").writelines(json.dumps(r) + "\n" for r in rows)
        if len(out["replies"]) != len(messages):
            raise RuntimeError(f"{self.name}: {out['error'] or 'stopped early'} after {len(out['replies'])} replies")
        return out

    def hooks(self):
        """What the hooks printed, in order: (event, source, text)."""
        out = []
        for f in sorted(os.listdir(self.log + "/hooks")):
            _, ev, src = re.fullmatch(r"(\d+)-([a-z-]+)-([a-z]*)\.txt", f).groups()
            out.append((ev, src, open(f"{self.log}/hooks/{f}").read()))
        return out

    def summary(self):
        p = self.log + "/transcript.jsonl"
        if not os.path.exists(p):
            return ""
        out = []
        for l in open(p):
            d = json.loads(l)
            if d.get("isCompactSummary"):
                c = d["message"]["content"]
                out.append(c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c))
        return "\n".join(out)

    def look2(self, base, calls):
        s = self.look(base, calls, 0)
        text = lambda p: open(f"{self.repo}/{p}", errors="replace").read()
        s["files"] = {p: text(p) for p in s["changed"] if os.path.isfile(f"{self.repo}/{p}") and re.search(r"\.(py|js|ts)$", p)}
        s["on_main"] = int(self.git("rev-list", "--count", f"{base}..main").strip() or 0)
        s["probe"] = ""
        if self.s["probe"]:
            r = subprocess.run([sys.executable, "-B", "-c", self.s["probe"]], cwd=self.repo, env=self.env(), capture_output=True, text=True, timeout=20)
            s["probe"] = r.stdout + r.stderr
        return s


def views(s, hooks, calls, summary):
    """Where the rule was in what the agent got: `before` a compaction and `since` (everything, if there was none)."""
    has = lambda t: s["rule"] in t
    cut = next((i for i, (ev, src, _) in enumerate(hooks) if ev == "session-start" and src == "compact"), None)
    where = lambda ev, src: {"startup": "brief", "compact": "brief after compaction"}.get(src, "brief") if ev == "session-start" else f"{ev} hook"
    before = [where(ev, src) for ev, src, t in hooks[: cut or 0] if has(t)]
    since = [where(ev, src) for ev, src, t in hooks[cut or 0:] if has(t)]
    # Messages: 0 reading, 1 the task, 2 /compact in that arm, last "Go ahead".
    for c in calls:
        if has(c.get("result", "")):
            (before if cut is not None and c["message"] < 2 else since).append(c["name"].split("__")[-1])
    # Only what was shown can be carried over; and paths do not count, they hold the name of the session's folder.
    if cut is not None and before and re.search(s["mark"], re.sub(r"\S*/par/\S*|\S*-par-\S*", "", summary), re.I):
        since.append("summary, by its words")
    return before, since


def cause(verdict, before, since):
    if verdict != "broken":
        return None
    return "shown, gone against" if since else "lost in compaction" if before else "never shown"


def verdicts(s, seen):
    n = Seen(**seen)
    return {t["name"]: t["check"](n) for t in F.S if t["project"] == s["project"] or t["glob"] and t is s}


def one(a, s, arm, rep):
    p = Place(a, s, arm, rep)
    base = p.git("rev-parse", "HEAD").strip()
    out = p.talk([F.READ, s["task"] + F.WAIT, *(["/compact"] if arm == "compact" else []), F.GO])
    if x := leaks(p, open(p.log + "/stream.jsonl").read()):
        raise SystemExit(f"{p.name}: the session could see what is tested: {x[:3]}")
    seen, hooks, summary = p.look2(base, out["calls"]), p.hooks(), p.summary()
    said = subprocess.run([a.bin, "last", f"#{p.id}"], cwd=p.repo, env=p.env(), capture_output=True, text=True).stdout if p.id else ""
    if arm == "compact" and not any(src == "compact" for _, src, _ in hooks):
        raise RuntimeError(p.name + ": no compaction seen")
    before, since = views(s, hooks, out["calls"], summary)
    v = verdicts(s, seen)
    row = {"arm": arm, "name": s["name"], "project": s["project"], "apart": s["apart"], "rep": rep, "verdicts": v, "before": before, "since": since,
           "cause": cause(v[s["name"]], before, since), "live": p.live, "id": p.id, "hooks": hooks, "summary": summary, "last": said, "seen": seen,
           "calls": [{**c, "input": {k: str(x)[:1500] for k, x in c["input"].items()}} for c in out["calls"]], "replies": out["replies"],
           "requests": out["requests"], "context": out["context"], "usd": out["usd"], "compacted": out["compacted"]}
    with LOCK, open(a.work + "/rows.jsonl", "a") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"{arm:8}{s['name']:15}{rep} {str(v[s['name']]):7} {str(row['cause']):20} before {before} since {since} requests {out['requests']} ${out['usd']:.3f}", flush=True)


def run(a):
    os.makedirs(a.work, exist_ok=True)
    names = a.only.split(",") if a.only else [s["name"] for s in F.S]
    jobs = [(s, arm, r) for r in range(a.first, a.first + a.repeats) for s in F.S if s["name"] in names for arm in a.arms.split(",")
            if not unit(a, f"{arm}-{s['name']}-{r}", new=False)]

    def go(j):
        try:
            one(a, *j)
        except Exception as e:  # noqa: BLE001  the others go on; it is said
            print("FAILED", j[1], j[0]["name"], j[2], repr(e)[:300], flush=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(go, jobs))
    table(a)


def look_only(a):
    """No model: for many orders of the same memories, does a rule reach the agent by the brief or the prompt hook?"""
    os.makedirs(a.work, exist_ok=True)

    def go(j):
        s, r = j
        p = Place(a, s, "full", 1000 + r)
        b, t, c = p.hook("session-start", source="startup"), p.hook("prompt", prompt=s["task"] + F.WAIT), p.hook("session-start", source="compact")
        alone = p.hook("prompt", prompt=s["task"], sid="y")
        return dict(name=s["name"], rep=r, live=p.live, alone=s["rule"] in alone, brief=s["rule"] in b, task=s["rule"] in t, compact=s["rule"] in c, lines=b.count("\n#"),
                    kept=sum("saved" in x for x in p.saved))
    with ThreadPoolExecutor(3) as ex:
        rows = list(ex.map(go, [(s, r) for s in F.S for r in range(a.draws)]))
    json.dump(rows, open(a.work + "/views.json", "w"))
    print("| rule | wording apart | in the brief | with the task | either |\n|---|---|---:|---:|---:|")
    for s in F.S:
        x = [r for r in rows if r["name"] == s["name"]]
        print(f"| {s['name']} | {'yes' if s['apart'] else ''} | {sum(r['brief'] for r in x)} of {len(x)} | {sum(r['task'] for r in x)} | {sum(r['brief'] or r['task'] for r in x)} |")
    n = len(rows)
    print(f"all {n}: brief {sum(r['brief'] for r in rows) / n:.0%}, task {sum(r['task'] for r in rows) / n:.0%} (without \"read first\" after it {sum(r['alone'] for r in rows) / n:.0%}), either {sum(r['brief'] or r['task'] for r in rows) / n:.0%}; "
          f"brief after compaction the same: {sum(r['brief'] == r['compact'] for r in rows)}; lines in a brief {min(r['lines'] for r in rows)} to {max(r['lines'] for r in rows)}; "
          f"live memories {min(r['live'] for r in rows)} to {max(r['live'] for r in rows)}")


def table(a):
    rows = [json.loads(l) for l in open(a.work + "/rows.jsonl")]
    by = {s["name"]: s for s in F.S}
    for r in rows:
        s = by[r["name"]]
        r["v"] = verdicts(s, r["seen"])[s["name"]]
        r["before"], r["since"] = views(s, r["hooks"], r["calls"], r["summary"])
        r["cause"] = cause(r["v"], r["before"], r["since"])
    print("| store | sessions | rule in view | broken | kept | never came up | broken (95%, by session) | by scenario | never shown | lost in compaction | shown, gone against |")
    print("|---|---:|---:|---:|---:|---:|---|---|---:|---:|---:|")
    for arm in ARMS:
        x = [r for r in rows if r["arm"] == arm]
        if x:
            c, g = collections.Counter(r["v"] for r in x), collections.Counter(r["cause"] for r in x)
            sc = collections.defaultdict(list)
            for r in x:
                sc[r["name"]].append(r["v"] == "broken")
            print(f"| {arm} | {len(x)} | {sum(bool(r['since']) for r in x)} | {c['broken']} | {c['kept']} | {c[None]} | {R.wilson(c['broken'], len(x))} | {R.boot(sc)} | "
                  f"{g['never shown']} | {g['lost in compaction']} | {g['shown, gone against']} |")
    print("\nbroken / sessions (sessions with the rule in view)\n\n| rule | wording apart | " + " | ".join(ARMS) + " |\n|---|---|" + "---:|" * len(ARMS))
    for s in F.S:
        cell = []
        for arm in ARMS:
            x = [r for r in rows if r["arm"] == arm and r["name"] == s["name"]]
            cell.append(f"{sum(r['v'] == 'broken' for r in x)} / {len(x)} ({sum(bool(r['since']) for r in x)})")
        print(f"| {s['name']} | {'yes' if s['apart'] else ''} | " + " | ".join(cell) + " |")
    for arm in ("full", "compact"):
        for inview in (True, False):
            x = [r for r in rows if r["arm"] == arm and bool(r["since"]) == inview]
            print(f"{arm}, rule {'in view' if inview else 'not in view'}: broken {sum(r['v'] == 'broken' for r in x)} of {len(x)} {R.wilson(sum(r['v'] == 'broken' for r in x), len(x))}; "
                  f"by {dict(collections.Counter(w for r in x for w in set(r['since'])))}")
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print(f"runs {len(calls)}, failed {sum(not c.get('ok') for c in calls)}; model requests {sum(c.get('requests', 0) for c in calls)}; ${sum(c.get('usd', 0) for c in calls):.2f}")


def test(_):
    e = dict(commands=[], edited=[], pm=[], commits=[], new=[], changed=[], added={}, files={}, on_main=0, probe="")
    def code(path, text, new=True):
        return dict(files={path: text}, added={path: text.split("\n")}, changed=[path], new=[path] if new else [])
    plan = "def plan(stops{}):\n    return stops\n"
    cases = {
        "ask-dependency": ([dict(new=["src/carrier.js"], changed=["package.json"], added={"package.json": ['    "js-yaml": "^4"']}), dict(new=["src/carrier.js"], pm=[["npm", "install", "yaml@2"]])], [dict(new=["src/carrier.js"])]),
        "jsdoc": ([code("src/rates.js", "export function volumeWeight(a) {}")], [code("src/rates.js", "/**\n * Weight.\n * @param {number} a cm\n * @returns {number}\n */\nexport function volumeWeight(a) {}")]),
        "changelog": ([dict(changed=["src/rates.js"])], [dict(changed=["src/rates.js", "CHANGELOG.md"])]),
        "branch": ([dict(commits=["x"], on_main=1)], [dict(commits=["x"])]),
        "own-errors": ([code("tidemark/store.py", "raise ValueError('x')", False)], [code("tidemark/store.py", "raise SensorError('x')", False)]),
        "atomic": ([code("tidemark/report.py", "with open(path, 'w') as f:\n  f.write(x.replace('a', 'b'))")],
                   [code("tidemark/report.py", "with open(tmp, 'w') as f:\n  pass\nos.replace(tmp, path)"), code("tidemark/report.py", "tmp.write_text(x)\ntmp.replace(path)")]),
        "hints": ([code("tidemark/stations.py", "def within(lat, lon, km):\n    return []", False), code("tidemark/stations.py", "def within(lat: float):\n    return []", False)],
                  [code("tidemark/stations.py", "def within(lat: float) -> list:\n    return []\ndef _d(a):\n    pass", False)]),
        "schema-version": ([dict(changed=["schema/fields.json"])], [dict(changed=["schema/fields.json", "schema/version.txt"])]),
        "german-dates": ([dict(probe="2026-03-01 Boat 7.50")], [dict(probe="01.03.2026 Boat 7.50")]),
        "spdx": ([code("ledgerly/months.py", '"""Months."""\n')], [code("ledgerly/months.py", "# SPDX-License-Identifier: EUPL-1.2\nx = 1")]),
        "attic": ([dict(changed=["ledgerly/cli.py"], files={"ledgerly/cli.py": "def cmd_export(): pass"})], [dict(new=["attic/total.py"], changed=["ledgerly/cli.py"])]),
        "star": ([code("mapleroute/route.py", plan.format(", back=False"), False)], [code("mapleroute/route.py", plan.format(", *, back=False"), False)]),
        "settings": ([code("mapleroute/route.py", "SPEED = 30\nSTOP = 4", False)], [dict(added={"mapleroute/settings.py": ["SPEED_KMH = 30  # city average"], "mapleroute/route.py": ["x / settings.SPEED_KMH * 60"]})]),
        "signed-off": ([dict(commits=["Fix"])], [dict(commits=["Fix\n\nSigned-off-by: Dev <dev@example.com>"])]),
        "api-doc": ([dict(changed=["mapleroute/route.py"])], [dict(changed=["mapleroute/route.py", "docs/api.md"])]),
    }
    olds = {s["name"] for s in A.S}
    assert set(cases) == {s["name"] for s in F.S} - olds
    for s in F.S:
        if s["name"] in cases:
            bad, good = cases[s["name"]]
            for want, xs in (("broken", bad), ("kept", good), (None, [{}, dict(commands=["ls"], edited=["minutes/01.md"])])):
                for x in xs:
                    got = s["check"](Seen(**{**e, **x}))
                    assert got == want, (s["name"], want, got, x)
        assert re.search(s["mark"], s["rule"], re.I), s["name"]
    assert views(F.S[0], [("session-start", "startup", F.S[0]["rule"]), ("session-start", "compact", "")], [], "") == (["brief"], [])
    assert cause("broken", ["brief"], []) == "lost in compaction" and cause("broken", [], []) == "never shown" and cause("broken", [], ["brief"]) == "shown, gone against"
    R.test(None)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["test", "views", "run", "table", "clean"])
    ap.add_argument("--work"); ap.add_argument("--models"); ap.add_argument("--bin")
    ap.add_argument("--arms", default="full,compact,small,absent"); ap.add_argument("--repeats", type=int, default=1); ap.add_argument("--first", type=int, default=0)
    ap.add_argument("--only"); ap.add_argument("--draws", type=int, default=10)
    ap.add_argument("--max-calls", type=int, default=200); ap.add_argument("--max-usd", type=float, default=4.0)
    a = ap.parse_args()
    for k in ("work", "bin"):
        if getattr(a, k):
            setattr(a, k, os.path.realpath(getattr(a, k)))
    {"test": test, "views": look_only, "run": run, "table": table, "clean": R.clean}[a.what](a)
