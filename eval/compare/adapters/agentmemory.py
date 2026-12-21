"""agentmemory (rohitg00/agentmemory) through its REST API, as its own
evaluation adapter drives it (eval/runner/adapters/agentmemory.ts):
POST /remember with a project per store, POST /search.

Two ways to run it:

- against a daemon you started (see eval/compare/README.md):
    url=http://127.0.0.1:13111/agentmemory  secret=<file with the bearer token>
    data=<its --data-dir, for disk>  pgrep=<pattern matching its processes, for RAM>
- spawn=1: a fresh daemon per store, started and stopped here, as its own
  evaluation sandbox does (eval/runner/sandbox.ts). Every `remember` holds one
  global lock and compares the new memory with the stored ones, so a write
  gets slower as the store grows; one store per question keeps the large
  LongMemEval sets feasible.
    cli=<node_modules/@agentmemory/agentmemory/dist/cli.mjs>  iii=<iii engine binary>
    workers=<dir with the iii state and http workers>  root=<dir for the instances>  port=<first port>
"""

import os
import shutil
import signal
import subprocess
import time

from .base import Adapter, http_json


def descendants(pid):
    out = subprocess.run(["ps", "-A", "-o", "pid=,ppid="], capture_output=True, text=True).stdout
    kids = {}
    for line in out.splitlines():
        p, pp = (int(x) for x in line.split())
        kids.setdefault(pp, []).append(p)
    todo, seen = [pid], []
    while todo:
        p = todo.pop()
        seen.append(p)
        todo += kids.get(p, [])
    return seen


class AgentMemory(Adapter):
    def __init__(self, opts):
        self.opts = opts
        self.spawn = opts.get("spawn") == "1"
        self.url = opts.get("url", "http://127.0.0.1:13111/agentmemory")
        self.headers = {}
        if opts.get("secret"):
            self.headers["Authorization"] = "Bearer " + open(opts["secret"]).read().strip()
        self.dir, self.pat = opts.get("data"), opts.get("pgrep")
        self.live = []  # pids of the running instance (spawn mode)
        self.ver = None

    def version(self):
        return self.ver

    def pids(self):
        if self.spawn:
            return list(self.live)
        if not self.pat:
            return []
        out = subprocess.run(["pgrep", "-f", self.pat], capture_output=True, text=True).stdout
        return [int(p) for p in out.split()]

    def data_dir(self):
        return self.opts.get("root") if self.spawn else self.dir

    def _start(self, name):
        o = self.opts
        root = os.path.join(os.path.abspath(o["root"]), name)
        home = os.path.join(root, "home")
        os.makedirs(os.path.join(home, ".agentmemory", "bin"), exist_ok=True)
        shutil.copy(o["iii"], os.path.join(home, ".agentmemory", "bin", "iii"))
        port = int(o.get("port", 13200))
        env = {
            "PATH": os.pathsep.join([os.path.dirname(shutil.which("node")), os.path.join(home, ".agentmemory", "bin"),
                                     "/usr/bin", "/bin", "/usr/sbin"]),
            "HOME": home, "TMPDIR": os.environ.get("TMPDIR", "/tmp"), "CI": "1", "NO_COLOR": "1",
            "LANG": "C.UTF-8", "AGENTMEMORY_PROVIDER": "noop", "AGENTMEMORY_AUTO_COMPRESS": "false",
            "CONSOLIDATION_ENABLED": "false", "GRAPH_EXTRACTION_ENABLED": "false",
            "EMBEDDING_PROVIDER": o.get("embeddings", "local"), "AGENTMEMORY_WORKER_BIN_DIR": o["workers"],
            "HF_HOME": os.path.join(os.path.abspath(o["root"]), "hf"),
        }
        if env["EMBEDDING_PROVIDER"] == "none":
            del env["EMBEDDING_PROVIDER"]
        log = open(os.path.join(root, "daemon.log"), "a")
        p = subprocess.Popen(["node", o["cli"], "--port", str(port), "--data-dir", os.path.join(root, "state")],
                             cwd=root, env=env, stdout=log, stderr=log, start_new_session=True)
        url = f"http://127.0.0.1:{port}/agentmemory"
        for _ in range(600):
            try:
                live = http_json(url + "/livez", timeout=5)
                secret = os.path.join(home, ".agentmemory", "secret")
                headers = {"Authorization": "Bearer " + open(secret).read().strip()} if os.path.exists(secret) else {}
                http_json(url + "/health", headers=headers, timeout=5)
                break
            except Exception:
                time.sleep(0.5)
        else:
            raise RuntimeError(f"agentmemory did not start in {root}")
        state = os.path.join(home, ".agentmemory", "engine-state.json")
        import json
        compose = json.load(open(state)).get("composePid") if os.path.exists(state) else None
        self.live = [p.pid] + ([compose] if compose else [])
        self.ver = self.ver or subprocess.run(["node", o["cli"], "--version"], capture_output=True, text=True,
                                              env=env).stdout.strip()
        return {"url": url, "headers": headers, "proc": p}

    def _stop(self, inst):
        pids = []
        for root_pid in self.live:
            pids += descendants(root_pid)
        for sig in (signal.SIGTERM, signal.SIGKILL):
            for p in pids:
                try:
                    os.kill(p, sig)
                except ProcessLookupError:
                    pass
            time.sleep(1.5)
        self.live = []

    def open(self, name):
        store = {"project": "eval-" + name, "ids": {}}
        if self.spawn:
            store["inst"] = self._start(name)
            store["url"], store["headers"] = store["inst"]["url"], store["inst"]["headers"]
        else:
            store["url"], store["headers"] = self.url, self.headers
        return store

    def add(self, store, memories):
        for m in memories:
            r = http_json(store["url"] + "/remember", {"content": m["text"], "type": "fact", "project": store["project"],
                                                       "agentId": store["project"]}, store["headers"])
            store["ids"][r["memory"]["id"]] = m["id"]

    def search(self, store, query, k):
        r = http_json(store["url"] + "/search", {"query": query, "project": store["project"],
                                                 "agentId": store["project"], "limit": k, "format": "full"},
                      store["headers"])
        out, seen = [], set()
        for row in r.get("results") or []:
            oid = (row.get("observation") or {}).get("id") or row.get("obsId") or row.get("id")
            mid = store["ids"].get(oid)
            if mid is None or mid in seen:
                continue
            seen.add(mid)
            out.append((mid, row.get("combinedScore", row.get("score"))))
        return out[:k]

    def close(self, store):
        if self.spawn:
            self._stop(store["inst"])


def make(opts):
    return AgentMemory(opts)
