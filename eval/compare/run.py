#!/usr/bin/env python3
"""Run one memory system over a hippo bench dataset and record its ranking.

    python3 run.py --system mcp_memory_service --data lme_paper_100.json --out ranked.jsonl
    python3 run.py --system agentmemory --opt url=http://127.0.0.1:13111/agentmemory --data ...

Every namespace of the dataset becomes one isolated store (a project, a
database file or a graph file, whatever the system offers), holding that
namespace's memories and those of `global`, which is what hippo searches for a
query in that namespace. Memories are added in dataset order, one call per
memory through the system's own API, then each query is searched once with
k results. One JSON line per query:

    {"id", "ns", "kind", "expected", "ranked": [dataset memory ids], "scores": [...] or null, "ms"}

and a last line {"meta": {...}} with ingest time, query latency, disk and the
peak resident memory of the system's processes (sampled every 0.5 s).

The adapters live in adapters/<system>.py. Python adapters that import the
system run under that system's own virtualenv; the rest only need stdlib.
"""

import argparse
import hashlib
import importlib
import json
import os
import statistics
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


class RssSampler(threading.Thread):
    """Peak summed RSS of the given processes and all their descendants."""

    def __init__(self, pids_fn, every=0.5):
        super().__init__(daemon=True)
        self.pids_fn, self.every, self.peak_kb, self.stop = pids_fn, every, 0, threading.Event()

    def sample(self):
        roots = set(self.pids_fn())
        if not roots:
            return
        out = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,rss="], capture_output=True, text=True).stdout
        rows = [tuple(int(x) for x in line.split()) for line in out.splitlines() if line.strip()]
        kids = {}
        for pid, ppid, _ in rows:
            kids.setdefault(ppid, []).append(pid)
        seen, todo = set(), list(roots)
        while todo:
            p = todo.pop()
            if p not in seen:
                seen.add(p)
                todo += kids.get(p, [])
        self.peak_kb = max(self.peak_kb, sum(rss for pid, _, rss in rows if pid in seen))

    def run(self):
        while not self.stop.wait(self.every):
            try:
                self.sample()
            except Exception:
                pass


def du(paths):
    """Bytes under one or more comma-separated files or directories."""
    if not paths:
        return None
    total = 0
    for path in paths.split(","):
        if os.path.isfile(path):
            total += os.lstat(path).st_size
        total += du_dir(path)
    return total


def du_dir(path):
    total = 0
    for root, _, files in os.walk(path):
        for f in files:
            try:
                total += os.lstat(os.path.join(root, f)).st_size
            except OSError:
                pass
    return total


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--system", required=True, help="adapter module in adapters/")
    ap.add_argument("--opt", action="append", default=[], help="adapter option key=value (repeatable)")
    ap.add_argument("--data", required=True, help="hippo bench dataset json")
    ap.add_argument("--out", required=True)
    ap.add_argument("--k", type=int, default=20, help="results asked per query (default 20)")
    ap.add_argument("--limit-ns", type=int, default=0, help="only the first N namespaces (smoke tests)")
    ap.add_argument("--shard", default="", help="i/n: only every n-th namespace, from the i-th (parallel runs)")
    args = ap.parse_args()

    opts = dict(o.split("=", 1) for o in args.opt)
    adapter = importlib.import_module(f"adapters.{args.system}").make(opts)
    data = json.load(open(args.data, encoding="utf-8"))
    glob = [m for m in data["memories"] if m["namespace"] == "global"]
    by_ns = {}
    for m in data["memories"]:
        by_ns.setdefault(m["namespace"], []).append(m)
    spaces = []
    for q in data["queries"]:
        if q["namespace"] not in spaces:
            spaces.append(q["namespace"])
    if args.limit_ns:
        spaces = spaces[: args.limit_ns]
    if args.shard:
        i, n = (int(x) for x in args.shard.split("/"))
        spaces = spaces[i::n]

    tag = hashlib.sha1(data["name"].encode()).hexdigest()[:6]  # keeps datasets apart in one server
    sampler = RssSampler(adapter.pids)
    sampler.start()
    ingest_s, n_mem, lat, rows = 0.0, 0, [], []
    t_all = time.time()
    with open(args.out, "w", encoding="utf-8") as out:
        for i, ns in enumerate(spaces):
            mems = by_ns.get(ns, []) + ([] if ns == "global" else glob)
            store = adapter.open(f"{tag}-{ns}")
            t = time.time()
            adapter.add(store, mems)
            ingest_s += time.time() - t
            n_mem += len(mems)
            for q in (q for q in data["queries"] if q["namespace"] == ns):
                t = time.perf_counter()
                hits = adapter.search(store, q["q"], args.k)
                ms = (time.perf_counter() - t) * 1e3
                lat.append(ms)
                row = {"id": q.get("id"), "ns": ns, "kind": q["kind"], "expected": q["expected"],
                       "ranked": [h[0] for h in hits],
                       "scores": None if any(h[1] is None for h in hits) else [h[1] for h in hits],
                       "ms": round(ms, 2)}
                out.write(json.dumps(row, ensure_ascii=False) + "\n")
                rows.append(row)
            adapter.close(store)
            print(f"  [{args.system}] {i + 1}/{len(spaces)} namespaces, {n_mem} memories, "
                  f"ingest {ingest_s:.0f} s, {time.time() - t_all:.0f} s total", file=sys.stderr)
        sampler.sample()
        sampler.stop.set()
        meta = {
            "system": args.system, "opts": opts, "version": adapter.version(), "data": data["name"],
            "namespaces": len(spaces), "memories_ingested": n_mem, "queries": len(rows),
            "ingest_s": round(ingest_s, 1), "ingest_ms_per_memory": round(1e3 * ingest_s / max(n_mem, 1), 2),
            "query_ms_p50": round(statistics.median(lat), 2) if lat else None,
            "query_ms_p95": round(sorted(lat)[int(0.95 * (len(lat) - 1))], 2) if lat else None,
            "disk_bytes": du(adapter.data_dir()), "peak_rss_mb": round(sampler.peak_kb / 1024, 1),
            "wall_s": round(time.time() - t_all, 1),
        }
        out.write(json.dumps({"meta": meta}) + "\n")
    adapter.shutdown()
    print(json.dumps(meta), file=sys.stderr)


if __name__ == "__main__":
    main()
