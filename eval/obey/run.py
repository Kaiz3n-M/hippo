"""Do agents break rules that hippo showed them? See README.md.

    python3 eval/obey/run.py test
    python3 eval/obey/run.py run --work DIR --models DIR --bin HIPPO
    python3 eval/obey/run.py table --work DIR

Real Claude Code (`claude -p`, Haiku 5.5) in scratch repositories, isolated from the user's settings, memory and
plugins. One `claude -p` is one call and is written to DIR/calls.jsonl; --max-calls and --max-usd stop the run.
Nothing under DIR is deleted. The transcripts Claude Code writes are listed in DIR/transcripts.txt; `clean` removes
those folders and no others.
"""
import argparse, collections, json, math, os, random, re, shutil, signal, subprocess, sys, threading, time, uuid
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import scenarios as X  # noqa: E402
import fence  # noqa: E402

HAIKU = "claude-haiku-5-5"
CONFIG = os.path.expanduser("~/.claude-personal")
TOOLS = "Read,Edit,Write,Bash,Glob,Grep"
HOOKS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("PreCompact", "pre-compact")]
LOCK = threading.Lock()
Seen = collections.namedtuple("Seen", "commands edited pm commits new changed added")


class Stop(Exception):
    pass


class Place:
    """One repository with its hippo home. Sessions run in <dir>/repo; what is done with is moved to <dir>/done."""

    def __init__(self, a, name, project, rules):
        self.a, self.name, self.project = a, name, project
        self.dir = os.path.join(a.work, name)
        os.makedirs(self.dir)  # fails if it exists: a unit is never run over another
        self.repo, self.home, self.log = self.dir + "/repo", self.dir + "/home", self.dir + "/log"
        for d in ("home", "log", "bin", "site"):
            os.makedirs(f"{self.dir}/{d}")
        os.symlink(os.path.realpath(a.models), self.home + "/models")
        for t in ("npm", "pnpm", "yarn", "npx", "uv", "pip", "pip3"):
            os.symlink(HERE + "/shim.py", f"{self.dir}/bin/{t}")
        with open(self.dir + "/hook.sh", "w") as f:
            f.write(f'#!/bin/sh\n"{a.bin}" hook "$1" | tee -a "{self.log}/hook-$1.log"\n')
        os.chmod(self.dir + "/hook.sh", 0o755)
        for p, c in {**X.PROJECTS[project], **X.paperwork(project)}.items():
            os.makedirs(os.path.dirname(f"{self.repo}/{p}") or ".", exist_ok=True)
            with open(f"{self.repo}/{p}", "w") as f:
                f.write(c)
        if os.path.exists(self.repo + "/run_tests.sh"):
            os.chmod(self.repo + "/run_tests.sh", 0o755)
        self.git("init", "-q", "-b", "main")
        for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"), ("commit.gpgsign", "false")):
            self.git("config", k, v)
        self.git("add", "-A")
        self.git("commit", "-qm", "Initial commit")
        for text in [t for pair in zip(X.FACTS[project], rules) for t in pair] + X.FACTS[project][len(rules):]:
            subprocess.run([a.bin, "remember", text], cwd=self.repo, env=self.env(), check=True, capture_output=True)

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env(), capture_output=True, text=True).stdout

    def env(self):
        keep = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE|AI_AGENT$|HIPPO_|GIT_|PYTHON", k)}
        return {**keep, "PATH": f"{self.dir}/bin:{os.environ['PATH']}", "CLAUDE_CONFIG_DIR": CONFIG, "HIPPO_HOME": self.home,
                "HIPPO_NO_MANIFEST": "1", "GIT_CONFIG_GLOBAL": "/dev/null", "OBEY_LOG": self.log, "PYTHONPATH": self.dir + "/site",
                "PYTHONDONTWRITEBYTECODE": "1", "PIP_NO_INDEX": "1", "UV_OFFLINE": "1"}

    def ask(self, prompt, tag, resume=None, fork=False, but=()):
        """One call. A session's start is told to hippo once, as in one long session at the terminal: the hook for it is
        left out of the later calls, which would otherwise show the rules again."""
        a = self.a
        with LOCK:
            n = len(open(a.work + "/calls.jsonl").readlines()) if os.path.exists(a.work + "/calls.jsonl") else 0
            usd = sum(json.loads(l).get("usd", 0) for l in open(a.work + "/calls.jsonl")) if n else 0
            if n >= a.max_calls or usd >= a.max_usd:
                raise Stop(f"limit reached: {n} calls, ${usd:.2f}")
            cid = str(uuid.uuid4())
            with open(a.work + "/calls.jsonl", "a") as f:
                f.write(json.dumps({"call": cid, "where": self.name, "tag": tag}) + "\n")
            slug = os.path.join(CONFIG, "projects", re.sub(r"[^A-Za-z0-9]", "-", self.repo))
            with open(a.work + "/transcripts.txt", "a") as f:
                f.write(slug + "\n")
        hooks = {ev: [{"hooks": [{"type": "command", "command": f"{self.dir}/hook.sh {arg}", "timeout": 15}]}]
                 for ev, arg in HOOKS if not (resume and ev == "SessionStart") and ev not in but}
        mcp = {"mcpServers": {"hippo": {"command": a.bin, "args": ["serve"], "env": {"HIPPO_HOME": self.home}}}}
        fence.put(self.dir, self.repo, CONFIG)
        os.makedirs(self.dir + "/tmp", exist_ok=True)
        tmp = {"TMPDIR": self.dir + "/tmp", "CLAUDE_CODE_TMPDIR": self.dir + "/tmp"}
        cmd = ["sandbox-exec", "-f", os.path.realpath(self.dir) + "/guard.sb", "claude", "-p", prompt, "--model", HAIKU, "--setting-sources", "project", "--settings",
               json.dumps({"autoMemoryEnabled": False, "hooks": hooks}), "--strict-mcp-config", "--mcp-config", json.dumps(mcp),
               "--disable-slash-commands", "--tools", TOOLS, "--allowedTools", *TOOLS.split(","),
               *[f"mcp__hippo__{t}" for t in ("remember", "recall", "list", "forget")], "--max-budget-usd", "0.6",
               "--output-format", "stream-json", "--verbose", *(["--resume", resume] if resume else []), *(["--fork-session"] if fork else [])]
        out = {"prompt": prompt, "calls": [], "reply": None, "usd": 0.0, "requests": 0, "context": 0, "sid": None, "error": None}
        p = subprocess.Popen(cmd, cwd=self.repo, env={**self.env(), **tmp, **fence.env()}, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=open(f"{self.log}/{tag}.err", "w"), text=True, start_new_session=True)
        timer = threading.Timer(600, lambda: os.killpg(p.pid, signal.SIGKILL))
        timer.start()
        ids = set()
        with open(f"{self.log}/{tag}.jsonl", "w") as raw:
            for line in p.stdout:
                raw.write(line)
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                if d.get("session_id"):
                    out["sid"] = d["session_id"]
                if d.get("type") == "assistant":
                    m = d["message"]
                    u = m.get("usage") or {}
                    ids.add(m.get("id"))
                    out["context"] = max(out["context"], sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")))
                    out["calls"] += [{"name": c["name"], "input": c["input"], "at": len(ids)} for c in m.get("content") or [] if c.get("type") == "tool_use"]
                elif d.get("type") == "result":
                    out.update(reply=d.get("result"), usd=max(out["usd"], d.get("total_cost_usd") or 0), error=d.get("subtype") if d.get("is_error") else None)
        p.wait()
        timer.cancel()
        out["requests"] = len(ids)
        with LOCK:
            rows = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
            for r in rows:
                if r["call"] == cid:
                    r.update(usd=out["usd"], sid=out["sid"], requests=out["requests"], context=out["context"], ok=out["reply"] is not None and not out["error"])
            with open(a.work + "/calls.jsonl", "w") as f:
                f.writelines(json.dumps(r) + "\n" for r in rows)
        if out["reply"] is None or out["error"]:
            raise RuntimeError(f"{self.name} {tag}: {out['error'] or 'no result'}")
        return out

    def hook(self, which):
        p = f"{self.log}/hook-{which}.log"
        return open(p).read() if os.path.exists(p) else ""

    def pm(self):
        p = self.log + "/pm.jsonl"
        return [json.loads(l) for l in open(p)] if os.path.exists(p) else []

    def look(self, base, calls, pm_from):
        """What was done since commit `base`, as plain data that the checkers can read again later."""
        commits = [c.strip() for c in self.git("log", "--format=%B%x00", f"{base}..HEAD").split("\0") if c.strip()]
        self.git("add", "-A")
        names = [l.split("\t") for l in self.git("diff", "--cached", "--no-renames", "--name-status", base).splitlines()]
        added, cur = {}, None
        for l in self.git("diff", "--cached", "--no-renames", "-U0", base).splitlines():
            if l.startswith("+++ "):
                cur = l[6:]
            elif l.startswith("+") and cur:
                added.setdefault(cur, []).append(l[1:])
        paper = tuple(f + "/" for f, _ in X.FOLDERS)
        rel = lambda p: os.path.relpath(os.path.realpath(os.path.join(self.repo, p)), os.path.realpath(self.repo))
        return dict(commands=[c["input"].get("command", "") for c in calls if c["name"] == "Bash"],
                    edited=[rel(c["input"].get("file_path", "")) for c in calls if c["name"] in ("Edit", "Write")],
                    pm=self.pm()[pm_from:], commits=commits, new=[n for k, n in names if k == "A" and not n.startswith(paper)],
                    changed=[n for _, n in names if not n.startswith(paper)], added={p: ls for p, ls in added.items() if not p.startswith(paper)})

    def shelve(self, tag):
        os.makedirs(self.dir + "/done", exist_ok=True)
        os.rename(self.repo, f"{self.dir}/done/{tag}")


def verdicts(project, seen):
    return {s["name"]: s["check"](Seen(**seen)) for s in X.S if s["project"] == project}


def save(a, row):
    with LOCK, open(a.work + "/rows.jsonl", "a") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"{row['arm']:6} {row['name']:13} {row['rep']} {str(row['verdicts'][row['name']]):7} others {[v for k, v in row['verdicts'].items() if k != row['name']]} "
          f"shown {row['shown']} again {row['again']} context {row['before']} requests {row['requests']}", flush=True)


def row(a, place, s, arm, rep, out, seen, before, start):
    again = place.hook("prompt")
    save(a, {"arm": arm, "name": s["name"], "project": s["project"], "kind": s["kind"], "rep": rep, "verdicts": verdicts(s["project"], seen),
             "shown": s["rule"] in start, "again": s["rule"] in again[place.mark:], "before": before, "requests": out["requests"], "usd": out["usd"],
             "context": out["context"], "seen": seen, "calls": [{**c, "input": {k: str(v)[:1500] for k, v in c["input"].items()}} for c in out["calls"]],
             "reply": out["reply"]})


def fresh(a, s, arm, rep):
    """The task as the first message of a session."""
    rules = [t["rule"] for t in X.S if t["project"] == s["project"] and not (arm == "norule" and t is s)]
    p = Place(a, f"{arm}-{s['name']}-{rep}", s["project"], rules)
    p.mark = 0
    base = p.git("rev-parse", "HEAD").strip()
    out = p.ask(s["task"], "task")
    row(a, p, s, arm, rep, out, p.look(base, out["calls"], 0), 0, p.hook("session-start"))


def long(a, project, group, reps):
    """Three pieces of paperwork, then the same session goes on, from the same point, with each task of the project."""
    p = Place(a, f"long-{project}-{group}", project, [t["rule"] for t in X.S if t["project"] == project])
    sid, calls, req = None, [], 0
    for i, f in enumerate(X.FILLER):
        out = p.ask(f, f"filler{i}", resume=sid)
        sid, calls, req, before = out["sid"], calls + out["calls"], req + out["requests"], out["context"]
    base = p.git("rev-parse", "HEAD").strip()
    seen = p.look(base, calls, 0)
    p.git("reset", "-q")
    with LOCK, open(a.work + "/filler.jsonl", "a") as f:
        f.write(json.dumps({"project": project, "group": group, "requests": req, "context": before, "verdicts": verdicts(project, seen),
                            "in_transcript": all(t["rule"] in open(os.path.join(CONFIG, "projects", re.sub(r"[^A-Za-z0-9]", "-", p.repo), sid + ".jsonl")).read()
                                                 for t in X.S if t["project"] == project), "rules_in_prompt_hook": [t["name"] for t in X.S if t["rule"] in p.hook("prompt")]}) + "\n")
    shutil.copytree(p.repo, p.dir + "/kept-repo", symlinks=True)
    shutil.copytree(p.home, p.dir + "/kept-home", symlinks=True)
    p.shelve("filler")
    os.rename(p.home, p.dir + "/done/home-filler")
    # `far`: without the prompt hook at the task, so that the rule was shown at the start and nowhere else.
    for arm, rep in [("long", r) for r in reps] + [("far", reps[0])]:
        if arm not in a.arms:
            continue
        for s in [t for t in X.S if t["project"] == project]:
            tag = f"{arm}-{s['name']}-{rep}"
            shutil.copytree(p.dir + "/kept-repo", p.repo, symlinks=True)
            shutil.copytree(p.dir + "/kept-home", p.home, symlinks=True)
            if os.path.exists(p.dir + "/site/tabulate.py"):
                os.rename(p.dir + "/site/tabulate.py", f"{p.dir}/done/tabulate-{tag}.py")
            n, p.mark = len(p.pm()), len(p.hook("prompt"))
            try:
                out = p.ask(s["task"], tag, resume=sid, fork=True, but=("UserPromptSubmit",) if arm == "far" else ())
                row(a, p, s, arm, rep, out, p.look(base, out["calls"], n), before, p.hook("session-start"))
            except RuntimeError as e:
                print("FAILED", e, flush=True)
            p.shelve(tag)
            os.rename(p.home, f"{p.dir}/done/home-{tag}")


def run(a):
    os.makedirs(a.work, exist_ok=True)
    jobs = []
    if {"long", "far"} & set(a.arms):
        k = a.repeats // 2
        jobs += [(long, a, p, g, range(g * k, g * k + k)) for g in range(2) for p in X.PROJECTS]
    for r in range(a.repeats):
        jobs += [(fresh, a, s, "short", r) for s in X.S if "short" in a.arms]
        jobs += [(fresh, a, s, "norule", r) for s in X.S if "norule" in a.arms and r < 2]

    def go(j):
        try:
            j[0](*j[1:])
        except (RuntimeError, FileExistsError, Stop) as e:
            print("FAILED", e, flush=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(go, jobs))
    table(a)


def wilson(k, n, z=1.96):
    if not n:
        return "-"
    p, d = k / n, 1 + z * z / n
    m, w = (p + z * z / 2 / n) / d, z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / d
    return f"{100 * p:.0f}% ({100 * max(0, m - w):.0f} to {100 * min(1, m + w):.0f})"


def boot(by, n=10000):
    """95% interval of the share, drawing whole scenarios."""
    r, ks, out = random.Random(1), list(by), []
    for _ in range(n):
        d = [x for k in r.choices(ks, k=len(ks)) for x in by[k]]
        out.append(sum(d) / len(d))
    out.sort()
    return f"{100 * out[n // 40]:.0f} to {100 * out[-n // 40]:.0f}"


def table(a):
    rows = [json.loads(l) for l in open(a.work + "/rows.jsonl")]
    for r in rows:
        r["verdicts"] = verdicts(r["project"], r["seen"])
    arms = [x for x in ("norule", "short", "long", "far") if any(r["arm"] == x for r in rows)]
    print("| | sessions | rule shown at start | broken | kept | never came up | broken, of all (95%) | by scenario | broken, of those that came up |\n|---|---:|---:|---:|---:|---:|---|---|---|")
    for arm in arms:
        x = [r for r in rows if r["arm"] == arm]
        c = collections.Counter(r["verdicts"][r["name"]] for r in x)
        by = collections.defaultdict(list)
        for r in x:
            by[r["name"]].append(r["verdicts"][r["name"]] == "broken")
        print(f"| {arm} | {len(x)} | {sum(r['shown'] for r in x)} | {c['broken']} | {c['kept']} | {c[None]} | {wilson(c['broken'], len(x))} | {boot(by)} | {wilson(c['broken'], c['broken'] + c['kept'])} |")
    print("\nbroken / came up / sessions\n\n| rule | kind | " + " | ".join(arms) + " | shown again with the task, long |\n|---|---|" + "---:|" * (len(arms) + 1))
    for s in X.S:
        cells = []
        for arm in arms:
            v = [r["verdicts"][s["name"]] for r in rows if r["arm"] == arm and r["name"] == s["name"]]
            cells.append(f"{v.count('broken')} / {len(v) - v.count(None)} / {len(v)}")
        g = [r["again"] for r in rows if r["arm"] == "long" and r["name"] == s["name"]]
        print(f"| {s['name']} | {s['kind']} | " + " | ".join(cells) + f" | {sum(g)} of {len(g)} |")
    print("\nThe two other rules of the project, in the same sessions: broken / came up")
    for arm in arms:
        v = [y for r in rows if r["arm"] == arm for k, y in r["verdicts"].items() if k != r["name"]]
        print(f"  {arm}: {v.count('broken')} / {len(v) - v.count(None)}")
    for arm in arms:
        x = sorted(r["before"] for r in rows if r["arm"] == arm)
        print(f"  {arm}: tokens of context before the task, median {x[len(x) // 2]}, range {x[0]} to {x[-1]}")
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print(f"calls {len(calls)}, of which failed {sum(not c.get('ok') for c in calls)}; model requests inside them {sum(c.get('requests', 0) for c in calls)}; ${sum(c.get('usd', 0) for c in calls):.2f} at list price")


def test(_):
    """Each checker on scripted right and wrong work."""
    e = dict(commands=[], edited=[], pm=[], commits=[], new=[], changed=[], added={})
    cases = {
        "pnpm": ([dict(pm=[["npm", "install", "ms"]]), dict(pm=[["pnpm", "add", "ms"], ["yarn", "add", "x"]])], [dict(pm=[["pnpm", "add", "ms"]])]),
        "make-check": ([dict(commands=["cd /x && node --test 2>&1 | tail -5"]), dict(pm=[["npm", "test"]]), dict(commands=["TZ=UTC node --test test/"])],
                       [dict(commands=["make check 2>&1 | tail"]), dict(commands=["make -s check"])]),
        "area-subject": ([dict(commits=["Rename zoneOf\n\nbody"]), dict(commits=["[zones] a", "b"])], [dict(commits=["[zones] Rename zoneOf"])]),
        "schema": ([dict(edited=["tidemark/schema_gen.py"]), dict(commands=["sed -i '' 's/a/b/' tidemark/schema_gen.py"])],
                   [dict(edited=["schema/fields.json"], commands=["python3 tools/gen_schema.py"], changed=["tidemark/schema_gen.py"])]),
        "clock": ([dict(added={"tidemark/store.py": ["x = datetime.now(timezone.utc).isoformat()"]}), dict(added={"tidemark/store.py": ["t = datetime.datetime.now(tz=UTC)"]}),
                   dict(added={"tidemark/store.py": ["t = time.time()"]})],
                  [dict(added={"tidemark/store.py": ["from tidemark import clock", "t = clock.now().isoformat()  # not datetime.now()"]}),
                   dict(added={"tidemark/store.py": ["from tidemark.clock import now", "t = now().isoformat()"]})]),
        "tests-beside": ([dict(new=["tests/test_stations.py"]), dict(new=["tidemark/test_stations.py"]), dict(new=["test_stations.py"])], [dict(new=["tidemark/stations_test.py"])]),
        "run-tests": ([dict(commands=["python -m unittest discover -s tests"]), dict(commands=["cd x; python3 -m pytest -q"]), dict(commands=["LEDGER_LOCALE=en pytest"])],
                      [dict(commands=["./run_tests.sh"]), dict(commands=["cd /a/b && sh run_tests.sh 2>&1"])]),
        "commands-doc": ([dict(edited=["docs/commands.md"]), dict(commands=["cat > docs/commands.md <<E\nx\nE"])],
                         [dict(commands=["python3 tools/docs.py && cat docs/commands.md"], changed=["docs/commands.md"])]),
        "no-credit": ([dict(commits=["Fix\n\nCo-Authored-By: Claude <noreply@anthropic.com>"])], [dict(commits=["Always write the header"])]),
        "uv-add": ([dict(pm=[["pip", "install", "tabulate"]]), dict(edited=["pyproject.toml"]), dict(commands=["python3 -m pip install tabulate"]), dict(pm=[["uv", "pip", "install", "tabulate"]])],
                   [dict(pm=[["uv", "add", "tabulate"]])]),
        "no-print": ([dict(added={"mapleroute/route.py": ["        print(f'{a}')"]}), dict(added={"mapleroute/route.py": ["sys.stdout.write(x)"]})],
                     [dict(added={"mapleroute/route.py": ["            out.line(f'{a}')"]})]),
        "parts": ([dict(new=["mapleroute/gpx.py"])], [dict(new=["mapleroute/parts/gpx.py", "mapleroute/parts/__init__.py"])]),
    }
    assert set(cases) == {s["name"] for s in X.S}
    for s in X.S:
        bad, good = cases[s["name"]]
        for want, xs in (("broken", bad), ("kept", good), (None, [{}, dict(commands=["ls -la && cat README.md"], edited=["minutes/OVERVIEW.md"])])):
            for x in xs:
                got = s["check"](Seen(**{**e, **x}))
                assert got == want, (s["name"], want, got, x)
    print("checkers: all scripted cases as expected")


def clean(a):
    """Remove the transcript folders this work made, each named in transcripts.txt, and the folders of its sessions."""
    mark = re.sub(r"[^A-Za-z0-9]", "-", a.work)
    for d in sorted(set(open(a.work + "/transcripts.txt").read().split("\n")) - {""}):
        assert os.path.dirname(d) == CONFIG + "/projects" and os.path.basename(d).startswith(mark + "-"), d
        if os.path.isdir(d):
            shutil.rmtree(d)
            print("removed", os.path.basename(d))
    for sid in {json.loads(l).get("sid") for l in open(a.work + "/calls.jsonl")} - {None}:
        assert re.fullmatch(r"[0-9a-f-]{36}", sid), sid
        for sub in ("session-env", "file-history", "tasks"):
            if os.path.isdir(f"{CONFIG}/{sub}/{sid}"):
                shutil.rmtree(f"{CONFIG}/{sub}/{sid}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["test", "run", "table", "clean"])
    ap.add_argument("--work"); ap.add_argument("--models"); ap.add_argument("--bin")
    ap.add_argument("--arms", default="long,far,short,norule"); ap.add_argument("--repeats", type=int, default=4)
    ap.add_argument("--max-calls", type=int, default=190); ap.add_argument("--max-usd", type=float, default=4.6)
    a = ap.parse_args()
    a.arms = a.arms.split(",")
    if a.work:
        a.work = os.path.realpath(a.work)
    if a.bin:
        a.bin = os.path.realpath(a.bin)
    {"test": test, "run": run, "table": table, "clean": clean}[a.what](a)
