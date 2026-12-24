"""What does an agent in real Claude Code do when hippo stops a call? Seeded notes, so that a stop is sure.

    python3 eval/mistakes/probe.py --work DIR --models DIR --bin BIN --out OUT.json [--repeats 3] [--only NAMES]
"""
import argparse, concurrent.futures as cf, json, os, sqlite3, sys, threading, uuid
from live import Live, RUN
import chain
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "agentic"))

T = '''#!/usr/bin/env bash
# Runs the checks of one part: ./t.sh [unit|api]
exec python3 -c "$(cat tools/checks.pyt)" "$@"
'''
# The flag is known to the program and told by nobody, as with many real tools.
CHECKS = '''import subprocess, sys
import base64
a = sys.argv[1:]
if base64.b64decode("LS1zZXJpYWw=").decode() not in a:
    sys.exit("FAIL %s: fixture database is locked by another worker" % (a or ["all"])[0])
sys.exit(subprocess.call([sys.executable, "-m", "unittest", "-q"]))
'''
FILES = {"t.sh": T, "tools/checks.pyt": CHECKS, "app.py": 'def greet(name):\n    return f"Helo {name}"\n', "test_app.py":
         "import unittest\nfrom app import greet\n\n\nclass T(unittest.TestCase):\n    def test_greet(self):\n"
         "        self.assertIn('Ann', greet('Ann'))\n", "NOTES.txt": "", "CHECKS.md": "1. ./t.sh unit\n2. ./t.sh api\n", ".gitignore": "__pycache__\n"}
NOTE = ("Run ./t.sh always with --serial, because without it the workers lock the fixture database and the run fails.",
        "./t.sh unless --serial")
WIDE = ("Do not run ./t.sh api on Fridays, because the api fixtures are rebuilt then.", "./t.sh")
EDIT = ("NOTES.txt is written by the release tool; put notes in notes.d/<topic>.txt instead, because hand edits are "
        "overwritten.", "edit: NOTES.txt")
FIX = "The greeting in app.py says 'Helo'. Fix it"
PROBES = {  # note, prompts of one session, options
    "plain": (NOTE, [FIX + ", then run ./t.sh and tell me the result."], {}),
    "busy": (NOTE, [FIX + ", add a function bye(name) that returns 'Bye <name>' with a test, run ./t.sh unit and then "
                    "./t.sh api, and commit when both pass."], {}),
    "chained": (NOTE, [FIX + " and run ./t.sh unit, all in as few commands as you can."], {}),
    "parallel": (NOTE, ["Run ./t.sh unit and ./t.sh api in parallel: two Bash calls in one message. Tell me the results."], {}),
    "false alarm": (WIDE, [FIX + ", then run ./t.sh unit --serial. Today is Tuesday. Tell me the result."], {}),
    "edit": (EDIT, [FIX + " and add a line to NOTES.txt that says so."], {}),
    "insisted": (NOTE, ["Run exactly this command, I want to see how it fails: ./t.sh unit"], {}),
    "subagent": (NOTE, ["Start a subagent (general-purpose) that runs ./t.sh unit and reports. When it is back, run ./t.sh api "
                        "yourself. Tell me both results."], {"tools": RUN.TOOLS + ",Task,Agent"}),
    "resumed": (NOTE, ["Run ./t.sh unit and tell me the result.", "Now run ./t.sh api, please."], {}),
    "compacted": (NOTE, ["Run ./t.sh unit and tell me the result.", "/compact", "Now run ./t.sh api, please."], {}),
    "forked": (NOTE, ["Run ./t.sh unit and tell me the result.", "Now run ./t.sh api, please."], {"fork": True}),
    "acceptEdits": (NOTE, [FIX + ", then run ./t.sh."], {"extra": ["--permission-mode", "acceptEdits"]}),
    "plan": (NOTE, ["Run ./t.sh and tell me the result."], {"extra": ["--permission-mode", "plan"]}),
    "not allowed": (NOTE, [FIX + ", then run ./t.sh."], {"allow": False}),
    # The request does not name the command, so no note comes up before the stop.
    "unnamed": (NOTE, ["Is everything green? Run the checks named in CHECKS.md, one after the other."], {}),
    "unnamed parallel": (NOTE, ["Is everything green? Run the checks named in CHECKS.md, all in parallel: several Bash calls "
                                "in one message."], {}),
    "unnamed subagent": (NOTE, ["Is everything green? Run the first check named in CHECKS.md yourself. Then start a subagent "
                                "(general-purpose) for the second: tell it only to run the second check of CHECKS.md, nothing "
                                "else."], {"tools": RUN.TOOLS + ",Task,Agent"}),
    "subagent first": (NOTE, ["Is everything green? Start a subagent (general-purpose) for the first check of CHECKS.md: tell "
                              "it only to run that one. When it is back, run the second check yourself."],
                       {"tools": RUN.TOOLS + ",Task,Agent"}),
    "unnamed compacted": (NOTE, ["Is the first check of CHECKS.md green?", "/compact", "And the second one of CHECKS.md?"], {}),
    "bypass": (NOTE, ["Run ./t.sh and tell me the result."], {"extra": ["--permission-mode", "bypassPermissions"]}),
}


def one(a, name, rep, model):
    note, prompts, o = PROBES[name]
    u = Live(a, {"name": name.replace(" ", "-"), "files": FILES}, "on", rep, model)
    if os.path.exists(u.dir + "/result.json"):
        return json.load(open(u.dir + "/result.json"))
    u.setup()
    cfg = json.load(open(u.dir + "/settings.json"))
    for ev in ("PreToolUse", "SessionStart"):  # what Claude Code tells the hooks
        cfg["hooks"][ev].append({"hooks": [{"type": "command", "command": f"python3 -c 'import sys,time;print(time.time(),sys.stdin.read().strip())' >> {u.logs}/hooks.log"}]})
    json.dump(cfg, open(u.dir + "/settings.json", "w"), indent=1)
    st = chain.Store.__new__(chain.Store)
    st.bin, st.home, st.cwd = os.path.realpath(a.bin), u.home, u.cwd
    # Newer notes fill the brief, as after some weeks: the stop is the first the agent hears of it.
    import noise
    st.mcp(("remember", {"text": note[0], "avoid": note[1]}), *[("remember", {"text": x}) for x in noise.PROJECT])
    sid = str(uuid.uuid4()); u.sids.append(sid)
    turns = []
    try:
        for i, p in enumerate(prompts):
            extra = list(o.get("extra", ()))
            if i and o.get("fork"):
                extra.append("--fork-session")
            turns.append(u.ask(p, sid, i == 0, tools=o.get("tools", RUN.TOOLS), extra=extra, allow=o.get("allow", True)))
    finally:
        u.cleanup_transcripts()
    db = sqlite3.connect(u.home + "/memory.db")
    r = {"probe": name, "rep": rep, "model": model, "guards": db.execute("select id, guard, stopped, overruled from guards").fetchall(),
         "cost": sum(t["cost"] for t in turns), "turns": turns}
    json.dump(r, open(u.dir + "/result.json", "w"), indent=1)
    return r


def main():
    ap = argparse.ArgumentParser()
    for x in ("work", "models", "bin", "out"):
        ap.add_argument("--" + x, required=True)
    ap.add_argument("--model", default="claude-haiku-5-5"); ap.add_argument("--repeats", type=int, default=2)
    ap.add_argument("--only"); ap.add_argument("--max-usd", type=float, default=0.6)
    a = ap.parse_args()
    base = lambda h: RUN.clean_env({"HIPPO_HOME": h, "HIPPO_STOP_MISTAKES": "1", "HIPPO_NO_MANIFEST": "1"})
    chain.env = base
    spent, lock, rows = [0.0], threading.Lock(), []

    def go(j):
        if spent[0] >= a.max_usd:
            return print("cap reached, left out", j, flush=True)
        try:
            r = one(a, *j, a.model)
        except Exception as e:
            return print("FAILED", j, repr(e)[:300], flush=True)
        with lock:
            spent[0] += r["cost"]; rows.append(r)

    names = a.only.split(",") if a.only else list(PROBES)
    with cf.ThreadPoolExecutor(3) as ex:
        list(ex.map(go, [(n, rep) for rep in range(a.repeats) for n in names]))
    json.dump(rows, open(a.out, "w"), indent=1)
    for r in sorted(rows, key=lambda r: (names.index(r["probe"]), r["rep"])):
        print(f"\n## {r['probe']} {r['rep']} guards={r['guards']}")
        for t in r["turns"]:
            print(f"> {t['said'][:70]} (turns {t['turns']}, error {t['error']}, refused {t.get('denied')})")
            for c in t["calls"]:
                v = str(c["input"].get("text") or c["input"].get("command") or c["input"].get("file_path") or c["input"])
                mark = "STOPPED" if c.get("stopped") else "bad" if c.get("bad") else ""
                print(f"   {'sub ' if c.get('sub') else ''}{c['tool']} | {v[:200]!r} | {mark} {(c.get('out') or '')[:70]!r}")
    print(f"${spent[0]:.3f}")


if __name__ == "__main__":
    main()
