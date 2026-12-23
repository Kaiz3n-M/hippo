"""Points 4 and 5 of the rule: 0.12.0 and the frozen build over one set, through the real MCP server and hooks.

    python3 eval/closest/same.py BENCH.json OLD_HIPPO NEW_HIPPO --work DIR --models DIR

Every question of the largest project goes to `recall` in both servers, by turns, and every fourth to the prompt
hook. A run of its own home, configuration folder and databases in DIR; nothing real is read. Stdlib only.
"""
import argparse
import collections
import json
import os
import shutil
import statistics
import subprocess
import time


def main():
    ap = argparse.ArgumentParser()
    for x in ("data", "old", "new"):
        ap.add_argument(x, type=os.path.abspath)
    ap.add_argument("--work", required=True, type=os.path.abspath)
    ap.add_argument("--models", required=True, type=os.path.abspath)
    ap.add_argument("--project", help="instead of the largest")
    a = ap.parse_args()
    data = json.load(open(a.data, encoding="utf-8"))
    ns = a.project or collections.Counter(q["namespace"] for q in data["queries"] if q["namespace"] != "global").most_common(1)[0][0]
    shutil.rmtree(a.work, ignore_errors=True)
    proj = os.path.join(a.work, ns)  # a folder's name is its project
    os.makedirs(os.path.join(proj, ".git"))
    env = {}
    for n in ("old", "new"):
        h = os.path.join(a.work, n + "-home")
        os.makedirs(os.path.join(h, "hippo"))
        os.symlink(a.models, os.path.join(h, "hippo", "models"))
        env[n] = {"PATH": os.environ["PATH"], "HOME": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude",
                  "HIPPO_DB": h + "/memory.db", "RAYON_NUM_THREADS": "4", "VECLIB_MAXIMUM_THREADS": "4"}

    class Server:
        def __init__(self, n):
            self.p = subprocess.Popen([getattr(a, n), "serve", "--namespace", ns], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                      stderr=subprocess.DEVNULL, text=True, env=env[n], cwd=proj)
            self.n = 0
            self.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
            self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

        def rq(self, method, params):
            self.n += 1
            self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
            self.p.stdin.flush()
            while (r := json.loads(self.p.stdout.readline())).get("id") != self.n:
                pass
            return r["result"]

        def call(self, name, **args):
            return self.rq("tools/call", {"name": name, "arguments": args})["content"][0]["text"]

        def close(self):
            self.p.stdin.close()
            self.p.wait(30)

    s = Server("old")
    for m in data["memories"]:
        if m["namespace"] in (ns, "global"):
            s.call("remember", text=m["text"], key=m.get("key"), namespace=m["namespace"])
    s.close()
    shutil.copy(env["old"]["HIPPO_DB"], env["new"]["HIPPO_DB"])
    qs = [q["q"] for q in data["queries"] if q["namespace"] == ns]
    out = {}
    for n in ("old", "new"):
        out[n] = []
        for i, q in enumerate([""] + qs[::4]):
            e = {"session_id": f"s{i}", "cwd": proj, "hook_event_name": "UserPromptSubmit" if q else "SessionStart", "source": "startup", "prompt": q}
            r = subprocess.run([getattr(a, n), "hook", "prompt" if q else "session-start"], input=json.dumps(e), capture_output=True, text=True, env=env[n], cwd=proj)
            out[n].append(r.stdout)
    print(f"{ns}: brief and {len(qs[::4])} prompt hooks: {sum(x == y for x, y in zip(out['old'], out['new']))} of {len(out['old'])} the same bytes, "
          f"{sum(bool(x.strip()) for x in out['new'])} not empty")
    two, ms, kind = {n: Server(n) for n in ("old", "new")}, {"old": [], "new": []}, collections.Counter()
    for s in two.values():
        s.call("recall", query="warm up")
    for i, q in enumerate(qs):
        r = {}
        for n in ("old", "new") if i % 2 else ("new", "old"):
            t = time.perf_counter()
            r[n] = two[n].call("recall", query=q)
            ms[n].append(1e3 * (time.perf_counter() - t))
        kind["same" if r["old"] == r["new"] else "no memory -> closest" if r["old"] == "no memory" and r["new"].startswith("no clear match") else "same, then close" if r["new"].startswith(r["old"] + "\nclose, may not answer:\n") else "OTHER"] += 1
    for s in two.values():
        s.close()
    for n, v in ms.items():
        print(f"{n}: mean {statistics.mean(v):.0f}, 95th percentile {sorted(v)[int(0.95 * len(v))]:.0f} ms")
    print(f"recall, {len(qs)} questions: {dict(kind)}; median {statistics.median(ms['old']):.1f} and {statistics.median(ms['new']):.1f} ms, "
          f"paired difference {statistics.median(y - x for x, y in zip(ms['old'], ms['new'])):+.2f} ms")


if __name__ == "__main__":
    main()
