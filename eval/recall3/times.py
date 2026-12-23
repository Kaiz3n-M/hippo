"""How long saving and recalling take, against another build, turn by turn on copies of one store; and what filling an old
database costs whoever uses it meanwhile. Stdlib only.

    python3 eval/recall3/times.py DATA.json STORE.db PROJECT WORK --home DIR BIN_OLD BIN_NEW
"""
import json
import os
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ask2"))
import ours  # noqa: E402

LACKING = "SELECT count(*) FROM memories WHERE superseded_by IS NULL AND enc IS NULL AND coalesce(key, '') NOT LIKE 'playbook.%'"

data, store, ns, work, _, home, *bins = sys.argv[1:]
data = json.load(open(data, encoding="utf-8"))
qs = [q["q"] for q in data["queries"]]
p = lambda v: f"median {statistics.median(v):.1f} ms, 95th percentile {sorted(v)[len(v) * 95 // 100]:.1f}, most {max(v):.1f}"


def timed(f):
    t = time.perf_counter()
    f()
    return 1e3 * (time.perf_counter() - t)


def hook(b, db, q):
    env = {"PATH": "/usr/bin:/bin", "HOME": f"{home}/home", "HIPPO_HOME": f"{home}/hippo", "HIPPO_DB": db, "HIPPO_NAMESPACE": ns}
    return subprocess.run([b, "hook", "prompt"], input=json.dumps({"prompt": q, "session_id": "t", "cwd": work}), env=env, cwd=work, text=True, capture_output=True).stdout


os.makedirs(work, exist_ok=True)
dbs = [f"{work}/{i}.db" for i in range(2)]
for db in dbs:
    shutil.copy(store, db)
s = [ours.Server(b, home, db, ns) for b, db in zip(bins, dbs)]
for x, b in zip(s, bins):
    print(f"{os.path.basename(b)}: first recall after the start {timed(lambda: x.call('recall', query='where is it')):.0f} ms")
time.sleep(3)
ms = [[], []]
for n, q in enumerate(qs * 2):
    for i in (0, 1) if n % 2 else (1, 0):
        ms[i].append(timed(lambda: s[i].call("recall", query=q)))
print("recall:", *(f"\n  {os.path.basename(b)}: {p(v)}" for b, v in zip(bins, ms)))
ms = [[], []]
for n in range(150):
    t = f"Take {n}: " + data["memories"][n % len(data["memories"])]["text"]
    for i in (0, 1) if n % 2 else (1, 0):
        ms[i].append(timed(lambda: s[i].call("remember", text=t, key=f"take.n{n}")))
print("save:", *(f"\n  {os.path.basename(b)}: {p(v)}" for b, v in zip(bins, ms)))
for x, b in zip(s, bins):
    rss = subprocess.run(["ps", "-o", "rss=", "-p", str(x.p.pid)], capture_output=True, text=True).stdout
    print(f"{os.path.basename(b)}: {int(rss) / 1024:.0f} MB of memory")
    x.close()
# The new build on a database without any vector, as an update finds it: recalls and prompt hooks while it is filled.
c = sqlite3.connect(dbs[1])
c.execute("UPDATE memories SET enc = NULL, enc_model = NULL")
c.commit()
hooks = [timed(lambda: hook(bins[1], dbs[1], q)) for q in qs[:25]]
print(f"prompt hook, nothing else running: {p(hooks)}")
x, t = ours.Server(bins[1], home, dbs[1], ns), time.time()
r, h = [], []
for q in qs * 3:
    left = c.execute(LACKING).fetchone()[0]
    if not left:
        break
    r.append(timed(lambda: x.call("recall", query=q)))
    if len(r) % 4 == 0:
        h.append(timed(lambda: hook(bins[1], dbs[1], q)))
print(f"filled {c.execute('SELECT count(enc) FROM memories').fetchone()[0]} memories in {time.time() - t:.0f} s; meanwhile recall {p(r)}; prompt hook {p(h or [0])}")
x.close()
