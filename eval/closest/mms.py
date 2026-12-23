"""What an agent gets from mcp-memory-service: its own MCP server over stdio (`memory server`), memories saved
with `memory_store`, each question put to `memory_search` with nothing but the query, so with its defaults.

    python3 eval/closest/mms.py DATA.json OUT.json --home DIR     # DIR holds .venv and home, see README.md

One store per namespace with that namespace's memories and the global ones, as in eval/compare: hippo's scoping,
which mcp-memory-service would otherwise have to do without. `conversation_id` keeps it from dropping a memory as
a near-duplicate. OUT.json: the tool's description and, per question, the reply word for word. Stdlib only.
"""
import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys


class Server:
    def __init__(self, home, store, **more):
        h = os.path.join(home, "home")
        self.err = os.path.join(store, "stderr.log")
        env = {"PATH": "/usr/bin:/bin", "HOME": h, "XDG_CACHE_HOME": f"{h}/.cache", "XDG_CONFIG_HOME": f"{h}/.config",
               "XDG_DATA_HOME": f"{h}/.local/share", "MCP_MEMORY_STORAGE_BACKEND": "sqlite_vec",
               "MCP_MEMORY_SQLITE_PATH": f"{store}/memories.db", "MCP_MEMORY_BASE_DIR": store,
               "MCP_MEMORY_ONNX_ALLOW_DOWNLOAD": "0", "HF_HUB_OFFLINE": "1", "OMP_NUM_THREADS": "4", **more}
        self.p = subprocess.Popen([os.path.join(home, ".venv/bin/memory"), "server"], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=open(self.err, "w"), text=True, env=env, cwd=store)
        self.n = 0
        self.info = self.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                           "clientInfo": {"name": "eval", "version": "0"}})["serverInfo"]
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.tools = {t["name"]: t for t in self.rq("tools/list", {})["tools"]}

    def rq(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while line := self.p.stdout.readline():
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("id") == self.n:
                return r["result"]
        sys.exit(f"the server stopped; see {self.err}")

    def call(self, name, **args):
        r = self.rq("tools/call", {"name": name, "arguments": args})
        return "\n".join(c["text"] for c in r["content"] if c["type"] == "text")

    def close(self):
        self.p.stdin.close()
        self.p.wait(30)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("out")
    ap.add_argument("--home", required=True)
    a = ap.parse_args()
    home = os.path.abspath(a.home)
    data = json.load(open(a.data, encoding="utf-8"))
    replies, tool, info = [None] * len(data["queries"]), None, None
    for ns in sorted({q["namespace"] for q in data["queries"]}):
        store = os.path.join(home, "stores", os.path.basename(a.out), ns)
        shutil.rmtree(store, ignore_errors=True)
        os.makedirs(store)
        s = Server(home, store)
        info, tool = s.info, s.tools["memory_search"]["description"]
        mems = [m for m in data["memories"] if m["namespace"] in (ns, "global")]
        for m in mems:
            r = s.call("memory_store", content=m["text"], conversation_id=ns)
            if "uplicate" in r:  # the same text twice in one store
                print(f"{ns}/{m['id']}: refused as a duplicate")
            elif "stored successfully" not in r:
                sys.exit(f"{ns}/{m['id']} not stored: {r}")
        for n, q in enumerate(data["queries"]):
            if q["namespace"] == ns:
                replies[n] = s.call("memory_search", query=q["q"])
        s.close()
        print(f"{ns}: {len(mems)} memories stored")
    json.dump({"server": info, "tool": tool, "replies": replies}, open(a.out, "w", encoding="utf-8"), indent=0)
    print(f"{info}; {len(replies)} replies, {statistics.mean(len(r) / 4 for r in replies):.0f} tokens on average")


if __name__ == "__main__":
    main()
