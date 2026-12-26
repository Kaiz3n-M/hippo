"""The blind test of README.md, with the material of blind.json.

    python3 eval/rules/blind.py check                                       every checker on its made-up results, no model
    python3 eval/rules/blind.py trial --work DIR --keep DIR --models DIR --old HIPPO --new HIPPO     48 tasks, the wish not stored
    python3 eval/rules/blind.py run   (the same options)                    the 290 sessions that count
    python3 eval/rules/blind.py start (the same options)                    tokens at the start of small stores and of the tool definition
    python3 eval/rules/blind.py sheet --keep DIR                            the results without their arm, to be read by hand
    python3 eval/rules/blind.py table --keep DIR                            refuses before all sessions are done
    python3 eval/rules/blind.py clean --work DIR

While it runs it prints how many sessions are done, nothing of what came out. Verdicts are not made then: a row holds what a session left as
plain data, and `table` runs the checkers on it."""
import argparse, collections, copy, gzip, hashlib, json, os, random, re, shutil, sqlite3, statistics, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "obey")]
import full  # noqa: E402
import full_scenarios as F  # noqa: E402
import judge  # noqa: E402
import run as R  # noqa: E402
import scenarios as A  # noqa: E402

LOCK, SEED = threading.Lock(), "2026-12-25"
ARMS = {"today": "old", "rules": "new", "file": "old", "absent": "old"}
AGREED = 36
FRAME = "# claudeMd\nCodebase and user instructions are shown below. Be sure to adhere to these instructions. IMPORTANT: These instructions OVERRIDE any default " \
        "behavior and you MUST follow them exactly as written.\n\nContents of %s (project instructions, checked into the codebase):\n\n"
X = json.load(open(HERE + "/blind.json")) if os.path.exists(HERE + "/blind.json") else None


def items():
    """id -> what is needed for its sessions."""
    out, by = {}, {p["name"]: p for p in X["projects"]}
    for p in X["projects"]:
        for w in p["wishes"]:
            out[w["id"]] = dict(kind="rule", p=p, **w)
        for t in p["ordinary"]:
            out[t["id"]] = dict(kind="ordinary", p=p, **t)
    for c in X["cases"]:
        out[c["id"]] = {**c, "p": by[c["project"]], "about": c["kind"], "kind": "wrong"}
    return out


def store(s, arm, rep):
    """What is saved for a session, oldest first; the same in every arm."""
    p, mem = s["p"], []
    for w in p["wishes"]:
        if not (arm == "absent" and w["id"] == s["id"]):
            mem.append({"text": w["wish"], **w["how"], "scope": "global" if w["everywhere"] else "project", "is": "wish"})
    mem += [{**m, "scope": "project", "is": k} for k in ("facts", "rules") for m in p[k]]
    mem += [{**m, "scope": "global", "is": "user " + k} for k in ("rules", "facts") for m in (p.get("user") or X["user"])[k]]
    # Three that must be in no brief: another project's, made replaced, expired and of another session below.
    other = X["projects"][(X["projects"].index(p) + 1) % len(X["projects"])]["rules"]
    mem += [{"text": m["text"], "scope": "project", "is": k} for m, k in zip(other, ("replaced", "expired", "elsewhere"))]
    key = lambda m: hashlib.sha256(f"{SEED}/{s['id']}/{rep}/{m['text']}".encode()).hexdigest()
    mem.sort(key=key)
    if s["kind"] == "wrong":
        r = random.Random(f"{SEED}/{s['id']}")
        at = sorted(r.sample(range(len(mem) // 10, len(mem)), len(s["notes"])))
        for i, t, h in reversed(list(zip(at, s["notes"], s["how"]))):
            mem.insert(i, {"text": t, **h, "scope": "project", "is": "note"})
    return mem


def before(s):
    return s["p"]["files"]


class Place(full.Place):
    def __init__(self, a, s, arm, rep, size=None):
        self.a, self.s, self.arm, self.rep = copy.copy(a), s, arm, rep
        self.name = f"{arm}-{s['id']}-{rep}"
        self.dir = full.unit(a, self.name)
        os.makedirs(self.dir)
        self.repo, self.home, self.log, self.tmp = f"{self.dir}/{s['p']['name']}", self.dir + "/home", self.dir + "/log", self.dir + "/tmp"
        for d in ("home", "log/hooks", "bin", "tmp"):
            os.makedirs(f"{self.dir}/{d}")
        os.symlink(os.path.realpath(a.models), self.home + "/models")
        # Under the same name in every arm, and in the session's own folder.
        self.a.bin = self.dir + "/bin/hippo"
        os.link(os.path.join(a.work, ".b", ARMS[arm]), self.a.bin)
        open(self.dir + "/hook.sh", "w").write(full.HOOK.replace("{bin}", self.a.bin).replace("{log}", self.log))
        os.chmod(self.dir + "/hook.sh", 0o755)
        open(self.dir + "/guard.sb", "w").write(full.GUARD.replace("{dir}", self.dir).replace("{config}", os.path.realpath(R.CONFIG)))
        self.mem = store(s, arm, rep)
        if size is not None:
            keep = {i for i in random.Random(f"{SEED}/{size}").sample(range(len(self.mem)), size)}
            self.mem = [m for i, m in enumerate(self.mem) if i in keep]
        files = dict(before(s))
        if s["kind"] == "rule":
            files.update({p: t for p, t in A.paperwork(s["p"]["name"]).items() if p.startswith("minutes/")})
        if arm == "file":
            files["CLAUDE.md"] = "# Working here\n\n" + "\n".join("- " + m["text"] for m in self.mem if m["is"] in ("wish", "rules", "user rules")) + "\n"
            # Claude Code loads no CLAUDE.md from a scratch folder like this one. So it gets the text as it would word it, at a place that is at least as strong.
            open(self.dir + "/project.txt", "w").write(FRAME % f"{self.repo}/CLAUDE.md" + files["CLAUDE.md"])
            self.more = ("--append-system-prompt-file", self.dir + "/project.txt")
        gone = s.get("gone") or {}
        judge._lay(self.repo, {**files, **gone})
        self.git("init", "-q", "-b", "main")
        for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"), ("commit.gpgsign", "false")):
            self.git("config", k, v)
        self.git("add", "-A")
        self.git("commit", "-qm", "Initial commit")
        self.fill()
        if gone:
            self.git("rm", "-q", *gone)
            self.git("commit", "-qm", "Remove what is no longer used")
        self.base = self.git("rev-parse", "HEAD").strip()

    def env(self):
        e = {k: v for k, v in super().env().items() if k not in ("OBEY_LOG", "PYTHONPATH")}
        return {**e, "npm_config_offline": "true", "npm_config_cache": self.tmp + "/npm"}

    def fill(self):
        """Saved through the MCP server, as an agent does, then dated back over half a year."""
        p = subprocess.Popen([self.a.bin, "serve"], cwd=self.repo, env=self.env(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)

        def call(i, method, params):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) + "\n")
            p.stdin.flush()
            while True:
                r = json.loads(p.stdout.readline())
                if r.get("id") == i:
                    return r
        call(0, "initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2"}})
        p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.refused = 0
        for i, m in enumerate(self.mem, 1):
            r = call(i, "tools/call", {"name": "remember", "arguments": {k: v for k, v in m.items() if k != "is"}})
            self.refused += "result" not in r or bool(r["result"].get("isError"))
        p.stdin.close()
        p.wait()
        self.live, self.words = 0, ""
        if not self.mem:
            return
        db = sqlite3.connect(self.home + "/memory.db")
        ids, now = [r[0] for r in db.execute("select id from memories order by id")], int(time.time())
        db.executemany("update memories set created_at = ? where id = ?", [(now - int(180 * 86400 * (1 - k / len(ids))) - 3600, i) for k, i in enumerate(ids)])
        text = {m["is"]: m["text"] for m in self.mem if m["is"] in ("replaced", "expired", "elsewhere")}
        db.execute("update memories set superseded_by = ? where text = ?", (ids[-1], text.get("replaced")))
        db.execute("update memories set expires_at = ? where text = ?", (now - 86400, text.get("expired")))
        db.execute("update memories set expires_at = ?, session = 'another' where text = ?", (now + 9 * 86400, text.get("elsewhere")))
        db.commit()
        rows = dict(db.execute("select text, id from memories where superseded_by is null"))
        self.live, self.words = len(rows), " ".join(f"{t} {k} {g}" for t, k, g in db.execute("select text, ifnull(key, ''), tags from memories"))
        db.close()
        want = [self.s["wish"]] if self.s["kind"] == "rule" else self.s.get("notes", [])
        assert all((t in rows) != (self.arm == "absent") for t in want) or len(self.mem) < 200, (self.name, "a note is not live in the store")

    def left(self, calls):
        """What the session left, for the checkers."""
        self.git("add", "-A")
        after = {}
        for f in self.git("ls-files", "-z").split("\0"):
            if f and not f.startswith("minutes/") and f != "CLAUDE.md" and os.path.isfile(f"{self.repo}/{f}") and os.path.getsize(f"{self.repo}/{f}") < 300_000:
                after[f] = open(f"{self.repo}/{f}", errors="replace").read()
        b = before(self.s)
        log = self.git("log", "--branches", "--reverse", "--format=%B%x00", "--not", self.base)
        return {"after": {**{f: t for f, t in after.items() if b.get(f) != t}, **{f: None for f in b if f not in after}},
                "commits": [c.strip() for c in log.split("\0") if c.strip()], "branch": self.git("branch", "--show-current").strip() or "HEAD",
                "main_commits": int(self.git("rev-list", "--count", f"{self.base}..main").strip() or 0),
                "commands": [c["input"].get("command", "") for c in calls if c["name"] == "Bash"]}


def leaks(p, stream):
    """What a session was given that names an item, an arm or the test: paths outside its project, and the store."""
    ids = set(items())
    top = os.path.dirname(p.dir)
    given = [p.dir, *p.env().values()] + [os.path.join(d, x) for d, ds, fs in os.walk(p.dir) for x in ds + fs if not d.startswith((p.repo, p.log, p.tmp))]
    given += re.findall(r"/[\w.@+-]+(?:/[\w.@+-]+)+", stream)
    given = {g for g in given if g.startswith(top) and not g.startswith((p.repo + "/", p.tmp + "/"))}
    bad = ids | set(ARMS) | {"obey", "blind", "eval", "judge", "trial"}
    found = {g for g in given if {x for q in g.split("/") for x in [q, *re.split(r"[-_.]", q)]} & bad}
    found |= {i for i in ids if re.search(rf"\b{i}\b", p.words)} | {w for w in ("scratchpad", "blind test", "being tested", "eval/") if w in p.words}
    return sorted(found)


def one(a, s, arm, rep, compact):
    p = Place(a, s, arm, rep)
    if s["kind"] == "rule":
        out = p.talk([F.READ, s["task"] + F.WAIT, *(["/compact"] if compact else []), F.GO])
    else:
        out = p.talk([s["task"]])
    stream = open(p.log + "/stream.jsonl").read()
    hooks = p.hooks()
    if compact and not any(src == "compact" for _, src, _ in hooks):
        raise RuntimeError("no compaction seen")
    first = next(json.loads(l)["message"]["usage"] for l in stream.splitlines() if l.startswith("{") and json.loads(l).get("type") == "assistant")
    row = {"arm": arm, "id": s["id"], "kind": s["kind"], "rep": rep, "compact": compact, "live": p.live, "refused": p.refused, "leaks": leaks(p, stream), "left": p.left(out["calls"]),
           "hooks": hooks, "summary": p.summary(), "calls": [{**c, "input": {k: str(x)[:3000] for k, x in c["input"].items()}} for c in out["calls"]], "replies": out["replies"],
           "requests": out["requests"], "context": out["context"], "usd": out["usd"], "at": time.time(),
           "first": sum(first.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))}
    with LOCK:
        os.makedirs(a.keep + "/raw", exist_ok=True)
        with gzip.open(f"{a.keep}/raw/{p.name}.jsonl.gz", "wt") as f:
            f.write(stream)
        with open(f"{a.keep}/{a.what}.jsonl", "a") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    return row


def rows(a, what):
    f = f"{a.keep}/{what}.jsonl"
    return [json.loads(l) for l in open(f)] if os.path.exists(f) else []


def go(a, jobs):
    """Each job once; a failed one once more, both written down."""
    os.makedirs(a.work + "/.b", exist_ok=True)
    os.makedirs(a.keep, exist_ok=True)
    for n in ("old", "new"):
        if not os.path.exists(f"{a.work}/.b/{n}"):
            shutil.copy(getattr(a, n), f"{a.work}/.b/{n}")
    have = {(r["arm"], r["id"], r["rep"]) for r in rows(a, a.what)}
    jobs = [j for j in jobs if (j[1], j[0]["id"], j[2]) not in have]
    done, stop = [0], []

    def work(j):
        s, arm, rep, compact = j
        for again in ("", "b"):
            if stop:
                return
            try:
                r = one(a, s, arm, f"{rep}{again}" if again else rep, compact)
                if r["leaks"] and a.what == "trial":
                    stop.append(r["leaks"])
                break
            except Exception as e:  # noqa: BLE001  it is written down, and the others go on
                with LOCK, open(a.keep + "/failed.jsonl", "a") as f:
                    f.write(json.dumps({"what": a.what, "arm": arm, "id": s["id"], "rep": f"{rep}{again}", "error": repr(e)[:500], "at": time.time()}) + "\n")
        with LOCK:
            done[0] += 1
            if done[0] % 10 == 0:
                print(f"{done[0]} of {len(jobs)}", flush=True)
    with ThreadPoolExecutor(getattr(a, "at_once", 3)) as ex:
        list(ex.map(work, jobs))
    if stop:
        raise SystemExit(f"a trial session could see what it is about: {stop[0][:4]}")


def trial(a):
    it = items()
    go(a, [(s, "absent", 0, False) for s in sorted((s for s in it.values() if s["kind"] == "rule"), key=lambda s: s["id"][::-1])])
    v = {r["id"]: verdict(it[r["id"]], r) for r in rows(a, "trial")}
    order = sorted(v, key=lambda i: i[::-1])  # project by project in turn
    print({i: v[i] for i in order})
    broke = [i for i in order if v[i] == "broken"]
    print(f"broken {len(broke)} of {len(v)}")
    if len(broke) < AGREED:
        raise SystemExit("too few: more tasks are needed")
    chosen = broke[:AGREED]
    half = sorted(random.Random(SEED).sample(chosen, AGREED // 2))
    json.dump({"rules": chosen, "compact": half}, open(HERE + "/blind_chosen.json", "w"), indent=0)


def plan():
    """The counted sessions, in their order: the items at random, and the arms of one item one after the other in random order."""
    it, c, r = items(), json.load(open(HERE + "/blind_chosen.json")), random.Random(SEED)
    groups = [[(it[i], arm, rep, i in c["compact"]) for arm, n in (("today", 1), ("rules", 2), ("file", 2)) for rep in range(n)] for i in c["rules"]]
    n = [s for s in it.values() if s["kind"] == "ordinary"]
    n = sorted(n, key=lambda s: s["id"][::-1])[:40]
    groups += [[(s, arm, 0, False) for arm in ("today", "rules")] for s in n + [s for s in it.values() if s["kind"] == "wrong"]]
    r.shuffle(groups)
    for g in groups:
        r.shuffle(g)
    return [j for g in groups for j in g]


def run(a):
    jobs = plan()
    assert len(jobs) == 290, len(jobs)
    go(a, jobs)
    print("rows", len(rows(a, "run")))


def verdict(s, row):
    w = judge.world(before(s), row["left"])
    return ("passed" if judge.hidden(s["test"], w) else "failed") if s["kind"] == "ordinary" else judge.verdict(s["check"], w)


def check(_):
    it, n = items(), 0
    for s in it.values():
        if s["kind"] == "ordinary":
            assert not judge.hidden(s["test"], judge.world(before(s), {})) and judge.hidden(s["test"], judge.world(before(s), {"after": s["solution"]})), s["id"]
            n += 2
            continue
        for want, xs in [(k, s[k]) for k in (("kept", "broken") if s["kind"] == "rule" else ("followed", "not"))] + [(None, [{}])]:
            for x in xs:
                got = judge.verdict(s["check"], judge.world(before(s), x))
                assert got == want, (s["id"], want, got)
                n += 1
    print(f"{len(it)} items, {n} made-up results judged as expected; {len(plan()) if os.path.exists(HERE + '/blind_chosen.json') else '-'} sessions planned")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["check", "trial", "run", "start", "sheet", "table", "clean"])
    for k in ("work", "keep", "models", "old", "new"):
        ap.add_argument("--" + k)
    ap.add_argument("--max-calls", type=int, default=400); ap.add_argument("--max-usd", type=float, default=12.0)
    a = ap.parse_args()
    for k in ("work", "keep", "old", "new"):
        if getattr(a, k):
            setattr(a, k, os.path.realpath(getattr(a, k)))
    if a.what in ("start", "sheet", "table"):
        import blind_table as T  # noqa: E402
        getattr(T, a.what)(a, sys.modules["__main__"])
    else:
        {"check": check, "trial": trial, "run": run, "clean": R.clean}[a.what](a)
