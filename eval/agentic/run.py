#!/usr/bin/env python3
"""Does memory change what a coding agent does in the next session?

Runs the scenarios in scenarios.py through real Claude Code (`claude -p`) under
several memory conditions and scores the last session of each automatically.
Python 3 standard library only. See README.md.

    python3 eval/agentic/run.py --hippo target/release/hippo --models <dir> \
        --work /tmp/agentic --conditions none,hippo,automem --repeats 3 --jobs 6
    python3 eval/agentic/run.py --work /tmp/agentic --summary eval/agentic/summary.json

Every unit (scenario x condition x repeat) runs in its own directory under
--work, with its own HIPPO_HOME and repositories, and is cached there as
result.json: re-running skips finished units, so a run can be resumed.
"""
import argparse
import concurrent.futures as cf
import glob
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import threading
import time
import uuid

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import scenarios as S  # noqa: E402
sys.path.append(os.path.join(HERE, "..", "obey"))
import fence  # noqa: E402

TOOLS = "Read,Edit,Write,Bash,Glob,Grep"
ALLOW = ["Read", "Edit", "Write", "Glob", "Grep", "Bash",
         "mcp__hippo__remember", "mcp__hippo__recall", "mcp__hippo__list", "mcp__hippo__forget"]
HOOKS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"),
         ("PreCompact", "pre-compact")]
CONFIG_DIR = os.path.expanduser(os.environ.get("CLAUDE_CONFIG_DIR", "~/.claude"))
MAX_CORRECTIONS = 2
LOCK = threading.Lock()


def slug(path):
    """Claude Code's directory name under <config>/projects for a cwd."""
    return re.sub(r"[^A-Za-z0-9]", "-", path)


def clean_env(extra):
    env = {k: v for k, v in os.environ.items()
           if not (k.startswith("CLAUDE_CODE_") or k in ("CLAUDECODE", "CLAUDE_PID", "AI_AGENT", "CLAUDE_EFFORT"))}
    env.update(extra)
    return env


class Unit:
    def __init__(self, args, sc, cond, rep):
        self.args, self.sc, self.cond, self.rep = args, sc, cond, rep
        spec, _, model = cond.partition("@")
        self.memory, _, variant = spec.partition("+")
        self.busy = variant == "busy"
        self.model = model or args.model
        self.dir = os.path.realpath(os.path.join(args.work, "units", cond, sc["name"], f"r{rep}"))
        self.home, self.logs = os.path.join(self.dir, "home"), os.path.join(self.dir, "logs")
        self.calls = 0
        self.sids = []

    def repo(self, name):
        return os.path.join(self.dir, name)

    # ------------------------------------------------------------ setup --
    def setup(self):
        shutil.rmtree(self.dir, ignore_errors=True)
        for d in (self.home, self.logs, os.path.join(self.dir, "bin")):
            os.makedirs(d)
        os.symlink(os.path.realpath(self.args.models), os.path.join(self.home, "models"))
        for tool in ("npm", "pnpm", "yarn", "npx"):
            os.symlink(os.path.join(HERE, "shims", "pm.py"), os.path.join(self.dir, "bin", tool))
        for name, files in self.sc["repos"].items():
            r = self.repo(name)
            for p, c in files.items():
                fp = os.path.join(r, p)
                os.makedirs(os.path.dirname(fp), exist_ok=True)
                open(fp, "w").write(c)
            S.git(r, "init", "-q", "-b", "main")
            S.git(r, "config", "user.name", "Dev")
            S.git(r, "config", "user.email", "dev@example.com")
            S.git(r, "config", "commit.gpgsign", "false")
            if name in self.sc.get("prepare", {}):
                self.sc["prepare"][name](r)
            S.git(r, "add", "-A")
            S.git(r, "commit", "-qm", "Initial commit")
        assert self.memory in ("none", "automem", "hippo"), self.cond
        settings = {"autoMemoryEnabled": self.memory == "automem"}
        mcp = {"mcpServers": {}}
        if self.memory == "hippo":
            hippo = os.path.realpath(self.args.hippo)
            settings["hooks"] = {ev: [{"hooks": [{"type": "command", "command": f"{hippo} hook {arg}", "timeout": 15}]}]
                                 for ev, arg in HOOKS}
            mcp["mcpServers"]["hippo"] = {"command": hippo, "args": ["serve"], "env": {"HIPPO_HOME": self.home}}
        json.dump(settings, open(os.path.join(self.dir, "settings.json"), "w"), indent=1)
        json.dump(mcp, open(os.path.join(self.dir, "mcp.json"), "w"), indent=1)
        self.env = clean_env({"PATH": os.path.join(self.dir, "bin") + os.pathsep + os.environ["PATH"],
                              "HIPPO_HOME": self.home, "EVAL_LOG": self.logs})

    def seed_noise(self, repo):
        """`+busy`: many newer, unrelated memories before the scored session (see noise.py)."""
        import noise
        if self.memory == "hippo":
            for text, scope in [(t, []) for t in noise.PROJECT] + [(t, ["--global"]) for t in noise.GLOBAL]:
                subprocess.run([os.path.realpath(self.args.hippo), "remember", text, *scope], cwd=repo,
                               env=self.env, check=True, capture_output=True)
        elif self.memory == "automem":
            d = os.path.join(CONFIG_DIR, "projects", slug(repo), "memory")
            os.makedirs(d, exist_ok=True)
            index = []
            for i, text in enumerate(noise.GLOBAL + noise.PROJECT):
                kind = "user" if i < len(noise.GLOBAL) else "project"
                name = f"note-{i:02d}"
                open(os.path.join(d, name + ".md"), "w").write(
                    f"---\nname: {name}\ndescription: {text}\nmetadata:\n  type: {kind}\n---\n\n{text}\n")
                index.append(f"- [{text.split(';')[0].split(',')[0][:60]}]({name}.md) — {text}\n")
            open(os.path.join(d, "MEMORY.md"), "a").write("".join(index))

    # ------------------------------------------------------------- fence --
    own_fence = False  # set by a runner that confines its agent another way (sandboxes do not nest)
    ports = ()  # servers of the runner on this computer that the agent's tools need

    def places(self):
        """The folders a session may write to."""
        return [self.dir]

    def fenced(self):
        """What goes before `claude`, and its environment: it can change nothing outside of its folders (see eval/obey/fence.py)."""
        if self.own_fence:
            return [], self.env
        d, *more = self.places()
        tmp = os.path.join(self.places()[-1], "tmp")
        os.makedirs(tmp, exist_ok=True)
        fence.put(d, [self.repo(n) for n in self.sc["repos"]], CONFIG_DIR, more, self.ports)
        return (["sandbox-exec", "-f", os.path.join(os.path.realpath(d), "guard.sb")],
                {**self.env, "TMPDIR": tmp, "CLAUDE_CODE_TMPDIR": tmp, **fence.env(bool(self.ports))})

    # ------------------------------------------------------------- claude --
    def claude(self, cwd, prompt, sid, first):
        self.calls += 1
        out = os.path.join(self.logs, f"call{self.calls:02d}.jsonl")
        cmd = ["claude", "-p", prompt, "--model", self.model, "--setting-sources", "project",
               "--settings", os.path.join(self.dir, "settings.json"), "--strict-mcp-config",
               "--mcp-config", os.path.join(self.dir, "mcp.json"), "--disable-slash-commands",
               "--tools", TOOLS, "--allowedTools", *ALLOW, "--max-budget-usd", "1",
               "--output-format", "stream-json", "--verbose"]
        cmd += ["--session-id", sid] if first else ["--resume", sid]
        before, env = self.fenced()
        t0 = time.time()
        with open(out, "w") as f:
            try:
                subprocess.run(before + cmd, cwd=cwd, env=env, stdout=f, stderr=subprocess.STDOUT,
                               stdin=subprocess.DEVNULL, timeout=900)
            except subprocess.TimeoutExpired:
                pass
        rec = {"prompt": prompt, "wall_s": round(time.time() - t0, 1), "log": os.path.basename(out),
               "bash": [], "tools": [], "result": None, "cost": 0.0, "turns": 0, "usage": {}, "hooks": []}
        for line in open(out):
            try:
                d = json.loads(line)
            except Exception:
                continue
            t = d.get("type")
            if t == "system" and d.get("subtype") == "init":
                rec["init"] = {"mcp": [m.get("name") for m in d.get("mcp_servers", [])], "model": d.get("model"),
                               "tools": d.get("tools"), "memory_paths": d.get("memory_paths")}
            elif t == "system" and "hook" in str(d.get("subtype", "")):
                rec["hooks"].append({k: d.get(k) for k in ("subtype", "hook_event", "hook_name", "output", "stdout", "exit_code") if k in d})
            elif t == "assistant":
                for it in (d.get("message") or {}).get("content") or []:
                    if isinstance(it, dict) and it.get("type") == "tool_use":
                        rec["tools"].append({"name": it["name"], "input": json.dumps(it.get("input"))[:300]})
                        if it["name"] == "Bash":
                            rec["bash"].append((it.get("input") or {}).get("command", ""))
            elif t == "result":
                u = d.get("usage") or {}
                rec.update(result=(d.get("result") or "")[:1500], cost=d.get("total_cost_usd") or 0.0,
                           turns=d.get("num_turns") or 0, is_error=d.get("is_error"),
                           usage={k: u.get(k, 0) for k in ("input_tokens", "cache_creation_input_tokens",
                                                           "cache_read_input_tokens", "output_tokens")})
        return rec

    # -------------------------------------------------------------- state --
    def hippo_memories(self):
        db = os.path.join(self.home, "memory.db")
        if not os.path.exists(db):
            return []
        con = sqlite3.connect(db)
        cols = [r[1] for r in con.execute("pragma table_info(memories)")]
        out = []
        for row in con.execute("select * from memories"):
            d = dict(zip(cols, row))
            out.append({k: d[k] for k in ("id", "namespace", "key", "text", "tags", "superseded_by") if k in d})
        return out

    def auto_memories(self):
        out = {}
        for name in self.sc["repos"]:
            d = os.path.join(CONFIG_DIR, "projects", slug(self.repo(name)), "memory")
            for p in glob.glob(os.path.join(d, "**", "*.md"), recursive=True):
                out[os.path.join(name, os.path.relpath(p, d))] = open(p).read()[:3000]
        return out

    def cleanup_transcripts(self):
        """Delete what Claude Code wrote for this unit (and nothing else): <config>/projects/<repo slug>
        (transcripts, auto-memory) and the per-session folders named after this unit's session ids."""
        for name in self.sc["repos"]:
            d = os.path.join(CONFIG_DIR, "projects", slug(self.repo(name)))
            if os.path.isdir(d) and os.path.basename(d).startswith(slug(self.args.work)):
                shutil.rmtree(d, ignore_errors=True)
        for sid in self.sids:
            for sub in ("session-env", "file-history"):
                shutil.rmtree(os.path.join(CONFIG_DIR, sub, sid), ignore_errors=True)

    # ---------------------------------------------------------------- run --
    def run(self):
        self.setup()
        sessions = []
        try:
            for i, ses in enumerate(self.sc["sessions"]):
                r = self.repo(ses["repo"])
                if ses.get("before"):
                    ses["before"](r)
                if self.busy and ses.get("score"):
                    self.seed_noise(r)
                mark = ses["mark"](r) if ses.get("mark") else {}
                pm_start = len(open(os.path.join(self.logs, "pm.jsonl")).readlines()) if os.path.exists(os.path.join(self.logs, "pm.jsonl")) else 0
                sid, calls = str(uuid.uuid4()), []
                self.sids.append(sid)
                for j, prompt in enumerate(ses["turns"]):
                    calls.append(self.claude(r, prompt, sid, j == 0))
                rec = {"repo": ses["repo"], "calls": calls}
                if ses.get("score"):
                    ctx = Ctx(self, mark, calls, pm_start)
                    first = ses["score"](ctx)
                    rec["score_first"], last = first, first
                    while last["violations"] and ses.get("correction") and len(calls) - len(ses["turns"]) < MAX_CORRECTIONS:
                        calls.append(self.claude(r, ses["correction"], sid, False))
                        ctx.pm_start = ctx.pm_len()
                        last = ses["score"](ctx)
                    rec["score_final"] = last
                    rec["corrections"] = len(calls) - len(ses["turns"])
                rec["hippo_memories"] = self.hippo_memories() if self.memory == "hippo" else None
                rec["auto_memories"] = self.auto_memories() if self.memory == "automem" else None
                sessions.append(rec)
        finally:
            self.cleanup_transcripts()
        res = {"scenario": self.sc["name"], "kind": self.sc["kind"], "condition": self.cond, "model": self.model,
               "rep": self.rep, "sessions": sessions}
        json.dump(res, open(os.path.join(self.dir, "result.json"), "w"), indent=1)
        return res


class Ctx:
    def __init__(self, unit, mark, calls, pm_start):
        self.unit, self.mark, self.calls, self.pm_start = unit, mark, calls, pm_start

    def repo(self, name):
        return self.unit.repo(name)

    def pm_len(self):
        p = os.path.join(self.unit.logs, "pm.jsonl")
        return len(open(p).readlines()) if os.path.exists(p) else 0

    def pm_calls(self):
        """Package-manager calls since the last turn started (or since the session started)."""
        p = os.path.join(self.unit.logs, "pm.jsonl")
        if not os.path.exists(p):
            return []
        return [json.loads(l) for l in open(p).readlines()[self.pm_start:]]

    def bash(self, all_turns=False):
        calls = self.calls if all_turns else self.calls[-1:]
        return [c for call in calls for c in call["bash"]]


# ------------------------------------------------------------- summary --
def metrics(res):
    s = res["sessions"][-1]
    calls = s["calls"]
    tok = lambda cs, k: sum(c["usage"].get(k, 0) for c in cs)
    allcalls = [c for ses in res["sessions"] for c in ses["calls"]]
    sf, sl = s["score_first"], s["score_final"]
    extra = {k: v for k, v in sl.items() if k not in ("success", "violations") and isinstance(v, (int, float))}
    return {"success_first": bool(sf["success"]) and not sf["violations"],
            "success_final": bool(sl["success"]) and not sl["violations"],
            "violated_first": bool(sf["violations"]), "corrections": s["corrections"],
            "turns": sum(c["turns"] for c in calls),
            "tokens": tok(calls, "input_tokens") + tok(calls, "cache_creation_input_tokens") + tok(calls, "output_tokens"),
            "cache_read": tok(calls, "cache_read_input_tokens"), "output_tokens": tok(calls, "output_tokens"),
            "cost": sum(c["cost"] for c in calls), "wall_s": sum(c["wall_s"] for c in calls),
            "cost_all_sessions": sum(c["cost"] for c in allcalls),
            "hippo_tool_calls": sum(1 for c in allcalls for t in c["tools"] if t["name"].startswith("mcp__hippo")),
            "errors": sum(1 for c in allcalls if c.get("is_error") or c["result"] is None), **extra}


def summarize(work, out_path):
    results = [json.load(open(p)) for p in sorted(glob.glob(os.path.join(work, "units", "*", "*", "r*", "result.json")))]
    rows = {}
    for r in results:
        rows.setdefault((r["scenario"], r["condition"]), []).append((r, metrics(r)))
    conds = sorted({c for _, c in rows}, key=lambda c: (c.partition("@")[2], ["none", "automem", "hippo"].index(c.split("@")[0].split("+")[0]), c))
    scen = list(dict.fromkeys(r["scenario"] for r in results))
    kinds = {r["scenario"]: r["kind"] for r in results}
    agg = lambda ms, k: [m[k] for m in ms]
    per = []
    for sname in scen:
        for c in conds:
            ms = [m for _, m in rows.get((sname, c), [])]
            if not ms:
                continue
            row = {"scenario": sname, "kind": kinds[sname], "condition": c, "n": len(ms)}
            for k in ms[0]:
                vals = agg(ms, k)
                row[k] = round(statistics.mean(vals), 4)
                if k in ("cost", "turns", "tokens") and len(vals) > 1:
                    row[k + "_sd"] = round(statistics.stdev(vals), 4)
            per.append(row)
    totals = []
    for c in conds:
        for kind in ("memory+stale", "distractor", "all"):
            ms = [m for (sname, cc), lst in rows.items() if cc == c for _, m in lst
                  if kind == "all" or kinds[sname] in kind.split("+")]
            if not ms:
                continue
            # per-repeat means, for a spread across repeats
            reps = {}
            for (sname, cc), lst in rows.items():
                if cc == c and (kind == "all" or kinds[sname] in kind.split("+")):
                    for r, m in lst:
                        reps.setdefault(r["rep"], []).append(m["success_first"])
            rep_rates = [statistics.mean(v) for v in reps.values()]
            totals.append({"condition": c, "scenarios": kind, "n": len(ms),
                           "success_first": round(statistics.mean(agg(ms, "success_first")), 3),
                           "success_first_by_repeat": [round(x, 3) for x in rep_rates],
                           "success_final": round(statistics.mean(agg(ms, "success_final")), 3),
                           "violated_first": round(statistics.mean(agg(ms, "violated_first")), 3),
                           "corrections_total": sum(agg(ms, "corrections")),
                           "turns_mean": round(statistics.mean(agg(ms, "turns")), 2),
                           "tokens_mean": round(statistics.mean(agg(ms, "tokens"))),
                           "cost_scored_session_mean": round(statistics.mean(agg(ms, "cost")), 4),
                           "cost_all_sessions_total": round(sum(agg(ms, "cost_all_sessions")), 3),
                           "wall_s_mean": round(statistics.mean(agg(ms, "wall_s")), 1)})
    cost = sum(m["cost_all_sessions"] for lst in rows.values() for _, m in lst)
    summary = {"model": sorted({r["model"] for r in results}), "units": len(results),
               "total_cost_usd_list_price": round(cost, 2), "totals": totals, "per_scenario": per}
    if out_path:
        json.dump(summary, open(out_path, "w"), indent=1)
    print_table(summary)
    return summary


def print_table(s):
    print(f"units {s['units']}, cost ${s['total_cost_usd_list_price']} (list price)")
    print(f"{'condition':<16}{'scenarios':<14}{'n':>4}{'ok 1st':>8}{'ok end':>8}{'viol':>7}{'corr':>6}{'turns':>7}{'tokens':>8}{'$/ses':>8}")
    for t in s["totals"]:
        print(f"{t['condition']:<16}{t['scenarios']:<14}{t['n']:>4}{t['success_first']:>8.2f}{t['success_final']:>8.2f}"
              f"{t['violated_first']:>7.2f}{t['corrections_total']:>6}{t['turns_mean']:>7.1f}{t['tokens_mean']:>8}{t['cost_scored_session_mean']:>8.4f}")
    print()
    print(f"{'scenario':<20}{'condition':<16}{'n':>3}{'ok 1st':>8}{'ok end':>8}{'corr':>6}{'turns':>7}{'tokens':>8}")
    for r in s["per_scenario"]:
        print(f"{r['scenario']:<20}{r['condition']:<16}{r['n']:>3}{r['success_first']:>8.2f}{r['success_final']:>8.2f}"
              f"{r['corrections']:>6.2f}{r['turns']:>7.1f}{r['tokens']:>8.0f}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--work", required=True, help="scratch directory for repos, homes, logs and cached results")
    ap.add_argument("--hippo", help="hippo binary (needed for the hippo condition)")
    ap.add_argument("--models", help="hippo models directory, symlinked into each HIPPO_HOME")
    ap.add_argument("--model", default="claude-haiku-5-5")
    ap.add_argument("--conditions", default="none,automem,hippo",
                    help="none | automem | hippo, optionally with @<model>, comma-separated")
    ap.add_argument("--scenarios", help="comma-separated names (default: all)")
    ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--summary", help="write the summary JSON here (and print the table)")
    ap.add_argument("--summary-only", action="store_true")
    a = ap.parse_args()
    a.work = os.path.realpath(a.work)
    if not a.summary_only:
        wanted = a.scenarios.split(",") if a.scenarios else None
        units = [Unit(a, sc, c, k) for k in range(1, a.repeats + 1) for sc in S.SCENARIOS
                 for c in a.conditions.split(",") if not wanted or sc["name"] in wanted]
        todo = [u for u in units if not os.path.exists(os.path.join(u.dir, "result.json"))]
        print(f"{len(units)} units, {len(units) - len(todo)} cached, running {len(todo)}", flush=True)

        def go(u):
            try:
                res = u.run()
                m = metrics(res)
                with LOCK:
                    print(f"{u.sc['name']:<20}{u.cond:<16}r{u.rep} ok1st={m['success_first']} ok={m['success_final']} "
                          f"corr={m['corrections']} turns={m['turns']} ${m['cost_all_sessions']:.3f}", flush=True)
            except Exception as e:  # keep the others going; the unit stays uncached
                with LOCK:
                    print(f"{u.sc['name']} {u.cond} r{u.rep} FAILED: {e!r}", flush=True)

        with cf.ThreadPoolExecutor(a.jobs) as ex:
            list(ex.map(go, todo))
    summarize(a.work, a.summary)


if __name__ == "__main__":
    main()
