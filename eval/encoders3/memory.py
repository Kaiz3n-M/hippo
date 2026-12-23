"""Memory of the MCP server: resident after 50 recalls (`ps`) and at its peak (getrusage), builds by turns, each run a new process.

    python3 eval/encoders3/memory.py DATA.json PROJECT WORK RUNS NAME=BIN,HOME ...

saved: the store is filled through `remember` by the server measured. opened: it is there with all vectors. old: it is there and has no
vector, so that the server fills it. `footprint` (macOS) leaves out pages of mapped files. HOME is as for eval/ask2/ours.py.
"""
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + "/../ask2")
import ours  # noqa: E402


def lacking(db, further):
    c = sqlite3.connect(db, timeout=10)
    q = "SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL" + (" OR enc2 IS NULL)" if further else ")")
    n = c.execute(q).fetchone()[0]
    c.close()
    return n


def wait(db, further):
    while lacking(db, further):
        time.sleep(0.2)
    time.sleep(1)


def run(bin, home, db, ns, qs, further, save=()):
    s, t = ours.Server(bin, home, db, ns), time.time()
    for m in save:
        s.call("remember", text=m["text"], key=m.get("key"), namespace=ns if m["id"].startswith("fill") else m["namespace"])
    s.call("recall", query="warm up")
    wait(db, further)
    took = time.time() - t
    for q in qs[:50]:
        s.call("recall", query=q)
    pid = s.p.pid
    steady = int(subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True).stdout) / 1024
    f = subprocess.run(["footprint", str(pid)], capture_output=True, text=True).stdout
    f = re.search(r"Footprint: (\d+) (KB|MB|GB)", f)
    s.p.stdin.close()
    _, status, use = os.wait4(pid, 0)
    s.p.returncode = status
    shutil.rmtree(s.cwd, ignore_errors=True)
    peak = use.ru_maxrss / (1 << 20 if sys.platform == "darwin" else 1 << 10)
    return steady, peak, int(f.group(1)) if f else 0, took


if __name__ == "__main__":
    data, ns, work, runs, *arms = sys.argv[1:]
    d = json.load(open(data))
    qs = [q["q"] for q in d["queries"] if q["namespace"] == ns]
    qs += [q["q"] for q in d["queries"] if q["namespace"] != ns]
    mem = [m for m in d["memories"] if m["id"].startswith("fill") or m["namespace"] in (ns, "global")]
    print(len(mem), "memories")
    os.makedirs(work, exist_ok=True)
    out = {}
    for r in range(int(runs)):
        for a in arms if r % 2 == 0 else arms[::-1]:
            n, rest = a.split("=")
            b, home = rest.split(",")
            further = os.path.isdir(home + "/hippo/models/close-encoders-1") and "today" not in n
            db = f"{work}/{n}.db"
            for x in (db, db + "-wal", db + "-shm"):
                if os.path.exists(x):
                    os.remove(x)
            out.setdefault((n, "saved"), []).append(run(b, home, db, ns, qs, further, mem))
            out.setdefault((n, "opened"), []).append(run(b, home, db, ns, qs, further))
            c = sqlite3.connect(db)
            c.execute("UPDATE memories SET enc = NULL, enc_model = NULL" + (", enc2 = NULL, enc2_model = NULL" if further else ""))
            c.commit()
            c.close()
            out.setdefault((n, "old"), []).append(run(b, home, db, ns, qs, further))
    for (n, k), v in out.items():
        print(f"{n:8} {k:7}", *(f"{w} {statistics.median(x):.0f} ({min(x):.0f}-{max(x):.0f})" for w, x in zip(("steady", "peak", "footprint", "seconds"), zip(*v))), sep="  ")
