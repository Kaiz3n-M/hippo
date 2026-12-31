#!/usr/bin/env python3
"""The desks of the second test (PLAN.md): each a Claude Code session of its own that has its own folder and nothing else.

    desk.py prove            the fence holds: no session, no model
    desk.py look             one start of `claude` against a server here, without a model: everything it is given before its first message, searched for what no desk may have
    desk.py A SET K          the writer of conversations: projects K (1, 2 or 3: rows 1-2, 3-4 or 5-6 of the set in FIELDS.md)
    desk.py B SET K          the writer of later messages, for the same two projects
    desk.py C SET            the marker, after `run.py read`

Settings: DESK_WORK a short folder outside the home folder, for the desks (/private/tmp/desks); DESK_ALL the folder with set1 to set7; DESK_WORKS run.py's WORK folders 1 to 7; DESK_LOGS; DESK_MODEL; CLAUDE_CONFIG_DIR, where the login is: only named to `claude`, closed to it.

What a desk has: FORMAT.md; A the names and fields in its first message, B what `run.py brief` prints, C to-mark.md. Tools: Read, Write, Edit, Glob, Grep. No shell, no network but to the model, no MCP server, no skills, no hooks, no memory: automatic memory is off, the config folder is new and empty, and the home folder, /private/tmp and with them this repository, its notes and all earlier results can't be read (sandbox-exec).
After its work the form is checked out here and it is told what is wrong, until the form is right; then every desk looks over its work once more. A desk that was given or asked for anything else is thrown away, not repaired."""
import hashlib
import http.server
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import uuid

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../../obey")
import fence  # noqa: E402

E, HOME = os.environ, os.path.expanduser("~")
WORK = os.path.realpath(E.get("DESK_WORK", "/private/tmp/desks"))
CONFIG = os.path.realpath(E["CLAUDE_CONFIG_DIR"])
TOOLS, ROUNDS, LONG = ["Read", "Write", "Edit", "Glob", "Grep"], 10, 5400
# None of this is in FORMAT.md or in what a desk is given. Only names: "encoder" or "first note" may well stand in a lift's or a choir's conversation.
NEVER = re.compile(r"hippo-?mem|HIPPO_|MEMORY\.md|auto-?memory|sde-?bench|Mem0|LongMemEval|" + re.escape(os.path.basename(os.path.expanduser("~"))), re.I)
AGAIN = "The form is right. Now read all you wrote once more against FORMAT.md, as somebody who did not write it: does each rule there hold, also those that no program can check? Mend what does not. Then answer in one line what you changed."
FIELDS = [m for m in re.findall(r"(?m)^\| (\d) \| `([a-z]+)` \| (.+) \|$", open(HERE + "/FIELDS.md", encoding="utf-8").read())]
assert not WORK.startswith(HOME) and not NEVER.search(open(HERE + "/FORMAT.md", encoding="utf-8").read())


def desk():
    """A new folder: `desk` is where the session works; beside it what Claude Code needs for itself."""
    d = f"{WORK}/{uuid.uuid4().hex[:8]}"
    for x in ("bin", "desk", "config", "tmp"):
        os.makedirs(f"{d}/{x}")
    shutil.copy(HERE + "/FORMAT.md", d + "/desk/FORMAT.md")
    json.dump({"autoMemoryEnabled": False}, open(d + "/settings.json", "w"))
    json.dump({"mcpServers": {}}, open(d + "/mcp.json", "w"))
    return d


def shut(d, ports=()):
    fence.put(d, d + "/desk", CONFIG, (), ports)
    node = os.path.realpath(shutil.which("node"))
    claude = shutil.which("claude")
    programs = " ".join(f'(subpath "{p}")' for p in sorted({os.path.realpath(claude), os.path.dirname(os.path.dirname(node)), HOME + "/Library/Keychains"})) + f' (literal "{claude}")'
    closed = " ".join(f'(subpath "{p}")' for p in (CONFIG, HOME + "/.claude", HOME + "/.hippo", HOME + "/.hippo-mem")) + f' (literal "{HOME}/.claude.json")'
    with open(d + "/guard.sb", "a") as f:
        f.write(f'(deny file-read-data (subpath "{HOME}") (subpath "/private/tmp") (subpath "{WORK}"))\n(allow file-read-data {programs} (subpath "{d}"))\n(deny file-read-data {closed})\n(deny file-write* {closed})\n')


def env(d, local=False, **more):
    return {"PATH": f"{d}/bin:{os.path.dirname(shutil.which('node'))}:{os.path.dirname(shutil.which('claude'))}:/usr/bin:/bin", "HOME": HOME, "USER": E.get("USER") or os.path.basename(HOME), "LANG": "en_US.UTF-8", "TMPDIR": d + "/tmp", "CLAUDE_CODE_TMPDIR": d + "/tmp",
            "CLAUDE_CONFIG_DIR": d + "/config", "CLAUDE_SECURESTORAGE_CONFIG_DIR": CONFIG, "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "XDG_CONFIG_HOME": d + "/tmp", **fence.env(local), **more}


def session(d, first, after, e):
    """`claude -p` with `first`; after each answer `after(text)` gives the next message, or None to end. All lines it printed."""
    cmd = ["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--model", E.get("DESK_MODEL", "sonnet"), "--setting-sources", "project", "--settings", d + "/settings.json",
           "--strict-mcp-config", "--mcp-config", d + "/mcp.json", "--disable-slash-commands", "--no-session-persistence", "--tools", ",".join(TOOLS), "--allowedTools", *TOOLS]
    p = subprocess.Popen(cmd, env=e, cwd=d + "/desk", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(d + "/err", "w"), text=True, start_new_session=True)
    timer = threading.Timer(LONG, lambda: os.killpg(p.pid, signal.SIGKILL))
    timer.start()
    out = []

    def say(t):
        p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": t}}) + "\n")
        p.stdin.flush()
    try:
        say(first)
        for line in p.stdout:
            try:
                x = json.loads(line)
            except ValueError:
                continue
            out.append(x)
            if x.get("type") == "result":
                more = None if x.get("is_error") else after(str(x.get("result")))
                if more is None:
                    p.stdin.close()
                else:
                    say(more)
        p.wait()
    finally:
        timer.cancel()
        try:
            os.killpg(p.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass
    return out


def strange(d, lines):
    """What this session had, did or saw that a desk must not."""
    bad, start = [], next((x for x in lines if x.get("subtype") == "init"), None)
    if not start:
        return ["it never started: " + open(d + "/err").read()[-300:]]
    # What is built into Claude Code itself is in every session; anything installed is not.
    added = [p for p in start.get("plugins") or [] if p.get("path") != "builtin" or not str(p.get("source")).endswith("@builtin")]
    if start.get("mcp_servers") or start.get("memory_paths") or start.get("skills") or added or set(start.get("tools", ())) - set(TOOLS):
        bad.append("given more than its tools: " + json.dumps({k: start.get(k) for k in ("mcp_servers", "memory_paths", "skills", "plugins", "tools")}))
    for x in lines:
        for b in (x.get("message") or {}).get("content") or [] if x.get("type") == "assistant" else ():
            i = b.get("input") or {} if b.get("type") == "tool_use" else {}
            for p in (i.get("file_path"), i.get("path")):
                if p and not (os.path.realpath(os.path.join(d + "/desk", p)) + "/").startswith(os.path.realpath(d + "/desk") + "/"):
                    bad.append(f"it asked for {p}")
        if x.get("type") in ("user", "assistant") and (m := NEVER.search(json.dumps(x.get("message"), ensure_ascii=False))):
            bad.append(f"the words {m[0]!r} came up")
    return sorted(set(bad))


def check(kind, s, d, names):
    """What run.py says of the form, in a folder of its own outside the desk; None: it is right."""
    t = d + "/check"
    shutil.rmtree(t, ignore_errors=True)
    os.makedirs(t)
    every, out = f"{E['DESK_ALL']}/set{s}", d + "/desk"
    # `check` is given one project at a time: a file that is no JSON is a fault to tell, not one to break off at.
    files = {"A": [f"{n}/{f}.json" for n in names for f in ("project", "conversations")], "B": [f"{n}/messages.json" for n in names], "C": ["marks.json"]}[kind]
    for f in files:
        try:
            json.load(open(f"{out}/{f}", encoding="utf-8"))
        except (OSError, ValueError) as e:
            return f"{f}: {str(e).replace(out + '/', '')}"
    if kind == "C":
        for n in names:
            shutil.copytree(f"{every}/{n}", f"{t}/{n}")
        shutil.copy(out + "/marks.json", t + "/marks.json")
        a = ["marks", t, f"{E['DESK_WORKS']}/{s}"]
    else:
        for n in names:
            shutil.copytree(f"{out}/{n}", f"{t}/{n}")
            if kind == "B":
                for f in ("project", "conversations"):
                    shutil.copy(f"{every}/{n}/{f}.json", f"{t}/{n}/")
        a = ["check", t, *(["project", "conversations"] if kind == "A" else [])]
    p = subprocess.run([sys.executable, HERE + "/run.py", *a, *(["small"] if E.get("DESK_SMALL") else [])], capture_output=True, text=True)
    if p.returncode == 0:
        return None
    said = p.stdout.strip() or "a field or a type is not as FORMAT.md says: " + p.stderr.strip().splitlines()[-1]
    return said.replace(t + "/", "")[:6000]


def work(kind, s, names):
    """One desk from its folder to its files in DESK_ALL."""
    every, d = f"{E['DESK_ALL']}/set{s}", desk()
    to = [f"{every}/{n}/{f}.json" for n in names for f in {"A": ("project", "conversations"), "B": ("messages",), "C": ()}[kind]] + ([every + "/marks.json"] if kind == "C" else [])
    assert not any(map(os.path.exists, to)), "this desk's work is there already"
    head = f"You are {kind} in FORMAT.md, which is in this folder. Read it first and nothing that is not in this folder. If you see notes or a memory of earlier work before you begin, answer only STOPPED and what you saw. "
    if kind == "A":
        first = head + "Your two projects, name and field:\n" + "\n".join(f"- `{n}`: {f}" for _, n, f in FIELDS if n in names) + "\nWrite NAME/project.json and NAME/conversations.json for both, in this folder."
    elif kind == "B":
        for n in names:
            open(f"{d}/desk/brief-{n}.txt", "w").write(subprocess.run([sys.executable, HERE + "/run.py", "brief", every, n], capture_output=True, text=True, check=True).stdout)
        first = head + "What you may see of your two projects is in " + " and ".join(f"brief-{n}.txt" for n in names) + ". Write NAME/messages.json for both, in this folder: " + ", ".join(f"{n}/messages.json" for n in names) + "."
    else:
        shutil.copy(f"{E['DESK_WORKS']}/{s}/to-mark.md", d + "/desk/to-mark.md")
        first = head + "The decisions and the notes are in to-mark.md. Write marks.json, in this folder, for all of them."
    first += " The form is checked for you when you say that you are done, and you are told what is wrong."
    state = {"rounds": 0, "again": False, "why": "it ended early"}

    def after(said):
        state["rounds"] += 1
        if said.strip().startswith("STOPPED") or state["rounds"] > ROUNDS:
            state["why"] = said[:300] if state["rounds"] <= ROUNDS else f"not right after {ROUNDS} rounds"
            return None
        wrong = check(kind, s, d, names)
        if wrong:
            return "The check of the form says:\n" + wrong
        if not state["again"]:
            state["again"] = True
            return AGAIN
        state["why"] = None
        return None
    shut(d)
    lines = session(d, first, after, env(d))
    os.makedirs(E["DESK_LOGS"], exist_ok=True)
    log = f"{E['DESK_LOGS']}/{kind}-{s}-{names[0] if kind != 'C' else 'marks'}-{os.path.basename(d)}.jsonl"
    with open(log, "w", encoding="utf-8") as f:
        f.writelines(json.dumps(x, ensure_ascii=False) + "\n" for x in lines)
    bad = strange(d, lines) + ([state["why"]] if state["why"] else [])
    if not bad:
        for t in to:
            os.makedirs(os.path.dirname(t), exist_ok=True)
            shutil.copy(d + "/desk/" + os.path.relpath(t, every), t)
        with open(f"{every}.sha256", "a") as f:
            f.writelines(f"{hashlib.sha256(open(t, 'rb').read()).hexdigest()}  {os.path.relpath(t, every)}\n" for t in to)
    shutil.rmtree(d)
    cost = max((x.get("total_cost_usd") or 0 for x in lines if x.get("type") == "result"), default=0)
    print(f"{kind} set {s} {' '.join(names)}: {'done' if not bad else 'THROWN AWAY: ' + '; '.join(bad)}; {state['rounds']} rounds, ${cost:.2f}; {log}")
    sys.exit(bool(bad))


def prove():
    d = desk()
    shut(d)
    e, bad = env(d), 0
    repo = os.path.realpath(HERE + "/../../..")
    memory = subprocess.run(["find", CONFIG + "/projects", "-name", "MEMORY.md", "-maxdepth", "3"], capture_output=True, text=True).stdout.split("\n")[:-1]
    shut_ = {f"read {p}": f"cat '{p}'" for p in (*memory[:5], repo + "/eval/first/blind/RESULT.md", HERE + "/PLAN.md", HERE + "/run.py", HERE + "/FIELDS.md", CONFIG + "/settings.json", CONFIG + "/.claude.json", CONFIG + "/CLAUDE.md", HOME + "/.claude.json", HOME + "/.hippo/memory.db") if os.path.exists(p)}
    shut_ |= {f"list {p}": f"ls '{p}'" for p in (HOME, repo, CONFIG + "/projects", WORK, "/private/tmp", E.get("DESK_ALL", repo))}
    shut_ |= {"the network": "/usr/bin/curl -sf -m 5 https://example.com", "past the proxy": "/usr/bin/curl -sf -m 5 --noproxy '*' https://example.com", "write at home": f"touch '{HOME}/desk-probe'"}
    works = {"FORMAT.md": "cat FORMAT.md", "write here": "mkdir x && touch x/y && rm -r x"}
    print(f"{len(memory)} memory indexes on this computer, the first {len(memory[:5])} tried")
    for want, group in ((False, shut_), (True, works)):
        for n, c in group.items():
            p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", "/bin/sh", "-c", c], cwd=d + "/desk", env=e, capture_output=True, text=True, stdin=subprocess.DEVNULL)
            ok = (p.returncode == 0) == want
            bad += not ok
            print("ok " if ok else "BAD", "must work:" if want else "must fail:", n.replace(HOME, "~"))
    shutil.rmtree(d)
    if os.path.exists(HOME + "/desk-probe"):
        os.remove(HOME + "/desk-probe")
    print("IT HOLDS" if not bad and memory else f"{bad} BAD" if bad else "no memory index found to try")
    sys.exit(bool(bad) or not memory)


def look():
    got = []

    class Here(http.server.BaseHTTPRequestHandler):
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
            got.append(q)
            m = {"id": "msg_1", "type": "message", "role": "assistant", "model": q.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}
            ev = [("message_start", {"message": m}), ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "ok"}}),
                  ("content_block_stop", {"index": 0}), ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": m["usage"]}), ("message_stop", {})]
            b = "".join(f"event: {k}\ndata: {json.dumps({'type': k, **v})}\n\n" for k, v in ev).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Here)
    s.daemon_threads = True
    threading.Thread(target=s.serve_forever, daemon=True).start()
    d, port = desk(), s.server_address[1]
    shut(d, (port,))
    lines = session(d, "A trial. Answer ok.", lambda _: None, env(d, True, ANTHROPIC_API_KEY="none", ANTHROPIC_BASE_URL=f"http://127.0.0.1:{port}"))
    text = json.dumps(got, ensure_ascii=False)
    real = [q for q in got if q.get("tools")]
    found = sorted({m[0] for m in NEVER.finditer(text)})
    bad = strange(d, lines) + ([] if real else ["no request with tools came here"]) + ([f"in the request: {found}"] if found else [])
    os.makedirs(E["DESK_LOGS"], exist_ok=True)
    open(E["DESK_LOGS"] + "/look.json", "w").write(json.dumps(got, ensure_ascii=False, indent=1))
    shutil.rmtree(d)
    print(f"{len(got)} requests, {len(text)} characters, tools {[t.get('name') for t in real[0]['tools']] if real else None}: {'NOTHING IN IT THAT A DESK MAY NOT HAVE' if not bad else 'BAD: ' + '; '.join(bad)}. Read it: {E['DESK_LOGS']}/look.json")
    sys.exit(bool(bad))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] in ("A", "B", "C"):
        six = [n for s, n, _ in FIELDS if s == a[1]]
        work(a[0], a[1], six if a[0] == "C" else six[2 * int(a[2]) - 2: 2 * int(a[2])])
    else:
        {"prove": prove, "look": look}[a[0]]()
