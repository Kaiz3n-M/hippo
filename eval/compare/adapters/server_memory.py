"""The reference MCP memory server (@modelcontextprotocol/server-memory), a
knowledge graph in a JSON-lines file, over MCP stdio. Each memory is one
entity (name: the dataset id, one observation: the text), saved with
`create_entities`; a query goes to `search_nodes`, which returns every entity
whose name, type or an observation contains the query string (case
insensitive), in stored order, with no ranking and no limit.

Options: cmd=<path to its dist/index.js>  dir=<directory for the graph files>
"""

import os

from .base import Adapter, McpStdio


class ServerMemory(Adapter):
    def __init__(self, opts):
        self.js, self.dir = opts["cmd"], opts.get("dir", "./server-memory-stores")
        os.makedirs(self.dir, exist_ok=True)
        self.mcp = None

    def version(self):
        import json
        pkg = os.path.join(os.path.dirname(os.path.dirname(self.js)), "package.json")
        return json.load(open(pkg))["version"]

    def pids(self):
        return [self.mcp.p.pid] if self.mcp else []

    def data_dir(self):
        return self.dir

    def open(self, name):
        env = dict(os.environ, MEMORY_FILE_PATH=os.path.join(os.path.abspath(self.dir), f"{name}.jsonl"))
        self.mcp = McpStdio(["node", self.js], env=env)
        return self.mcp

    def add(self, mcp, memories):
        for m in memories:
            mcp.call("create_entities", {"entities": [{"name": m["id"], "entityType": "memory",
                                                       "observations": [m["text"]]}]})

    def search(self, mcp, query, k):
        r = mcp.call("search_nodes", {"query": query})
        ents = (r.get("structuredContent") or {}).get("entities", [])
        return [(e["name"], None) for e in ents][:k]

    def close(self, mcp):
        mcp.close()
        self.mcp = None


def make(opts):
    return ServerMemory(opts)
