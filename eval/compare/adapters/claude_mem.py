"""claude-mem (thedotmack/claude-mem) through its local worker's HTTP API, the
endpoints behind its MCP tools: POST /api/memory/save (the `save_memory`
tool: an explicit note, stored as an observation, no LLM call) with a
project per store, and GET /api/search (the `search` tool: SQLite FTS5 and
all-MiniLM-L6-v2 vectors fused by reciprocal rank).

The search tool lists its matches newest first (orderBy date_desc, the only
orders its MCP schema offers); here they are asked in relevance order
(orderBy=relevance, which the worker supports), which can only help it on
the ranking metrics. The LLM observer that turns an agent's tool calls into
observations is not used: memories are saved as given.

Options: url=http://127.0.0.1:13777  data=<CLAUDE_MEM_DATA_DIR>  pgrep=<pattern>
"""

import subprocess
import time
import urllib.parse

from .base import Adapter, http_json


class ClaudeMem(Adapter):
    def __init__(self, opts):
        self.url = opts.get("url", "http://127.0.0.1:13777")
        self.dir, self.pat = opts.get("data"), opts.get("pgrep")
        self.order = opts.get("order", "relevance")

    def version(self):
        return http_json(self.url + "/api/health").get("version")

    def pids(self):
        if not self.pat:
            return []
        return [int(p) for p in subprocess.run(["pgrep", "-f", self.pat], capture_output=True, text=True).stdout.split()]

    def data_dir(self):
        return self.dir

    def open(self, name):
        return {"project": "eval-" + name, "ids": {}}

    def add(self, store, memories):
        for m in memories:
            r = http_json(self.url + "/api/memory/save", {"text": m["text"], "project": store["project"]})
            if not r.get("success"):
                raise RuntimeError(f"save failed: {r}")
            store["ids"].setdefault(r["id"], m["id"])
        # Vectors are written by a background indexer: wait until it has caught up
        # (on a busy machine this can take a long while; give up after 3 hours).
        for _ in range(3 * 3600 // 5):
            r = http_json(self.url + "/api/search?" + urllib.parse.urlencode(
                {"query": "status", "project": store["project"], "limit": 1}))
            ms = r.get("meaningSearch") or {}
            if ms.get("state") == "ready" and ms.get("indexed", 0) >= ms.get("total", 0):
                return
            time.sleep(5)
        raise RuntimeError(f"vector index did not catch up: {ms}")

    def search(self, store, query, k):
        q = {"query": query, "project": store["project"], "limit": k, "format": "json", "type": "observations"}
        if self.order:
            q["orderBy"] = self.order
        r = http_json(self.url + "/api/search?" + urllib.parse.urlencode(q))
        out = []
        for o in r.get("observations") or []:
            mid = store["ids"].get(o["id"])
            if mid is not None:
                out.append((mid, None))
        return out[:k]


def make(opts):
    return ClaudeMem(opts)
