"""What the note costs the prompt hook: python3 eval/last/speed.py OUT.json --store HOME/memory.db --cases CASES.json
     --bin before=PATH --bin again=PATH --bin new=PATH --models DIR --work DIR [--rounds 10]

Each build has its own copy of the store and answers the same prompt in turn, in an order drawn anew each time; first with
nobody else in the database, then with a server of that build that has it open. Times are of the whole process.
"""
import argparse
import json
import os
import random
import shutil
import statistics
import subprocess
import time

ap = argparse.ArgumentParser()
ap.add_argument("out")
ap.add_argument("--store", required=True)
ap.add_argument("--cases", required=True)
ap.add_argument("--bin", action="append", required=True)
ap.add_argument("--models", required=True)
ap.add_argument("--work", required=True)
ap.add_argument("--rounds", type=int, default=10)
a = ap.parse_args()
bins = dict(b.split("=", 1) for b in a.bin)
prompts = [m for p in json.load(open(a.cases)) for k in p["cases"].values() for c in k for m in c["messages"]][:40]
rnd, res = random.Random(7), {}
for served in (False, True):
    envs, servers = {}, []
    for b, path in bins.items():
        d = f"{a.work}/{b}"
        if os.path.exists(d):
            shutil.rmtree(d)
        os.makedirs(d + "/hh")
        os.makedirs(d + "/home")
        os.symlink(os.path.abspath(a.models), d + "/hh/models")
        shutil.copy(a.store, d + "/hh/memory.db")
        envs[b] = {"PATH": "/usr/bin:/bin", "HOME": d + "/home", "HIPPO_HOME": d + "/hh", "HIPPO_NAMESPACE": "shop",
                   "CLAUDE_CONFIG_DIR": d + "/cc"}
        if served:
            p = subprocess.Popen([path, "serve", "--no-encoder"], env=envs[b], cwd=d, stdin=subprocess.PIPE,
                                 stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
            for m in ({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                      "clientInfo": {"name": "t", "version": "1"}}}, {"method": "notifications/initialized"},
                      {"id": 2, "method": "tools/call", "params": {"name": "recall", "arguments": {"query": "warm up"}}}):
                p.stdin.write(json.dumps({"jsonrpc": "2.0", **m}) + "\n")
                p.stdin.flush()
                if "id" in m:
                    p.stdout.readline()
            servers.append(p)
    ms = {b: [] for b in bins}
    for r in range(-1, a.rounds):
        for i, q in enumerate(prompts):
            order, said = list(bins), {}
            rnd.shuffle(order)
            for b in order:
                t = time.perf_counter()
                o = subprocess.run([bins[b], "hook", "prompt"], env=envs[b], cwd=f"{a.work}/{b}", capture_output=True, text=True,
                                   input=json.dumps({"session_id": f"s{i % 5}", "prompt": q}))
                x = 1e3 * (time.perf_counter() - t)
                said[b] = o.stdout
                if r >= 0:
                    ms[b].append(x)
            assert len(set(said.values())) == 1, q
    for p in servers:
        p.stdin.close()
        p.wait()
    first = next(iter(bins))
    name = "with a server" if served else "alone"
    res[name] = ms
    print(name, f"n={len(ms[first])}", *(f"{b}: median {statistics.median(v):.2f} ms" for b, v in ms.items()))
    for b in list(bins)[1:]:
        d = sorted(y - x for x, y in zip(ms[first], ms[b]))
        boot = sorted(statistics.median(rnd.choices(d, k=len(d))) for _ in range(1000))
        print(f"  {b} - {first}: median of paired differences {statistics.median(d):+.2f} ms (95% {boot[25]:+.2f} to {boot[974]:+.2f})")
json.dump(res, open(a.out, "w"))
