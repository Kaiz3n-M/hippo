"""What an agent gets from ai-memory's own MCP server (`ai-memory serve --transport http`), in the form of eval/ask2/theirs.py.

    python3 eval/rivals/aimemory.py DATA.json OUT.json --bin BIN --data DIR --models DIR [--rerank] [--personal profile|project] [--title]

One project per namespace asked in: the unrelated memories first, then its own in the order of the file. As its instructions say: a
memory with a key is the page `notes/KEY.md`, so a later one under the same key replaces it, and `workspace` and `project` are given
with each call. Personal memories go to its cross-project profile (`scope: "profile"`), or into each project with the tag `personal`.
--title starts each page with a `# Title` line, the memory's first words. `memory_query` is asked with the question alone.

It cuts longer pages to snippets and has `memory_read_page` for the rest. An agent would have to choose which to read; here every page
it found is shown whole, which can only help it. `served` keeps what it sent, by which its tokens are counted. Pages found under
`raw_hits` do not occur, as nothing is captured. No LLM is configured. Stdlib only.
"""
import argparse
import atexit
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import time
import urllib.request

PORT = 18761


class Server:
    def __init__(self, bin_, data, home, rerank):
        env = {"PATH": "/usr/bin:/bin", "HOME": home, "CLAUDE_CONFIG_DIR": home + "/.claude", "RUST_LOG": "warn"}
        env |= {"AI_MEMORY_RERANKER": "local"} if rerank else {}
        self.data, self.log = data, open(data + ".log", "a")
        self.p = subprocess.Popen([bin_, "serve", "--transport", "http", "--bind", f"127.0.0.1:{PORT}", "--data-dir", data], env=env,
                                  stdout=self.log, stderr=self.log)
        atexit.register(self.p.kill)
        for _ in range(120):
            try:
                self.info = self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
                break
            except OSError:
                time.sleep(0.5)
        self.tools = {t["name"]: t for t in self.rpc("tools/list", {})["tools"]}

    def rpc(self, method, params):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
        r = urllib.request.Request(f"http://127.0.0.1:{PORT}/mcp", body, {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"})
        t = urllib.request.urlopen(r, timeout=300).read().decode()
        r = json.loads(t if t.startswith("{") else [x[5:] for x in t.splitlines() if x.startswith("data:") and x[5:].strip()][-1])
        if "error" in r or r["result"].get("isError"):
            raise SystemExit(f"{method} {str(params)[:300]}: {str(r)[:600]}")
        return r["result"]

    def call(self, tool, **a):
        return self.rpc("tools/call", {"name": tool, "arguments": a})["content"][0]["text"]

    def pages(self):
        c = sqlite3.connect(f"file:{self.data}/db/memory.sqlite?mode=ro", uri=True, timeout=60)
        try:
            return c.execute("select count(*) from page_embeddings").fetchone()[0]
        finally:
            c.close()

    def close(self):
        self.p.terminate()
        self.p.wait(60)


def fill(s, a, data):
    names = sorted({q["namespace"] for q in data["queries"]})
    body = {}

    def page(m, path, tags=()):
        t = m["text"]
        head = " ".join(t.split())
        head = head if len(head) <= 80 else head[:80].rsplit(" ", 1)[0]
        return {"path": path, "body": f"# {head}\n\n{t}" if a.title else t, **({"tags": list(tags)} if tags else {})}

    def path(m):
        return f"notes/{re.sub(r'[^a-z0-9/._-]+', '-', m['key'].lower())}.md" if m.get("key") else f"notes/{m['id']}.md"

    n, own = 0, [m for m in data["memories"] if m["namespace_"] == "global"]
    if a.personal == "profile":
        for m in own:
            r = json.loads(s.call("memory_write_page", scope="profile", **page(m, path(m))))
            body["global", r["path"]] = m["text"]
    for ns in names:
        mems = [m for m in data["memories"] if m["namespace_"] in ("", ns) or (a.personal == "project" and m["namespace_"] == "global")]
        todo, seen = [], {}
        for i, m in enumerate(mems):
            p = page(m, path(m) if m["namespace_"] != "global" else path(m).replace("notes/", "notes/personal/"), ["personal"] if m["namespace_"] == "global" else ())
            body[ns, p["path"]] = m["text"]
            if i == 0 or p["path"] in seen:  # the first makes the project; an update replaces its page
                if todo:
                    s.call("memory_write_pages_batch", workspace="eval", project=ns, pages=todo)
                    todo = []
                s.call("memory_write_page", workspace="eval", project=ns, **p)
            else:
                todo.append({**p, "create_only": True})
            seen[p["path"]] = 1
            if len(todo) == 50 or (todo and i == len(mems) - 1):
                s.call("memory_write_pages_batch", workspace="eval", project=ns, pages=todo)
                todo = []
        n += len(seen)
        print(f"{ns}: {len(mems)} memories, {len(seen)} pages", flush=True)
    n += len(own) if a.personal == "profile" else 0
    t = time.time()
    while s.pages() < n:
        if time.time() - t > 3600:
            raise SystemExit(f"{s.pages()} of {n} pages have a vector")
        time.sleep(1)
    return body


def main():
    ap = argparse.ArgumentParser()
    for x in ("data", "out"):
        ap.add_argument(x)
    ap.add_argument("--bin", required=True, type=os.path.abspath)
    ap.add_argument("--data", dest="dir", required=True, type=os.path.abspath)
    ap.add_argument("--models", required=True)
    ap.add_argument("--rerank", action="store_true")
    ap.add_argument("--title", action="store_true")
    ap.add_argument("--personal", choices=["profile", "project"], default="profile")
    a = ap.parse_args()
    data = json.load(open(a.data, encoding="utf-8"))
    for m in data["memories"]:
        m["namespace_"] = "" if m["id"].startswith("fill") else m["namespace"]
    home = a.dir + ".home"
    os.makedirs(home, exist_ok=True)
    if not os.path.exists(a.dir + ".pages"):
        shutil.rmtree(a.dir, ignore_errors=True)
        os.makedirs(a.dir)
        shutil.copytree(a.models, a.dir + "/models")
        s = Server(a.bin, a.dir, home, False)
        body = fill(s, a, data)
        s.close()
        json.dump([[*k, v] for k, v in body.items()], open(a.dir + ".pages", "w"))
    body = {(ns, p): t for ns, p, t in json.load(open(a.dir + ".pages"))}
    s = Server(a.bin, a.dir, home, a.rerank)
    s.call("memory_query", query="warm up", workspace="eval", project=data["queries"][0]["namespace"])
    replies, served, ms = [], [], []
    for q in data["queries"]:
        t = time.perf_counter()
        r = s.call("memory_query", query=q["q"], workspace="eval", project=q["namespace"])
        ms.append(1e3 * (time.perf_counter() - t))
        served.append(r)
        r = json.loads(r)
        for part, hits in r.items():
            for h in hits if isinstance(hits, list) else ():
                whole = body.get((q["namespace"], h.get("path"))) or body.get(("global", h.get("path")))
                if whole is None and not h.get("path", "").startswith("_"):  # `_lint/report.md` is one it writes itself
                    raise SystemExit(f"unknown page {part} {h}")
                h["snippet"] = whole or h["snippet"]
        replies.append(json.dumps(r, indent=2, ensure_ascii=False))
    json.dump({"server": s.info["serverInfo"], "tool": s.tools["memory_query"]["description"], "replies": replies, "served": served, "ms": ms},
              open(a.out, "w", encoding="utf-8"), indent=0)
    s.close()
    ids = {m["id"]: m["text"] for m in data["memories"]}
    ans = [(n, q) for n, q in enumerate(data["queries"]) if q["expected"]]
    esc = lambda t: json.dumps(t, ensure_ascii=False)[1:-1]
    held = [any(esc(ids[e]) in replies[n] for e in q["expected"]) for n, q in ans]
    own = [h for h, (n, q) in zip(held, ans) if any(m["id"] in q["expected"] and m["namespace_"] == "global" for m in data["memories"])]
    print(f"{s.info['serverInfo']}; expected memory in {sum(held)} of {len(ans)} replies ({sum(own)} of {len(own)} personal); served "
          f"{statistics.mean(len(r) / 4 for r in served):.0f} tokens, whole {statistics.mean(len(r) / 4 for r in replies):.0f}, median {statistics.median(ms):.0f} ms", flush=True)


if __name__ == "__main__":
    main()
