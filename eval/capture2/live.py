"""Does the end of a real Claude Code session start the reading, is a missed one caught up, and is nothing read twice?   live.py [CASE...]

Real Claude Code in the fence of eval/obey (no writes outside the case's folder, no way out), in a home of its own, with the hooks as `hippo setup claude-code` and `hippo capture on` install them,
talking to a made-up API on this machine; hippo's model is a script that takes 6 seconds and logs every call. No login, no cost.
Closed by: the end of -p, /exit, ctrl-d twice, the terminal going away, SIGTERM; then, where no hook can run, SIGKILL of the session; SIGKILL of the reading itself; a reading that is stopped as by a sleeping machine and goes on;
one whose connection is gone when the machine wakes up. After each a second session, which must catch up what is missing and read nothing twice."""
import fcntl
import http.server
import json
import os
import pty
import select
import shutil
import signal
import sqlite3
import struct
import subprocess
import sys
import termios
import threading
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../obey"))
import fence  # noqa: E402
from llm import path  # noqa: E402

BIN = os.environ["HIPPO_NEW"]
SAID = "Add a health endpoint please, we moved staging to Frankfurt last week so mind the region."
NEXT = "Now add a test for that endpoint, only the happy path, and keep the file short please."


class Api(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(404)
        self.end_headers()
    do_HEAD = do_GET

    def out(self, kind, body):
        self.send_response(200)
        self.send_header("content-type", kind)
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        d = json.loads(self.rfile.read(int(self.headers.get("Content-Length") or 0)) or b"{}")
        if "count_tokens" in self.path:
            return self.out("application/json", b'{"input_tokens": 9}')
        m = {"id": "msg_1", "type": "message", "role": "assistant", "model": d.get("model", "x"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 9, "output_tokens": 1}}
        if not d.get("stream"):
            m.update(content=[{"type": "text", "text": "Done."}], stop_reason="end_turn")
            return self.out("application/json", json.dumps(m).encode())
        self.out("text/event-stream", "".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in (
            {"type": "message_start", "message": m}, {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}},
            {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "Done."}}, {"type": "content_block_stop", "index": 0},
            {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 2}}, {"type": "message_stop"})).encode())


API = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Api)
threading.Thread(target=API.serve_forever, daemon=True).start()
MODEL = '''#!/usr/bin/env python3
import json, os, re, sys, time
t = sys.stdin.read()
s = t.split("<session", 1)[1]
with open("{d}/calls", "a") as f:
    f.write(json.dumps([os.getpid(), os.getppid(), "Frankfurt" in s, "happy path" in s]) + "\\n")
time.sleep(6)
if os.path.exists("{d}/gone"):
    sys.exit(1)
fs = []
for m in re.finditer(r'<entry n="(\\d+)" who="developer">(.*?)</entry>', s, re.S):
    if "Frankfurt" in m[2]:
        fs.append(dict(n=int(m[1]), quote="we moved staging to Frankfurt last week", text="Staging runs in Frankfurt.", about="project", kind="fact"))
print(json.dumps(dict(is_error=False, result=json.dumps(dict(facts=fs, drop=[])), usage=dict(input_tokens=9, output_tokens=9), total_cost_usd=0)))
'''


class Case:
    def __init__(self, name):
        d = self.d = os.path.realpath(path("live", name, "x"))[:-2]
        shutil.rmtree(d, ignore_errors=True)
        self.app, self.cfg = d + "/app", d + "/cfg"
        for x in ("cfg", "home/.hippo", "app", "tmp"):
            os.makedirs(os.path.join(d, x))
        subprocess.run(["git", "init", "-q", self.app], check=True)
        os.symlink(os.environ["CAP2_MODELS"], d + "/home/.hippo/models")
        with open(d + "/model.py", "w") as f:
            f.write(MODEL.replace("{d}", d))
        os.chmod(d + "/model.py", 0o755)
        fence.put(d, self.app, self.cfg, ports=(API.server_port,))
        self.env = {"PATH": d + "/bin:" + os.environ["PATH"], "HOME": d + "/home", "HIPPO_HOME": d + "/home/.hippo", "CLAUDE_CONFIG_DIR": self.cfg, "TERM": "xterm-256color", "LANG": "en_US.UTF-8", "TMPDIR": d + "/tmp", "SHELL": "/bin/zsh",
                    "USER": "tester", "ANTHROPIC_API_KEY": "sk-ant-made-up-key-0000", "ANTHROPIC_BASE_URL": f"http://127.0.0.1:{API.server_port}", "HF_HUB_OFFLINE": "1", **fence.env(local=True)}
        json.dump({"hasCompletedOnboarding": True, "theme": "dark", "customApiKeyResponses": {"approved": ["sk-ant-made-up-key-0000"[-20:]], "rejected": []},
                   "projects": {self.app: {"hasTrustDialogAccepted": True, "hasCompletedProjectOnboarding": True}}}, open(self.cfg + "/.claude.json", "w"))
        box = ["sandbox-exec", "-f", d + "/guard.sb"]
        s = subprocess.run([*box, BIN, "setup", "claude-code"], cwd=self.app, env=self.env, capture_output=True, text=True)
        p = subprocess.run([*box, BIN, "--llm-command", d + "/model.py", "capture", "on"], cwd=self.app, env=self.env, capture_output=True, text=True)
        if p.returncode or "SessionEnd" not in open(self.cfg + "/settings.json").read():
            raise SystemExit("not set up: " + s.stdout + s.stderr + p.stdout + p.stderr)
        self.cmd = [*box, "claude"]

    def once(self, text):
        t = time.time()
        p = subprocess.run([*self.cmd, "-p", text], cwd=self.app, env=self.env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
        if "Done" not in p.stdout:
            print("   -p said", p.stdout[-200:], p.stderr[-200:])
        return time.time() - t

    def screen(self, how):
        pid, fd = pty.fork()
        if pid == 0:
            os.chdir(self.app)
            os.execvpe(self.cmd[0], self.cmd, self.env)
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        buf = b""

        def pump(s):
            nonlocal buf
            end = time.time() + s
            while time.time() < end:
                if select.select([fd], [], [], .1)[0]:
                    try:
                        buf += os.read(fd, 65536)
                    except OSError:
                        return
        pump(10)
        os.write(fd, SAID.encode())
        pump(1.5)
        os.write(fd, b"\r")
        t = time.time()
        while time.time() - t < 60 and not self.said("Done."):
            pump(.5)
        pump(3)
        t = time.time()
        if how == "exit":
            os.write(fd, b"/exit")
            pump(1)
            t = time.time()
            os.write(fd, b"\r")
        elif how == "ctrl-d":
            os.write(fd, b"\x04")
            pump(.3)
            os.write(fd, b"\x04")
        elif how == "window":
            os.close(fd)
        else:
            os.kill(pid, {"SIGTERM": signal.SIGTERM, "SIGKILL": signal.SIGKILL}[how])
        while time.time() - t < 30:
            if how == "window":
                time.sleep(.05)
            else:
                pump(.05)
            if os.waitpid(pid, os.WNOHANG)[0]:
                break
        else:
            print("   still there after 30 s")
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
        with open(self.d + "/screen.txt", "wb") as f:
            f.write(buf)
        return time.time() - t

    def said(self, text):
        for base, _, fs in os.walk(self.cfg + "/projects"):
            for f in fs:
                if f.endswith(".jsonl") and text in open(os.path.join(base, f), encoding="utf-8").read():
                    return True
        return False

    def calls(self):
        return [json.loads(x) for x in open(self.d + "/calls")] if os.path.exists(self.d + "/calls") else []

    def mems(self):
        q = sqlite3.connect(self.d + "/home/.hippo/memory.db")
        r = [x[0] for x in q.execute("SELECT text FROM memories WHERE source = 'session' AND superseded_by IS NULL")]
        q.close()
        return r

    def until(self, f, s=40):
        end = time.time() + s
        while time.time() < end and not f():
            time.sleep(.2)
        return bool(f())

    def age(self):
        """A session that nothing ended counts as over after a quarter of an hour: so much passes."""
        q = sqlite3.connect(self.d + "/home/.hippo/memory.db")
        q.execute("UPDATE capture_sessions SET seen = seen - 1000")
        q.commit()
        q.close()

    def end(self, name, note):
        """A second session; then: all saved once, no word read twice."""
        first = bool(self.mems())
        self.once(NEXT)
        self.until(lambda: any(c[3] for c in self.calls()) and self.mems())
        time.sleep(8)
        ok1 = sum(c[2] for c in self.calls())
        good = self.mems() == ["Staging runs in Frankfurt."] and sum(c[3] for c in self.calls()) == 1
        print(f"{'ok  ' if good else 'FAIL'} {name:12} {note} | saved before the next session: {'yes' if first else 'no'} | after it: {len(self.mems())} memory; the words were sent {ok1} time(s), the next session's {sum(c[3] for c in self.calls())}", flush=True)
        return good, first, ok1


def run(name):
    c = Case(name)
    if name == "p":
        s = c.once(SAID)
        ok = c.until(c.mems)
        r = c.end(name, f"took {s:.1f} s in all")
        return ok and r[0] and r[2] == 1
    if name in ("exit", "ctrl-d", "window", "SIGTERM"):
        s = c.screen(name)
        ok = c.until(c.mems)
        r = c.end(name, f"closed in {s:.1f} s")
        return ok and r[0] and r[2] == 1
    if name == "SIGKILL":
        c.screen(name)
        time.sleep(8)
        missed = not c.calls()
        c.age()
        r = c.end(name, "no hook ran")
        return missed and r[0] and r[2] == 1
    # The reading itself is hit, 2 seconds into the model's answer.
    c.once(SAID)
    c.until(c.calls)
    time.sleep(2)
    model, reader = c.calls()[0][:2]  # both started by this test
    if name == "reader-killed":
        os.kill(reader, signal.SIGKILL)
        os.kill(model, signal.SIGKILL)
        time.sleep(8)
        r = c.end(name, "killed while it read")
        return not r[1] and r[0] and r[2] == 2  # sent again, since nothing had been saved
    if name == "asleep":
        os.kill(reader, signal.SIGSTOP)
        os.kill(model, signal.SIGSTOP)
        time.sleep(30)
        os.kill(model, signal.SIGCONT)
        os.kill(reader, signal.SIGCONT)
        ok = c.until(c.mems)
        r = c.end(name, "stopped for 30 s, then went on")
        return ok and r[0] and r[2] == 1
    if name == "woken-offline":
        open(c.d + "/gone", "w").close()
        time.sleep(8)
        os.remove(c.d + "/gone")
        r = c.end(name, "its connection was gone")
        return not r[1] and r[0] and r[2] == 2


if __name__ == "__main__":
    names = sys.argv[1:] or ["p", "exit", "ctrl-d", "window", "SIGTERM", "SIGKILL", "reader-killed", "asleep", "woken-offline"]
    res = {n: run(n) for n in names}
    print(res, sum(map(bool, res.values())), "of", len(res))
    print("refused by the fence:", sorted(set(fence.REFUSED)))
    sys.exit(not all(res.values()))
