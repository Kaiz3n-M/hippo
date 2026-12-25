"""What notes cost, for the rule's last point: python3 eval/last/speed2.py OUT.json --notes CASES.json
     --bin before=PATH --bin again=PATH --bin new=PATH --models DIR --work DIR [--rounds 1000] [--only alone,served,large,recall]

A round is one prompt, answered by each build in turn, in an order drawn anew. Three settings for the prompt hook:
alone; with a server of the same build that has the database open; with 1,000 memories. And `recall`: a call to a
running server right after a prompt hook of the same build, timed at the client, with 1,000 memories.
Each build has a home and a store of its own, with the same memories. Times are of the whole process.
"""
import argparse
import json
import os
import random
import re
import shutil
import sqlite3
import statistics
import subprocess
import time

ap = argparse.ArgumentParser()
ap.add_argument("out")
ap.add_argument("--notes", required=True)
ap.add_argument("--bin", action="append", required=True)
ap.add_argument("--models", required=True)
ap.add_argument("--work", required=True)
ap.add_argument("--rounds", type=int, default=1000)
ap.add_argument("--only", default="alone,served,large,recall")
a = ap.parse_args()
bins = dict(b.split("=", 1) for b in a.bin)
first = next(iter(bins))
data = json.load(open(a.notes))
prompts = [m for p in data for k in p["cases"].values() for c in k for m in c["messages"]]
rnd, res = random.Random(7), {}


def env(d):
    return {"PATH": "/usr/bin:/bin", "HOME": d + "/home", "HIPPO_HOME": d + "/hh", "HIPPO_NAMESPACE": "shop", "CLAUDE_CONFIG_DIR": d + "/cc"}


def make(d):
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d + "/hh")
    os.makedirs(d + "/home")
    os.symlink(os.path.abspath(a.models), d + "/hh/models")
    return d


def fill(many):
    """A store of 80 memories, or of 1,000: the notes of every project, and those again with a number in them."""
    d = make(f"{a.work}/fill")
    texts = [t for p in data for t in p["notes"]["project"] + p["notes"]["user"]]
    texts = [t if i < len(texts) else f"{t.rstrip('.')}, as of ticket {i}." for i, t in enumerate((texts * 20)[: 1000 if many else 80])]
    path = d + "/in.jsonl"
    with open(path, "w") as f:
        for t in texts:
            f.write(json.dumps({"namespace": "shop", "text": t}) + "\n")
    r = subprocess.run([bins[first], "import", path], env=env(d), cwd=d, capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    db = sqlite3.connect(d + "/hh/memory.db")
    n = db.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL").fetchone()[0]
    db.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    db.close()
    return d + "/hh/memory.db", n


class Server:
    def __init__(self, b, d):
        self.p = subprocess.Popen([bins[b], "serve", "--no-encoder"], env=env(d), cwd=d, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL, text=True)
        self.say({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}})
        self.p.stdout.readline()
        self.say({"method": "notifications/initialized"})
        self.recall("warm up")

    def say(self, m):
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", **m}) + "\n")
        self.p.stdin.flush()

    def recall(self, q):
        self.say({"id": 2, "method": "tools/call", "params": {"name": "recall", "arguments": {"query": q}}})
        return json.loads(self.p.stdout.readline())["result"]["content"][0]["text"]

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def median_ci(d):
    boot = sorted(statistics.median(rnd.choices(d, k=len(d))) for _ in range(1000))
    return statistics.median(d), boot[25], boot[974]


for name in a.only.split(","):
    store, n = fill(name in ("large", "recall"))
    places, servers = {}, {}
    for b in bins:
        places[b] = make(f"{a.work}/{b}")
        shutil.copy(store, places[b] + "/hh/memory.db")
        if name in ("served", "recall"):
            servers[b] = Server(b, places[b])
    ms, spoke = {b: [] for b in bins}, []
    for r in range(-20, a.rounds):
        q, order, said = prompts[r % len(prompts)], list(bins), {}
        rnd.shuffle(order)
        for b in order:
            def hook():
                return subprocess.run([bins[b], "hook", "prompt"], env=env(places[b]), cwd=places[b], capture_output=True, text=True,
                                      input=json.dumps({"session_id": f"s{r // 25}", "prompt": q})).stdout
            if name == "recall":
                hook()
            t = time.perf_counter()
            said[b] = servers[b].recall(q) if name == "recall" else hook()
            x = 1e3 * (time.perf_counter() - t)
            if r >= 0:
                ms[b].append(x)
        assert len(set(said.values())) == 1, q
        if r >= 0:
            spoke.append(bool(said[first]) and "no memory" not in said[first][:20])
    for s in servers.values():
        s.close()
    res[name] = {"ms": ms, "spoke": spoke, "memories": n}
    print(f"{name}: {n} memories, {a.rounds} rounds, {sum(spoke)} with a reply;", *(f"{b} {statistics.median(v):.2f}" for b, v in ms.items()), "ms at the median")
    for b in list(bins)[1:]:
        d = [y - x for x, y in zip(ms[first], ms[b])]
        for what, part in (("all", d), ("with a reply", [x for x, s in zip(d, spoke) if s]), ("without", [x for x, s in zip(d, spoke) if not s])):
            if len(part) > 20:
                print("  {} - {}, {}: {:+.2f} ms (95% {:+.2f} to {:+.2f})".format(b, first, what, *median_ci(part)), flush=True)
json.dump(res, open(a.out, "w"))
shutil.rmtree(a.work)
