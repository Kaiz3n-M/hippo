"""An existing database with the new build, and the new build without its files.

    python3 eval/encoders3/old.py DATA.json PROJECT WORK OLD=BIN,HOME NEW=BIN,HOME [BAD_HOME]

OLD's server makes a store and its vectors, and answers. Copies of that store: NEW with OLD's home, which has not the new files, and with
BAD_HOME, whose files are damaged, must answer the same bytes. Then NEW with its own files, asked without a pause while it fills;
then OLD again on that database, which must answer as before, save a memory, and answer that; then NEW again.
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

data, ns, work, old, new, *bad = sys.argv[1:]
d = json.load(open(data))
qs = [q["q"] for q in d["queries"]]
old, new = (x.split("=")[1].split(",") for x in (old, new))
os.makedirs(work, exist_ok=True)


def count(db, col):
    c = sqlite3.connect(db, timeout=10)
    try:
        return c.execute(f"SELECT count({col}) FROM memories WHERE superseded_by IS NULL").fetchone()[0]
    finally:
        c.close()


def start(arm, db):
    s = ours.Server(*arm, db, ns)
    s.call("recall", query="warm up")
    time.sleep(3)  # its models are loaded
    return s


def ask(s, qs):
    ms, out = [], []
    for q in qs:
        t = time.perf_counter()
        out.append(s.call("recall", query=q))
        ms.append(1e3 * (time.perf_counter() - t))
    return out, ms


def copy(name):
    to = f"{work}/{name}.db"
    for x in ("", "-wal", "-shm"):
        if os.path.exists(to + x):
            os.remove(to + x)
    if name != "old":
        sqlite3.connect(f"{work}/old.db").execute("PRAGMA wal_checkpoint(TRUNCATE)")
        shutil.copy(f"{work}/old.db", to)
    return to


same = lambda a, b: f"{sum(x == y for x, y in zip(a, b))} of {len(a)}"
med = lambda v: f"median {statistics.median(v):.0f} ms, 95th percentile {sorted(v)[len(v) * 95 // 100]:.0f}, most {max(v):.0f}"
db = copy("old")
s = ours.Server(*old, db, ns)
n = 0
for m in d["memories"]:
    if m["id"].startswith("fill") or m["namespace"] in (ns, "global"):
        s.call("remember", text=m["text"], key=m.get("key"), namespace=ns if m["id"].startswith("fill") else m["namespace"])
        n += 1
s.call("recall", query="warm up")
while count(db, "enc") < n:
    time.sleep(0.2)
time.sleep(1)
before, ms = ask(s, qs)
s.close()
print(f"old build, {n} memories: recall {med(ms)}")
for name, home in [("without the new files", old[1])] + [("with damaged files", h) for h in bad]:
    x = copy("other")
    s = start((new[0], home), x)
    got, _ = ask(s, qs)
    s.close()
    print(f"new build {name}: the old build's bytes in {same(got, before)} replies; further vectors made: {count(x, 'enc2')}")
x = copy("new")
s = ours.Server(*new, x, ns)
t, during, ms = time.time(), [], []
while count(x, "enc2") < n:
    o, m = ask(s, [qs[len(during) % len(qs)]])
    during += o
    ms += m
print(f"new build on the old database: filled in {time.time() - t:.0f} s with recalls all the time; {len(ms)} of them, {med(ms)}; the old build's bytes in {same(during, before)}")
time.sleep(1)
after, ms = ask(s, qs)
s.close()
print(f"filled: recall {med(ms)}; replies unlike the old build's {sum(a != b for a, b in zip(after, before))}")
s = start(old, x)
again, _ = ask(s, qs)
print(f"old build again on that database: its own bytes in {same(again, before)}")
print(s.call("remember", text="The spare key of the boathouse hangs behind the kiln", key="boathouse.key", namespace=ns)[:60])
print(s.call("recall", query="where is the spare key of the boathouse")[:80])
s.close()
print(f"vectors now: {count(x, 'enc')} and {count(x, 'enc2')} of {n + 1}")
s = start(new, x)
print("new build again:", s.call("recall", query="where is the spare key of the boathouse")[:80])
print(f"vectors now: {count(x, 'enc')} and {count(x, 'enc2')} of {n + 1}; integrity {sqlite3.connect(x).execute('PRAGMA integrity_check').fetchone()[0]}")
s.close()
