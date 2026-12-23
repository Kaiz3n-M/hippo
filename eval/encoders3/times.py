"""Warm `recall`, 4 threads, builds by turns on copies of one store that has all vectors; then saving, and a recall right after each.

    python3 eval/encoders3/times.py DATA.json STORE.db PROJECT WORK ROUNDS NAME=BIN,HOME ...     (the first is what the others are held against)
"""
import json
import os
import shutil
import sqlite3
import statistics
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + "/../ask2")
import ours  # noqa: E402

data, store, ns, work, rounds, *arms = sys.argv[1:]
d = json.load(open(data))
qs = [q["q"] for q in d["queries"]]
os.makedirs(work, exist_ok=True)


def timed(s, name, **a):
    t = time.perf_counter()
    s.call(name, **a)
    return 1e3 * (time.perf_counter() - t)


def show(what, ms):
    first = next(iter(ms))
    for n, v in ms.items():
        o = sorted(v)
        dif = statistics.median(a - b for a, b in zip(v, ms[first]))
        print(f"{what} {n}: median {statistics.median(v):.1f} ms, 95th percentile {o[len(o) * 95 // 100]:.1f}, most {o[-1]:.1f}; question by question {dif:+.1f}", flush=True)


S = {}
for a in arms:
    n, rest = a.split("=")
    b, home = rest.split(",")
    db = f"{work}/{n}.db"
    for x in ("-wal", "-shm"):
        if os.path.exists(db + x):
            os.remove(db + x)
    sqlite3.connect(store).execute("PRAGMA wal_checkpoint(TRUNCATE)")
    shutil.copy(store, db)
    S[n] = ours.Server(b, home, db, ns)
    print(f"{n}: first recall after the start {timed(S[n], 'recall', query='where is it'):.0f} ms")
time.sleep(5)
for s in S.values():
    for q in qs[:20]:
        s.call("recall", query=q)
ms = {n: [] for n in S}
for i, q in enumerate(qs * int(rounds)):
    o = list(S)
    o = o[i % len(o):] + o[:i % len(o)]
    for n in o:
        ms[n].append(timed(S[n], "recall", query=q))
show("recall", ms)
save, after = {n: [] for n in S}, {n: [] for n in S}
for i in range(100):
    o = list(S)
    for n in o[i % len(o):] + o[:i % len(o)]:
        save[n].append(timed(S[n], "remember", text=f"Take {i}: " + d["memories"][i]["text"], key=f"take.n{i}"))
        after[n].append(timed(S[n], "recall", query=qs[i]))
show("save", save)
show("recall right after a save", after)
for s in S.values():
    s.close()
