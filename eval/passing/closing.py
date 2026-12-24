"""python3 closing.py BIN MODELS WORK : does Claude Code run the SessionEnd hook when a session is closed, and does closing wait for the reading?
Real Claude Code in a scratch HOME and config, talking to a made-up API on this machine: no login, no cost. hippo's model call is a script that
takes 6 seconds. Closed by -p ending, /exit, ctrl-d twice, the terminal going away (SIGHUP), SIGTERM and SIGKILL; after SIGKILL a new session."""
import http.server, json, os, pty, select, shutil, signal, sqlite3, subprocess, sys, threading, time, uuid
B, models, W = os.path.realpath(sys.argv[1]), os.path.realpath(sys.argv[2]), os.path.realpath(sys.argv[3])
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): self.send_response(404); self.end_headers()
    do_HEAD = do_GET
    def do_POST(self):
        b = self.rfile.read(int(self.headers.get("Content-Length") or 0)); d = json.loads(b or b"{}")
        if "count_tokens" in self.path: o = json.dumps({"input_tokens": 9}).encode(); self.send_response(200); self.send_header("content-type", "application/json"); self.end_headers(); self.wfile.write(o); return
        m = {"id": "msg_1", "type": "message", "role": "assistant", "model": d.get("model", "x"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 9, "output_tokens": 1}}
        if not d.get("stream"):
            m.update(content=[{"type": "text", "text": "Done."}], stop_reason="end_turn"); self.send_response(200); self.send_header("content-type", "application/json"); self.end_headers(); self.wfile.write(json.dumps(m).encode()); return
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e in ({"type": "message_start", "message": m}, {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}, {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "Done."}}, {"type": "content_block_stop", "index": 0}, {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 2}}, {"type": "message_stop"}):
            self.wfile.write(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n".encode())
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
SAID = "Add a health endpoint please, we moved staging to Frankfurt last week so mind the region."
def make(name):
    d = os.path.join(W, name); shutil.rmtree(d, ignore_errors=True)
    for x in ("cfg", "hh", "app", "home", "tmp"): os.makedirs(os.path.join(d, x))
    app = os.path.join(d, "app"); subprocess.run(["git", "init", "-q", app]); os.symlink(models, d + "/hh/models"); open(app + "/README.md", "w").write("A shop.\n")
    fake = d + "/model.py"; open(fake, "w").write("#!/usr/bin/env python3\nimport json,sys,time\nsys.stdin.read(); time.sleep(6)\nprint(json.dumps({'result': json.dumps({'facts': [{'message': 1, 'quote': 'we moved staging to Frankfurt last week', 'text': 'Staging runs in Frankfurt.', 'about': 'project'}]}), 'usage': {}}))\n"); os.chmod(fake, 0o755)
    hook = d + "/hook.sh"; open(hook, "w").write(f'#!/bin/bash\nn() {{ python3 -c "import time;print(time.time())"; }}\ns=$(n); {B} hook "$1"; e=$(n); echo "$1 $s $e" >> {d}/hooks.log\n'); os.chmod(hook, 0o755)
    ev = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("SessionEnd", "session-end")]
    json.dump({"hooks": {e: [{"hooks": [{"type": "command", "command": f"{hook} {a}", "timeout": 15}]}] for e, a in ev}}, open(d + "/set.json", "w"))
    json.dump({"hasCompletedOnboarding": True, "theme": "dark", "customApiKeyResponses": {"approved": ["sk-ant-made-up-key-0000"[-20:]], "rejected": []}, "projects": {app: {"hasTrustDialogAccepted": True, "hasCompletedProjectOnboarding": True}}}, open(d + "/cfg/.claude.json", "w"))
    env = {"PATH": os.environ["PATH"], "HOME": d + "/home", "CLAUDE_CONFIG_DIR": d + "/cfg", "TERM": "xterm-256color", "LANG": "en_US.UTF-8", "TMPDIR": d + "/tmp", "SHELL": "/bin/zsh", "ANTHROPIC_API_KEY": "sk-ant-made-up-key-0000", "ANTHROPIC_BASE_URL": f"http://127.0.0.1:{srv.server_port}",
           "HIPPO_HOME": d + "/hh", "HIPPO_MODE": "model", "HIPPO_LLM_STAGES": "passing", "HIPPO_LLM_COMMAND": fake, "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"}
    return d, app, env
ARGS = lambda d: ["claude", "--settings", d + "/set.json", "--setting-sources", "project", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}']
def mems(d):
    q = sqlite3.connect(d + "/hh/memory.db"); r = [x[0] for x in q.execute("select text from memories where source='passing'")]; q.close(); return r
def report(name, d, t0, gone):
    log = [l.split() for l in open(d + "/hooks.log")] if os.path.exists(d + "/hooks.log") else []; e = [l for l in log if l[0] == "session-end"]
    at = None
    while time.time() - t0 < 25 and not at:
        at = time.time() - t0 if mems(d) else None; time.sleep(.2)
    print(f"{name:10} closed after {gone:.2f} s | session-end hook " + (f"ran {float(e[-1][2]) - float(e[-1][1]):.3f} s" if e else "did not finish or run") + f" | saved {'%.1f s after closing' % at if at else 'nothing within 25 s'} {mems(d)}", flush=True)
def screen(d, app, env, how):
    pid, fd = pty.fork()
    if pid == 0: os.chdir(app); os.execvpe("claude", ARGS(d), env)
    import fcntl, struct, termios; fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0)); buf = b""
    def pump(s):
        nonlocal buf; end = time.time() + s
        while time.time() < end:
            if select.select([fd], [], [], .1)[0]:
                try: buf += os.read(fd, 65536)
                except OSError: return
    pump(6); os.write(fd, SAID.encode()); pump(1); os.write(fd, b"\r")
    t = time.time()
    while time.time() - t < 25 and not (os.path.exists(d + "/hooks.log") and "stop " in open(d + "/hooks.log").read()): pump(.5)
    pump(1); t0 = time.time()
    if how == "/exit": os.write(fd, b"/exit"); pump(.7); t0 = time.time(); os.write(fd, b"\r")
    elif how == "ctrl-d": os.write(fd, b"\x04"); pump(.3); os.write(fd, b"\x04")
    elif how == "window": os.close(fd)
    else: os.kill(pid, {"SIGTERM": signal.SIGTERM, "SIGKILL": signal.SIGKILL}[how])
    while time.time() - t0 < 20:
        if how != "window": pump(.05)
        else: time.sleep(.05)
        if os.waitpid(pid, os.WNOHANG)[0]: break
    else: print("still there"); os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
    gone = time.time() - t0; open(d + "/screen.txt", "wb").write(buf); return t0, gone
if __name__ == "__main__":
    d, app, env = make("p"); t = time.time(); sid = str(uuid.uuid4())
    subprocess.run(ARGS(d) + ["-p", SAID, "--session-id", sid], cwd=app, env=env, stdin=subprocess.DEVNULL, capture_output=True); whole = time.time() - t; t0 = time.time()
    d2, app2, env2 = make("p-off"); env2.pop("HIPPO_MODE"); t = time.time(); subprocess.run(ARGS(d2) + ["-p", SAID], cwd=app2, env=env2, stdin=subprocess.DEVNULL, capture_output=True); off = time.time() - t
    report("-p", d, t0, 0); print(f"           -p took {whole:.2f} s in all, with model mode off {off:.2f} s; then saved: {mems(d2)}")
    for how in ("/exit", "ctrl-d", "window", "SIGTERM", "SIGKILL"):
        d, app, env = make(how.strip("/")); t0, gone = screen(d, app, env, how); report(how, d, t0, gone)
        if how == "SIGKILL":
            s = [os.path.join(d, "hh/sessions", f) for f in os.listdir(d + "/hh/sessions") if f.endswith(".json")]
            for f in s: x = json.load(open(f)); x["seen"] -= 1000; json.dump(x, open(f, "w"))
            t0 = time.time(); subprocess.run(ARGS(d) + ["-p", "Now add a test for that endpoint, only the happy path."], cwd=app, env=env, stdin=subprocess.DEVNULL, capture_output=True); report("next one", d, t0, 0)
