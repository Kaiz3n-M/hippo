"""eval/closest/mms.py for a large store: the unrelated memories (ids `fill…`) are saved once and that store copied for
each namespace, whose own memories are then added. Same server, same calls, same OUT.json, plus the time per search.

    python3 eval/ask/theirs.py DATA.json OUT.json --home DIR [--base DIR/base1000]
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
from mms import Server  # noqa: E402


def save(s, mems, conversation):
    for m in mems:
        r = s.call("memory_store", content=m["text"], conversation_id=conversation)
        if "stored successfully" not in r and "uplicate" not in r:
            sys.exit(f"{m['id']} not stored: {r}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("out")
    ap.add_argument("--home", required=True)
    ap.add_argument("--base", help="keep the store of unrelated memories here, and use it if it is there")
    a = ap.parse_args()
    home = os.path.abspath(a.home)
    data = json.load(open(a.data, encoding="utf-8"))
    fill = [m for m in data["memories"] if m["id"].startswith("fill")]
    base = os.path.abspath(a.base) if a.base else os.path.join(home, "stores", os.path.basename(a.out), "base")
    if not os.path.exists(os.path.join(base, "done")):
        shutil.rmtree(base, ignore_errors=True)
        os.makedirs(base)
        s, t = Server(home, base), time.time()
        save(s, fill, "fill")
        s.close()
        open(os.path.join(base, "done"), "w").close()
        print(f"{len(fill)} unrelated memories saved in {time.time() - t:.0f} s", flush=True)
    replies, ms, tool, info = [None] * len(data["queries"]), [], None, None
    for ns in sorted({q["namespace"] for q in data["queries"]}):
        store = os.path.join(home, "stores", os.path.basename(a.out), ns)
        shutil.rmtree(store, ignore_errors=True)
        shutil.copytree(base, store)
        s = Server(home, store)
        info, tool = s.info, s.tools["memory_search"]["description"]
        save(s, [m for m in data["memories"] if m["namespace"] in (ns, "global") and not m["id"].startswith("fill")], ns)
        for n, q in enumerate(data["queries"]):
            if q["namespace"] == ns:
                t = time.perf_counter()
                replies[n] = s.call("memory_search", query=q["q"])
                ms.append(1e3 * (time.perf_counter() - t))
        s.close()
        shutil.rmtree(store)
    json.dump({"server": info, "tool": tool, "replies": replies, "ms": ms}, open(a.out, "w", encoding="utf-8"), indent=0)
    print(f"{len(replies)} replies, {statistics.mean(len(r) / 4 for r in replies):.0f} tokens on average, median {statistics.median(ms):.0f} ms")


if __name__ == "__main__":
    main()
