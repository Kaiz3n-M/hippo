#!/usr/bin/env python3
"""The measurement of RULE.md here: does an agent mend more bugs when all notes stand before it at the start?

    run.py stores | dry | dry calls | prove | look | smoke | main | report NAME

A session, its fence, its container and its grade are ../live/run.py, the stores ../parts/run.py. Here are the three arms, the proof that each gets what it should, the order
and the figures. Settings as in ../live/run.py, with SDE_BIN (one build for both arms with hippo-mem) and SDE_STORES (<bug>.plain.db). `dry` needs no model, no login, no Docker and no boltons.
`dry calls` is one bug in the three arms: the stand-in server also asks for a silent command, an edit and a command that fails, and looks whether the second look's note stands in the next request."""
import http.server
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
if sys.argv[1:2] == ["dry"]:
    # Nothing of the login: `dry` has a folder and a key of its own.
    os.environ["CLAUDE_CONFIG_DIR"] = os.path.realpath(os.environ["SDE_WORK"]) + "/nobody"
    os.makedirs(os.environ["CLAUDE_CONFIG_DIR"], exist_ok=True)
os.environ.setdefault("SDE_BIN2", os.environ["SDE_BIN"])
sys.path.insert(0, HERE + "/../parts")
_spec = __import__("importlib.util").util.spec_from_file_location("parts", HERE + "/../parts/run.py")
P = __import__("importlib.util").util.module_from_spec(_spec)
_spec.loader.exec_module(P)
L = P.L

# In its own scratch folder Claude Code loads no CLAUDE.md (eval/whole/README.md): that was the fault of the first run.
assert not re.search(r"/claude-\d+/.*/scratchpad(/|$)", L.WORK), "SDE_WORK must not be in Claude Code's scratch folder: it loads no CLAUDE.md there"

# A session's folder has the arm's name, so the names say nothing.
ARMS, NAME = ("a", "b", "c"), {"a": "hippo-mem", "b": "hippo-mem, all notes", "c": "file"}
# The run was made with 0.32.1, which took 8,000 without this variable. Since 0.33.0 24,000 can be set, and the variable does nothing.
BUDGET, MOST = 24000, {"HIPPO_TEST_ALL_NOTES_MOST": "24000"}
L.ARMS, L.BINS, L.FILE = ARMS, {"a": "hippo-mem", "b": "hippo-mem"}, ("c",)
L.SETUP, L.MORE = {a: f"{L.WORK}/setup-{a}.json" for a in "ab"}, {"b": MOST}
P.ARMS, P.NAME = ("a", "b"), NAME
JOBS, P.WEEK, STOP = 2, 5, P.STOP
CHARS = 2.7  # characters a token, from whole readings of such a file
NONE = 8050  # tokens of the first request with none of it, in the median of the first run


def setup():
    L.setup()
    n = []
    for a, more in (("a", []), ("b", ["--all-notes", str(BUDGET)])):
        s, cc = f"{L.WORK}/setup-{a}", f"{L.WORK}/bin/cc-{a}"
        shutil.rmtree(cc, ignore_errors=True)
        os.makedirs(cc)
        L.install(L.WORK + "/bin/hippo-mem", s, *more, **MOST)
        # hippo-mem reads in the user's settings how many hooks a start has, and gives all notes only if they are enough. A session here has its settings by `--settings`,
        # and the login's folder is closed to it. So its hooks are told where a copy of these settings is.
        shutil.copy2(s + "/.claude/settings.json", cc + "/settings.json")
        c = json.load(open(cc + "/settings.json"))
        for h in (h for groups in c["hooks"].values() for g in groups for h in g["hooks"] if h["type"] == "command"):
            h["command"] = f"CLAUDE_CONFIG_DIR='{cc}' {h['command']}"
        json.dump(c, open(f"{L.WORK}/setup-{a}.json", "w"), indent=1)
        n.append(len(c["hooks"]["SessionStart"]))
    print("hooks at the session start:", n)
    assert n == [1, 9], n


def lacks(arm, t, start, first=None, before=None):
    """What an arm did not get at its start, or None. `start`: what its hooks said; `first`: tokens of its first request; `before`: all text of that request."""
    ms = L.memories(f"{L.WORK}/stores/{t}")
    if arm == "b":
        got = {int(x) for x in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)", before if before is not None else start)}
        gone = {m["id"] for m in ms} - got
        if gone:
            return f"{len(gone)} of {len(ms)} notes are not in it"
    if arm == "a" and "notes that hold for this project" in start:
        return "all notes, where only the brief should be"
    if arm == "c" and before is not None:
        gone = [m for m in ms if " ".join(m["text"].split()) not in before]
        if gone:
            return f"{len(gone)} of {len(ms)} notes are not in it"
    # Nine tenths of what the notes weigh; a file that is not loaded, or a hook's output that is cut, is far below.
    size = {"a": 0, "b": len(start), "c": len(L.notes(t))}[arm] / CHARS
    if first is not None and first < NONE + 0.9 * size:
        return f"the first request had {first} tokens, expected at least {NONE + 0.9 * size:.0f}"
    if first is not None and arm == "a" and first > NONE + 9000:
        return f"the first request had {first} tokens, more than hippo-mem's own"


def note(name, row):
    row["load"] = [round(x, 1) for x in os.getloadavg()]  # other work on the computer, for the seconds
    if row["arm"] in ARMS and not row["broken"] and name != "look":
        row["broken"] = row["lacks"] = lacks(row["arm"], row["task"], row["start"], row["first"])
        if row["broken"]:
            row["solved"] = False
        row["own"] = len(P.own(row["task"]))
        # Only for the two arms with hippo-mem; the file holds them all.
        row["own_shown"], row["added"] = P.shown(row, P.own(row["task"])) if row["arm"] in L.BINS else (row["own"], len(L.notes(row["task"])))
        row["recall"] = sum("recall" in x for x in row["tools"])
    P.L_note(name, row)


L.note = note
ROOM = 8  # GB: with less free on the disk no session starts


def session(job):
    """One session, unless a stop holds."""
    free = shutil.disk_usage(L.WORK).free / 1e9
    if free < ROOM and not STOP.is_set():
        STOP.set()
        print(f"STOP: {free:.1f} GB free", flush=True)
    if not STOP.is_set():
        L.session(job)


# ---------------------------------------------------------------- without a model

def words(m):
    """All text of one message, what tools answered included."""
    c = m["content"]
    c = [{"text": c}] if isinstance(c, str) else c
    return "\n".join(b["text"] if isinstance(b.get("text"), str) else words({"content": b["content"]}) if b.get("content") else "" for b in c)


def serve(e, cwd):
    """`hippo-mem serve`, and what asks it."""
    p = subprocess.Popen([L.WORK + "/bin/hippo-mem", "serve"], env=e, cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)

    def call(method, params, n=[0]):  # noqa: B006
        n[0] += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while (x := json.loads(p.stdout.readline())).get("id") != n[0]:
            pass
        return x["result"]

    call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "run", "version": "1"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    p.stdin.flush()
    return p, call


def warm():
    """The stores have no encoder's vectors: they were made on the way of a command. A user's store has them, from the first server on. Without this each session makes them anew, some 330 notes by three
    encoders, and until they are there the second look is silent or goes by the first alone. A server on each store makes them now."""
    d = L.WORK + "/warm"
    os.makedirs(d, exist_ok=True)
    for t in L.PLAIN + L.AMENDED[:2]:
        h, at = f"{L.WORK}/stores/{t}/home", time.time()
        p, call = serve({"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": h, "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1"}, d)
        left = 1
        while left:
            call("tools/call", {"name": "look", "arguments": {"event": "x", "tool": "Bash", "input": '{"command": "sh tests/fails.sh"}', "error": "it fails", "session": "", "agent": ""}})
            c = sqlite3.connect(h + "/memory.db")
            has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
            left = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0] if has else 1
            c.close()
            assert time.time() < at + 600, f"{t}: {left} notes still without vectors"
            time.sleep(0.5)
        p.stdin.close()
        p.wait()
        c = sqlite3.connect(h + "/memory.db")
        c.execute("PRAGMA journal_mode=DELETE")
        c.close()
        print(t, f"vectors of all notes, {time.time() - at:.0f} s", flush=True)
    shutil.rmtree(d)


class Calls:
    """The answers of the stand-in server that ask for a tool, and what must then stand in the next request."""
    STEPS = ("a silent command", "an edit", "a command that fails")
    TOLD = re.compile(r"<hippo-memory>\nFrom an earlier session.*?\n#(\d+) ", re.S)

    def __init__(self):
        self.edit, self.error, self.folder, self.ids = "", "", "", ()

    def choose(self, t):
        """Two notes that arm a has not been given at its start and that the second look has for an edit and for an error. Asked of a server of its own, with a copy of the store."""
        d = f"{L.WORK}/choose"
        shutil.rmtree(d, ignore_errors=True)
        shutil.copytree(f"{L.WORK}/stores/{t}/home", d + "/home", symlinks=True)
        os.makedirs(d + "/boltons")
        subprocess.run(["git", "init", "-q", d + "/boltons"], check=True, env=L.GIT)
        subprocess.run(["git", "-C", d + "/boltons", "remote", "add", "origin", L.REMOTE], check=True, env=L.GIT)
        e = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1"}
        exe = L.WORK + "/bin/hippo-mem"
        ask = {"session_id": "choose", "cwd": d + "/boltons", "source": "startup", "prompt": L.PROMPT.format(bug=L.TASKS[t]["bug_report"])}
        said = "".join(subprocess.run([exe, "hook", k], input=json.dumps(ask), env=e, cwd=ask["cwd"], capture_output=True, text=True, check=True).stdout for k in ("session-start", "prompt"))
        p, call = serve(e, ask["cwd"])
        ids, session = [], 0
        for error in (False, True):
            for _ in range(20):  # the encoders come some seconds after the server
                time.sleep(4)
                for m in L.memories(d):
                    # Its words, not its text: that must be found only where hippo-mem says it.
                    w = " ".join(m["text"].split()).split(" ")
                    text = " ".join(w[len(w) // 2:] + w[:len(w) // 2])
                    if f"#{m['id']} " in said or m["id"] in ids or len(w) < 8:
                        continue
                    session += 1
                    tool, given = ("Bash", {"command": "sh tests/fails.sh"}) if error else ("Write", {"file_path": d + "/boltons/boltons/dry.py", "content": f"# {text}\n"})
                    r = call("tools/call", {"name": "look", "arguments": {"event": "x", "tool": tool, "input": json.dumps(given), "error": text if error else "", "session": f"c{session}", "agent": ""}})
                    if self.TOLD.findall(json.loads(r["content"][0]["text"]).get("hookSpecificOutput", {}).get("additionalContext", "")) == [str(m["id"])]:
                        ids.append(m["id"])
                        self.edit, self.error = (self.edit, text + "\n") if error else (f"# {text}\n", "")
                        break
                if len(ids) == 1 + error:
                    break
        p.stdin.close()
        p.wait()
        shutil.rmtree(d)
        assert len(ids) == 2, "the second look has nothing to say for any note"
        self.ids = ids
        print("notes that the second look should bring:", ids, flush=True)

    def seen(self, arm, d):
        """What of hippo-mem was on in the session, by Claude Code's own log, and how it logs a hook."""
        ls = [json.loads(l) for l in open(d + ".log", encoding="utf-8") if l.startswith("{")]
        ran, forms = {}, {}
        for x in ls:
            if x.get("subtype") == "hook_response":
                ran[x.get("hook_event")] = ran.get(x.get("hook_event"), 0) + 1
                forms[x.get("hook_event")] = {k: v if k in ("exit_code", "outcome", "hook_name") else type(v).__name__ for k, v in x.items() if k not in ("type", "subtype", "uuid", "session_id")}
        init = next((x for x in ls if x.get("subtype") == "init"), {})
        print(f"{NAME[arm]}: Claude Code {init.get('claude_code_version')}; servers {[(m['name'], m['status']) for m in init.get('mcp_servers', [])]}; tools of hippo-mem {[x for x in init.get('tools') or [] if 'hippo' in x]}; hooks that ran {ran}", flush=True)
        due = {"SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "Stop"} if arm in L.BINS else set()
        self.gone = sorted(due - set(ran)) or sorted(set(ran) - due)
        for k, v in forms.items():
            print("   ", k, json.dumps(v))

    def answer(self, got):
        n = sum(b.get("type") == "tool_result" for m in got[-1]["messages"] if isinstance(m["content"], list) for b in m["content"])
        steps = (("Bash", {"command": "true", "description": "Do nothing"}), ("Write", {"file_path": self.folder + "/boltons/dry.py", "content": self.edit}), ("Bash", {"command": "sh tests/fails.sh", "description": "Run a test"}))
        if n == 0:
            time.sleep(10)  # as a model thinks: hippo-mem's encoders are loaded in this time, and without them the second look is silent
        return steps[n] if n < len(steps) else None

    def wrong(self, arm, row, got):
        """What is not as it should be after the calls, or None."""
        if row["broken"]:
            return "broken: " + row["broken"]
        if self.gone:
            return f"hooks that did not run, or ran where none should: {self.gone}"
        qs = [q for q in got if q.get("tools")]
        if len(qs) != 4:
            return f"{len(qs)} requests, not 4"
        if row["tools"] != ["Bash", "Write", "Bash"]:
            return f"the tools were {row['tools']}"
        was, seen, new = words({"content": [{"text": words(m)} for m in qs[0]["messages"]]}), [], []
        for a, b in zip(qs, qs[1:]):
            new.append("\n".join(words(m) for m in b["messages"][len(a["messages"]):]))
            seen.append([int(x) for x in self.TOLD.findall(new[-1])])
        if len(set(x for y in seen for x in y)) != sum(map(len, seen)):
            return f"a note was told twice: {seen}"
        again = [x for y in seen for x in y if re.search(rf"(?m)^#{x} (?!.*\[a note of \d+ characters, not shown)", was)]
        if again:
            return f"told again, though given at the start: {again}"
        due = [[], [self.ids[0]], [self.ids[1]]] if arm == "a" else [[], [], []]
        if arm == "b" and any(f"#{i} " not in was for i in self.ids):
            return "a note was not given at the start"
        if seen != due:
            return "; ".join(f"after {s}: told {x}, not {y}" for s, x, y in zip(self.STEPS, seen, due) if x != y)
        # Not in a path of this run, whose folder may have the name in it: Claude Code says where it wrote a file.
        if "hippo" in (new[0] if arm != "c" else "".join(new)).replace(L.WORK, ""):
            return "text of hippo-mem where none should be"
        if sorted(int(x) for x in self.TOLD.findall(row["look"].replace("\\n", "\n"))) != sorted(x for y in seen for x in y):
            return f"the row does not have what was told: {row['look'][:200]!r}"


def dry():
    """Claude Code with the very settings of each arm, against a server on this computer that writes down each request. All 27 bugs."""
    got = []

    class H(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *a):
            pass

        def do_HEAD(self):
            self.send_response(200)
            self.send_header("Content-Length", "0")
            self.end_headers()
        do_GET = do_HEAD

        def do_POST(self):
            q = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
            if "count_tokens" not in self.path:
                got.append(q)
            use, call = {"input_tokens": 1, "output_tokens": 1}, None
            if calls and q.get("tools"):
                call = calls.answer(got)
            m = {"id": "msg_" + uuid.uuid4().hex, "type": "message", "role": "assistant", "model": q.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": use}
            block, part = {"type": "text", "text": ""}, {"type": "text_delta", "text": "ok"}
            if call:
                block = {"type": "tool_use", "id": "toolu_" + uuid.uuid4().hex, "name": call[0], "input": {}}
                part = {"type": "input_json_delta", "partial_json": json.dumps(call[1])}
            ev = [("message_start", {"message": m}), ("content_block_start", {"index": 0, "content_block": block}), ("content_block_delta", {"index": 0, "delta": part}),
                  ("content_block_stop", {"index": 0}), ("message_delta", {"delta": {"stop_reason": "tool_use" if call else "end_turn", "stop_sequence": None}, "usage": use}), ("message_stop", {})]
            b = "".join(f"event: {k}\ndata: {json.dumps({'type': k, **v})}\n\n" for k, v in ev).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)

    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
    s.daemon_threads = True
    threading.Thread(target=s.serve_forever, daemon=True).start()
    port, shut, env, bad = s.server_address[1], L.shut, L.env, 0
    calls = Calls() if sys.argv[2:] == ["calls"] else None
    starts = 0
    # As in a session, but for the model, the login, the container and the grade.
    L.shut = lambda d, r, ports=(): shut(d, r, (*ports, port))
    L.env = lambda d, local=False, **more: env(d, local, HOME=d, ANTHROPIC_API_KEY="none", ANTHROPIC_BASE_URL=f"http://127.0.0.1:{port}", **more)
    L.box = lambda *a, **k: subprocess.CompletedProcess(a, 0, "none", "")
    L.grade = lambda *a: {"solved": None}

    def tree(t, dest):
        """A small folder in place of boltons: what an arm is given at the start does not depend on the code."""
        os.makedirs(dest + "/tests")
        open(dest + "/tests/test_regression.py", "w", encoding="utf-8").write(t["regression_test"])
        if calls:
            open(dest + "/tests/fails.sh", "w").write(f"cat tests/fails.txt >&2\nexit 1\n")
            open(dest + "/tests/fails.txt", "w", encoding="utf-8").write(calls.error)
    L.tree = tree
    print("| bug | notes | " + " | ".join(f"{NAME[a]}: characters" for a in ARMS) + " |\n|---|---:|---:|---:|---:|")
    for t in L.PLAIN[:1] if calls else L.PLAIN:
        size = []
        if calls:
            calls.choose(t)
            # Commands of this file's own, in the session's fence: no container.
            L.SHELL = '#!/bin/bash\nexec /bin/bash "$@"\n'.replace("{", "{{").replace("}", "}}")
        for a in ARMS:
            got.clear()
            if calls:
                calls.folder = f"{L.WORK}/u/dry-{t}-{a}-1-1/boltons"
            row, d = L.unit("dry", t, a, 1)
            if calls:
                # Kept before anything is judged: a fault of the check can be mended without another start.
                json.dump({"row": row, "requests": got, "edit": calls.edit, "error": calls.error, "ids": calls.ids}, open(f"{L.OUT}/calls-{a}.json", "w"))
                shutil.copy2(d + ".log", f"{L.OUT}/calls-{a}.log")
                calls.seen(a, d)
            shutil.rmtree(d, ignore_errors=True)
            c = [m["content"] for m in got[0]["messages"]] if got else []
            text = "\n".join(x if isinstance(x, str) else "\n".join(b.get("text") or "" for b in x if isinstance(b.get("text"), str)) for x in c)
            why = "no request" if not got else lacks(a, t, row["start"], before=text) or (calls and calls.wrong(a, row, got))
            bad += bool(why)
            starts += 1
            size.append(f"{len(text)}{' **' + why + '**' if why else ''}")
        print(f"| {t[8:-4]} | {len(L.memories(f'{L.WORK}/stores/{t}'))} | " + " | ".join(size) + " |", flush=True)
        if bad:
            break  # the rest would say the same
    print(starts, "starts of claude")
    print("EACH ARM GETS WHAT IT SHOULD" if not bad else f"{bad} BAD")
    sys.exit(bool(bad))


# ---------------------------------------------------------------- with one

def go(run, tasks, reps):
    """The three arms of a bug and a run stand together, in an order drawn by the seed; two sessions at once."""
    rnd, jobs = random.Random("hippo-sde-3:" + run), []
    for rep in range(1, reps + 1):
        for t in tasks:
            jobs += [(run, t, a, rep) for a in rnd.sample(ARMS, 3)]
    have = [(r["task"], r["arm"], r["rep"]) for r in L.got(run) if not r["broken"] or r["attempt"] == 2]
    jobs = [j for j in jobs if j[1:] not in have]
    print(run, len(jobs), "sessions to go", time.strftime("%H:%M"), flush=True)
    with ThreadPoolExecutor(JOBS) as ex:
        for f in [ex.submit(session, j) for j in jobs]:
            f.result()
    report(run)


def smoke():
    go("smoke", L.AMENDED[1:2], 1)
    rs = [r for r in L.got("smoke")]
    ok = {r["arm"] for r in rs if not r["broken"]} == set(ARMS)
    open(L.OUT + "/smoke.ok", "w").write("yes") if ok else None
    print("THE SMOKE HOLDS: each arm got what it should" if ok else "THE SMOKE FAILED: main does not start")


def main():
    assert os.path.exists(L.OUT + "/smoke.ok"), "first the smoke"
    go("main", L.PLAIN, 3)


def report(run):
    al = L.got(run)
    last = {(r["task"], r["arm"], r["rep"]): r for r in al}
    ts = [t for t in L.PLAIN + L.AMENDED if any(k[0] == t for k in last)]
    of = {a: [[r for k, r in last.items() if k[:2] == (t, a)] for t in ts] for a in ARMS}
    share = {a: [sum(bool(r.get("solved")) for r in x) / max(1, len(x)) for x in of[a]] for a in ARMS}
    print(f"\n## {run}: {len(ts)} bugs, {len(last)} sessions\n\n| | solved | share (95%, over bugs) | first request, tokens (least to most) | own notes before the agent | `recall` in | turns | cost | cost a bug solved | seconds |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for a in ARMS:
        f = [r for x in of[a] for r in x]
        m = lambda k: sum(r.get(k) or 0 for r in f) / max(1, len(f))  # noqa: E731
        n, usd, first = sum(bool(r.get("solved")) for r in f), sum(r["usd"] or 0 for r in f), sorted(r["first"] for r in f) or [0]
        print(f"| {NAME[a]} | {n} of {len(f)} | {L.spread(share[a])} | {first[len(first) // 2]} ({first[0]} to {first[-1]}) | {m('own_shown'):.2f} of {m('own'):.2f} | {sum(bool(r.get('recall')) for r in f)} | {m('turns'):.2f} | ${m('usd'):.4f} | {f'${usd / n:.4f}' if n else '-'} | {m('wall'):.0f} |")
    print()
    for x, y in (("b", "a"), ("b", "c"), ("a", "c")):
        print(f"- {NAME[x]} minus {NAME[y]}: {L.spread([p - q for p, q in zip(share[x], share[y])])} points")
    print("\n| bug | " + " | ".join(NAME[a] for a in ARMS) + " |\n|---|---:|---:|---:|")
    for i, t in enumerate(ts):
        print(f"| {t[8:-4]} | " + " | ".join(str(sum(bool(r.get("solved")) for r in of[a][i])) for a in ARMS) + " |")
    bad = [r for r in al if r["broken"]]
    print(f"\nbroken: {len(bad)} of {len(al)} started;", [(r["task"], NAME[r["arm"]], r["rep"], r["broken"][:90]) for r in bad])
    short = {NAME[a]: sum(bool(r.get("lacks")) for k, r in last.items() if k[1] == a) for a in ARMS}
    print("did not get what they should, also at the second try:", short, "NO VERDICT" if max(short.values()) > 8 else "")
    print(f"cost ${sum(r['usd'] or 0 for r in al):.2f}; limits first {al[0]['limits']}, last {al[-1]['limits']}")


if __name__ == "__main__":
    what = sys.argv[1]
    if what in ("stores", "prove") or not os.path.exists(L.WORK + "/setup-b.json"):
        setup()
    {"stores": lambda: (P.stores(), warm()), "dry": dry, "prove": L.prove, "look": lambda: L.look("b"), "smoke": smoke, "main": main, "report": lambda: report(sys.argv[2])}[what]()
