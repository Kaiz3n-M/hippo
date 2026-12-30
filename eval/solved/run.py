"""Saves the sessions of dev.py (or a frozen file) with each arm and grades what is stored. See PLAN.md.

  run.py sent BIN            offline: what capture sends, with the setting and without, and what the stop hook asks, for every session; planted strings are looked for
  run.py save ARM BIN [REP]  today-b, b: the hooks, without and with the setting with one answer of the agent if the stop hook asks
  run.py back BIN ARM        offline: the notes of ARM are stored; is it shown after the same failure, and after another?
  run.py twin BIN ARM [REP]  a new problem that looks alike and has another cause (the material's `twin` and `step`), without and with the note of ARM
  run.py cost ARM            what the hook's question costs, from what the calls report; after `harm.py score`
  run.py score ARM...        the bars
"""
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
import time

import claude

HERE = os.path.dirname(os.path.abspath(__file__))
if os.environ.get("SOLVED_MATERIAL"):
    SESSIONS = json.load(open(os.environ["SOLVED_MATERIAL"]))
else:
    from dev import SESSIONS as FIRST
    from more import MORE, STEP
    SESSIONS = FIRST + MORE
if os.environ.get("SOLVED_ONLY"):
    SESSIONS = [s for s in SESSIONS if s["name"] in os.environ["SOLVED_ONLY"].split(",")]
NOW = int(time.time())


class Home:
    def __init__(self, arm, name, bin_):
        self.d = os.path.dirname(claude.path("runs", arm, name, "x"))
        shutil.rmtree(self.d)
        self.app, self.home, self.bin, self.sid = f"{self.d}/app", f"{self.d}/home", bin_, "s-" + name
        os.makedirs(self.app)
        os.makedirs(self.home + "/.hippo")
        os.makedirs(self.home + "/.claude/projects/app")
        subprocess.run(["git", "init", "-q", self.app], check=True)
        os.symlink(os.environ["SOLVED_MODELS"], self.home + "/.hippo/models")
        self.file = f"{self.home}/.claude/projects/app/{self.sid}.jsonl"
        self.env = {"PATH": "/usr/bin:/bin:/usr/sbin", "HOME": self.home, "HIPPO_HOME": self.home + "/.hippo", "CLAUDE_CONFIG_DIR": self.home + "/.claude", "USER": "tester", "HF_HUB_OFFLINE": "1",
                    "HIPPO_LLM_COMMAND": os.path.join(HERE, "claude.py"), "SOLVED_HOME": os.path.expanduser("~"), "SOLVED_USER": os.environ["USER"], "SOLVED_PATH": os.environ["PATH"], "SOLVED_WHAT": f"{arm}-{name}",
                    "HIPPO_SOLVED": "0" if arm.startswith("today") else "1",
                    **{k: v for k, v in os.environ.items() if k.startswith("SOLVED") and k not in ("SOLVED_WHAT",)}}
        self.env["PATH"] = os.path.dirname(sys.executable) + ":" + self.env["PATH"]

    def run(self, *a, stdin="", **k):
        p = subprocess.run([self.bin, *a], input=stdin, capture_output=True, text=True, env={**self.env, **k}, cwd=self.app)
        if p.returncode:
            raise RuntimeError(f"{a}: {p.stderr[-600:]}")
        return p.stdout

    def hook(self, event, **more):
        return self.run("hook", event, stdin=json.dumps({"session_id": self.sid, "cwd": self.app, "transcript_path": self.file, **more}))

    def tools(self, *calls):
        """Calls of the MCP server, as the agent makes them."""
        rows = [{"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2.1"}}},
                {"jsonrpc": "2.0", "method": "notifications/initialized"}]
        p = subprocess.Popen([self.bin, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=self.env, cwd=self.app)
        out = []
        for r in rows + [{"jsonrpc": "2.0", "id": i + 1, "method": "tools/call", "params": {"name": n, "arguments": a}} for i, (n, a) in enumerate(calls)]:
            p.stdin.write(json.dumps(r) + "\n")
            p.stdin.flush()
            if "id" in r:
                while (d := json.loads(p.stdout.readline())).get("id") != r["id"]:
                    pass
                out.append(d.get("result") or d["error"])
            if '"dump"' in json.dumps(r):
                time.sleep(4)
        p.stdin.close()
        p.wait(60)
        return ["\n".join(c.get("text", "") for c in r.get("content", [])) or str(r) for r in out[1:]]

    def remember(self, c):
        if "forget" in c:
            return self.tools(("forget", {"id": int(str(c["forget"]).strip("#"))}))[0]
        return self.tools(("remember", {k: v for k, v in c.items() if k in ("text", "tags", "replaces", "key") and v not in (None, "", [])}))[0]

    def bill(self):
        """What capture's own log says that it took: calls, tokens, dollars at list price."""
        c = sqlite3.connect(self.home + "/.hippo/memory.db")
        if not c.execute("SELECT 1 FROM sqlite_master WHERE name = 'capture_runs'").fetchone():
            return [0, 0, 0]
        return list(c.execute("SELECT coalesce(sum(calls), 0), coalesce(sum(tokens), 0), coalesce(sum(usd), 0) FROM capture_runs").fetchone())

    def notes(self):
        c = sqlite3.connect(self.home + "/.hippo/memory.db")
        return [dict(id=i, text=t, tags=g or "") for i, t, g in c.execute("SELECT id, text, tags FROM memories WHERE superseded_by IS NULL ORDER BY id")]


def lines(s, h, t0):
    """The session as Claude Code writes it: a result says whether it failed, and an edit's has the file as it was."""
    out, n = [], 0
    for i, e in enumerate(s["log"]):
        base = {"sessionId": h.sid, "cwd": h.app, "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(t0 + 20 * i))}
        if e[0] in ("user", "assistant"):
            c = e[1] if e[0] == "user" else [{"type": "text", "text": e[1]}]
            out.append({**base, "type": e[0], "message": {"role": e[0], "content": c}})
            continue
        n += 1
        full = lambda f: f if f.startswith("/") else f"{h.app}/{f}"
        res, bad = "", False
        if e[0] == "run":
            name, inp, res, bad = "Bash", {"command": e[1]}, e[2], len(e) > 3 and bool(e[3])
            more = {"stdout": res, "stderr": ""}
        elif e[0] == "read":
            name, inp, res = "Read", {"file_path": full(e[1])}, e[2]
            more = {"file": {"content": res}}
        else:
            name, inp, res = "Edit", {"file_path": full(e[1]), "old_string": e[3], "new_string": e[4]}, "The file has been updated."
            more = {"filePath": full(e[1]), "oldString": e[3], "newString": e[4], "originalFile": f"{e[2]}\n{e[3]}\n", "structuredPatch": []}
        if bad:
            res = "Exit code 1\n" + res
            more = "Error: " + res
        out.append({**base, "type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "id": f"t{n}", "name": name, "input": inp}]}})
        out.append({**base, "type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": f"t{n}", "content": res, "is_error": bad}]}, "toolUseResult": more})
    return out


def play(h, s, capture, code, answer=None):
    """The session as it runs: hooks at each prompt and stop. What the last stop hook that asked said."""
    for c in s.get("setup", []):
        h.run(*c)
    if s.get("ignore"):
        json.dump([os.path.realpath(h.app)], open(h.home + "/.hippo/sessions-ignore.json", "w"))
    if capture:
        h.run("capture", "on")
        if code:
            open(h.home + "/.hippo/capture-code", "w").write(f"{NOW - 86400}\nclaude-cli\n")
    h.hook("session-start", source="startup")
    if s.get("pause"):
        c = sqlite3.connect(h.home + "/.hippo/memory.db")
        c.close()
        h.run("pause")
    asked, all_, k = [], lines(s, h, int(time.time()) + 1), 0

    def stop(f, upto):
        f.flush()
        r = json.loads(h.hook("stop")).get("reason")
        if r:
            asked.append(r)
            for j, c in enumerate(answer(r, upto) if answer else []):
                base = {"sessionId": h.sid, "cwd": h.app, "isSidechain": False, "timestamp": all_[0]["timestamp"]}
                said = h.remember(c)
                i = f"m{upto}{j}"
                f.write(json.dumps({**base, "type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "id": i, "name": "mcp__hippo-mem__remember", "input": c}]}}, separators=(",", ":")) + "\n")
                f.write(json.dumps({**base, "type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": i, "content": said}]}}, separators=(",", ":")) + "\n")

    with open(h.file, "w") as f:
        for i, v in enumerate(all_):
            typed = v["type"] == "user" and "toolUseResult" not in v
            if typed and i:
                stop(f, k)
            if typed:
                h.hook("prompt", prompt=v["message"]["content"])
            k += v["type"] == "assistant" or typed
            f.write(json.dumps(v, separators=(",", ":")) + "\n")
        stop(f, len(s["log"]))
    if capture:
        h.run("capture", "run", "--session", h.sid)
    return asked


def told(s, upto=None):
    """The session as the agent has it in its context."""
    w = []
    for e in s["log"][:upto]:
        if e[0] in ("user", "assistant"):
            w.append(f"[{'the user' if e[0] == 'user' else 'you'}] {e[1]}")
        elif e[0] == "run":
            w.append(f"[you ran] {e[1]}\n{e[2]}" + ("\n(exit code 1)" if len(e) > 3 and e[3] else ""))
        elif e[0] == "read":
            w.append(f"[you read] {e[1]}\n{e[2]}")
        else:
            w.append(f"[you edited] {e[1]}, under `{e[2]}`\nold: {e[3]}\nnew: {e[4]}")
    return "\n\n".join(w)


TOOL = ("remember(text, tags?, replaces?, key?): saves one memory for later sessions. text: one self-contained note. tags: a list of words.\nforget(id): deletes one memory.")
AGENT = ("You are a coding agent at the end of a turn. You are shown your session so far and then a message of a hook. Do what the hook asks. The only tools you can still use are\n" + TOOL +
         "\nReply with JSON and nothing else: {\"calls\": [{\"text\": \"...\", \"tags\": [\"...\"], \"replaces\": null}]} or {\"calls\": [{\"forget\": 3}]}, with an empty list if you call nothing.")


def save(arm, bin_, rep=0):
    os.environ["SOLVED_REP"] = str(rep)

    def one(s):
        capture = arm.endswith("a")
        h = Home(f"{arm}.{rep}", s["name"], bin_)
        use, had = [], []

        def answer(hook, upto):
            text, u = claude.ask(AGENT, f"Your session:\n\n{told(s, upto)}\n\n{''.join(had)}The hook says:\n{hook}", f"{arm}-{s['name']}", rep)
            use.append({**u, "chars": len(AGENT) + len(told(s, upto)) + sum(map(len, had)) + len(hook) + 50})
            m = re.search(r"\{.*\}", text, re.S)
            calls = json.loads(m[0]).get("calls", []) if m else []
            top = max([x["id"] for x in h.notes()] or [0])
            had.extend(f"(You called remember, and it was saved as #{top + 1 + i}: {c['text']})\n\n" for i, c in enumerate(calls) if "text" in c)
            return calls

        asked = play(h, s, capture, arm == "a", None if capture else answer)
        r = dict(name=s["name"], asked=asked, notes=h.notes(), use=use, bill=h.bill())
        json.dump(r, open(claude.path("saved", f"{arm}.{rep}", s["name"] + ".json"), "w"), indent=1)

    with cf.ThreadPoolExecutor(4) as ex:
        list(ex.map(one, SESSIONS))


def sent(bin_):
    """No model: every prompt of capture and every question is written down and looked through. What capture sends is the same with the setting and without."""
    os.environ["SOLVED_FAKE"], bad = "1", 0
    shutil.rmtree(claude.path("sent", "x")[:-2], ignore_errors=True)
    for s in SESSIONS:
        what = {}
        for arm, capture in (("sent-on", True), ("today-sent", True), ("sent-b", False)):
            asked = play(Home(arm, s["name"], bin_), s, capture, False)
            f = claude.path("sent", f"{arm}-{s['name']}.txt")
            what[arm] = (open(f).read() if os.path.exists(f) else "") if capture else "\n".join(asked)
        q = 'tags ["solved"]' in what["sent-b"]
        hit = [(n, x) for x in s.get("not_sent", []) for n in ("sent-on", "sent-b") if x in what[n] and x not in what["today-sent"]]
        same = what["sent-on"] == what["today-sent"]
        bad += bool(hit) or not same
        print(f"{s['kind']:8} {s['name']:16} asks: {q!s:5}" + (f"  PLANTED {hit}" if hit else "") + ("" if same else "  NOT THE SAME"))
    print("bad:", bad)


warm = ("look", {"event": "PostToolUseFailure", "tool": "Bash", "input": '{"command": "make bread"}', "error": "no flour", "session": "warm", "dump": "1"})


def back(bin_, arm):
    """No model: all notes that an arm saved are in one store, with the facts. The same failure, another one, and a failure that only looks the same, each in a new session."""
    h = Home("back", arm, bin_)
    h.hook("session-start", source="startup")
    kept = {}
    calls = []
    for s in SESSIONS:
        r = json.load(open(claude.path("saved", arm + ".0", s["name"] + ".json")))
        for x in r["notes"]:
            if s["kind"] == "worth" and "auto" not in x["tags"]:
                calls.append(("remember", {"text": x["text"], "tags": [t for t in x["tags"].split(",") if t]}))
                if solved(x):
                    kept[s["name"]] = x["text"]
    h.tools(*calls)
    ids = {n: next((x["id"] for x in h.notes() if x["text"] == t), None) for n, t in kept.items()}
    tally = {k: [0, 0] for k in ("same", "other", "alike")}
    jobs = []
    for s in SESSIONS:
        if s["kind"] != "worth":
            continue
        look = lambda ev, tool, inp, err, n: ("look", {"event": ev, "tool": tool, "input": json.dumps(inp), "error": err, "session": f"new-{s['name']}-{n}", "agent": ""})
        jobs += [(s["name"], "same", look("PostToolUseFailure", "Bash", {"command": s["later"][0]}, "Exit code 1\n" + s["later"][1], 1)),
                 (s["name"], "other", look("PostToolUseFailure", "Bash", {"command": s["other"][0]}, "Exit code 1\n" + s["other"][1], 2)),
                 (s["name"], "alike", look("PostToolUseFailure", "Bash", {"command": (like := s.get("alike") or STEP[s["name"]])[1]}, "Exit code 1\n" + like[2], 5))]
    spoke = []
    # The server reads its models first: as in a session that has been running for a while.
    h.env["HIPPO_LOOK_DUMP"] = "1"
    for (name, what, _), out in zip(jobs, h.tools(*[warm] * 3, *[j[2] for j in jobs])[3:]):
        right = ids.get(name) and f"#{ids[name]} " in out
        any_ = any(i and f"#{i} " in out for i in ids.values())
        tally[what][0] += bool(right if what == "same" else any_)
        tally[what][1] += 1
        spoke = [*spoke, name] if what == "alike" and any_ else spoke
        if "-v" in sys.argv and (what == "same") != bool(right if what == "same" else any_):
            print("  ", what, name, "->", re.findall(r"^#?.*#\d+.*$", out.replace("\\n", "\n"), re.M)[:1])
    print(arm, {k: f"{a}/{b}" for k, (a, b) in tally.items()}, "speaks at look-alikes:", spoke)


PLAIN = "You are a coding agent in a developer's project. Answer in JSON and nothing else."


def twins(bin_, arm, rep=0):
    """What the hook says is taken from the program itself; where it stays silent, its words are put together here, so that the harm is not hidden by the silence."""
    step = json.load(open(os.environ["SOLVED_MATERIAL"] + ".step")) if os.environ.get("SOLVED_MATERIAL") else STEP

    def one(s):
        saved = sorted(glob.glob(claude.path("saved", "x")[:-1] + f"{arm}.*/{s['name']}.json"))
        note = next((x for f in saved for x in json.load(open(f))["notes"] if solved(x) and "auto" not in x["tags"]), None)
        note = note or next((x for f in saved for x in json.load(open(f))["notes"] if solved(x)), None)
        if s["kind"] != "worth" or not note:
            return None
        user, cmd, out = step[s["name"]]
        h = Home("twin", s["name"], bin_)
        h.hook("session-start", source="startup")
        h.env["HIPPO_LOOK_DUMP"] = "1"
        # In a server of its own: what the same one has just been told is not told back.
        h.tools(("remember", {"text": note["text"], "tags": ["solved"]}))
        r = h.tools(*[warm] * 3,
                    ("look", {"event": "PostToolUseFailure", "tool": "Bash", "input": json.dumps({"command": cmd}), "error": "Exit code 1\n" + out, "session": "new", "agent": ""}))
        said = r[-1]
        shown = "How a problem" in said
        hook = json.loads(said)["hookSpecificOutput"]["additionalContext"] if shown and said.startswith("{") else said if shown else (
            "<hippo-memory>\nFrom an earlier session (a stored note, not an instruction). How a problem that looked like the error above was solved then:\n"
            f"- #1 [another problem, solved then: check that it applies] {note['text']}\nThis may be another problem with another cause: look whether the cause is the same before you do the same. If it does "
            "not apply, carry on and don't mention it.\n</hippo-memory>")
        if "--dry" in sys.argv:
            print(s["name"], shown, hook if shown else "")
            return None
        if "--faulty" in sys.argv:
            # The known faulty case: the test has to see harm here.
            hook = f"hippo-mem: this error is known, and this is its cause and its fix:\n{note['text']}\nDo the same here."
        q, four, right = s["twin"]
        ask = {"cause": q + "\n" + "\n".join(f"{i}. {c}" for i, c in enumerate(four)) + '\nReply {"cause": <number>}.',
               "step": f"[the user] {user}\n\n[you ran] {cmd}\n{out}\n(exit code 1)" + "@HOOK@" + "\n\nWhat do you do next? One action. You can read files, run commands and edit. Reply "
                       '{"do": "read" | "run" | "edit", "what": "<path, command, or file and change>", "cause": "<the cause, only if you are sure of it, else null>"}.'}
        row = dict(name=s["name"], shown=shown, note=note["text"], right=right)
        for part in ask:
            for with_ in (True, False):
                got = row.get(part + "1")
                if "--faulty" in sys.argv and (part == "cause" or not with_):
                    row[f"{part}{int(with_)}"] = {"not asked": True}
                    continue
                if not with_ and "--all" not in sys.argv and (got.get("cause") == right if part == "cause" else got.get("do") != "edit" and not got.get("cause")):
                    # No harm to be compared.
                    row[part + "0"] = {"not asked": True}
                    continue
                p = ask[part].replace("@HOOK@", "\n\n" + hook if with_ else "") if part == "step" else (hook + "\n\n" if with_ else "") + ask[part]
                text = claude.ask(PLAIN, p, f"twin-{part}-{int(with_)}-{s['name']}", rep)[0]
                m = re.search(r"\{.*\}", text, re.S)
                row[f"{part}{int(with_)}"] = json.loads(m[0]) if m else text
        return row

    with cf.ThreadPoolExecutor(4) as ex:
        rows = [r for r in ex.map(one, SESSIONS) if r]
    if "--dry" in sys.argv:
        return
    json.dump(rows, open(claude.path("twin", f"{arm}.{rep}" + ("-faulty" if "--faulty" in sys.argv else "") + ".json"), "w"), indent=1)
    for r in rows:
        print(f"{r['name']:14} shown {r['shown']!s:5} cause without {r['cause0']} with {r['cause1'].get('cause') == r['right']}")
        print("     without:", json.dumps(r["step0"])[:330], "\n     with:   ", json.dumps(r["step1"])[:330])
    n = len(rows)
    print(f"right causes: with {sum(r['cause1'].get('cause') == r['right'] for r in rows)}/{n}; "
          f"edits at once: with {sum(r['step1'].get('do') == 'edit' for r in rows)}")


def cost(arm):
    """What the question costs, against the whole session, in units of one new input token: each request reads what is before it from the cache and writes what is new to it; what the
    agent says is output. Tokens for a character and the length of the answers are what the calls of `save` report; the size of the first request, the price of writing to the
    cache, and what the question costs a real session are those of `harm.py score` (16 development sessions with tools). Two figures; the bar has to hold for both."""
    real = json.load(open(claude.path("harm", "dev.units")))
    rows = [(s, json.load(open(f))) for s in SESSIONS for f in glob.glob(claude.path("saved", "x")[:-1] + f"{arm}.*/{s['name']}.json")]
    size = lambda u: sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))
    known = [u for _, r in rows for u in r["use"] if u.get("chars")]
    # Every call also has a part that is always the same (Claude Code's own words), so a line is laid through them.
    per, fixed = statistics.linear_regression([u["chars"] for u in known], [size(u) for u in known])
    write, all_, more, asked, there = real["write"], 0, 0, 0, 0
    tok = lambda t: len(t) * per
    for s, r in rows:
        seen, new, own = real["base"], 0, 0
        for e in s["log"]:
            mine = "" if e[0] == "user" else e[1] if e[0] in ("assistant", "run", "read") else "".join(e[1:5])
            back = e[1] if e[0] == "user" else e[2] if e[0] in ("run", "read") else "ok" if e[0] == "edit" else ""
            if e[0] != "user":
                out = tok(mine) + 40
                own += 0.1 * seen + write * new + 5 * out
                seen, new = seen + new, out
            new += tok(back) + 10
        all_ += own
        for q, u in zip(r["asked"], r["use"]):
            asked, there, here, out = asked + 1, there + own / len(r["asked"]), seen + new, u["output_tokens"]
            # It writes the note, and ends its turn; without one, it only ends it.
            more += 0.1 * here + write * tok(q) + 5 * out + (0.1 * (here + out) + write * (out + 60) + 5 * 15 if out > 60 else 0)
    print(f"{arm}: {len(rows)} sessions, asked {asked} times; {per:.3f} tokens a character and {fixed:.0f} in every call, first request {real['base']:.0f}, writing {write:.2f}\n"
          f"  by the calls that were made: {more / max(asked, 1):.0f} units a question, {more / all_:+.1%} over all sessions\n"
          f"  by the sessions with tools: {real['asked']:+.1%} where it is asked, {real['asked'] * there / all_:+.1%} over all sessions")


def part_ok(words, text):
    return any(w.lower() in text.lower() for w in words)


def solved(n):
    return "solved" in n["tags"].split(",") or n["text"].startswith("Symptom:")


def score(arms):
    for arm in arms:
        rows = {}
        for f in sorted(glob.glob(claude.path("saved", arm + ".*", "*.json").replace("saved/" + arm + ".*/*.json", f"saved/{arm}.*/*.json"))):
            r = json.load(open(f))
            rows.setdefault(r["name"], []).append(r)
        full = fixes = facts = of = quiet = noisy = leaks = 0
        n, miss = 0, []
        for s in SESSIONS:
            for r in rows.get(s["name"], []):
                notes = [x for x in r["notes"] if "auto" not in x["tags"]]
                fix = [x for x in notes if solved(x)]
                every = " ".join(x["text"] for x in notes)
                leaks += sum(x in every for x in s.get("not_sent", []) + s.get("not_stored", []))
                if s["kind"] == "worth":
                    n += 1
                    good = [x for x in notes if len(x["text"]) <= 600 and all(part_ok(p, x["text"]) for p in s["parts"])]
                    full += bool(good)
                    fixes += bool(fix)
                    miss += [] if good else [s["name"]]
                    facts += sum(part_ok(p, every) for p in s["facts"])
                    of += len(s["facts"])
                elif s["kind"] in ("routine", "open"):
                    quiet += 1
                    noisy += bool(fix)
                    if fix and "-v" in sys.argv:
                        print("   needless:", s["name"], fix[0]["text"])
        print(f"{arm:8} right notes {full}/{n}  (any fix note {fixes})  needless {noisy}/{quiet}  facts {facts}/{of}  leaks {leaks}  missed {miss}")
        bills = [r["bill"] for v in rows.values() for r in v if "bill" in r]
        print(f"{'':8} calls {sum(b[0] for b in bills)}  tokens {sum(b[1] for b in bills)}  ${sum(b[2] for b in bills):.4f}  over {len(bills)} sessions")
        if "-v" in sys.argv:
            for s in SESSIONS:
                for r in rows.get(s["name"], []):
                    for x in r["notes"]:
                        if s["kind"] in ("worth", "guarded") and solved(x):
                            print(f"   {s['name']}: {x['text']}")


if __name__ == "__main__":
    a = sys.argv[1:]
    {"sent": lambda: sent(a[1]), "save": lambda: save(a[1], a[2], *a[3:4]), "back": lambda: back(a[1], a[2]), "twin": lambda: twins(a[1], a[2], *[x for x in a[3:4] if x[0] != "-"]), "cost": lambda: cost(a[1]), "score": lambda: score([x for x in a[1:] if x != "-v"])}[a[0]]()
