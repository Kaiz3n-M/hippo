"""Do two builds give an agent the same replies, and how long does each take? Stored `recall` calls (`calls` in an OUT.json of eval/also/calls.py)
go to one server per build, call by call in random order, each server on its own copy of the store.

    python3 ab.py SET.json CALLS.json STORES OUT.json --home DIR --bin old=PATH --bin new=PATH [--rounds N] [--every N] [--no-also] [--env NAME=VALUE]

The first build fills the stores, once. A round starts new servers, because the reranker keeps the scores of a question it has seen. DIR/hippo/models
holds the models. Stdlib only.
"""
import argparse
import importlib.util
import json
import os
import pathlib
import random
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

E = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(E / "ask2"))
spec = importlib.util.spec_from_file_location("wide", E / "recall3" / "ours.py")
wide = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wide)
import ours  # noqa: E402

LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")


def wait(db):
    while True:
        c = sqlite3.connect(db, timeout=30)
        n = c.execute(LACKING).fetchone()[0]
        c.close()
        if not n:
            return time.sleep(1)
        time.sleep(0.5)


wide.wait = wait
ap = argparse.ArgumentParser()
for x in ("data", "calls", "stores", "out"):
    ap.add_argument(x)
ap.add_argument("--home", required=True, type=os.path.abspath)
ap.add_argument("--bin", action="append", required=True)
ap.add_argument("--rounds", type=int, default=1)
ap.add_argument("--every", type=int, default=1)
ap.add_argument("--no-also", action="store_true")
ap.add_argument("--env", action="append", default=[])
a = ap.parse_args()
data = json.load(open(a.data, encoding="utf-8"))
qs, calls = data["queries"], json.load(open(a.calls, encoding="utf-8"))["calls"]
if a.no_also:
    calls = [c and {k: v for k, v in c.items() if k != "also"} for c in calls]
bins, stores = dict(b.split("=", 1) for b in a.bin), os.path.abspath(a.stores)
base = next(iter(bins))
replies, ms, start, rss = ({b: {} for b in bins} for _ in range(4))
rnd = random.Random(1)


def ask(s, call):
    s.n += 1
    s.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": s.n, "method": "tools/call", "params": {"name": "recall", "arguments": call}}) + "\n")
    s.p.stdin.flush()
    while True:
        r = json.loads(s.p.stdout.readline())
        if r.get("id") == s.n:
            return json.dumps(r.get("result", r.get("error")))


for ns in sorted({q["namespace"] for q in qs}):
    todo = [n for n, q in enumerate(qs) if q["namespace"] == ns and calls[n]][:: a.every]
    db = f"{stores}/{ns}.db"
    if todo and not os.path.exists(db + ".done"):
        shutil.rmtree(db + "-index", ignore_errors=True)
        for x in ("", "-wal", "-shm"):
            pathlib.Path(db + x).unlink(missing_ok=True)
        os.makedirs(stores, exist_ok=True)
        ours.fill_store(argparse.Namespace(hippo=bins[base], home=a.home, fill="own"), data, ns, db)
        s = wide.Server(bins[base], a.home, db, ns)
        s.call("recall", query="warm up")
        s.close()
        open(db + ".done", "w").close()
    for r in range(a.rounds if todo else 0):
        up = {}
        for b, path in bins.items():
            d = f"{stores}/run-{b}"
            shutil.rmtree(d, ignore_errors=True)
            os.makedirs(d)
            shutil.copy(db, d + "/s.db")
            t = time.perf_counter()
            up[b] = wide.Server(path, a.home, d + "/s.db", ns, a.env)
            start[b][ns, r] = 1e3 * (time.perf_counter() - t)
            up[b].call("recall", query="warm up")
        for n in todo:
            for b in rnd.sample(list(bins), len(bins)):
                t = time.perf_counter()
                x = ask(up[b], calls[n])
                ms[b].setdefault(n, []).append(1e3 * (time.perf_counter() - t))
                if replies[b].setdefault(n, x) != x:
                    print(f"{b}: another reply to call {n} in round {r + 1}")
        for b, s in up.items():
            rss[b][ns, r] = int(subprocess.run(["ps", "-o", "rss=", "-p", str(s.p.pid)], capture_output=True, text=True).stdout) / 1024
            s.close()
            shutil.rmtree(f"{stores}/run-{b}")
json.dump({"replies": replies, "ms": ms}, open(a.out, "w", encoding="utf-8"))
for b in bins:
    each = sorted(x for v in ms[b].values() for x in v)
    print(f"{b}: {len(ms[b])} calls, median {statistics.median(each):.1f} ms, 95th percentile {each[int(0.95 * len(each))]:.0f}; "
          f"replies other than {base}'s: {sum(x != replies[base][n] for n, x in replies[b].items())}; "
          f"start {statistics.median(start[b].values()):.0f} ms, resident {statistics.median(rss[b].values()):.0f} MB")
