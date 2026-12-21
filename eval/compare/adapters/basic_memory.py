"""basic-memory (basicmachines-co/basic-memory) over its MCP server on stdio
(`basic-memory mcp`): `bm_write` saves each memory as a Markdown note,
`bm_search` searches with its default mode (hybrid: SQLite full text and
bge-small-en-v1.5 vectors through FastEmbed, with its default similarity
floor of 0.55), page size k. One project; each store is a folder, and a
search is limited to it with `path`. Run under the virtualenv where the
package is installed (its Python must allow SQLite extensions, or semantic
search is silently off).

Options: bin=<path to the basic-memory executable>  notes=<project folder>
"""

import json
import os
import subprocess

from .base import Adapter, McpStdio


def safe(s):
    return "".join(c if c.isalnum() or c in "-_" else "_" for c in s)


class BasicMemory(Adapter):
    def __init__(self, opts):
        self.bin, self.notes = opts["bin"], os.path.abspath(opts.get("notes", "./bm-notes"))
        self.project = opts.get("project", "eval")
        self.mcp = McpStdio([self.bin, "mcp"], env=dict(os.environ))
        r = self.mcp.call("bm_project_create", {"name": self.project, "path": self.notes, "output_format": "json"})
        self.dbdir = opts.get("db")

    def version(self):
        return subprocess.run([self.bin, "--version"], capture_output=True, text=True).stdout.strip()

    def pids(self):
        return [self.mcp.p.pid]

    def data_dir(self):
        return ",".join(p for p in (self.notes, self.dbdir) if p)

    def open(self, name):
        return {"dir": safe(name), "ids": {}}

    def add(self, store, memories):
        for m in memories:
            r = self.mcp.call("bm_write", {"identifier": f"{store['dir']}/{safe(m['id'])}.md", "title": m["id"],
                                           "content": m["text"], "project": self.project, "output_format": "json"})
            d = json.loads(r["content"][0]["text"])
            store["ids"][d["permalink"]] = m["id"]

    def search(self, store, query, k):
        r = self.mcp.call("bm_search", {"query": query, "project": self.project, "path": store["dir"],
                                        "output_format": "json", "page_size": k})
        d = json.loads(r["content"][0]["text"])
        out = []
        for x in d.get("results", []):
            mid = store["ids"].get(x.get("permalink"))
            if mid and mid not in [o[0] for o in out]:
                out.append((mid, x.get("score")))
        return out[:k]

    def shutdown(self):
        self.mcp.close()


def make(opts):
    return BasicMemory(opts)
