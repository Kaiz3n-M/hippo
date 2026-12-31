#!/usr/bin/env python3
"""The second blind run (PLAN.md), from the texts to the bars. The form of the texts: FORMAT.md. ../blind/run.py is the first one's and stays as it was.

    run.py check SET                 form and numbers of the projects that are there, also of one alone
    run.py check SET whole           the same, and that all six of FIELDS.md are there
    run.py brief SET NAME            all that the writer of messages.json may see
    run.py read SET WORK             `capture` reads the conversations (model calls, by the program in BLIND_MODEL); stores; WORK/to-mark.md
    run.py marks SET WORK            the form of marks.json
    run.py run SET WORK              every message through the hooks, without and with the running server; WORK/run.json. Says nothing of what came out
    run.py time SET WORK             bar 6, for the first set only; WORK/time.json. Take the build locks first
    run.py report ALL WORKS          the bars, held or missed, over ALL/set1 to set7 with WORKS/1 to 7; not before all seven are run

Settings: BLIND_BIN the frozen build (FROZEN.md has its sha256), BLIND_OLD the released program it is held against, BLIND_MODELS hippo-mem's models, BLIND_MODEL what `capture` calls instead of `claude`,
BLIND_OTHERS a folder with small.jsonl and large.jsonl, the notes that stand beside the projects' (316, and 1,000 more), each with text, created_at, tags and the session it came from. WORK has to be a short path: a socket's has 103 bytes at most.
`capture` gets this program's own environment beside its settings, for a BLIND_MODEL that needs some (../../sdebench/live/shim.py: SDE_REAL_HOME, SDE_REAL_CONFIG, SDE_LOG). `read` and `run` go on where they stopped.
`check SET project conversations` before there are messages. `small` as an option of any: for a trial with fewer and shorter texts.

The server's answer comes too late when the computer is busy, and then the hook's own choice is shown. So `run` waits before each case until the load is under QUIET, and `report` says how many messages the server chose."""
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import socket
import statistics
import signal
import subprocess
import sys
import time
import uuid
from collections import Counter

sys.dont_write_bytecode = True
A = [a for a in sys.argv[1:] if a != "small"]
SMALL, WHAT, M = "small" in sys.argv, A[0], A[1]
W = os.path.realpath(A[2]) if len(A) > 2 and WHAT != "brief" else None
E = os.environ
NS, LATE, STORES, QUIET = "proj", (0, 0.25, 1), ("small", "large"), 8
NEAR, LIMIT = "near", 4000  # the third kind of store, without a bar
OFF, ON, SETS = {"HIPPO_FIRST_NOTE": "0"}, {"HIPPO_FIRST_NOTE": "1"}, 7
LINES = re.compile(r"(?m)^#\d+ .*$")
PLAIN = set("about after again before between could every first from have into should their them then there these they this those what when where which while will with without would does each other over some than that your".split())
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
key = lambda t: int(hashlib.sha256(("blind:" + t).encode()).hexdigest(), 16)  # noqa: E731
ids = lambda t: [int(x) for x in FULL.findall(t)]  # noqa: E731
folders = lambda m: sorted(n for n in os.listdir(m) if os.path.isdir(f"{m}/{n}"))  # noqa: E731
NAMES = folders(M)
FIELDS = {n: int(k) for k, n in re.findall(r"(?m)^\| (\d) \| `([a-z]+)` \|", open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "FIELDS.md"), encoding="utf-8").read())}


# ---------------------------------------------------------------- the texts

def check(part=("project", "conversations", "messages")):
    bad, whole_set = [], "whole" in part
    part = tuple(p for p in part if p != "whole") or ("project", "conversations", "messages")

    def say(ok, where, what):
        if not ok:
            bad.append(f"{where}: {what}")

    def fields(x, want, where):
        say(isinstance(x, dict) and set(x) == set(want), where, f"fields {sorted(x) if isinstance(x, dict) else type(x).__name__}, not {sorted(want)}")
        return isinstance(x, dict) and set(x) == set(want)
    text = lambda t, a=1, b=10**6: isinstance(t, str) and a <= len(t.strip()) <= b  # noqa: E731
    say(NAMES, M, "no project")
    if whole_set:
        of = {FIELDS.get(n) for n in NAMES}
        say(len(of) == 1 and set(NAMES) == {n for n in FIELDS if FIELDS[n] in of}, M, f"{NAMES}: not the six of one set in FIELDS.md")
    for n in NAMES:
        say(SMALL or n in FIELDS, n, "a name that is not in FIELDS.md")
        gone = [f for f in part if not os.path.exists(f"{M}/{n}/{f}.json")]
        say(not gone, n, f"without {gone}")
        if gone:
            continue
        p = load(M, n, "project.json")
        if fields(p, ("name", "what", "quiet"), n):
            say(p["name"] == n and 12 <= len(p["what"].split()) <= 40, n, "name, or length of `what`")
            say(len(p["quiet"]) == 6 and all(text(x) and 3 <= len(x.split()) <= 10 for x in p["quiet"]), n, "quiet: number or length")
        cs = load(M, n, "conversations.json")
        say(len(cs) == 6 and [c.get("id") for c in cs] == [f"c{i}" for i in range(1, 7)], n, "not six conversations c1 to c6")
        two = 0
        for c in cs:
            at = f"{n}/{c.get('id')}"
            if not fields(c, ("id", "messages", "decisions"), at):
                continue
            say(SMALL or 12 <= len(c["messages"]) <= 40, at, f"{len(c['messages'])} messages, not 12 to 40")
            for m in c["messages"]:
                say(set(m) == {"role", "text"} and m["role"] in ("user", "assistant") and text(m["text"]), at, f"a message {str(m)[:60]}")
            say(c["messages"][0]["role"] == "user", at, "the first message is not the user's")
            say(1 <= len(c["decisions"]) <= 4 and [d.get("id") for d in c["decisions"]] == [c["id"] + x for x in "abcd"[: len(c["decisions"])]], at, "the decisions' number or ids")
            for d in c["decisions"]:
                at = f"{n}/{d.get('id')}"
                if not fields(d, ("id", "about", "parts", "replaced"), at):
                    continue
                say(6 <= len(d["about"].split()) <= 16 and 3 <= len(d["parts"]) <= 5, at, "length of `about`, or number of parts")
                if not all([fields(x, ("said", "text"), at) for x in d["parts"] + d["replaced"]]):
                    continue
                say(all(text(x["text"]) and len(x["text"].split()) >= 4 for x in d["parts"] + d["replaced"]), at, "a part that is no sentence")
                said = {x["said"] for x in d["parts"]}
                say(said == {c["id"]} or len(said) == 2 and c["id"] in said and min(said) >= "c1" and max(said) == c["id"], at, f"said in {sorted(said)}: not its own conversation, nor it and one before")
                say(all(len(said) == 2 and x["said"] == min(said) for x in d["replaced"]), at, "a replaced part that was not said in the earlier of two conversations")
                two += len(said) == 2
        ds = [d for c in cs for d in c.get("decisions", ())]
        say(len(ds) == 12, n, f"{len(ds)} decisions, not 12")
        say(two == 4, n, f"{two} decisions over two conversations, not 4")
        say(sum(bool(d.get("replaced")) for d in ds) >= 2, n, "fewer than two decisions with a replaced part")
        say(SMALL or sum(len(c["messages"]) >= 28 for c in cs) >= 2, n, "fewer than two conversations of 28 messages or more")
        # What is said of the texts besides their form can only be told by reading them; two slips can be seen.
        whole = {c["id"]: " ".join(m["text"] for m in c["messages"]).lower() for c in cs}
        for d in ds:
            for x in d.get("parts", []) + d.get("replaced", []):
                num = set(re.findall(r"\d+", x.get("text", "")))
                say(num <= set(re.findall(r"\d+", whole.get(x.get("said"), ""))), f"{n}/{d['id']}", f"a number of this part is not in {x.get('said')} (write it with digits there too): {x.get('text', '')[:70]}")
        words = lambda t: {w[:6] for w in re.findall(r"[a-z]{4,}", t.lower()) if w not in PLAIN}  # noqa: E731
        areas = {d["id"]: words(d["about"]) - words(n) for d in ds}
        for i, x in enumerate(p["quiet"], 1):
            for a, w in areas.items():
                say(len(words(x) & w) < 2, n, f"quiet area {i} is near {a}: {sorted(words(x) & w)}")
        if "messages" not in part:
            continue
        ds, q = [d["id"] for d in ds], load(M, n, "messages.json")
        if not fields(q, ("tasks", "open", "ordinary", "sessions"), n):
            continue
        size = lambda ts: (sum(350 <= len(t) <= 700 for t in ts), sum(10 <= len(t) < 200 for t in ts))  # noqa: E731
        say(sorted(t.get("decision", "") for t in q["tasks"]) == sorted(ds), n, "tasks: not one for each decision")
        say(all(set(t) == {"decision", "text"} and text(t["text"], 10, 700) for t in q["tasks"]), n, "tasks: fields or length")
        say(SMALL or size([t["text"] for t in q["tasks"]]) == (6, 6), n, f"tasks: {size([t['text'] for t in q['tasks']])} long and short, not 6 and 6")
        say(sorted(t.get("quiet", 0) for t in q["open"]) == [1, 2, 3, 4, 5, 6] and all(set(t) == {"quiet", "text"} and text(t["text"], 10, 700) for t in q["open"]), n, "open: not one for each quiet area, fields or length")
        say(SMALL or size([t["text"] for t in q["open"]]) == (3, 3), n, f"open: {size([t['text'] for t in q['open']])} long and short, not 3 and 3")
        for t in q["open"]:
            for a, w in areas.items():
                both = words(t["text"]) & w - words(p["what"])
                say(len(both) < 3, n, f"open {t.get('quiet')} is near {a}: {sorted(both)}")
        say(len(q["ordinary"]) == 8 and all(text(t, 20, 200) for t in q["ordinary"]), n, "ordinary: number or length")
        say(len(q["sessions"]) == 3 and all(set(s) == {"messages"} and 6 <= len(s["messages"]) <= 8 for s in q["sessions"]), n, "sessions: number or length")
        say(sum(any(m.get("decision") for m in s["messages"][1:]) for s in q["sessions"]) >= 2, n, "sessions: fewer than two that turn to a second area")
        for s in q["sessions"]:
            say(all(set(m) == {"decision", "text"} and text(m["text"]) and m["decision"] in (None, *ds) for m in s["messages"]) and s["messages"][0]["decision"], n, "sessions: a message's fields or decision")
    print("\n".join(bad) if bad else f"the form is right: {len(NAMES)} projects")
    sys.exit(bool(bad))


def brief():
    n = A[2]
    p = load(M, n, "project.json")
    print(p["what"] + "\n")
    for c in load(M, n, "conversations.json"):
        for d in c["decisions"]:
            print(f"{d['id']}: {d['about']}")
    print("\nQuiet areas:")
    for i, x in enumerate(p["quiet"], 1):
        print(f"{i}: {x}")


# ---------------------------------------------------------------- hippo-mem as Claude Code runs it

def home(tag, db=None):
    h = f"{W}/h/{tag}"
    shutil.rmtree(h, ignore_errors=True)
    for x in ("hippo", "cwd", "claude"):
        os.makedirs(f"{h}/{x}")
    os.symlink(os.path.realpath(E["BLIND_MODELS"]), h + "/hippo/models")
    subprocess.run(["git", "init", "-q", h + "/cwd"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": h})
    if db:
        copy(db, h + "/hippo/memory.db")
    return h


def copy(a, b):
    x, y = sqlite3.connect(f"file:{a}?mode=ro", uri=True), sqlite3.connect(b)
    x.backup(y)
    y.execute("PRAGMA journal_mode=DELETE")
    y.close(), x.close()


def env(h, **more):
    return {"PATH": "/usr/bin:/bin", "HOME": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "CLAUDE_PROJECT_DIR": h + "/cwd", "HF_HUB_OFFLINE": "1", "TZ": "UTC", **more}


def hook(exe, h, event, session, prompt="", **more):
    p = subprocess.run([exe, "hook", event, "--namespace", NS], cwd=h + "/cwd", env=env(h, **more), text=True, capture_output=True, input=json.dumps({"cwd": h + "/cwd", "session_id": session, "prompt": prompt, "source": "startup"}))
    assert p.returncode == 0, p.stderr
    return p.stdout


class Server:
    """Opened as Claude Code 2.1.358 does: `server/discover`, and `initialize` only where that is no answer; every request says who asks."""

    def __init__(self, h, name="claude-code"):
        self.p = subprocess.Popen([E["BLIND_BIN"], "serve", "--namespace", NS], cwd=h + "/cwd", env=env(h, HIPPO_LOOK_DUMP="1", **ON), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n, self.db, who, can = 0, h + "/hippo/memory.db", {"name": name, "title": "Claude Code", "version": "2.1.358"}, {"roots": {"listChanged": True}, "elicitation": {"form": {}, "url": {}}}
        self.meta = {"_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientInfo": who, "io.modelcontextprotocol/clientCapabilities": can}}
        if "result" not in self.call("server/discover", {}):
            self.meta = {}
            self.call("initialize", {"protocolVersion": "2025-11-25", "capabilities": can, "clientInfo": who})
            self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.call("tools/list", {})

    def call(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": {**params, **self.meta}}) + "\n")
        self.p.stdin.flush()
        while (d := json.loads(self.p.stdout.readline())).get("id") != self.n:
            pass
        return d["result"]["content"][0]["text"] if method == "tools/call" else d

    def ready(self):
        """Until every note has its vectors of all encoders and the server answers with them the same five times."""
        was, same = None, 0
        for _ in range(12000):
            d = json.loads(self.call("tools/call", {"name": "look", "arguments": {"tool": "Bash", "input": '{"command": "make test"}', "error": "", "dump": "1"}}))
            now = [(x["id"], x["f"]) for x in d.get("top") or []]
            same, was = same + 1 if now and now == was and not self.lacking() else 0, now
            if same == 5:
                return self
            time.sleep(0.1)
        raise SystemExit("the encoders never came")

    def lacking(self):
        c = sqlite3.connect(self.db)
        has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
        n = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0] if has else 1
        c.close()
        return n

    def close(self):
        self.p.stdin.close()
        self.p.wait()


# ---------------------------------------------------------------- the notes

def read():
    """Each conversation is a session of Claude Code that has ended, read by `capture run` in the order of their days."""
    os.makedirs(W, exist_ok=True)
    c = W + "/capture"
    h = c if os.path.exists(c) else home("../capture")
    cwd, folder = h + "/cwd", f"{h}/claude/projects/" + re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(h + "/cwd"))
    os.makedirs(folder, exist_ok=True)
    e = {**E, **env(h, HIPPO_LLM_COMMAND=os.path.realpath(E["BLIND_MODEL"]), HIPPO_LLM_MAX_CALLS="90", BLIND_LOG=W + "/calls.jsonl"), "PATH": E["PATH"]}
    run = lambda *a, inp="": subprocess.run([E["BLIND_BIN"], *a, "--namespace", NS], cwd=cwd, env=e, input=inp, capture_output=True, text=True)  # noqa: E731
    p = run("capture", "on")
    assert p.returncode == 0, p.stdout + p.stderr
    done = load(W, "read.json") if os.path.exists(W + "/read.json") else {}
    # The six of a project in their order, on six days of half a year.
    talks = []
    for n in NAMES:
        days = sorted(random.Random(key(n)).sample(range(180), 6))
        talks += [(1781946000 + 86400 * d, f"{n}/{t['id']}", t) for d, t in zip(days, load(M, n, "conversations.json"))]
    for at, name, t in sorted(talks, key=lambda x: x[:2]):
        if name in done:
            continue
        sid, f = str(uuid.uuid5(uuid.NAMESPACE_URL, "blind/" + name)), None
        f, j = f"{folder}/{sid}.jsonl", lambda **m: json.dumps({"session_id": sid, "cwd": cwd, "transcript_path": f, **m})  # noqa: B023
        open(f, "w").close()
        run("hook", "session-start", inp=j(source="startup"))
        with open(f, "w", encoding="utf-8") as o:
            for i, m in enumerate(t["messages"]):
                at += 40 + key(f"{name}{i}") % 200
                x = m["text"] if m["role"] == "user" else [{"type": "text", "text": m["text"]}]
                o.write(json.dumps({"sessionId": sid, "cwd": cwd, "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at)), "uuid": f"{sid}-{i}", "type": m["role"], "message": {"role": m["role"], "content": x}}) + "\n")
        os.utime(f, (at, at))
        run("hook", "stop", inp=j())
        p = run("capture", "run", "--session", sid)
        ok = p.returncode == 0 and "(0 failed)" in p.stdout and " in 0 model calls" not in p.stdout
        print(name, p.returncode, (p.stdout + p.stderr).strip()[-160:].replace("\n", " "), flush=True)
        assert ok, "stopped: this conversation was not read"
        done[name] = sid
        json.dump(done, open(W + "/read.json", "w"))
    stores(h, done)


def mems(db):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    r = c.execute("SELECT m.id, m.text, o.session FROM memories m LEFT JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL ORDER BY m.id").fetchall()
    c.close()
    return r


def fill(db, tag, rows):
    if os.path.exists(f"{W}/{tag}.db"):
        return
    h = home("fill-" + tag, db)
    with open(h + "/notes.jsonl", "w", encoding="utf-8") as f:
        f.writelines(json.dumps({"namespace": NS, **{k: r[k] for k in ("text", "created_at", "tags")}}) + "\n" for r in rows)
    subprocess.run([E["BLIND_BIN"], "import", h + "/notes.jsonl"], cwd=h + "/cwd", env=env(h), check=True, capture_output=True)
    # The conversation a note came from does not go through an import.
    c = sqlite3.connect(h + "/hippo/memory.db")
    num = {t: i for i, t in c.execute("SELECT id, text FROM memories")}
    c.executemany("INSERT OR IGNORE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", [(num[r["text"]], r["session"], r["created_at"]) for r in rows if r.get("session") and r["text"] in num])
    c.commit(), c.close()
    s = Server(h).ready()
    s.close()
    copy(h + "/hippo/memory.db", f"{W}/{tag}.new")
    os.rename(f"{W}/{tag}.new", f"{W}/{tag}.db")
    shutil.rmtree(h)
    print(tag, len(mems(f"{W}/{tag}.db")), "notes", flush=True)


def others(n):
    return [json.loads(l) for l in open(f"{E['BLIND_OTHERS']}/{n}.jsonl", encoding="utf-8")]


def fits(db):
    """Whether hippo-mem would give all notes of this store at a session's start with the limit LIMIT, by its own count."""
    h = home("fits", db)
    # As `setup claude-code --all-notes` writes it: only then does the hook give them all.
    said = [f"{E['BLIND_BIN']} hook session-start --all-notes {LIMIT}" + (f" --part {i}" if i > 1 else "") for i in range(1, 10)]
    json.dump({"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": c}]} for c in said]}}, open(h + "/claude/settings.json", "w"))
    p = subprocess.run([E["BLIND_BIN"], "hook", "session-start", "--all-notes", str(LIMIT), "--part", "2", "--namespace", NS], cwd=h + "/cwd", env=env(h), text=True, capture_output=True, input=json.dumps({"cwd": h + "/cwd", "session_id": "s", "source": "startup"}))
    assert p.returncode == 0, p.stderr
    return bool(re.search(r"All \d+ notes", p.stdout))


def near(done):
    """A store for each project alone: its own notes and so many of the 316 others, whole conversations in a drawn order, that all of them just no longer fit LIMIT."""
    notes = mems(f"{W}/small.db")
    told = set(done.values())
    rest = sorted((x for x in notes if x[2] not in told), key=lambda x: (key(str(x[2])), x[0]))
    for n in NAMES:
        if os.path.exists(f"{W}/near-{n}.db"):
            continue
        own = {i for i, _, s in notes if s in {done[k] for k in done if k.startswith(n + "/")}}

        def make(more, mine=own):
            f = f"{W}/near.new"
            if os.path.exists(f):
                os.remove(f)
            copy(f"{W}/small.db", f)
            c = sqlite3.connect(f)
            c.execute(f"DELETE FROM memories WHERE id NOT IN ({','.join(map(str, sorted(mine | {x[0] for x in rest[:more]})))})")
            c.commit(), c.close()
            return f
        low, high = -1, len(rest)  # the fewest that do not fit any more
        assert not fits(make(high)), f"{n}: even all of them fit"
        assert fits(make(0, set(sorted(own)[:5]))), "five notes do not fit: the hook does not give them"
        while high - low > 1:
            mid = (low + high) // 2
            low, high = (mid, high) if fits(make(mid)) else (low, mid)
        os.rename(make(high), f"{W}/near-{n}.db")
        print(f"near-{n}", len(own), "own notes and", high, "others", flush=True)


def stores(h, done):
    """The projects' notes in one store with 316 others, with 1,000 more, and with those of the large one in several wordings up to 10,000."""
    own = h + "/hippo/memory.db"
    small, large = others("small"), others("large")
    fill(own, "small", small)
    fill(f"{W}/small.db", "large", large)
    words = ("north", "south", "east", "west", "upper", "lower", "inner", "outer", "first", "last")
    more = [{**r, "session": None, "text": f"{r['text']} (service {w}, {i})"} for w in words for i, r in enumerate(large)]
    tags = ("large", "ten") if SMALL or os.path.basename(os.path.realpath(M)) == "set1" else ("large",)
    if "ten" in tags:  # only bar 6 needs it, and that is measured with the first set
        fill(f"{W}/large.db", "ten", more[: 10000 - len(mems(f"{W}/large.db"))])
    near(done)
    # The numbers of the notes are the same in all: the projects' own come first.
    by = {}
    for i, t, s in mems(f"{W}/small.db"):
        by.setdefault(s, []).append((i, t))
    for tag in tags:
        assert {(i, t) for i, t, s in mems(f"{W}/{tag}.db") if s in done.values()} == {(i, t) for s in done.values() for i, t in by.get(s, ())}, tag
    with open(W + "/to-mark.md", "w", encoding="utf-8") as f:
        for n in NAMES:
            cs = load(M, n, "conversations.json")
            f.write(f"\n# {n}\n")
            for d in (d for c in cs for d in c["decisions"]):
                f.write(f"\n{n}/{d['id']}: {d['about']}\n" + "".join(f"{k}. ({p['said']}) {p['text']}\n" for k, p in enumerate(d["parts"], 1)))
                f.write("".join(f"{k}. ({p['said']}, replaced) {p['text']}\n" for k, p in zip("ABCDE", d["replaced"])))
            for c in cs:
                f.write(f"\nNotes from {c['id']}:\n" + "".join(f"#{i} {' '.join(t.split())}\n" for i, t in by.get(done[f"{n}/{c['id']}"], ())))
    print("written:", W + "/to-mark.md")


def marks():
    k, there = load(M, "marks.json"), {i for i, _, s in mems(f"{W}/small.db") if s}
    for n in NAMES:
        for c in load(M, n, "conversations.json"):
            for d in c["decisions"]:
                x = k[f"{n}/{d['id']}"]
                assert set(x) == {"parts", "notes", "old"} and set(x["old"]) <= set(x["notes"]) and len(x["parts"]) == len(d["parts"]), (n, d["id"])
                assert set().union(*x["parts"]) <= set(x["notes"]) <= there, (n, d["id"], "a number that is no note, or a part's note that is not in `notes`")
    assert len(k) == 12 * len(NAMES), "decisions that are not there"
    return k


# ---------------------------------------------------------------- the run

def cases():
    """(id, what it is, messages)"""
    for n in NAMES:
        q = load(M, n, "messages.json")
        for t in q["tasks"]:
            yield f"{n}/{t['decision']}", "task", [t["text"]]
        for i, t in enumerate(q["open"]):
            yield f"{n}/open{i}", "open", [t["text"]]
        for i, t in enumerate(q["ordinary"]):
            yield f"{n}/ordinary{i}", "ordinary", [t]
        for i, s in enumerate(q["sessions"]):
            yield f"{n}/session{i}", "session", [m["text"] for m in s["messages"]]


def wait_quiet(load=4, tries=180):
    for _ in range(0 if SMALL else tries):
        if os.getloadavg()[0] < load:
            return
        time.sleep(10)
    print("not quiet: measured all the same", flush=True)


def who_chose(h, had):
    """Whether the server's choice was taken for the prompt after which `had` receipts are more; None where nothing was shown, of which there is none."""
    c = sqlite3.connect(h + "/hippo/memory.db")
    r = [("v" in f) for (f,) in c.execute("SELECT flags FROM receipts WHERE via = 'prompt' AND session = 's' ORDER BY seq")]
    c.close()
    return had + [None if len(r) == len([x for x in had if x is not None]) else r[-1]]


LIKE = []


def like(h, server):
    """What this build's hook sends so that its server knows it, read off at a socket of our own beside the server's. Every case has a home of its own, and this comes after its messages."""
    if not LIKE:
        path = f"{h}/hippo/run/{server.split('-')[0]}-{os.getpid()}"
        with socket.socket(socket.AF_UNIX) as spy:
            spy.bind(path)
            spy.listen(1)
            spy.settimeout(60)
            p = subprocess.Popen([E["BLIND_BIN"], "hook", "prompt", "--namespace", NS], cwd=h + "/cwd", env=env(h, **ON), stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True)
            p.stdin.write(json.dumps({"cwd": h + "/cwd", "session_id": "spy", "prompt": "please look at the page again"}))
            p.stdin.close()
            c, _ = spy.accept()
            LIKE.append(json.loads(c.makefile().readline())["like"])
            c.close()
            p.wait()
        os.remove(path)
    return LIKE[0]


def would(h, texts):
    """Whether the server, asked with all the time it wants, chooses for these messages itself. Where it would and did not, its answer came too late."""
    r, at = [], [x for x in os.listdir(h + "/hippo/run") if not x.endswith("~")]
    assert len(at) == 1, at
    known = like(h, at[0])
    for t in texts:
        c = socket.socket(socket.AF_UNIX)
        c.settimeout(60)
        c.connect(f"{h}/hippo/run/{at[0]}")
        c.sendall((json.dumps({"like": known, "session": "asked", "prompt": t}) + "\n").encode())
        got = b""
        while not got.endswith(b"\n") and (more := c.recv(65536)):
            got += more
        c.close()
        r.append(json.loads(got) != "Yours")
    return r


def run():
    """Each case on stores of its own, as a message can change them. old: the released program; off and none: this one, turned off beside a server, and turned on without one; on: with the server. In the third kind of store only off and on."""
    marks()
    out = load(W, "run.json") if os.path.exists(W + "/run.json") else []
    there = {(x["store"], x["id"]) for x in out}
    for store in (*STORES, NEAR):
        for i, kind, texts in cases():
            if (store, i) in there:
                continue
            said, server, own = {}, [], []
            wait_quiet(QUIET)
            for way, exe, more in (("old", E["BLIND_OLD"], {}), ("off", E["BLIND_BIN"], OFF), ("none", E["BLIND_BIN"], ON), ("on", E["BLIND_BIN"], ON)):
                if store == NEAR and way in ("old", "none"):
                    continue
                h = home(way, f"{W}/{store if store != NEAR else NEAR + '-' + i.split('/')[0]}.db")
                s = Server(h).ready() if way in ("off", "on") else None
                said[way] = [hook(exe, h, "session-start", "s", **more)]
                for t in texts:
                    said[way].append(hook(exe, h, "prompt", "s", t, **more))
                    if way == "on":
                        server = who_chose(h, server)
                if way == "on":
                    own = would(h, texts)
                if s:
                    s.close()
            out.append({"store": store, "id": i, "is": kind, "long": len(texts[0]) >= 200, "off": said["off"], "on": said["on"], "server": server, "would": own, "same": None if store == NEAR else said["old"] == said["off"] == said["none"], "load": round(os.getloadavg()[0], 1)})
            if out[-1]["same"] is False:
                out[-1]["old"], out[-1]["none"] = said["old"], said["none"]
            json.dump(out, open(W + "/run.new", "w"), ensure_ascii=False, indent=1)
            os.replace(W + "/run.new", W + "/run.json")
        print(store, len(out), flush=True)


def took(h, session, text, **more):
    at = time.perf_counter()
    hook(E["BLIND_BIN"], h, "prompt", session, text, **more)
    return 1e3 * (time.perf_counter() - at)


def clock():
    """The prompt hook from its start to its end, as Claude Code waits for it; turned off and on in turns."""
    res, rnd = {}, random.Random(3)
    msgs = [(i, t[0]) for i, kind, t in cases() if kind in ("task", "open")]
    rnd.shuffle(msgs)
    long, short = ([m for m in msgs if (len(m[1]) >= 200) == x][:15] for x in (True, False))
    msgs = [m for two in zip(long, short) for m in two]
    for store in (*STORES, "ten"):
        wait_quiet()
        h = home("time", f"{W}/{store}.db")
        r = res[store] = {"notes": len(mems(f"{W}/{store}.db")), "load": [round(os.getloadavg()[0], 1)], "messages": len(msgs), "ms": {}}

        def turns(name, rounds, some=msgs, before=lambda: None, after=lambda: None):
            for n in range(-1, rounds):  # the first round warms
                for i, t in some:
                    for way in ("off", "on") if n % 2 else ("on", "off"):
                        s, more = f"{name}-{i.replace('/', '-')}-{n}-{way}", OFF if way == "off" else ON
                        before()
                        first = took(h, s, t, **more)
                        # A later message of the same session: the next one's text.
                        later = took(h, s, some[(some.index((i, t)) + 2) % len(some)][1], **more) if name == "server" else None
                        after()
                        if n >= 0:
                            size = "long" if len(t) >= 200 else "short"
                            for k, ms in (("first", first), ("later", later)):
                                if ms is not None:
                                    r["ms"].setdefault(f"{name}, {k} message, {size}", {}).setdefault(way, []).append(ms)
        s = Server(h).ready()
        turns("server", 3)
        os.kill(s.p.pid, signal.SIGSTOP)
        turns("server hangs", 1)
        os.kill(s.p.pid, signal.SIGCONT)
        s.close()
        turns("no server", 1)
        # The first message of a session, so long after the server was started.
        for late in LATE:
            on = []

            def start():
                on.append(Server(h))
                time.sleep(late)  # noqa: B023
            turns(f"server started {late} s before", 1, msgs[:12], start, lambda: on.pop().close())  # noqa: B023
        r["load"].append(round(os.getloadavg()[0], 1))
        json.dump(res, open(W + "/time.json", "w"))
        print(store, r["load"], flush=True)


# ---------------------------------------------------------------- the bars

def shown(x, way, start=True):
    return {i for t in x[way][0 if start else 1:] for i in ids(t)}


def count(rows, k, held=lambda d, p: True):
    """Of the parts only those that `held` takes; one that no note says was lost before."""
    r = Counter()
    for x in rows:
        kind = x["is"]
        r[kind] += 1
        for way in ("off", "on"):
            now = shown(x, way, False)
            r[f"{kind} {way} notes"] += len(now)
            r[f"{kind} {way} any"] += bool(now)
            if kind != "task":
                continue
            d = k[x["id"]]
            parts = [set(p) for n, p in enumerate(d["parts"]) if p and held(x["id"], n)]
            r[f"{way} belong"] += len(now & set(d["notes"]))
            r[f"{way} old"] += len(now & set(d["old"]))
            r[f"{way} chars"] += sum(len(l) for l in LINES.findall(x[way][1]))
            if parts:
                v = sum(bool(p & shown(x, way)) for p in parts)
                r[f"{way} view"] += v / len(parts)
                r[f"{way} all"] += v == len(parts)
                r["n"] += way == "on"
                r["parts"] += len(parts) * (way == "on")
    return r


def gather():
    """All sets as one. Notes have their numbers in each store apart; they only meet the marks of their own set."""
    global M, W, NAMES
    top, works, k, rows, ds, sizes, all_ = M, W, {}, [], {}, {s: [] for s in (*STORES, NEAR)}, []
    sets = range(1, SETS + 1)
    if not SMALL:
        gone = [i for i in sets if not os.path.exists(f"{works}/{i}/run.json")]
        assert not gone, f"sets {gone} are not run: no report before all are"
    for i in sets if not SMALL else [int(x) for x in sorted(os.listdir(works)) if x.isdigit()]:
        M, W = f"{top}/set{i}", f"{works}/{i}"
        NAMES = folders(M)
        assert SMALL or set(NAMES) == {n for n in FIELDS if FIELDS[n] == i}, f"set {i}: {NAMES}"
        some = load(W, "run.json")
        assert len(some) == (len(STORES) + 1) * len(list(cases())), f"set {i}: the run is not finished"
        rows += some
        k.update(marks())
        ds.update({f"{n}/{d['id']}": d for n in NAMES for c in load(M, n, "conversations.json") for d in c["decisions"]})
        for s in STORES:
            sizes[s].append(len(mems(f"{W}/{s}.db")))
        sizes[NEAR] += [len(mems(f"{W}/{NEAR}-{n}.db")) for n in NAMES]
        all_ += NAMES
    assert len(set(all_)) == len(all_), "a name twice"
    M, W, NAMES = top, f"{works}/1", all_
    return k, rows, ds, sizes


def report():
    k, rows, ds, sizes = gather()
    failed, spare = [], -(-3 * len(NAMES) // 6)
    two = {i for i, d in ds.items() if len({p["said"] for p in d["parts"]}) == 2}

    store = None

    def bar(n, name, ok, text):
        print(f"| {n}. {name} | {text} | {'no bar' if store == NEAR else 'held' if ok else '**missed**'} |")
        if not ok and store != NEAR:
            failed.append(f"{n} ({name})")
    pct = lambda c, w: 100 * c[w] / max(c["n"], 1)  # noqa: E731
    print(f"{len(NAMES)} projects; the build {hashlib.sha256(open(E['BLIND_BIN'], 'rb').read()).hexdigest()}\n")
    for store in (*STORES, NEAR):
        rs = [x for x in rows if x["store"] == store]
        r, rnd = count(rs, k), random.Random(1)
        tasks = [x for x in rs if x["is"] == "task"]
        # Projects drawn again, and in each its conversations.
        per = {n: {} for n in NAMES}
        for x in tasks:
            per[x["id"].split("/")[0]].setdefault(x["id"][:-1], []).append(x)
        per = {n: [count(v, k) for v in c.values()] for n, c in per.items()}
        drawn = []
        for _ in range(10000):
            c = Counter()
            for n in rnd.choices(NAMES, k=len(NAMES)):
                for y in rnd.choices(per[n], k=len(per[n])):
                    c.update(y)
            drawn.append(pct(c, "on view") - pct(c, "off view"))
        drawn.sort()
        gain = pct(r, "on view") - pct(r, "off view")
        print(f"\n## {store}{', no bar: each project alone' if store == NEAR else ''}, {min(sizes[store])} to {max(sizes[store])} notes; {r['parts']} of {sum(len(d['parts']) for d in ds.values())} parts are in a note\n\n| bar | | |\n|---|---|---|")
        bar(1, "needed parts in view at tasks, at least +10 points, lower end above +4", gain >= 10 and drawn[250] > 4, f"{pct(r, 'off view'):.1f}% to {pct(r, 'on view'):.1f}%, {gain:+.1f} ({drawn[250]:.1f} to {drawn[9749]:.1f})")
        bar(2, "tasks with all parts in view, more", r["on all"] > r["off all"], f"{r['off all']} to {r['on all']} of {r['n']}")
        for kind in ("open", "ordinary"):
            bar(3, f"notes at `{kind}` messages, no more", r[f"{kind} on notes"] <= r[f"{kind} off notes"], f"{r[f'{kind} off notes']} to {r[f'{kind} on notes']} at {r[kind]} messages")
        bar(4, f"`open` messages with any note, at most {spare} more", r["open on any"] <= r["open off any"] + spare, f"{r['open off any']} to {r['open on any']} of {r['open']}")
        most = max(sum(len(l) for l in LINES.findall(x["on"][1])) for x in tasks)
        times = r["on chars"] / max(r["off chars"], 1)
        bar(5, "notes at a task, at most 1,500 characters, on average 2.2 times", most <= 1500 and times <= 2.2, f"at most {most}; {r['off chars'] / len(tasks):.0f} to {r['on chars'] / len(tasks):.0f}, {times:.2f} times")
        other = [x["id"] for x in rs if x["same"] is False]
        if store != NEAR:
            bar(7, "off, and without a server, the released program's bytes", not other, f"{len(rs) - len(other)} of {len(rs)} the same{'; not ' + str(other[:5]) if other else ''}")
        full = {way: sum(all(set(p) & shown(x, way) for p in k[x["id"]]["parts"]) for x in tasks) for way in ("off", "on")}
        print(f"\nBar 2 goes by the parts that a note says. With a part that no note says counted as missed: {full['off']} to {full['on']} of {len(tasks)}.")
        said = [v for x in rs for v in x["server"] if v is not None]
        both = [(v, w) for x in rs for v, w in zip(x["server"], x["would"]) if v is not None]
        print(f"\nThe server chose at {sum(said)} of {len(said)} messages that brought notes, at {sum(bool(x['server'][0]) for x in tasks)} of {sum(x['server'][0] is not None for x in tasks)} tasks. At {sum(w and not v for v, w in both)} its answer came too late; at {sum(not w for v, w in both)} it leaves the choice to the hook. Load {min(x['load'] for x in rs)} to {max(x['load'] for x in rs)}.\n\nBeside the bars:\n\n| | parts in view | | all parts | |\n|---|---|---|---|---|")
        for name, some, held in (("long reports", [x for x in tasks if x["long"]], None), ("short ones", [x for x in tasks if not x["long"]], None), ("decisions over two conversations", [x for x in tasks if x["id"] in two], None),
                                 ("- their parts from the earlier one", [x for x in tasks if x["id"] in two], False), ("- from the later one", [x for x in tasks if x["id"] in two], True), ("decisions of one conversation", [x for x in tasks if x["id"] not in two], None)):
            c = count(some, k, *(() if held is None else (lambda i, n: (ds[i]["parts"][n]["said"] == i.split("/")[1][:-1]) == held,)))  # noqa: B023
            print(f"| {name}, {c['n']} | {pct(c, 'off view'):.1f}% | {pct(c, 'on view'):.1f}% | {c['off all']} | {c['on all']} |")
        print("\n| project | parts in view | | |\n|---|---|---|---|")
        for n in NAMES:
            c = sum(per[n], Counter())
            print(f"| {n} | {pct(c, 'off view'):.1f}% | {pct(c, 'on view'):.1f}% | {pct(c, 'on view') - pct(c, 'off view'):+.1f} |")
        print(f"\nOf the notes at tasks {r['off belong']} of {r['task off notes']}, now {r['on belong']} of {r['task on notes']} belong to the decision; {r['off old']} and {r['on old']} say what was replaced.")
        ss = [x for x in rs if x["is"] == "session"]
        for way in ("off", "on"):
            twice = sum(len(a) - len(set(a)) for x in ss for a in ([i for t in x[way][1:] for i in ids(t)],))
            print(f"Sessions of several messages, {way}: {sum(len(ids(t)) for x in ss for t in x[way][1:]) / max(len(ss), 1):.1f} notes and {sum(len(l) for x in ss for t in x[way][1:] for l in LINES.findall(t)) / max(len(ss), 1):.0f} characters a session, {twice} notes again.")
    store = None
    if not os.path.exists(W + "/time.json"):
        failed.append("6 (not measured)")
    else:
        med, p95 = statistics.median, lambda v: sorted(v)[int(0.95 * len(v))]
        print("\n## Time\n\n| bar | | |\n|---|---|---|")
        times = load(W, "time.json")
        # Six kinds of start; the running server's with a first and a later message; each long and short.
        if set(times) != {*STORES, "ten"} or any(len(r["ms"]) != 14 for r in times.values()):
            failed.append("6 (not all of it measured)")
        for store, r in times.items():
            ten = store == "ten"
            for name, v in r["ms"].items():
                a, b = med(v["on"]) - med(v["off"]), p95(v["on"]) - p95(v["off"])
                full = name.startswith("server, ")
                line = (30 if ten else 20) if full else 30
                bar(6, f"{r['notes']} notes, {name}: median +{line}" + (", 95% +60" if full else ""), a <= line and (not full or b <= 60), f"{med(v['off']):.0f} to {med(v['on']):.0f}, {a:+.0f}; at 95% {b:+.0f}; {len(v['on'])} times; load {r['load'][0]} to {r['load'][1]}")
    print("\n" + ("ALL BARS HELD" if not failed else "MISSED: " + ", ".join(dict.fromkeys(failed))))


if __name__ == "__main__":
    {"check": lambda: check(tuple(A[2:]) or ("project", "conversations", "messages")), "brief": brief, "read": read, "run": run, "time": clock, "report": report, "marks": lambda: (marks(), print("the marks have the right form"))}[WHAT]()
