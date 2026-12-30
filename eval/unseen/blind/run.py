#!/usr/bin/env python3
"""The blind run of ../PLAN.md, from the texts to the bars. The form of the texts: FORMAT.md.

    run.py check MATERIAL            form and numbers
    run.py brief MATERIAL NAME       all that the writer of messages.json may see
    run.py read MATERIAL WORK        `capture` reads the conversations (model calls, by the program in BLIND_MODEL); stores; WORK/to-mark.md
    run.py run MATERIAL WORK         every message through the hooks and the server; WORK/run.json
    run.py time MATERIAL WORK        bar 7; WORK/time.json. Take the build locks first
    run.py report MATERIAL WORK      the bars, held or missed

It needs a build that has the related notes. No release has them: take the tag v0.32.2, `git apply` build.patch and build it (`cargo build --release`). The one used has the sha256 eeb7f23d54bcb6bdab2ce0cb477afc341eace7509575f2095ceef0b2c5b422fa; another build of the same source can have another.

Settings: BLIND_BIN that build, BLIND_OLD the published 0.32.2, BLIND_MODELS hippo-mem's models, BLIND_MODEL what `capture` calls instead of `claude`, BLIND_OTHERS a folder with small.jsonl and large.jsonl,
the notes that stand beside the projects' (316, and 1,000 more), each with text, created_at, tags and the session it came from. `capture` gets this program's own environment beside its settings, for a BLIND_MODEL that needs some (../../sdebench/live/shim.py: SDE_REAL_HOME, SDE_REAL_CONFIG, SDE_LOG). `read` goes on where it stopped.
`check MATERIAL project conversations` before there are messages. `small` as an option of `check` and the others: fewer projects than six, for a trial."""
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import threading
import time
import uuid
from collections import Counter

sys.dont_write_bytecode = True
A = [a for a in sys.argv[1:] if a != "small"]
SMALL, WHAT, M = "small" in sys.argv, A[0], A[1]
W = os.path.realpath(A[2]) if len(A) > 2 and WHAT != "brief" else None
E = os.environ
NS, LATE, STORES = "proj", (0, 0.25, 1), ("small", "large")
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
key = lambda t: int(hashlib.sha256(("blind:" + t).encode()).hexdigest(), 16)  # noqa: E731
ids = lambda t: [int(x) for x in FULL.findall(t)]  # noqa: E731
NAMES = sorted(n for n in os.listdir(M) if os.path.isdir(f"{M}/{n}"))


# ---------------------------------------------------------------- the texts

def check(part=("project", "conversations", "messages")):
    bad = []

    def say(ok, where, what):
        if not ok:
            bad.append(f"{where}: {what}")

    def fields(x, want, where):
        say(isinstance(x, dict) and set(x) == set(want), where, f"fields {sorted(x) if isinstance(x, dict) else type(x).__name__}, not {sorted(want)}")
        return isinstance(x, dict) and set(x) == set(want)
    text = lambda t, a=1, b=10**6: isinstance(t, str) and a <= len(t.strip()) <= b  # noqa: E731
    say(SMALL or len(NAMES) == 6, M, f"{len(NAMES)} projects, not 6")
    for n in NAMES:
        say(re.fullmatch("[a-z]{4,12}", n), n, "no name of 4 to 12 letters")
        for f in part:
            say(os.path.exists(f"{M}/{n}/{f}.json"), n, f"no {f}.json")
        if bad:
            continue
        p = load(M, n, "project.json")
        if fields(p, ("name", "what"), n):
            say(p["name"] == n and 12 <= len(p["what"].split()) <= 40, n, "name, or length of `what`")
        cs = load(M, n, "conversations.json")
        say(len(cs) == 6 and [c.get("id") for c in cs] == [f"c{i}" for i in range(1, 7)], n, "not six conversations c1 to c6")
        for c in cs:
            at = f"{n}/{c.get('id')}"
            if not fields(c, ("id", "messages", "decisions"), at):
                continue
            many = len(c["decisions"])
            low, high = (12, 18) if many == 1 else (20, 32)
            say(SMALL or low <= len(c["messages"]) <= high, at, f"{len(c['messages'])} messages, not {low} to {high}")
            for m in c["messages"]:
                say(set(m) == {"role", "text"} and m["role"] in ("user", "assistant") and text(m["text"]), at, f"a message {str(m)[:60]}")
            say(c["messages"][0]["role"] == "user", at, "the first message is not the user's")
            say([d.get("id") for d in c["decisions"]] == [c["id"] + "abcd"[i] for i in range(min(many, 4))], at, "the decisions' ids")
            for d in c["decisions"]:
                if fields(d, ("id", "about", "parts"), at):
                    say(6 <= len(d["about"].split()) <= 16 and 3 <= len(d["parts"]) <= 5 and all(text(x) for x in d["parts"]), f"{n}/{d['id']}", "length of `about`, or number of parts")
        say(sorted(len(c.get("decisions", ())) for c in cs) == [1, 1, 1, 2, 3, 4], n, "not three conversations with one decision and one each with two, three and four")
        if "messages" not in part:
            continue
        ds, q = [d["id"] for c in cs for d in c["decisions"]], load(M, n, "messages.json")
        if not fields(q, ("tasks", "open", "ordinary", "sessions"), n):
            continue
        say(sorted(t.get("decision", "") for t in q["tasks"]) == sorted(ds), n, "tasks: not one for each decision")
        say(all(set(t) == {"decision", "text"} and text(t["text"], 10, 700) for t in q["tasks"]), n, "tasks: fields or length")
        say(len(q["open"]) == 6 and all(text(t, 10, 700) for t in q["open"]), n, "open: number or length")
        say(len(q["ordinary"]) == 8 and all(text(t, 10, 200) for t in q["ordinary"]), n, "ordinary: number or length")
        say(len(q["sessions"]) == 3 and all(set(s) == {"messages"} and 6 <= len(s["messages"]) <= 8 for s in q["sessions"]), n, "sessions: number or length")
        for s in q["sessions"]:
            say(all(set(m) == {"decision", "text"} and text(m["text"]) and m["decision"] in (None, *ds) for m in s["messages"]) and s["messages"][0]["decision"], n, "sessions: a message's fields or decision")
    print("\n".join(bad) if bad else f"the form is right: {len(NAMES)} projects")
    sys.exit(bool(bad))


def brief():
    n = A[2]
    print(load(M, n, "project.json")["what"] + "\n")
    for c in load(M, n, "conversations.json"):
        for d in c["decisions"]:
            print(f"{d['id']}: {d['about']}")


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
    def __init__(self, h, name="claude-code"):
        self.p = subprocess.Popen([E["BLIND_BIN"], "serve", "--namespace", NS], cwd=h + "/cwd", env=env(h, HIPPO_LOOK_DUMP="1"), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n, self.db = 0, h + "/hippo/memory.db"
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": name, "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

    def call(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while (d := json.loads(self.p.stdout.readline())).get("id") != self.n:
            pass
        return d["result"]["content"][0]["text"] if method == "tools/call" else d

    def asked(self, session, prompt):
        """The hook beside the prompt hook, as `setup` writes it."""
        d = self.call("tools/call", {"name": "look", "arguments": {"event": "UserPromptSubmit", "input": prompt, "session": session}})
        return json.loads(d).get("hookSpecificOutput", {}).get("additionalContext", "")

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
    talks = [(1781946000 + 86400 * (key(f"{n}/{t['id']}") % 180), f"{n}/{t['id']}", t) for n in NAMES for t in load(M, n, "conversations.json")]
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


def stores(h, done):
    """The projects' notes in one store with 316 others, with 1,000 more, and with those of the large one in several wordings up to 10,000."""
    own = h + "/hippo/memory.db"
    small, large = others("small"), others("large")
    fill(own, "small", small)
    fill(f"{W}/small.db", "large", large)
    words = ("north", "south", "east", "west", "upper", "lower", "inner", "outer", "first", "last")
    more = [{**r, "session": None, "text": f"{r['text']} (service {w}, {i})"} for w in words for i, r in enumerate(large)]
    fill(f"{W}/large.db", "ten", more[: 10000 - len(mems(f"{W}/large.db"))])
    # The numbers of the notes are the same in all three: the projects' own come first.
    by = {}
    for i, t, s in mems(f"{W}/small.db"):
        by.setdefault(s, []).append((i, t))
    for tag in ("large", "ten"):
        assert {(i, t) for i, t, s in mems(f"{W}/{tag}.db") if s in done.values()} == {(i, t) for s in done.values() for i, t in by.get(s, ())}, tag
    with open(W + "/to-mark.md", "w", encoding="utf-8") as f:
        for n in NAMES:
            for c in load(M, n, "conversations.json"):
                f.write(f"\n## {n}/{c['id']}\n")
                for d in c["decisions"]:
                    f.write(f"\n{n}/{d['id']}: {d['about']}\n" + "".join(f"{k}. {p}\n" for k, p in enumerate(d["parts"], 1)))
                f.write("\nNotes:\n" + "".join(f"#{i} {' '.join(t.split())}\n" for i, t in by.get(done[f"{n}/{c['id']}"], ())))
    print("written:", W + "/to-mark.md")


def marks():
    k, there = load(M, "marks.json"), {i for i, _, s in mems(f"{W}/small.db") if s}
    for n in NAMES:
        for c in load(M, n, "conversations.json"):
            for d in c["decisions"]:
                x = k[f"{n}/{d['id']}"]
                assert set(x) == {"parts", "notes"} and len(x["parts"]) == len(d["parts"]), (n, d["id"])
                assert set().union(*x["parts"]) <= set(x["notes"]) <= there, (n, d["id"], "a number that is no note, or a part's note that is not in `notes`")
    assert len(k) == 12 * len(NAMES), "decisions that are not there"
    return k


# ---------------------------------------------------------------- the run

def cases():
    """(id, what it is, conversation, decision, messages)"""
    for n in NAMES:
        q = load(M, n, "messages.json")
        for t in q["tasks"]:
            yield f"{n}/{t['decision']}", "task", [t["text"]]
        for kind in ("open", "ordinary"):
            for i, t in enumerate(q[kind]):
                yield f"{n}/{kind}{i}", kind, [t]
        for i, s in enumerate(q["sessions"]):
            yield f"{n}/session{i}", "session", [m["text"] for m in s["messages"]]


def run():
    """Each case on stores of its own, as a message can change them. The server is asked once the prompt hook is done, so nothing depends on how busy the computer is; `time` has both at once."""
    marks()
    out = []
    for store in STORES:
        for i, kind, texts in cases():
            said = {}
            for way, exe, more in (("old", E["BLIND_OLD"], {}), ("off", E["BLIND_BIN"], {"HIPPO_RELATED": "0"}), ("on", E["BLIND_BIN"], {})):
                h = home(way, f"{W}/{store}.db")
                s = Server(h).ready() if way == "on" else None
                said[way] = [hook(exe, h, "session-start", "s", **more)]
                told = []
                for t in texts:
                    said[way].append(hook(exe, h, "prompt", "s", t, **more))
                    told.append(s.asked("s", t) if s else "")
                if s:
                    s.close()
            out.append({"store": store, "id": i, "is": kind, "said": said["on"], "told": told, "same": said["old"] == said["off"] == said["on"]})
            if not out[-1]["same"]:
                out[-1]["old"], out[-1]["off"] = said["old"], said["off"]
        print(store, len(out), flush=True)
        json.dump(out, open(W + "/run.json", "w"), ensure_ascii=False, indent=1)


def wait_quiet():
    for _ in range(0 if SMALL else 180):
        if os.getloadavg()[0] < 4:
            return
        time.sleep(10)
    print("not quiet in half an hour: measured all the same", flush=True)


def both(h, session, text, server=None, **more):
    """From the start until all hooks of the prompt are done, as Claude Code waits for them. (ms, what the server said)"""
    said, at = [""], time.perf_counter()
    t = threading.Thread(target=lambda: said.__setitem__(0, server.asked(session, text))) if server else None
    if t:
        t.start()
    hook(E["BLIND_BIN"], h, "prompt", session, text, **more)
    if t:
        t.join()
    return 1e3 * (time.perf_counter() - at), said[0]


def clock():
    off, res = {"HIPPO_RELATED": "0"}, {}
    msgs = [(i, t[0]) for i, kind, t in cases() if kind != "session"]
    random.Random(3).shuffle(msgs)
    for store in (*STORES, "ten"):
        wait_quiet()
        h = home("time", f"{W}/{store}.db")
        some, none = [], []
        for i, t in msgs:
            s = "x" + i.replace("/", "-")
            hook(E["BLIND_BIN"], h, "prompt", s, t)
            (some if load(h, f"hippo/sessions/{s}.rest")["pool"] else none).append((i, t))
        some, none = some[:25], none[:25]
        r = res[store] = {"notes": len(mems(f"{W}/{store}.db")), "load": [round(os.getloadavg()[0], 1)], "messages": [len(some), len(none)], "told": 0, "ms": {}, "first": {}}
        s = Server(h).ready()
        for n in range(-1, 3):
            for kind, i, t in [(k, *x) for y in zip(some, none) for k, x in zip(("something", "nothing"), y)] + [("something", *x) for x in some[len(none):]] + [("nothing", *x) for x in none[len(some):]]:
                for way in ("off", "on") if n % 2 else ("on", "off"):
                    ms, said = both(h, f"{i.replace('/', '-')}-{n}-{way}", t, s if way == "on" else None, **(off if way == "off" else {}))
                    if n >= 0:  # the first round warms
                        r["ms"].setdefault(f"{kind} {way}", []).append(ms)
                        r["told"] += bool(said)
        at = time.perf_counter()
        r["alone"] = [s.asked("nobody", some[0][1] if some else "x"), 1e3 * (time.perf_counter() - at)]
        s.close()
        # The first prompt of a session, so long after the server was started.
        for late in LATE:
            a, b = [], []
            for n, (i, t) in enumerate(some[:16]):
                x = Server(h)
                time.sleep(late)
                a.append(both(h, f"first-{late}-{n}-on", t, x)[0])
                b.append(both(h, f"first-{late}-{n}-off", t, **off)[0])
                x.close()
            r["first"][str(late)] = [a, b]
        r["load"].append(round(os.getloadavg()[0], 1))
        json.dump(res, open(W + "/time.json", "w"))
        print(store, r["load"], flush=True)


# ---------------------------------------------------------------- the bars

def count(rows, k):
    r = Counter()
    for x in rows:
        t = set(ids(x["told"][0]))
        r[x["is"]] += 1
        r[x["is"] + " told"] += bool(t)
        if x["is"] != "task":
            continue
        shown, d = {i for s in x["said"] for i in ids(s)}, k[x["id"]]
        parts = [set(p) for p in d["parts"] if p]  # one that no note says was lost before
        r["parts"] += len(d["parts"])
        r["held"] += len(parts)
        r["told notes"] += len(t)
        r["belong"] += len(t & set(d["notes"]))
        if x["many"]:
            r["told many"] += len(t)
            r["belong many"] += len(t & set(d["notes"]))
        if parts:
            had, has = (sum(bool(p & s) for p in parts) for s in (shown, shown | t))
            r["n"] += 1
            r["had"] += had / len(parts)
            r["has"] += has / len(parts)
            r["all had"] += had == len(parts)
            r["all has"] += has == len(parts)
    return r


def report():
    k, rows, failed = marks(), load(W, "run.json"), []
    many = {f"{n}/{c['id']}" for n in NAMES for c in load(M, n, "conversations.json") if len(c["decisions"]) > 1}

    def bar(n, name, ok, text):
        print(f"| {n}. {name} | {text} | {'held' if ok else '**missed**'} |")
        if not ok:
            failed.append(f"{n} ({name})")
    print(f"{E.get('BLIND_BIN', '')} {hashlib.sha256(open(E['BLIND_BIN'], 'rb').read()).hexdigest()}\n")
    for store in STORES:
        rs = [x | {"many": x["id"][:-1] in many} for x in rows if x["store"] == store]
        r, rnd = count(rs, k), random.Random(1)
        points = lambda c: 100 * (c["has"] - c["had"]) / max(c["n"], 1)  # noqa: E731
        share = lambda c: 100 * c["belong many"] / max(c["told many"], 1)  # noqa: E731
        # Projects drawn again, and in each its conversations.
        per = {n: {} for n in NAMES}
        for x in rs:
            if x["is"] == "task":
                per[x["id"].split("/")[0]].setdefault(x["id"][:-1], []).append(x)
        per = {n: [count(v, k) for v in c.values()] for n, c in per.items()}
        drawn = []
        for _ in range(10000):
            c = Counter()
            for n in rnd.choices(NAMES, k=len(NAMES)):
                for y in rnd.choices(per[n], k=len(per[n])):
                    c.update(y)
            drawn.append((points(c), share(c)))
        span = lambda j: (lambda v: f"{v[250]:.1f} to {v[9749]:.1f}")(sorted(d[j] for d in drawn))  # noqa: E731
        low = sorted(d[0] for d in drawn)[250]
        print(f"\n## {store}, {len(mems(f'{W}/{store}.db'))} notes; {r['held']} of {r['parts']} parts are in a note\n\n| bar | | |\n|---|---|---|")
        bar(1, "parts in view, at least +10 points, lower end above +4", points(r) >= 10 and low > 4, f"{100 * r['had'] / max(r['n'], 1):.1f}% to {100 * r['has'] / max(r['n'], 1):.1f}%, {points(r):+.1f} ({span(0)})")
        bar(2, "tasks with all parts, more", r["all has"] > r["all had"], f"{r['all had']} to {r['all has']} of {r['n']}")
        bar(3, "told notes of the decision asked for, several decisions, at least 40%", share(r) >= 40, f"{r['belong many']} of {r['told many']}, {share(r):.0f}% ({span(1)}); all tasks {r['belong']} of {r['told notes']}")
        bar(4, "told where nothing was decided, at most 30%", r["open told"] <= 0.3 * r["open"], f"{r['open told']} of {r['open']}")
        wrong, longest, around = [], 0, 0
        for x in rs:
            had = set()
            for t in x["told"]:
                notes = "".join(l + "\n" for l in t.splitlines() if re.match(r"#\d+ ", l))
                longest, around = max(longest, len(notes)), max(around, len(t) - len(notes))
                if len(notes) > 1000 or len(t) - len(notes) > 250 or set(ids(t)) & had or bool(t) != bool(ids(t)):
                    wrong.append(x["id"])
                had |= set(ids(t))
        bar(5, "text: 1,000 characters of notes, 250 around them, none twice", not wrong, f"at most {longest} and {around}{'; wrong at ' + str(wrong[:5]) if wrong else ''}")
        other = [x["id"] for x in rs if not x["same"]]
        bar(6, "session start and prompt hook, the same bytes", not other, f"{len(rs) - len(other)} of {len(rs)} the same{'; not ' + str(other[:5]) if other else ''}")
        ss = [x for x in rs if x["is"] == "session"]
        n = [sum(bool(t) for t in x["told"]) for x in ss]
        print(f"\nRecorded without a bar. Sessions of several messages: told in {sum(map(bool, n))} of {len(ss)}, at {sum(n)} of {sum(len(x['told']) for x in ss)} messages, times a session {dict(sorted(Counter(n).items()))}, at the first message {sum(bool(x['told'][0]) for x in ss)}; "
              f"{sum(len(t) for x in ss for t in x['told']) / max(len(ss), 1):.0f} characters a session, at most {max((sum(map(len, x['told'])) for x in ss), default=0)}. Told at {r['task told']} of {r['task']} tasks and {r['ordinary told']} of {r['ordinary']} ordinary messages.")
    if not os.path.exists(W + "/time.json"):
        failed.append("7 (not measured)")
    else:
        med, p95 = statistics.median, lambda v: sorted(v)[int(0.95 * len(v))]
        print("\n## Time\n\n| bar | | |\n|---|---|---|")
        for store, r in load(W, "time.json").items():
            ten, v = store == "ten", r["ms"]
            head = f"{r['notes']} notes, load {r['load'][0]} to {r['load'][1]}"
            enough = SMALL or min(r["messages"]) >= 25
            if "something on" in v and "nothing on" in v:
                a, b = (med(v["something on"]) - med(v["something off"])), (p95(v["something on"]) - p95(v["something off"]))
                bar(7, head + ", something to look at: " + ("+60 ms" if ten else "+40 ms, +80 at 95%"), enough and (a <= 60 if ten else a <= 40 and b <= 80), f"{med(v['something off']):.0f} to {med(v['something on']):.0f}, {a:+.0f}; at 95% {b:+.0f}; {r['messages'][0]} messages")
                c = med(v["nothing on"]) - med(v["nothing off"])
                bar(7, head + ", nothing: at most 3 ms apart", enough and abs(c) <= 3, f"{med(v['nothing off']):.0f} to {med(v['nothing on']):.0f}, {c:+.1f}; {r['messages'][1]} messages")
            else:
                bar(7, head, False, f"too few messages of a kind: {r['messages']}")
            bar(7, head + ", nothing left by the prompt hook: silent, after 400 ms at the latest", not r["alone"][0] and r["alone"][1] <= 420, f"{r['alone'][1]:.0f} ms")
            for late, (a, b) in r["first"].items():
                d = med(a) - med(b) if a else 999
                bar(7, f"{head}, first prompt {late} s after the server: +{130 if ten else 70} ms", d <= (130 if ten else 70), f"{d:+.0f}; {len(a)} messages")
    print("\n" + ("ALL BARS HELD" if not failed else "MISSED: " + ", ".join(dict.fromkeys(failed))))


if __name__ == "__main__":
    {"check": lambda: check(tuple(A[2:]) or ("project", "conversations", "messages")), "brief": brief, "read": read, "run": run, "time": clock, "report": report}[WHAT]()
