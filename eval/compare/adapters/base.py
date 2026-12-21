"""Shared pieces for the adapters: the interface, a JSON-over-HTTP helper and
a minimal MCP client over stdio (newline-delimited JSON-RPC). Stdlib only."""

import json
import os
import subprocess
import threading
import urllib.request


class Adapter:
    """One memory system. `open` returns an isolated store for one namespace."""

    def version(self):
        return None

    def pids(self):
        return [os.getpid()]

    def data_dir(self):
        return None

    def open(self, name):
        raise NotImplementedError

    def add(self, store, memories):
        raise NotImplementedError

    def search(self, store, query, k):
        """[(dataset memory id, score or None)], best first."""
        raise NotImplementedError

    def close(self, store):
        pass

    def shutdown(self):
        pass


def http_json(url, body=None, headers=None, method=None, timeout=300):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url, data=data, method=method or ("GET" if body is None else "POST"))
    req.add_header("Content-Type", "application/json")
    for k, v in (headers or {}).items():
        req.add_header(k, v)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode() or "null")


class McpStdio:
    """Talk to an MCP server started as a child process."""

    def __init__(self, cmd, env=None, cwd=None):
        self.p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                  env=env, cwd=cwd, text=True, bufsize=1)
        self.n = 0
        self.lock = threading.Lock()
        self.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                    "clientInfo": {"name": "hippo-compare", "version": "0"}})
        self.notify("notifications/initialized")

    def notify(self, method, params=None):
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": method, "params": params or {}}) + "\n")
        self.p.stdin.flush()

    def request(self, method, params):
        with self.lock:
            self.n += 1
            rid = self.n
            self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": rid, "method": method, "params": params}) + "\n")
            self.p.stdin.flush()
            while True:
                line = self.p.stdout.readline()
                if not line:
                    raise RuntimeError(f"MCP server exited during {method}")
                msg = json.loads(line)
                if msg.get("id") == rid:
                    if "error" in msg:
                        raise RuntimeError(f"{method}: {msg['error']}")
                    return msg["result"]

    def call(self, tool, args):
        r = self.request("tools/call", {"name": tool, "arguments": args})
        if r.get("isError"):
            raise RuntimeError(f"{tool}: {r.get('content')}")
        return r

    def close(self):
        try:
            self.p.stdin.close()
            self.p.wait(timeout=10)
        except Exception:
            self.p.kill()
