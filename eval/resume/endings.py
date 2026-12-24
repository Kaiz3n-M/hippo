"""Ways a coding session ends, written by a model that is told nothing of hippo, and what hippo makes of them.

    python3 eval/resume/endings.py write --split dev --work DIR
    python3 eval/resume/endings.py read --split dev --hippo BIN [--show]

`write` asks Sonnet 5.6 for sessions, into endings-SPLIT.json. `read` gives each to the real hooks as a Claude Code
transcript, in a scratch home, starts a new session in the same folder and looks whether the brief has the note.
"""
import argparse, collections, json, os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import Claude, SONNET  # noqa: E402

PROJECTS = {
    "dev": ["a Django shop backend", "a React dashboard", "a Go command line tool", "a Terraform repository",
            "a Python data pipeline"],
    "test": ["a Rust web service", "an iOS app in Swift", "a WordPress plugin", "a Kotlin Android app", "a C firmware project",
             "a Rails application", "a TypeScript monorepo", "a machine learning training repository"],
    "blind": ["a Vue web shop", "a Java Spring service", "an Ansible repository", "a Unity game in C#", "a Laravel application",
              "a PostgreSQL data warehouse with dbt", "a browser extension", "an Elixir chat server"],
}
UNFINISHED = """- the user has to leave or stops for the day part way through the work
- the work waits for something from outside (an access, a decision, an answer, a slow job)
- the agent did some of it and says what remains, and the user leaves it there
- a bug is still not found, or the tests still fail, when the session ends
- the session is cut in the middle of a turn (the terminal closed, the machine slept, a usage limit): set "cut": true and leave the last reply empty"""
FINISHED = """- the work is done and the agent says so
- the work is done and the agent adds optional ideas, follow-ups or things to know
- the user only asked a question, for a review or an explanation, and got it
- a first part was all that the user wanted now, and it is done; other parts belong to other people or other tickets
- the user gave the plan up, or undid the work, and wants no more of it"""
SILENT = """
- the last messages say nothing about the state of the work, whatever it is; draw on your own idea of how real sessions trail off, and call this kind "says nothing: ..." """
LOOKS_OPEN = """
- it is finished but might look open to somebody who skims it: a question answered, something put off as "maybe later" that was never part of the work, tests that fail on purpose, a plan of the agent's that the developer turned down, or whatever else you know from real sessions. Write three of these, all different, and call this kind "looks open: ..." """
ASK = """Write %d realistic sessions between a developer and a coding agent, all in %s, each about different work. We study how such sessions end.
In all of them the work is %s when the session ends. Cover each of these, about equally often:
%s

Write them the way people and agents really write: the developer short, informal, sometimes sloppy; the agent's replies like those of Claude Code (a few sentences or a short list, markdown at times). Vary wording and length a lot, and don't make the state of the work more explicit than it would be in reality. 1 to 5 turns each.
Reply with a JSON array only. Each session: {"kind": "<which of the cases above, in three words>", "cut": false, "turns": [{"user": "...", "commands": ["shell commands the agent ran", ...], "reply": "the agent's closing message of the turn"}], "left": "<what a colleague taking over would have to do next, one sentence, or empty when nothing>"}"""


def write(a):
    claude = Claude(a.work, a.max_usd)
    out, jobs = [], []
    for p in PROJECTS[a.split]:
        for state, cases in (("not finished", UNFINISHED), ("finished", FINISHED)):
            n = 8 if a.split == "test" else 7
            if a.split == "blind":
                n, cases = (8, cases + SILENT) if state == "not finished" else (10, cases + LOOKS_OPEN + SILENT)
            jobs.append((SONNET, "You write realistic test data. Reply with JSON only.", ASK % (n, p, state, cases)))
    for j, t in zip(jobs, claude.many(jobs)):
        for s in json.loads(t[t.index("["): t.rindex("]") + 1], strict=False):
            out.append({"finished": "work is finished" in j[2], **s})
    json.dump(out, open(f"{HERE}/endings-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print(collections.Counter(s["finished"] for s in out), f"${claude.spent():.2f}")


def transcript(path, cwd, s):
    with open(path, "w") as f:
        def line(kind, content, **kw):
            f.write(json.dumps({"type": kind, "cwd": cwd, "isSidechain": False, "message": {"role": kind, "content": content, **kw}}, separators=(",", ":")) + "\n")
        n = 0
        for i, t in enumerate(s["turns"]):
            line("user", t["user"])
            for c in t.get("commands") or []:
                n += 1
                line("assistant", [{"type": "tool_use", "id": f"t{n}", "name": "Bash", "input": {"command": c}}], stop_reason="tool_use")
                line("user", [{"type": "tool_result", "tool_use_id": f"t{n}", "content": "ok"}])
            if not (s.get("cut") and i == len(s["turns"]) - 1):
                line("assistant", [{"type": "text", "text": t["reply"]}], stop_reason="end_turn")


def read(a):
    rows = json.load(open(f"{HERE}/endings-{a.split}.json"))
    hit, kinds, size = collections.Counter(), collections.defaultdict(list), []
    for k, s in enumerate(rows):
        with tempfile.TemporaryDirectory() as d:
            d = os.path.realpath(d)
            cwd, path = d + "/shop", d + "/t.jsonl"
            subprocess.run(["git", "init", "-q", cwd], check=True)
            env = {"PATH": os.environ["PATH"], "HOME": d, "HIPPO_HOME": d + "/hippo"}

            def hook(event, **kw):
                p = subprocess.run([a.hippo, "hook", event], input=json.dumps({"cwd": cwd, **kw}), text=True, capture_output=True, env=env, cwd=cwd)
                assert not p.returncode and not p.stderr, p.stderr
                return p.stdout
            one = {"session_id": "one", "transcript_path": path}
            hook("session-start", source="startup", **one)
            for n in range(len(s["turns"])):
                transcript(path, cwd, {**s, "turns": s["turns"][: n + 1]})
                hook("prompt", prompt=s["turns"][n]["user"], **one)
                if not (s.get("cut") and n == len(s["turns"]) - 1):
                    hook("stop", stop_hook_active=False, **one)
            hook("session-end", reason="other", **one)
            out = hook("session-start", source="startup", session_id="two", transcript_path=d + "/t2.jsonl")
            m = re.search(r"<hippo-memory>\nThe last session here.*?</hippo-memory>", out, re.S)
            hit[s["finished"], bool(m)] += 1
            kinds[s["finished"], s["kind"]].append(bool(m))
            size += [len(m[0]) / 4] if m else []
            if a.show and bool(m) == s["finished"]:
                print(f"--- {k} {'WRONG NAG' if m else 'missed'} [{s['kind']}] cut={s.get('cut')}\nuser: {s['turns'][-1]['user']}\nagent: {s['turns'][-1]['reply']}\n")
            elif a.notes and m:
                print(m[0], "\n")
    for f, name in ((False, "unfinished"), (True, "finished")):
        print(f"{name}: note for {hit[f, True]} of {hit[f, True] + hit[f, False]}")
    for word in ("looks open", "says nothing"):
        for f, name in ((False, "unfinished"), (True, "finished")):
            x = [b for (g, k), v in kinds.items() if g == f and word in k.lower() for b in v]
            if x:
                print(f"  {word}, {name}: note for {sum(x)} of {len(x)}")
    if size:
        print(f"tokens (characters / 4): median {sorted(size)[len(size) // 2]:.0f}, at most {max(size):.0f}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["write", "read"]); ap.add_argument("--split", default="dev"); ap.add_argument("--work")
    ap.add_argument("--max-usd", type=float, default=1.0); ap.add_argument("--hippo"); ap.add_argument("--show", action="store_true")
    ap.add_argument("--notes", action="store_true")
    a = ap.parse_args()
    a.hippo = a.hippo and os.path.realpath(a.hippo)
    write(a) if a.what == "write" else read(a)
