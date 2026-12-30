#!/usr/bin/env python3
"""The measurement of RULE.md here: does an agent mend more bugs when all notes stand before it at the start?

    run.py stores | dry | prove | look | smoke | main | report NAME

A session, its fence, its container and its grade are ../live/run.py, the stores ../parts/run.py. Here are the three arms, the proof that each gets what it should, the order
and the figures. Settings as in ../live/run.py, with SDE_BIN (one build for both arms with hippo-mem) and SDE_STORES (<bug>.plain.db). `dry` needs no model, no login, no Docker and no boltons."""
import http.server
import json
import os
import random
import re
import shutil
import subprocess
import sys
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
if sys.argv[1:] == ["dry"]:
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
        for x in (s, cc):
            shutil.rmtree(x, ignore_errors=True)
        for x in (s + "/.claude", s + "/.hippo", cc):
            os.makedirs(x)
        os.symlink(L.MODELS, s + "/.hippo/models")
        subprocess.run([L.WORK + "/bin/hippo-mem", "setup", "claude-code", *more], capture_output=True, stdin=subprocess.DEVNULL,
                       env={"PATH": "/usr/bin:/bin", "HOME": s, "CLAUDE_CONFIG_DIR": s + "/.claude", "HIPPO_HOME": s + "/.hippo", "HF_HUB_OFFLINE": "1", **MOST})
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


# ---------------------------------------------------------------- without a model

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
            use = {"input_tokens": 1, "output_tokens": 1}
            m = {"id": "msg_" + uuid.uuid4().hex, "type": "message", "role": "assistant", "model": q.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": use}
            ev = [("message_start", {"message": m}), ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "ok"}}),
                  ("content_block_stop", {"index": 0}), ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": use}), ("message_stop", {})]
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
    L.tree = tree
    print("| bug | notes | " + " | ".join(f"{NAME[a]}: characters" for a in ARMS) + " |\n|---|---:|---:|---:|---:|")
    for t in L.PLAIN:
        size = []
        for a in ARMS:
            got.clear()
            row, d = L.unit("dry", t, a, 1)
            shutil.rmtree(d, ignore_errors=True)
            c = [m["content"] for m in got[0]["messages"]] if got else []
            text = "\n".join(x if isinstance(x, str) else "\n".join(b.get("text") or "" for b in x if isinstance(b.get("text"), str)) for x in c)
            why = "no request" if not got else lacks(a, t, row["start"], before=text)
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
        for f in [ex.submit(lambda j=j: None if STOP.is_set() else L.session(j)) for j in jobs]:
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
    {"stores": P.stores, "dry": dry, "prove": L.prove, "look": lambda: L.look("b"), "smoke": smoke, "main": main, "report": lambda: report(sys.argv[2])}[what]()
