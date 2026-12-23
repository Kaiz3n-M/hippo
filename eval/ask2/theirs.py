"""eval/ask/theirs.py with the keys: what an agent gets from mcp-memory-service's own MCP server.

    python3 eval/ask2/theirs.py DATA.json OUT.json --home DIR [--bases DIR] [--keys tag|text|none]

mcp-memory-service has no keys. Its field for a label is the tag, so a memory's key is saved as its tag and printed in its
replies; --keys text puts it before the text instead, as hippo prints it. In every store the unrelated memories are saved
first, then the set's own in the order of the file. The rest is as in eval/closest/mms.py. Stdlib only.
"""
import argparse
import json
import os
import pathlib
import shutil
import statistics
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
import mms  # noqa: E402


class Server(mms.Server):
    """Its model on the CPU, as in eval/compare: through CoreML it now and then fails to load, and the server then searches
    with hashes instead, saying so only in its log. That would not be the tool, so it stops the run."""

    def __init__(self, home, store):
        super().__init__(home, store, MCP_MEMORY_ONNX_PROVIDERS="CPUExecutionProvider")

    def close(self):
        super().close()
        if "hash embeddings" in open(self.err, encoding="utf-8").read():
            sys.exit(f"no embedding model, see {self.err}; onnx_models goes in DIR/home/.cache/mcp_memory")


def save(s, mems, conversation, keys):
    for m in mems:
        k = m.get("key")
        tags = {"metadata": {"tags": k}} if k and keys == "tag" else {}
        r = s.call("memory_store", content=f"[{k}] {m['text']}" if k and keys == "text" else m["text"], conversation_id=conversation, **tags)
        if "stored successfully" not in r and "uplicate" not in r:
            sys.exit(f"{m['id']} not stored: {r}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("out")
    ap.add_argument("--home", required=True)
    ap.add_argument("--bases", help="keep the stores of unrelated memories here, and use them if they are there")
    ap.add_argument("--keys", choices=["tag", "text", "none"], default="tag")
    a = ap.parse_args()
    home, data = os.path.abspath(a.home), json.load(open(a.data, encoding="utf-8"))
    work = os.path.join(home, "stores", os.path.basename(a.out))
    fill = [m for m in data["memories"] if m["id"].startswith("fill")]
    base = os.path.join(os.path.abspath(a.bases), str(len(fill))) if a.bases else os.path.join(work, "base")
    if not os.path.exists(os.path.join(base, "done")):
        shutil.rmtree(base, ignore_errors=True)
        os.makedirs(base)
        s, t = Server(home, base), time.time()
        save(s, fill, "fill", a.keys)
        s.close()
        open(os.path.join(base, "done"), "w").close()
        print(f"{len(fill)} unrelated memories saved in {time.time() - t:.0f} s", flush=True)
    replies, ms, tool, info = [None] * len(data["queries"]), [], None, None
    for ns in sorted({q["namespace"] for q in data["queries"]}):
        store = os.path.join(work, ns)
        shutil.rmtree(store, ignore_errors=True)
        shutil.copytree(base, store)
        s = Server(home, store)
        info, tool = s.info, s.tools["memory_search"]["description"]
        save(s, [m for m in data["memories"] if not m["id"].startswith("fill") and m["namespace"] in (ns, "global")], ns, a.keys)
        for n, q in enumerate(data["queries"]):
            if q["namespace"] == ns:
                t = time.perf_counter()
                replies[n] = s.call("memory_search", query=q["q"])
                ms.append(1e3 * (time.perf_counter() - t))
        s.close()
        shutil.rmtree(store)
    shutil.rmtree(work, ignore_errors=True)
    json.dump({"server": info, "tool": tool, "replies": replies, "ms": ms}, open(a.out, "w", encoding="utf-8"), indent=0)
    print(f"{info}; {len(replies)} replies, {statistics.mean(len(r) / 4 for r in replies):.0f} tokens on average, median {statistics.median(ms):.0f} ms")


if __name__ == "__main__":
    main()
