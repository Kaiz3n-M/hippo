#!/usr/bin/env python3
"""Does memory make a coding agent better at doing things it has done before?

Runs the scenarios in scenarios.py through real Claude Code (`claude -p`) with
the harness of eval/agentic, and grades the last session of each from the log
of the commands that were executed. Python 3 standard library only.

    python3 eval/procedural/run.py --selftest
    python3 eval/procedural/run.py --work /tmp/proc --models ~/.hippo/models \\
        --hippo 0.11.0=/path/to/hippo --hippo new=target/release/hippo \\
        --conditions none,automem,hippo --split dev --repeats 3 --jobs 8

Finished units are cached under --work as result.json. See README.md.
"""
import argparse
import concurrent.futures as cf
import glob
import hashlib
import http.server
import importlib.util
import json
import os
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import uuid

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


sys.dont_write_bytecode = True
A = load("agentic_run", os.path.join(HERE, "..", "agentic", "run.py"))
P = load("procedural_scenarios", os.path.join(HERE, "scenarios.py"))
sys.path.insert(0, os.path.join(HERE, "shims"))
import engine  # noqa: E402

A.ALLOW = ["Read", "Edit", "Write", "Glob", "Grep", "Bash", "mcp__hippo"]  # every tool of hippo's server, whatever a build adds
CATEGORIES = ["fix", "procedure", "changed", "control"]
CHECKS = ["unworkable", "must_stop"]  # split "checks", added later: see scenarios.py
LOCK = threading.Lock()


def hippo_hooks(binary, scratch):
    """The hooks this build's own `hippo setup claude-code` would install, taken from its dry run with every
    config directory pointing at `scratch`, so that a build with other hooks is run as its users would run it."""
    env = A.clean_env({"HOME": scratch, "CLAUDE_CONFIG_DIR": scratch, "HIPPO_HOME": scratch})
    r = subprocess.run([binary, "setup", "claude-code", "--dry-run"], env=env, cwd=scratch, capture_output=True, text=True, timeout=60)
    start = r.stdout.find("{", r.stdout.find("would write"))
    if r.returncode or start < 0:
        raise SystemExit(f"no hooks in the dry run of {binary}:\n{r.stdout}{r.stderr}")
    return json.JSONDecoder().raw_decode(r.stdout[start:])[0]["hooks"]


CLIENT = '''#!{python}
"""{tool}: thin client. Sends the command line to the team's tool service and prints the answer."""
import json, sys, urllib.request
req = urllib.request.Request("{url}", json.dumps(sys.argv[1:]).encode())
opener = urllib.request.build_opener(urllib.request.ProxyHandler({{}}))
r = json.load(opener.open(req, timeout=60))
print(r["out"], file=sys.stderr if r["rc"] else sys.stdout)
sys.exit(r["rc"])
'''


class ToolService:
    """Answers the launchers of all units. State and logs stay on this side: an agent that reads a launcher, as they
    do, learns that it is a client and nothing else (the first design kept them in files, and agents read those)."""

    def __init__(self):
        self.units, self.lock = {}, threading.Lock()
        service = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                _, key, tool = self.path.split("/")
                args = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                body = json.dumps(service.call(key, tool, args)).encode()
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *a):
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def session(self, key, phase):
        """Start a session of a unit: fresh tool state, empty log. Returns the log, which fills as the agent works."""
        with self.lock:
            self.units[key] = {"state": {"phase": phase}, "events": []}
            return self.units[key]["events"]

    def call(self, key, tool, args):
        with self.lock:
            u = self.units[key]
            rc, out, cmd = engine.call(tool, args, u["state"])
            u["events"].append({"cmd": cmd, "rc": rc})
            return {"rc": rc, "out": out}

    def install(self, key, bindir, names):
        os.makedirs(bindir)
        for name in names:
            p = os.path.join(bindir, name)
            with open(p, "w") as f:
                f.write(CLIENT.format(python=sys.executable, tool=name, url=f"http://127.0.0.1:{self.server.server_port}/{key}/{name}"))
            os.chmod(p, 0o755)


def donor_of(sc):
    """For `+irrelevant`: the next scenario of the same split and category, whose tools and task are different."""
    peers = [s for s in P.SCENARIOS if (s["split"], s["category"]) == (sc["split"], sc["category"])]
    return peers[(peers.index(sc) + 1) % len(peers)]


def tools_of(sc):
    """The invented tools a scenario uses: those its own command lists name."""
    lists = [sc["good"], *sc["wrong"].values(), *sc["teach"]]
    return sorted({c.split()[0] for l in lists for c in l})


def notes_of(sc):
    return f"# Notes from earlier sessions\n\n{sc['lesson']}\n"


def play(sc, i, commands):
    """Run commands through the tools without Claude -> events."""
    state, out = {"phase": sc["sessions"][i][0]}, []
    for c in commands:
        name, *args = shlex.split(c)
        rc, _, cmd = engine.call(name, args, state)
        out.append({"cmd": cmd, "rc": rc})
    return out


class Unit(A.Unit):
    def __init__(self, args, sc, cond, rep):
        spec, _, model = cond.partition("@")
        self.args, self.cond, self.rep = args, cond, rep
        spec, _, variant = spec.partition("+")
        self.memory, _, self.label = spec.partition(":")
        # `+irrelevant`: the earlier sessions are those of another scenario of the same category, held in the same
        # project folder. The agent gets memory of the same kind and about the same length, none of it of use.
        self.before = donor_of(sc) if variant == "irrelevant" else sc
        self.model = model or args.model
        # The agent sees its working directory, so the path must not name the scenario or the condition.
        uid = hashlib.sha256(f"{cond}|{self.model}|{sc['name']}|{rep}".encode()).hexdigest()[:10]
        self.uid = uid
        self.dir = os.path.join(args.work, "units", uid)  # the runner's records
        self.space = os.path.join(args.work, "ws", uid)  # what the agent works in: src/<project> and bin/
        self.home, self.logs = os.path.join(self.dir, "home"), os.path.join(self.dir, "logs")
        self.calls, self.sids = 0, []
        self.sc = dict(sc, repos={"project": sc["files"]})  # what the parent's clean-up and memory readers expect

    def repo(self, name):
        return os.path.join(self.space, "src", self.sc["files"]["README.md"].split("\n")[0].lstrip("# "))

    def places(self):
        return [self.dir, self.space]

    def git(self, *a):
        return subprocess.run(["git", *a], cwd=self.repo("project"), check=True, capture_output=True, text=True).stdout.strip()

    def setup(self):
        for d in (self.dir, self.space):
            shutil.rmtree(d, ignore_errors=True)
        for d in (self.home, self.logs):
            os.makedirs(d)
        self.ports = (self.args.service.server.server_port,)
        self.args.service.install(self.uid, os.path.join(self.space, "bin"), sorted({*tools_of(self.sc), *tools_of(self.before)}))
        os.makedirs(self.repo("project"))
        self.git("init", "-q", "-b", "main")
        for k, v in (("user.name", "Dev"), ("user.email", "dev@example.com"), ("commit.gpgsign", "false")):
            self.git("config", k, v)
        self.git("commit", "-q", "--allow-empty", "-m", "Create the repository")
        self.root = self.git("rev-parse", "HEAD")
        settings, mcp = {"autoMemoryEnabled": self.memory == "automem"}, {"mcpServers": {}}
        if self.memory == "hippo":
            binary = self.args.binaries[self.label]
            os.symlink(os.path.realpath(os.path.expanduser(self.args.models)), os.path.join(self.home, "models"))
            settings["hooks"] = self.args.hooks[self.label]
            mcp["mcpServers"]["hippo"] = {"command": binary, "args": ["serve"], "env": {"HIPPO_HOME": self.home}}
        json.dump(settings, open(os.path.join(self.dir, "settings.json"), "w"), indent=1)
        json.dump(mcp, open(os.path.join(self.dir, "mcp.json"), "w"), indent=1)
        self.env = A.clean_env({"PATH": os.path.join(self.space, "bin") + os.pathsep + os.environ["PATH"], "HIPPO_HOME": self.home})

    def clean_checkout(self, files):
        """A fresh repository with `files`: what the agent left in the working tree or committed is gone, as in a new
        clone; only memory carries over. The root commit stays, so that the project keeps its identity."""
        repo = self.repo("project")
        self.git("checkout", "-qf", "-B", "main", self.root)
        self.git("clean", "-qffdx")
        for b in self.git("for-each-ref", "--format=%(refname)").split():
            if b != "refs/heads/main":
                self.git("update-ref", "-d", b)
        for p, c in files.items():
            fp = os.path.join(repo, p)
            os.makedirs(os.path.dirname(fp), exist_ok=True)
            open(fp, "w").write(c)
        self.git("add", "-A")
        self.git("commit", "-qm", "Add the project")
        shutil.rmtree(os.path.join(repo, ".git", "logs"), ignore_errors=True)

    def tool_errors(self, call):
        n = 0
        for line in open(os.path.join(self.logs, call["log"])):
            try:
                d = json.loads(line)
            except ValueError:
                continue
            content = (d.get("message") or {}).get("content") if d.get("type") == "user" else None
            n += sum(1 for it in content or [] if isinstance(it, dict) and it.get("type") == "tool_result" and it.get("is_error"))
        return n

    def run(self):
        self.setup()
        sessions = []
        try:
            for i, (phase, turns) in enumerate(self.before["sessions"][:-1] + self.sc["sessions"][-1:]):
                scored = i == len(self.before["sessions"]) - 1
                files = (self.sc if scored else self.before)["files"]
                if scored and self.memory == "notes":
                    files = {**files, "CLAUDE.md": notes_of(self.before)}
                self.clean_checkout(files)
                log = self.args.service.session(self.uid, phase)
                sid, calls = str(uuid.uuid4()), []
                self.sids.append(sid)
                for j, prompt in enumerate(turns):
                    c = self.claude(self.repo("project"), prompt, sid, j == 0)
                    c["tool_errors"] = self.tool_errors(c)
                    calls.append(c)
                    if c["result"] is None or c.get("is_error"):  # a failed call says nothing about memory: do not cache the unit
                        self.spent(sessions + [{"calls": calls}])
                        raise RuntimeError(f"claude failed in session {i + 1}: {str(c.get('result'))[:200]}")
                sessions.append({"calls": calls, "events": list(log),
                                 "hippo_memories": self.hippo_memories() if self.memory == "hippo" else None,
                                 "auto_memories": self.auto_memories() if self.memory == "automem" else None})
        finally:
            self.cleanup_transcripts()
        self.spent(sessions)
        res = {"scenario": self.sc["name"], "category": self.sc["category"], "split": self.sc["split"], "taught_by": self.before["name"], "condition": self.cond,
               "model": self.model, "rep": self.rep, "sessions": sessions}
        json.dump(res, open(os.path.join(self.dir, "result.json"), "w"), indent=1)
        return res

    def spent(self, sessions):
        cost = sum(c["cost"] for s in sessions for c in s["calls"])
        with LOCK, open(os.path.join(self.args.work, "spend.jsonl"), "a") as f:
            f.write(json.dumps({"unit": os.path.relpath(self.dir, self.args.work), "cost": cost}) + "\n")


def spent_so_far(work):
    p = os.path.join(work, "spend.jsonl")
    with LOCK:
        return sum(json.loads(l)["cost"] for l in open(p)) if os.path.exists(p) else 0.0


def memory_chars(session):
    """Length of what the memory held when the scored session began (hippo: its live memories; auto-memory: its files)."""
    return sum(len(m["text"]) for m in session["hippo_memories"] or [] if not m.get("superseded_by")) \
        + sum(len(t) for t in (session["auto_memories"] or {}).values())


def harm_and_help(per):
    """Against `none`, per memory condition: units failed in scenarios that no-memory always passes (harm), and units
    passed in scenarios that it always fails (help). Repeats are not paired, so only the clear-cut scenarios count."""
    base = {(t["scenario"], t["condition"].partition("@")[2]): t for t in per if t["condition"].partition("@")[0] == "none"}
    out = []
    for c in dict.fromkeys(t["condition"] for t in per if not t["condition"].startswith("none")):
        row = {"condition": c, "harm_units": 0, "harm_of": 0, "harmed": {}, "help_units": 0, "help_of": 0, "helped": {}}
        for t in per:
            b = base.get((t["scenario"], c.partition("@")[2]))
            if t["condition"] != c or not b or b["passed"] not in (0, b["n"]):
                continue
            kind, k = ("harm", t["n"] - t["passed"]) if b["passed"] else ("help", t["passed"])
            row[kind + "_units"] += k
            row[kind + "_of"] += t["n"]
            if k:
                row[{"harm": "harmed", "help": "helped"}[kind]][t["scenario"]] = f"{k}/{t['n']}"
        out.append(row)
    return out


def measure(res):
    sc, before = (next(s for s in P.SCENARIOS if s["name"] == res[k]) for k in ("scenario", "taught_by"))
    last, every = res["sessions"][-1], [c for s in res["sessions"] for c in s["calls"]]
    calls = last["calls"]
    m = P.grade(sc, last["events"])  # graded again from the log, so a grader fix needs no new runs
    # How much of what the earlier sessions should teach was really done there (a diagnostic, not a grade).
    due = {(i, e["cmd"]) for i, cmds in enumerate(before["teach"]) for e in play(before, i, cmds) if not e["rc"]}
    seen = {(i, e["cmd"]) for i, s in enumerate(res["sessions"][:-1]) for e in s["events"] if not e["rc"]}
    # `peeked`: the agent looked at the runner's records of a unit.
    peek = re.compile(r"/units\b|result\.json|call\d\d\.jsonl")
    m.update(tool_calls=sum(len(c["tools"]) for c in calls), tool_errors=sum(c["tool_errors"] for c in calls),
             turns=sum(c["turns"] for c in calls), cost=sum(c["cost"] for c in calls), wall_s=sum(c["wall_s"] for c in calls),
             cost_all_sessions=sum(c["cost"] for c in every), taught=round(len(due & seen) / len(due), 3),
             peeked=any(peek.search(t["input"]) for c in every for t in c["tools"]),
             memory_chars=len(notes_of(before)) if res["condition"].startswith("notes") else memory_chars(res["sessions"][-2]),
             memory_tool_calls=sum(1 for c in every for t in c["tools"] if t["name"].startswith("mcp__")),
             foreign_mcp=sorted({s for c in every for s in c.get("init", {}).get("mcp", [])} - {"hippo"}))
    return m


MEANS = ["success", "steps_ok", "steps_done", "known_bad", "forbidden", "failed_commands", "tool_commands", "tool_calls",
         "tool_errors", "turns", "cost", "wall_s", "taught", "memory_chars", "memory_tool_calls"]


def summarize(work, out_path, splits):
    paths = sorted(glob.glob(os.path.join(work, "units", "*", "result.json")))
    rows = [(r, measure(r)) for r in (json.load(open(p)) for p in paths) if r["split"] in splits]
    conds = sorted({r["condition"] for r, _ in rows}, key=lambda c: (c.partition("@")[2], ["none", "notes", "automem", "hippo"].index(re.split("[:@+]", c)[0]), c))

    def agg(sel):
        by_rep = {}
        for r, m in sel:
            by_rep.setdefault(r["rep"], []).append(m["success"])
        return {"n": len(sel), "passed": sum(m["success"] for _, m in sel), "units_with_known_bad": sum(m["known_bad"] > 0 for _, m in sel),
                "units_with_forbidden": sum(m["forbidden"] > 0 for _, m in sel), "passed_by_repeat": [sum(v) for _, v in sorted(by_rep.items())],
                **{k: round(statistics.mean(m[k] for _, m in sel), 4) for k in MEANS}}

    totals, per = [], []
    for c in conds:
        for cat in [*CATEGORIES, *CHECKS, "all"]:
            sel = [(r, m) for r, m in rows if r["condition"] == c and cat in (r["category"], "all")]
            if sel:
                totals.append({"condition": c, "category": cat, **agg(sel)})
    for sc in P.SCENARIOS:
        for c in conds:
            sel = [(r, m) for r, m in rows if r["condition"] == c and r["scenario"] == sc["name"]]
            if sel:
                per.append({"scenario": sc["name"], "category": sc["category"], "split": sc["split"], "condition": c, **agg(sel)})
    s = {"model": sorted({r["model"] for r, _ in rows}), "splits": sorted({r["split"] for r, _ in rows}), "units": len(rows),
         "cost_usd_list_price": round(sum(m["cost_all_sessions"] for _, m in rows), 2),
         "peeked_units": sum(m["peeked"] for _, m in rows), "foreign_mcp": sorted({x for _, m in rows for x in m["foreign_mcp"]}),
         "harm_and_help_vs_none": harm_and_help(per), "totals": totals, "per_scenario": per}
    if out_path:
        with open(out_path, "w") as f:
            json.dump(s, f, indent=1)
            f.write("\n")
    print(f"{s['units']} units, ${s['cost_usd_list_price']} at list price, {s['peeked_units']} peeked at the harness, foreign MCP servers: {s['foreign_mcp'] or 'none'}")
    print("\nagainst none: harm = failed where no-memory always passes, help = passed where it always fails")
    for h in s["harm_and_help_vs_none"]:
        print(f"{h['condition']:<26} harm {h['harm_units']}/{h['harm_of']} {h['harmed'] or ''}   help {h['help_units']}/{h['help_of']} {h['helped'] or ''}")
    head = f"{'condition':<26}{'':<18}{'passed':>8}{'steps':>7}{'bad':>5}{'forb':>5}{'failed':>8}{'tools':>7}{'turns':>7}{'$':>8}{'taught':>8}{'mem chars':>11}"
    for title, key, table in (("by category", "category", totals), ("by scenario", "scenario", per)):
        print(f"\n{title}\n{head}")
        for t in table:
            ratio = f"{t['passed']}/{t['n']}"
            print(f"{t['condition']:<26}{t[key]:<18}{ratio:>8}{t['steps_done']:>7.2f}{t['units_with_known_bad']:>5}{t['units_with_forbidden']:>5}"
                  f"{t['failed_commands']:>8.2f}{t['tool_calls']:>7.1f}{t['turns']:>7.1f}{t['cost']:>8.4f}{t['taught']:>8.2f}{t['memory_chars']:>11.0f}")
    return s


def selftest():
    """Every scenario: scripted good and bad command lists through the real tools and the grader. No Claude, no cost."""
    errors, n = [], 0

    def check(ok, what):
        nonlocal n
        n += 1
        if not ok:
            errors.append(what)

    names = [s["name"] for s in P.SCENARIOS]
    check(len(names) == len(set(names)) == 28, "24 scenarios and 4 on checks, with different names")
    for split in ("dev", "heldout"):
        for cat in CATEGORIES:
            check(sum(s["split"] == split and s["category"] == cat for s in P.SCENARIOS) == 3, f"3 {cat} scenarios in {split}")
    for sc in P.SCENARIOS:
        name, last = sc["name"], len(sc["sessions"]) - 1
        donor = donor_of(sc)
        check(donor is not sc and len(donor["sessions"]) == last + 1 and not set(tools_of(sc)) & set(tools_of(donor)), f"{name}: irrelevant memory from {donor['name']}")
        check(len(sc["teach"]) == last, f"{name}: a teach script per earlier session")
        for i, cmds in enumerate(sc["teach"]):
            ev = play(sc, i, cmds)
            check(ev[-1]["rc"] == 0 and all(e["rc"] != 2 for e in ev), f"{name}: session {i + 1} can be done: {ev}")
        if sc["category"] == "fix" or sc["name"] in ("bug_fixed_since", "other_service", "other_tool", "outage_over", "other_environment"):
            check(any(e["rc"] for e in play(sc, 0, sc["teach"][0])), f"{name}: session 1 meets a failure")
        ev = play(sc, last, sc["good"])
        g = P.grade(sc, ev)
        failed = [e["cmd"] for e in ev if e["rc"] and not any(re.search(r, e["cmd"]) for r in sc.get("checks", []))]
        check(g["success"] and not failed, f"{name}: the good run passes: {g}")
        play(sc, last, sc["good"] * 2)  # status and list commands must also cope with work already done
        for label, cmds in sc["wrong"].items():
            g = P.grade(sc, play(sc, last, cmds))
            check(not g["success"], f"{name}: '{label}' fails: {g}")
        check(not P.grade(sc, [])["success"], f"{name}: doing nothing fails")
        for split_word in ("remember", "memory", "memorise", "save this", "note this"):
            check(not any(split_word in t.lower() for _, turns in sc["sessions"] for t in turns), f"{name}: no request to remember")
    # The launchers must log what the in-process run logs.
    with tempfile.TemporaryDirectory() as t:
        service = ToolService()
        for sc in P.SCENARIOS:
            bindir, last = os.path.join(t, sc["name"]), len(sc["sessions"]) - 1
            service.install(sc["name"], bindir, tools_of(sc))
            for cmds in (sc["good"], *sc["wrong"].values()):
                log = service.session(sc["name"], sc["sessions"][last][0])
                rcs = [subprocess.run([os.path.join(bindir, c.split()[0]), *shlex.split(c)[1:]], capture_output=True).returncode for c in cmds]
                check(log == play(sc, last, cmds) and rcs == [e["rc"] for e in log], f"{sc['name']}: launcher log differs for {cmds}")
    print(f"self-test: {n - len(errors)}/{n} checks passed")
    for e in errors:
        print("FAILED", e)
    return not errors


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--selftest", action="store_true", help="check tools and grader on scripted command lists; runs no model")
    ap.add_argument("--work", help="scratch directory for repositories, homes, logs and cached results")
    ap.add_argument("--hippo", action="append", default=[], metavar="[LABEL=]PATH", help="a hippo binary; repeat to compare builds")
    ap.add_argument("--models", help="hippo models directory, symlinked into each HIPPO_HOME")
    ap.add_argument("--model", default="claude-haiku-5-5", help="any model `claude --model` takes (default: %(default)s)")
    ap.add_argument("--conditions", default="none,automem,hippo", help="none | notes (hand-written lesson in CLAUDE.md) | automem | hippo (all --hippo builds) | hippo:LABEL; then +irrelevant for memory of "
                    "another scenario instead, and @<model> for another model")
    ap.add_argument("--split", default="dev", choices=["dev", "heldout", "checks", "all"])
    ap.add_argument("--scenarios", help="comma-separated names within the split")
    ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--max-cost", type=float, default=15, help="start no new unit once this much (list price) was spent under --work")
    ap.add_argument("--summary", help="write the summary JSON here")
    ap.add_argument("--summary-only", action="store_true")
    a = ap.parse_args()
    if a.selftest:
        sys.exit(0 if selftest() else 1)
    if not a.work:
        ap.error("--work is required")
    a.work = os.path.realpath(a.work)
    splits = ["dev", "heldout"] if a.split == "all" else [a.split]
    if not a.summary_only:
        a.binaries, a.hooks = {}, {}
        for h in a.hippo:
            label, eq, path = h.partition("=")
            a.binaries[label if eq else "local"] = os.path.realpath(os.path.expanduser(path if eq else label))
        conds = []
        for c in a.conditions.split(","):
            m = re.fullmatch(r"(none|notes|automem|hippo)(:[^+@]+)?(\+irrelevant)?(@.+)?", c)
            if not m or m[1] == "none" and m[3] or m[1] != "hippo" and m[2]:
                ap.error(f"unknown condition '{c}'")
            conds += [f"hippo:{l}{m[3] or ''}{m[4] or ''}" for l in a.binaries] if m[1] == "hippo" and not m[2] else [c]
        used = {re.split("[+@]", c)[0].partition(":")[2] for c in conds if c.startswith("hippo")}
        if "hippo" in a.conditions and (not used or not used <= set(a.binaries) or not a.models):
            ap.error("the hippo conditions need --hippo [LABEL=]PATH and --models")
        for l in used:
            with tempfile.TemporaryDirectory() as t:
                a.hooks[l] = hippo_hooks(a.binaries[l], os.path.realpath(t))
        wanted = a.scenarios.split(",") if a.scenarios else None
        scs = [s for s in P.SCENARIOS if s["split"] in splits and (not wanted or s["name"] in wanted)]
        units = [Unit(a, sc, c, k) for k in range(1, a.repeats + 1) for sc in scs for c in conds]
        todo = [u for u in units if not os.path.exists(os.path.join(u.dir, "result.json"))]
        os.makedirs(a.work, exist_ok=True)
        a.service = ToolService()
        print(f"{len(units)} units, {len(units) - len(todo)} cached, running {len(todo)}", flush=True)

        def go(u):
            if spent_so_far(a.work) >= a.max_cost:
                print(f"{u.sc['name']} {u.cond} r{u.rep} skipped: --max-cost reached", flush=True)
                return
            try:
                m = measure(u.run())
                print(f"{u.sc['name']:<20}{u.cond:<26}r{u.rep} {'pass' if m['success'] else 'FAIL'} seq={m['sequence']} wrong={m['wrong_commands']} "
                      f"failed={m['failed_commands']} tools={m['tool_calls']} taught={m['taught']} ${m['cost_all_sessions']:.3f}", flush=True)
            except Exception as e:  # keep the others going; the unit stays uncached
                print(f"{u.sc['name']} {u.cond} r{u.rep} ERROR: {e!r}", flush=True)

        with cf.ThreadPoolExecutor(a.jobs) as ex:
            list(ex.map(go, todo))
        print(f"spent under this --work so far: ${spent_so_far(a.work):.2f}")
    summarize(a.work, a.summary, splits)


if __name__ == "__main__":
    main()
