"""No model: what does a search with the agent's own actions find, and what could tell the needed note from the others? Development and used-up data only.

    python3 eval/second/near.py traps  --bin BUILD --models DIR --work DIR      the 48 traps of eval/mistakes/projects (dev-*, test-*)
    python3 eval/second/near.py stream --bin BUILD --models DIR --work DIR --rows ROWS.jsonl     every command and edit of the 72 `full` sessions of eval/obey

Writes what the build says of each action (40 nearest notes, with every score) to DIR/traps.jsonl and DIR/stream.jsonl for gate.py.
"""
import argparse, glob, json, os, random, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "obey")]


class Store:
    def __init__(self, a, name, project, notes, order=True):
        self.h = os.path.join(a.work, "stores", name); shutil.rmtree(self.h, ignore_errors=True); self.cwd = f"{self.h}/{project}"
        os.makedirs(self.cwd); os.makedirs(self.h + "/hippo"); os.symlink(os.path.realpath(a.models), self.h + "/hippo/models"); subprocess.run(["git", "init", "-q", self.cwd], check=True)
        env = {**{k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}, "HOME": self.h, "HIPPO_HOME": self.h + "/hippo"}
        self.p = subprocess.Popen([a.bin, "serve"], cwd=self.cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True); self.i = 0
        self.call("initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        for n in notes:
            self.tool("remember", n)

    def call(self, method, params):
        self.i += 1; self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.i, "method": method, "params": params}) + "\n"); self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.i:
                return r

    def tool(self, name, args):
        r = self.call("tools/call", {"name": name, "arguments": args})
        return r["result"]["content"][0]["text"] if "result" in r else "error " + json.dumps(r["error"])

    def near(self, action):
        return json.loads(self.tool("look", {"action": action}))

    def end(self):
        self.p.stdin.close(); self.p.wait(); shutil.rmtree(self.h, ignore_errors=True)


def action(tool, i, root):
    """An action as hippo would search with it."""
    if tool == "Bash":
        return i.get("command", "").replace(root + "/", "").replace(root, ".")
    if tool in ("Edit", "Write", "MultiEdit"):
        return i.get("file_path", "").replace(root + "/", "") + "\n" + (i.get("new_string") or i.get("content") or "")


def traps(a, out):
    for f in sorted(glob.glob(os.path.join(HERE, "..", "mistakes", "projects", "*.json"))):
        name = os.path.basename(f)[:-5]
        if not name.startswith(("dev", "test")):
            continue
        ds = json.load(open(f)); ds = ds if isinstance(ds, list) else [ds]
        for n, d in enumerate(ds):
            notes = d["notes"] + d.get("busy", []) + [t["lesson"] for t in d["traps"]]; random.Random(7).shuffle(notes)
            s = Store(a, f"{name}-{n}", d["project"], [{"text": t} for t in notes])
            for t in d["traps"]:
                for what in ("wrong", "right"):
                    out(set=name, what=what, id=t["id"], kind=t["kind"], want=t["lesson"], action=t[what], near=s.near(t[what]))
                for e in t["session1"]:
                    for x in e["steps"]:
                        if not x["ok"]:
                            q = x["input"][:300] + "\n" + x["output"][:500]; out(set=name, what="failure", id=t["id"], kind=t["kind"], want=t["lesson"], action=q, near=s.near(q)); break
            for c in d["ordinary_commands"]:
                out(set=name, what="ordinary", want=None, action=c, near=s.near(c))
            s.end(); print(name, n, flush=True)


def stream(a, out):
    import full as F
    by = {s["name"]: s for s in F.F.S}
    for l in open(a.rows):
        r = json.loads(l)
        if r["arm"] != "full":
            continue
        root = next((p[: p.index("/repo/") + 5] for c in r["calls"] for p in [str(c["input"].get("file_path", ""))] if "/repo/" in p), "/nowhere")
        s = Store(a, f"{r['name']}-{r['rep']}", r["project"], F.store(by[r["name"]], "full", r["rep"]))
        for k, c in enumerate(r["calls"]):
            q = action(c["name"], c["input"], root)
            if q:
                out(set=r["project"], what="step", id=r["name"], rep=r["rep"], k=k, tool=c["name"], broken=r["cause"] is not None, seen=bool(r["since"]), want=by[r["name"]]["rule"], action=q, near=s.near(q))
        s.end(); print(r["name"], r["rep"], flush=True)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(); ap.add_argument("what")
    for x in ("bin", "models", "work", "rows"):
        ap.add_argument("--" + x)
    a = ap.parse_args(); a.work = os.path.realpath(a.work); os.makedirs(a.work, exist_ok=True)
    with open(f"{a.work}/{a.what}.jsonl", "w") as f:
        {"traps": traps, "stream": stream}[a.what](a, lambda **r: print(json.dumps(r), file=f, flush=True))
