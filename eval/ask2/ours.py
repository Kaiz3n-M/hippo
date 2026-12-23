"""What an agent gets from hippo: its own MCP server over stdio, memories saved with `remember`, each question put to
`recall` with nothing but the query. The counterpart of eval/closest/mms.py and eval/ask/theirs.py, with the same OUT.json.

    python3 eval/ask2/ours.py DATA.json OUT.json --hippo BIN --home DIR [--stores DIR] [--fill global]

One store per namespace asked in, holding that namespace's memories, the global ones and, saved as the project's own, the
unrelated ones (ids `fill…`); --fill global saves those as personal. --stores keeps the stores and uses them again if they
are there. DIR/hippo/models holds hippo's models. Nothing of the user's is read. Stdlib only.
"""
import argparse
import json
import os
import shutil
import statistics
import subprocess
import tempfile
import time


class Server:
    def __init__(self, hippo, home, db, ns, extra=()):
        self.cwd = tempfile.mkdtemp(prefix="hippo-ours-")
        env = {"PATH": "/usr/bin:/bin", "HOME": f"{home}/home", "HIPPO_HOME": f"{home}/hippo", "CLAUDE_CONFIG_DIR": f"{home}/claude",
               "HIPPO_DB": db, "RAYON_NUM_THREADS": "4", "VECLIB_MAXIMUM_THREADS": "4", **dict(e.split("=", 1) for e in extra)}
        self.p = subprocess.Popen([os.path.abspath(hippo), "serve", "--namespace", ns], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL, text=True, env=env, cwd=self.cwd)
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
            r = json.loads(line)
            if r.get("id") == self.n:
                if "error" in r:
                    raise SystemExit(f"{method} {params}: {r['error']}")
                return r["result"]
        raise SystemExit("the server stopped")

    def call(self, name, **args):
        r = self.rq("tools/call", {"name": name, "arguments": {k: v for k, v in args.items() if v is not None}})
        return "\n".join(c["text"] for c in r["content"] if c["type"] == "text")

    def close(self):
        self.p.stdin.close()
        self.p.wait(60)
        shutil.rmtree(self.cwd, ignore_errors=True)


def fill_store(a, data, ns, db):
    s, t, odd = Server(a.hippo, a.home, db, ns), time.time(), []
    mems = [m for m in data["memories"] if m["id"].startswith("fill") or m["namespace"] in (ns, "global")]
    for m in mems:
        to = ("global" if a.fill == "global" else ns) if m["id"].startswith("fill") else m["namespace"]
        r = s.call("remember", text=m["text"], key=m.get("key"), namespace=to)
        if not r.startswith("saved #"):
            odd.append(f"{m['id']}: {r[:150]}")
    s.close()
    print(f"{ns}: {len(mems)} memories saved in {time.time() - t:.0f} s" + "".join(f"\n  {o}" for o in odd), flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("out")
    ap.add_argument("--hippo", required=True)
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--stores", type=os.path.abspath)
    ap.add_argument("--fill", choices=["own", "global"], default="own")
    ap.add_argument("--env", action="append", default=[])
    a = ap.parse_args()
    data = json.load(open(a.data, encoding="utf-8"))
    stores = a.stores or os.path.abspath(a.out) + ".stores"
    os.makedirs(stores, exist_ok=True)
    replies, ms, tool, info = [None] * len(data["queries"]), [], None, None
    for ns in sorted({q["namespace"] for q in data["queries"]}):
        db, done = f"{stores}/{ns}.db", f"{stores}/{ns}.done"
        if not os.path.exists(done):
            fill_store(a, data, ns, db)
            open(done, "w").close()
        s = Server(a.hippo, a.home, db, ns, a.env)
        info, tool = s.info, s.tools["recall"]["description"]
        s.call("recall", query="warm up")
        for n, q in enumerate(data["queries"]):
            if q["namespace"] == ns:
                t = time.perf_counter()
                replies[n] = s.call("recall", query=q["q"])
                ms.append(1e3 * (time.perf_counter() - t))
        s.close()
    json.dump({"server": info, "tool": tool, "replies": replies, "ms": ms}, open(a.out, "w", encoding="utf-8"), indent=0)
    if not a.stores:
        shutil.rmtree(stores)
    print(f"{info}; {len(replies)} replies, {statistics.mean(len(r) / 4 for r in replies):.0f} tokens on average, "
          f"median {statistics.median(ms):.0f} ms")


if __name__ == "__main__":
    main()
