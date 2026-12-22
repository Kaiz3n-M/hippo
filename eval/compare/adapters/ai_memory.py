"""ai-memory (akitaonrails/ai-memory) through its MCP tools over local HTTP
(`ai-memory serve --transport http`, what its setup runs as a service): one
page per memory with `memory_write_page`, one project per store, searched
with `memory_query`. No LLM provider is configured, which is its default.

Pages get opaque paths (`notes/m12.md`), so the dataset's ids cannot match a
query: ai-memory indexes paths. Its tool asks for a `# Title` line. With
title=1 the memory's first words become one (cut at 80 characters); without
it the title is the file name.

`explain` is on to read scores; it does not change the ranking. Its response
rank fuses positions (RRF) and says nothing about relevance, so for a
threshold use score=cosine, the best cosine similarity among the hits (given
to every hit: a floor on it silences the whole reply), or, on a server with
AI_MEMORY_RERANKER=local, score=rerank, the calibrated relevance that its own
`min_relevance` setting filters on.

Options: url=http://127.0.0.1:18761  data=<AI_MEMORY_DATA_DIR>  pid=<server pid>
         score=rank|cosine|rerank  title=0|1  vectors=1 (wait for them; needs data)
         batch=N (write with memory_write_pages_batch, one git commit per N pages:
         the same pages and ranking, faster on large sets)
         reuse=1 (the pages are already in the data directory: only search)
"""

import json
import os
import sqlite3
import time

from .base import Adapter, http_json

WORKSPACE = "eval"


class AiMemory(Adapter):
    def __init__(self, opts):
        self.url = opts.get("url", "http://127.0.0.1:18761")
        self.dir, self.pid = opts.get("data"), opts.get("pid")
        self.score, self.title = opts.get("score", "rank"), opts.get("title") == "1"
        self.vectors, self.reuse = opts.get("vectors") == "1", opts.get("reuse") == "1"
        self.batch, self.unscored = int(opts.get("batch", 0)), 0

    def rpc(self, method, params):
        r = http_json(self.url + "/mcp", {"jsonrpc": "2.0", "id": 1, "method": method, "params": params},
                      headers={"Accept": "application/json, text/event-stream"})
        if "error" in r or r["result"].get("isError"):
            raise RuntimeError(f"{method} {params.get('name')}: {r}")
        return r["result"]

    def call(self, tool, args):
        return json.loads(self.rpc("tools/call", {"name": tool, "arguments": args})["content"][0]["text"])

    def version(self):
        info = self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                       "clientInfo": {"name": "hippo-compare", "version": "0"}})
        return info["serverInfo"]["version"]

    def pids(self):
        return [int(self.pid)] if self.pid else []

    def data_dir(self):
        # the store, not the downloaded models or logs
        return ",".join(os.path.join(self.dir, d) for d in ("db", "wiki")) if self.dir else None

    def open(self, name):
        return {"project": name.lower(), "ids": {}}

    def add(self, store, memories):
        pages, todo = set(), []
        for i, m in enumerate(memories):
            path = f"notes/m{i}.md"
            store["ids"][path] = m["id"]
            if self.reuse:
                continue
            body = m["text"]
            if self.title:
                head = " ".join(body.split())
                body = f"# {head if len(head) <= 80 else head[:80].rsplit(' ', 1)[0]}\n\n{body}"
            if self.batch and i:  # the first page creates the project
                todo.append({"path": path, "body": body, "create_only": True})
                continue
            pages.add(self.call("memory_write_page", {"path": path, "body": body, "workspace": WORKSPACE,
                                                      "project": store["project"]})["page_id"])
        for i in range(0, len(todo), self.batch or 1):
            r = self.call("memory_write_pages_batch", {"workspace": WORKSPACE, "project": store["project"],
                                                       "pages": todo[i:i + self.batch]})
            pages |= {p["page_id"] for p in r["pages"]}
        if self.vectors and pages:
            self.wait_for_vectors(pages)

    def wait_for_vectors(self, pages):
        want = {p.replace("-", "").lower() for p in pages}
        for _ in range(3600):
            db = sqlite3.connect(f"file:{self.dir}/db/memory.sqlite?mode=ro", uri=True, timeout=60)
            have = {(x.hex() if isinstance(x, bytes) else x.replace("-", "").lower())
                    for (x,) in db.execute("select page_id from page_embeddings")}
            db.close()
            if want <= have:
                return
            time.sleep(1)
        raise RuntimeError(f"{len(want - have)} pages have no vector")

    def search(self, store, query, k):
        r = self.call("memory_query", {"query": query, "workspace": WORKSPACE, "project": store["project"],
                                       "limit": k, "explain": True})
        hits = r.get("hits", [])
        det = [h.get("score_details") or {} for h in hits]
        if self.score == "rerank":
            scores = [d.get("rerank_score") for d in det]
            if None in scores:
                self.unscored += 1  # the reranker timed out and the fused order came back
                print(f"  not reranked: {self.unscored}", flush=True)
                scores = [-1.0 if s is None else s for s in scores]
        elif self.score == "cosine":
            scores = [max((d["cosine"] for d in det if d.get("cosine") is not None), default=0.0)] * len(hits)
        else:
            scores = [-h["rank"] for h in hits]
        return [(store["ids"][h["path"]], s) for h, s in zip(hits, scores)][:k]


def make(opts):
    return AiMemory(opts)
