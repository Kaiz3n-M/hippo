"""Time of `recall` and of the prompt hook, two builds in turn, on the same store of N notes.   speed.py OLD NEW N OUT      (hold the build lock)
A tenth of the notes has ended, a tenth was replaced a month ago. Every question three times, the builds in changing order; FILLER as in fuller.py. Prints the load."""
import importlib.util as iu
import json
import os
import random
import sqlite3
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sp = iu.spec_from_file_location("correct_run", os.path.join(HERE, "..", "correct", "run.py"))
C = iu.module_from_spec(sp)
sp.loader.exec_module(C)
sys.argv, args = [sys.argv[0], "x", "b", "0"], sys.argv[1:]
import fuller  # noqa: E402

n, now = int(args[2]), int(time.time())
notes = fuller.filler()[:n]
qs = [q["q"] for q in json.load(open(os.path.join(HERE, "..", "heldout_dataset.json"), encoding="utf-8"))["queries"]][:60]
tmp, W = tempfile.mkdtemp(), {}
for name, b in (("old", args[0]), ("new", args[1])):
    home, cwd = os.path.join(tmp, name), os.path.join(tmp, name + "-work", "shop")
    os.makedirs(home)
    os.makedirs(cwd)
    os.symlink(os.path.realpath(os.environ["S1"] + "/models"), home + "/models")
    env = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}
    env.update(HOME=tmp, HIPPO_HOME=home)
    subprocess.run(["git", "init", "-q"], cwd=cwd, env=env, check=True)
    rows = [{"namespace": "shop", "text": t, "created_at": now - 86400 * 60} for t in notes]
    subprocess.run([b, "import", "-"], input="\n".join(map(json.dumps, rows)), text=True, env=env, cwd=cwd, capture_output=True, check=True)
    c = sqlite3.connect(home + "/memory.db")
    c.execute("update memories set expires_at = ? where id % 10 = 3", (now - 86400,))
    c.execute("update memories set superseded_by = id + 1 where id % 10 = 5 and id < (select max(id) from memories)")
    c.execute("update memories set created_at = ? where id % 10 = 6", (now - 86400 * 30,))
    c.commit()
    c.close()
    s = C.Server(b, env, cwd)
    s.call("recall", {"query": "warm up"})
    W[name] = {"s": s, "b": b, "env": env, "cwd": cwd, "recall": [], "hook": [], "size": []}
load = [os.getloadavg()[0]]
r = random.Random(1)
for k in range(3):
    for i, q in enumerate(qs):
        for name in r.sample(["old", "new"], 2):
            w = W[name]
            t = time.time()
            a = w["s"].call("recall", {"query": q})
            w["recall"].append(1000 * (time.time() - t))
            w["size"].append(len(a))
            t = time.time()
            subprocess.run([w["b"], "hook", "prompt"], input=json.dumps({"cwd": w["cwd"], "session_id": f"s{k}-{i}", "prompt": q}), env=w["env"], cwd=w["cwd"], text=True, capture_output=True)
            w["hook"].append(1000 * (time.time() - t))
load.append(os.getloadavg()[0])
at = lambda x, p: round(sorted(x)[int(p * len(x))], 1)  # noqa: E731
out = {"notes": n, "load": load, **{k: {"recall": [at(w["recall"], .5), at(w["recall"], .95)], "hook": [at(w["hook"], .5), at(w["hook"], .95)], "characters": round(sum(w["size"]) / len(w["size"]))} for k, w in W.items()}}
json.dump(out, open(args[3], "w"))
print(json.dumps(out))
for w in W.values():
    w["s"].close()
