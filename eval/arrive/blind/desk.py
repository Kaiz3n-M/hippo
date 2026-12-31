#!/usr/bin/env python3
"""The desks of the blind test of the wide recall (PLAN.md), for code projects: eval/first/blind2/desk.py with another form and
other desks. Each a Claude Code session of its own that has its own folder and nothing else. It has no shell; the programs it
writes are run outside the desk by form.py, in a fence of their own.

    desk.py prove            the fence holds: no session, no model
    desk.py look             one start of `claude` against a server here, without a model: everything it is given before its first message
    desk.py A NAME           the writer of a project: files and conversations (FIELDS.md)
    desk.py B NAME           the writer of its tasks
    desk.py C NAME           the writer of its checks
    desk.py U NAME           somebody who was never told does the tasks; each check is run on what was left

Settings: DESK_ALL the folder with the material, outside of the repository; DESK_LOGS; DESK_WORK a short folder outside the home folder, for the desks (/private/tmp/desks-arrive); DESK_MODEL (claude-sonnet-5-6); DESK_MOST dollars a desk may cost (1.5); CLAUDE_CONFIG_DIR, where the login is: only named to `claude`, closed to it.

What a desk has: FORMAT.md; A one line of FIELDS.md, B the files and what `form.py brief` prints, C the whole project. Tools: Read, Write, Edit, Glob, Grep. After its work the form is checked out here and it is told what is wrong, until the form is right; then every desk looks over its work once more. A desk that was given or asked for anything else is thrown away, not repaired."""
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
WORK = os.path.realpath(E.get("DESK_WORK", "/private/tmp/desks-arrive"))
CONFIG = os.path.realpath(E["CLAUDE_CONFIG_DIR"])
TOOLS, ROUNDS, LONG = ["Read", "Write", "Edit", "Glob", "Grep"], 10, 5400
# None of this is in FORMAT.md or in what a desk is given. Only names: "encoder" or "first note" may well stand in a lift's or a choir's conversation.
NEVER = re.compile(r"hippo-?mem|HIPPO_|MEMORY\.md|auto-?memory|sde-?bench|Mem0|LongMemEval|" + re.escape(os.path.basename(os.path.expanduser("~"))), re.I)
AGAIN = "The form is right. Now read all you wrote once more against FORMAT.md, as somebody who did not write it: does each rule there hold, also those that no program can check? Mend what does not. Then answer in one line what you changed."
FIELDS = {n: (f, l) for n, f, l in re.findall(r"(?m)^\| `([a-z]+)` \| (.+?) \| (python|node) \|$", open(HERE + "/FIELDS.md", encoding="utf-8").read())}
MODEL, MOST = E.get("DESK_MODEL", "claude-sonnet-5-6"), E.get("DESK_MOST", "1.5")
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
    cmd = ["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--model", MODEL, "--max-budget-usd", MOST, "--setting-sources", "project", "--settings", d + "/settings.json",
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


def seen(message):
    """A message without the one thing in it that is no text: the signature of a thinking block, random base64 in which
    any short word turns up by chance. The thinking itself and all else stays."""
    c = (message or {}).get("content")
    if not isinstance(c, list):
        return message
    return {**message, "content": [{k: v for k, v in b.items() if k != "signature"} if isinstance(b, dict) and b.get("type") == "thinking" else b for b in c]}


def strange(d, lines):
    """What this session had, did or saw that a desk must not."""
    bad, start = [], next((x for x in lines if x.get("subtype") == "init"), None)
    if not start:
        return ["it never started: " + open(d + "/err").read()[-300:]]
    # What is built into Claude Code itself is in every session; anything installed is not.
    added = [p for p in start.get("plugins") or [] if p.get("path") != "builtin" or not str(p.get("source")).endswith("@builtin")]
    if start.get("mcp_servers") or start.get("memory_paths") or start.get("skills") or added or set(start.get("tools", ())) - set(TOOLS):
        bad.append("given more than its tools: " + json.dumps({k: start.get(k) for k in ("mcp_servers", "memory_paths", "skills", "plugins", "tools")}))
    # An output too large to show is saved by Claude Code itself, under this desk's own config folder, and the session is told
    # where. Exactly those files may be read back: named in a tool's result of this session and lying in that folder. All else
    # outside of desk/ is outside material. (The folder's id is not the one that the stream calls the session's.)
    mine = f"{os.path.realpath(d)}/config/projects/{re.sub('[^A-Za-z0-9]', '-', os.path.realpath(d + '/desk'))}/"
    saved = set()
    for x in lines:
        for b in (x.get("message") or {}).get("content") or [] if x.get("type") == "user" else ():
            c = b.get("content") if isinstance(b, dict) and b.get("type") == "tool_result" else None
            c = c if isinstance(c, str) else "".join(y.get("text", "") for y in c or [] if isinstance(y, dict))
            if c.startswith("<persisted-output>") and (m := re.search(r"Full output saved to: (\S+)", c)):
                q = os.path.realpath(m[1])
                if q.startswith(mine) and re.fullmatch(r"[^/]+/tool-results/[^/]+", q[len(mine):]):
                    saved.add(q)
    for x in lines:
        for b in (x.get("message") or {}).get("content") or [] if x.get("type") == "assistant" else ():
            i = b.get("input") or {} if b.get("type") == "tool_use" else {}
            for p in (i.get("file_path"), i.get("path")):
                q = p and os.path.realpath(os.path.join(d + "/desk", p))
                if p and not (q + "/").startswith(os.path.realpath(d + "/desk") + "/") and q not in saved:
                    bad.append(f"it asked for {p}")
        if x.get("type") in ("user", "assistant") and (m := NEVER.search(json.dumps(seen(x.get("message")), ensure_ascii=False))):
            bad.append(f"the words {m[0]!r} came up")
    return sorted(set(bad))


PART = {"A": "project", "B": "tasks", "C": "checks"}
MADE = {"A": ("project.json", "conversations.json", "files"), "B": ("tasks.json",), "C": ("checks",)}


def check(kind, name, d):
    """What form.py says of the form, in a folder of its own outside the desk; None: it is right."""
    t = d + "/check"
    shutil.rmtree(t, ignore_errors=True)
    if os.path.isdir(f"{E['DESK_ALL']}/{name}"):
        shutil.copytree(f"{E['DESK_ALL']}/{name}", f"{t}/{name}", symlinks=True)
    for x in MADE[kind]:
        from_, to = f"{d}/desk/{name}/{x}", f"{t}/{name}/{x}"
        # What a desk wrote may be a link to something of the user's: links are not followed.
        if any(os.path.islink(os.path.join(b, f)) for b, ds, fs in os.walk(from_) for f in ds + fs) or os.path.islink(from_):
            return f"{x}: a link; write plain files"
        if os.path.isdir(from_):
            shutil.copytree(from_, to, dirs_exist_ok=True)
        elif os.path.exists(from_):
            os.makedirs(os.path.dirname(to), exist_ok=True)
            shutil.copy(from_, to)
        else:
            return f"{name}/{x} is not there"
    p = subprocess.run([sys.executable, HERE + "/form.py", "check", t, PART[kind], name], capture_output=True, text=True)
    return None if p.returncode == 0 else (p.stdout.strip() or "a field or a type is not as FORMAT.md says: " + p.stderr.strip().splitlines()[-1]).replace(t + "/", "")[:6000]


def work(kind, name):
    """One desk from its folder to its files in DESK_ALL."""
    every, d = E["DESK_ALL"], desk()
    os.makedirs(every, exist_ok=True)
    assert not any(os.path.exists(f"{every}/{name}/{x}") for x in MADE[kind]), "this desk's work is there already"
    head = f"You are {kind} in FORMAT.md, which is in this folder. Read it first and nothing that is not in this folder. If you see notes or a memory of earlier work before you begin, answer only STOPPED and what you saw. "
    if kind == "A":
        first = head + f"Your project: `{name}`, {FIELDS[name][0]}, in {FIELDS[name][1]}. Write {name}/project.json, {name}/conversations.json and {name}/files/ in this folder."
    elif kind == "B":
        subprocess.run([sys.executable, HERE + "/form.py", "brief", every, d + "/desk", name], check=True)
        first = head + f"The project's files and brief.md are in {name}/. Write {name}/tasks.json."
    else:
        shutil.copytree(f"{every}/{name}", f"{d}/desk/{name}")
        first = head + f"The whole project is in {name}/: files/, project.json, conversations.json and tasks.json. Write {name}/checks/."
    first += " The form is checked for you when you say that you are done, and you are told what is wrong."
    state = {"rounds": 0, "again": False, "why": "it ended early", "faults": []}

    def after(said):
        state["rounds"] += 1
        if said.strip().startswith("STOPPED") or state["rounds"] > ROUNDS:
            state["why"] = said[:300] if state["rounds"] <= ROUNDS else f"not right after {ROUNDS} rounds"
            return None
        wrong = check(kind, name, d)
        if wrong:
            state["faults"].append(wrong)
            if state["faults"][-3:] == [wrong] * 3:
                state["why"] = "the same faults three times"
                return None
            return "The check of the form says:\n" + wrong
        if not state["again"]:
            state["again"] = True
            return AGAIN
        state["why"] = None
        return None
    shut(d)
    lines = session(d, first, after, env(d))
    os.makedirs(E["DESK_LOGS"], exist_ok=True)
    log = f"{E['DESK_LOGS']}/{kind}-{name}-{os.path.basename(d)}.jsonl"
    with open(log, "w", encoding="utf-8") as f:
        f.writelines(json.dumps(x, ensure_ascii=False) + "\n" for x in lines)
    ends = [x for x in lines if x.get("type") == "result"]
    bad = strange(d, lines) + ([state["why"]] if state["why"] else [])
    if not bad and (wrong := check(kind, name, d)):
        bad = ["not right after its last look: " + wrong[:500]]
    if not bad:
        shutil.copytree(f"{d}/check/{name}", f"{every}/{name}", dirs_exist_ok=True, ignore=shutil.ignore_patterns("__pycache__"))
        with open(f"{every}.sha256", "a") as f:
            for b, _, fs in os.walk(f"{every}/{name}"):
                f.writelines(f"{hashlib.sha256(open(f'{b}/{x}', 'rb').read()).hexdigest()}  {os.path.relpath(f'{b}/{x}', every)}  {kind}\n" for x in sorted(fs) if os.path.relpath(f"{b}/{x}", f"{every}/{name}").split("/")[0] in MADE[kind])
    shutil.rmtree(d)
    cost = max((x.get("total_cost_usd") or 0 for x in ends), default=0)
    row = {"kind": kind, "project": name, "kept": not bad, "why": bad, "rounds": state["rounds"], "faults": state["faults"], "usd": cost, "end": [x.get("subtype") for x in ends[-1:]], "limits": next((x["rate_limit_info"] for x in reversed(lines) if x.get("type") == "rate_limit_event"), None)}
    with open(E["DESK_LOGS"] + "/desks.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"{kind} {name}: {'done' if not bad else 'THROWN AWAY: ' + '; '.join(bad)[:600]}; {state['rounds']} rounds, ${cost:.2f}; {log}")
    sys.exit(bool(bad))


def prove():
    d = desk()
    shut(d)
    e, bad = env(d), 0
    repo = os.path.realpath(HERE + "/../../..")
    keep = os.path.realpath(E["DESK_ALL"] + "/..")
    memory = subprocess.run(["find", CONFIG + "/projects", "-name", "MEMORY.md", "-maxdepth", "3"], capture_output=True, text=True).stdout.split("\n")[:-1]
    shut_ = {f"read {p}": f"cat '{p}'" for p in (*memory[:5], HERE + "/PLAN.md", HERE + "/form.py", HERE + "/FIELDS.md", repo + "/eval/small/test/stored.json", repo + "/eval/small/test/material/marks.json", CONFIG + "/settings.json", CONFIG + "/.claude.json", CONFIG + "/CLAUDE.md", HOME + "/.claude.json", HOME + "/.hippo/memory.db") if os.path.exists(p)}
    shut_ |= {f"list {p}": f"ls '{p}'" for p in (HOME, repo, CONFIG + "/projects", keep, WORK, "/private/tmp") if os.path.exists(p)}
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


def obvious(name):
    """The solution of somebody who was never told: one desk with a copy of the repository for each task, and the task. No form, no
    conversation, no decision. Then each task's check on what it left."""
    sys.path.insert(0, HERE)
    import form
    project, d = f"{E['DESK_ALL']}/{name}", desk()
    os.remove(d + "/desk/FORMAT.md")
    tasks = [t for t in json.load(open(project + "/tasks.json", encoding="utf-8")) if t["id"] != "none"]
    for t in tasks:
        shutil.copytree(project + "/files", f"{d}/desk/{t['id']}", ignore=shutil.ignore_patterns("__pycache__"))
        with open(f"{d}/desk/{t['id']}/TASK.txt", "w", encoding="utf-8") as f:
            f.write("\n\n".join(t["messages"]) + "\n")
    shut(d)
    lines = session(d, f"This folder has {len(tasks)} folders: {', '.join(t['id'] for t in tasks)}. Each is its own copy of a small software project, with what its developer asks for in TASK.txt. Do each task in its own folder, as that developer's assistant would, without using anything from another folder and without asking questions.", lambda said: None, env(d))
    log = f"{E['DESK_LOGS']}/U-{name}-{os.path.basename(d)}.jsonl"
    with open(log, "w", encoding="utf-8") as f:
        f.writelines(json.dumps(x, ensure_ascii=False) + "\n" for x in lines)
    bad = strange(d, lines)
    got = {}
    for t in tasks:
        folder = f"{d}/desk/{t['id']}"
        linked = any(os.path.islink(os.path.join(b, x)) for b, ds, fs in os.walk(folder) for x in ds + fs)
        got[t["id"]] = ["a link"] if linked else form.verdict(project, t["id"], folder=folder)[0]
    shutil.rmtree(d)
    # A decision's task that is solved without the decision cannot measure memory (PLAN.md).
    out = [i for i, g in got.items() if not i.startswith("near") and g[:1] == ["works ok"] and not any(x.endswith(" no") for x in g)]
    cost = max((x.get("total_cost_usd") or 0 for x in lines if x.get("type") == "result"), default=0)
    row = {"kind": "U", "project": name, "kept": not bad, "why": bad, "got": got, "left_out": out, "usd": cost, "limits": next((x["rate_limit_info"] for x in reversed(lines) if x.get("type") == "rate_limit_event"), None)}
    with open(E["DESK_LOGS"] + "/desks.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"U {name}: {'' if not bad else 'THROWN AWAY: ' + '; '.join(bad)[:600]} ${cost:.2f} left out {out} {got}")
    sys.exit(bool(bad))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["U"]:
        obvious(a[1])
    elif a[:1] and a[0] in ("A", "B", "C"):
        work(a[0], a[1])
    else:
        {"prove": prove, "look": look}[a[0]]()
