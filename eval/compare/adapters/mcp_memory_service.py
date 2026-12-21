"""mcp-memory-service (doobidoo/mcp-memory-service) in process, through the
MemoryService its MCP tools call: `store_memory` and `retrieve_memory`
(hybrid search: BM25 and all-MiniLM-L6-v2 vectors in SQLite-vec, its
defaults). Run under the virtualenv where the package is installed.

Each store is its own SQLite file. Memories are stored with the store name as
`conversation_id`, the documented way to save the turns of one conversation:
without it, a new memory too similar to a stored one is dropped as a
semantic duplicate. The dataset id goes into the metadata. Exact duplicate
texts are refused by the service and skipped (none of them is evidence).

Options: dir=<directory for the database files>
"""

import asyncio
import os

from .base import Adapter


class McpMemoryService(Adapter):
    def __init__(self, opts):
        from mcp_memory_service import __version__
        from mcp_memory_service.services.memory_service import MemoryService
        from mcp_memory_service.storage.sqlite_vec import SqliteVecMemoryStorage
        self._ver, self.Service, self.Storage = __version__, MemoryService, SqliteVecMemoryStorage
        self.dir = opts.get("dir", "./mms-stores")
        os.makedirs(self.dir, exist_ok=True)
        self.loop = asyncio.new_event_loop()

    def version(self):
        return self._ver

    def data_dir(self):
        return self.dir

    def run(self, coro):
        return self.loop.run_until_complete(coro)

    def open(self, name):
        st = self.Storage(os.path.join(self.dir, f"{name}.db"))
        self.run(st.initialize())
        return {"storage": st, "service": self.Service(st), "name": name}

    def add(self, store, memories):
        for m in memories:
            r = self.run(store["service"].store_memory(content=m["text"], conversation_id=store["name"],
                                                       metadata={"eval_id": m["id"]}))
            if not r.get("success"):
                if "Duplicate content" in str(r.get("error")):  # identical text already stored
                    continue
                raise RuntimeError(f"store_memory failed: {r}")

    def search(self, store, query, k):
        r = self.run(store["service"].retrieve_memories(query=query, n_results=k))
        out, seen = [], set()
        for m in r.get("memories", []):
            mid = (m.get("metadata") or {}).get("eval_id")
            if mid and mid not in seen:
                seen.add(mid)
                out.append((mid, m.get("similarity_score")))
        return out

    def close(self, store):
        self.run(store["storage"].close())


def make(opts):
    return McpMemoryService(opts)
