"""hippo as a session uses it, with a home and a clock of its own; and the sessions as Claude Code writes them down."""
import calendar
import json
import os
import subprocess
import threading
import time

from llm import path

BIN = {"0190": os.environ.get("HIPPO_0190"), "new": os.environ.get("HIPPO_NEW")}
HERE = os.path.dirname(os.path.abspath(__file__))


class Hippo:
    def __init__(self, where, project, which="new", serve=True, env=None):
        self.bin, self.home, self.cwd = BIN[which], os.path.join(where, "home"), os.path.join(where, project)
        os.makedirs(os.path.join(self.home, ".hippo"), exist_ok=True)
        if not os.path.isdir(self.cwd):
            os.makedirs(self.cwd)
            subprocess.run(["git", "init", "-q", self.cwd], check=True)
        if not os.path.lexists(os.path.join(self.home, ".hippo", "models")):
            os.symlink(os.environ["CAP2_MODELS"], os.path.join(self.home, ".hippo", "models"))
        self.clock = os.path.join(where, "clock")
        self.env = {"HOME": self.home, "HIPPO_HOME": os.path.join(self.home, ".hippo"), "PATH": os.environ["PATH"], "CLAUDE_CONFIG_DIR": os.path.join(self.home, ".claude"), "HF_HUB_OFFLINE": "1", "USER": os.environ["USER"],
                    "FAKE_CLOCK": self.clock, "DYLD_INSERT_LIBRARIES": os.environ["CAP2_CLOCK"], "HIPPO_LLM_COMMAND": os.path.join(HERE, "claude_shim.py"), "HIPPO_LLM_MODEL": "claude-haiku-5-5",
                    "CAP2": os.environ["CAP2"], "CAP2_HOME": os.environ["HOME"], "CAP2_CLAUDE": os.environ["CLAUDE_CONFIG_DIR"], "CAP2_REP": os.environ.get("CAP2_REP", "0"), "HIPPO_LLM_MAX_CALLS": "100000", **(env or {})}
        self.n, self.lock, self.p = 0, threading.Lock(), None
        if not os.path.exists(self.clock):
            self.at("2026-01-01")
        if serve:
            self.p = subprocess.Popen([self.bin, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=self.env, cwd=self.cwd)
            self.init = self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2.1"}})
            self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
            self.p.stdin.flush()
            self.tools = {t["name"]: t for t in self.rpc("tools/list", {})["tools"]}

    def at(self, date, minute=0):
        self.t = calendar.timegm(time.strptime(date, "%Y-%m-%d")) + 9 * 3600 + 60 * minute
        with open(self.clock + ".tmp", "w") as f:
            f.write(str(self.t))
        os.replace(self.clock + ".tmp", self.clock)

    def rpc(self, method, params):
        with self.lock:
            self.n += 1
            self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
            self.p.stdin.flush()
            while True:
                line = self.p.stdout.readline()
                if not line:
                    raise RuntimeError("hippo's server ended")
                r = json.loads(line)
                if r.get("id") == self.n:
                    return r["result"] if "result" in r else {"content": [{"text": "error: " + r["error"]["message"]}]}

    def call(self, tool, **a):
        return self.rpc("tools/call", {"name": tool, "arguments": a})["content"][0]["text"]

    def run(self, *args, stdin="", check=True):
        p = subprocess.run([self.bin, *args], input=stdin, capture_output=True, text=True, env=self.env, cwd=self.cwd)
        if check and p.returncode:
            raise RuntimeError(p.stderr[-500:])
        return p

    def hook(self, event, session, transcript, **more):
        d = {"session_id": session, "cwd": self.cwd, "transcript_path": transcript, **more}
        return self.run("hook", event, stdin=json.dumps(d)).stdout

    def close(self):
        if self.p:
            self.p.stdin.close()
            self.p.wait(60)


def lines(session, sid, cwd, t0):
    """One session as Claude Code's transcript lines, each entry a minute after the last. Tool inputs and results stand as it writes them."""
    out, n = [], 0
    for i, e in enumerate(session["entries"]):
        base = {"sessionId": sid, "cwd": cwd, "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(t0 + 60 * i)), "uuid": f"{sid}-{i}"}
        if e["who"] == "user":
            out.append((i, {**base, "type": "user", "message": {"role": "user", "content": e["text"]}}))
        elif e["who"] == "assistant":
            out.append((i, {**base, "type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": e["text"]}]}}))
        else:
            n += 1
            name, _, what = e["call"].partition(" ")
            name = name.strip(":") or "Bash"
            key = {"Bash": "command", "WebFetch": "url", "Grep": "pattern", "Glob": "pattern"}.get(name, "file_path")
            out.append((i, {**base, "type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "id": f"toolu_{sid}_{n}", "name": name, "input": {key: what.strip()}}]}}))
            out.append((i, {**base, "type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": f"toolu_{sid}_{n}", "content": e["text"]}]}, "toolUseResult": {"stdout": e["text"]}}))
    return out


def where(arm, proj):
    return os.path.dirname(path("stores", f"{arm}-{proj}", "x"))


MEM0_DOC = ("Memory server \"mem0\".\n\nTool `search_memory`: Search through stored memories. This method is called EVERYTIME the user asks anything.\n"
            "Parameters (JSON schema): {\"query\": {\"type\": \"string\"}}")  # its archived MCP server's text, as in eval/compare/stage1


class Mem0:
    """The reference arm's search, in a process of Mem0's own Python."""

    def __init__(self, proj):
        self.p = subprocess.Popen([os.environ["MEM0_PY"], os.path.join(HERE, "reference_arm.py"), "serve", proj], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.lock = threading.Lock()
        self.p.stdout.readline()

    def at(self, date):
        pass

    def call(self, tool, query, also=()):
        out = []
        with self.lock:
            for q in [query, *also][:3]:  # it has no `also`: more words are more searches
                self.p.stdin.write(json.dumps({"query": q}) + "\n")
                self.p.stdin.flush()
                out.append(json.loads(self.p.stdout.readline()))
        return "\n".join(dict.fromkeys("\n".join(out).splitlines()))

    def close(self):
        self.p.stdin.close()
        self.p.wait(60)
