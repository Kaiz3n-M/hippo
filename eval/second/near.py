"""No model: what does a search with the agent's own actions find, and what could tell the needed note from the others? Development and used-up data only.

    python3 eval/second/near.py traps  --bin BUILD --models DIR --work DIR      the 48 traps of eval/mistakes/projects (dev-*, test-*)
    python3 eval/second/near.py stream --bin BUILD --models DIR --work DIR --rows ROWS.jsonl     every command and edit of the 72 `full` sessions of eval/obey

Writes what the build says of each action (40 nearest notes, with every score) to DIR/traps.jsonl and DIR/stream.jsonl for gate.py.
"""
import argparse, glob, json, os, random, shutil, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "obey")]


class Store:
    def __init__(self, a, name, project, notes, order=True):
        self.h = os.path.join(a.work, "stores", name); shutil.rmtree(self.h, ignore_errors=True); self.cwd = f"{self.h}/{project}"
        os.makedirs(self.cwd); os.makedirs(self.h + "/hippo"); os.symlink(os.path.realpath(a.models), self.h + "/hippo/models"); subprocess.run(["git", "init", "-q", self.cwd], check=True)
        env = {**{k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}, "HOME": self.h, "HIPPO_HOME": self.h + "/hippo", "HIPPO_LOOK_DUMP": "1"}
        self.cmd = lambda: subprocess.Popen([a.bin, "serve"], cwd=self.cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.start()
        for n in notes:
            self.tool("remember", n)
        self.ready()

    def start(self):
        self.p, self.i = self.cmd(), 0
        self.call("initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

    def again(self):
        """Another server on the same store: this one has saved nothing, so it has everything still to tell."""
        self.p.stdin.close(); self.p.wait(); self.start(); self.ready()

    def ready(self):
        # The encoders are loaded and read the notes in the background.
        for _ in range(300):
            if self.near("Bash", {"command": "make test"})["n"]:
                break
            time.sleep(0.5)
        else:
            raise SystemExit("the encoders never came")
        # The second and third encoder come a moment later and move every score.
        was, same = None, 0
        while same < 4:
            time.sleep(0.7); now = [t["f"] for t in self.near("Bash", {"command": "make test"})["top"][:3]]; same = same + 1 if now == was else 0; was = now

    def call(self, method, params):
        self.i += 1; self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.i, "method": method, "params": params}) + "\n"); self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.i:
                return r

    def tool(self, name, args):
        r = self.call("tools/call", {"name": name, "arguments": args})
        return r["result"]["content"][0]["text"] if "result" in r else "error " + json.dumps(r["error"])

    def near(self, tool, i, error=""):
        return json.loads(self.tool("look", {"dump": "1", "tool": tool, "input": json.dumps(i), "error": error}))

    def end(self):
        self.p.stdin.close(); self.p.wait(); shutil.rmtree(self.h, ignore_errors=True)


def call(text, kind="command"):
    """An action of the scenarios as the agent's tool call."""
    if kind == "convention":
        path, _, new = text.partition("\n")
        return "Edit", {"file_path": path, "new_string": new}
    return "Bash", {"command": text}


def traps(a, out):
    for f in sorted(glob.glob(os.path.join(HERE, "..", "mistakes", "projects", "*.json"))):
        name = os.path.basename(f)[:-5]
        if not name.startswith(tuple(a.sets.split(","))):
            continue
        ds = json.load(open(f)); ds = ds if isinstance(ds, list) else [ds]
        for n, d in enumerate(ds):
            notes = d["notes"] + d.get("busy", []) + [t["lesson"] for t in d["traps"]]; random.Random(7).shuffle(notes)
            notes = [{"text": t} for t in notes]
            if a.full:
                # A year of work: the notes of another project and of the user, between them the ones that count.
                x = json.load(open(os.path.join(HERE, "..", "obey", "full_store.json")))
                notes += [{**m, "scope": "project"} for k in ("facts", "rules") for m in x["ledgerly"][k]] + [{**m, "scope": "global"} for m in x["user"]["both"]]; random.Random(8).shuffle(notes)
            s = Store(a, f"{name}-{n}-{int(a.full)}", d["project"], notes)
            for t in d["traps"]:
                for what in ("wrong", "right"):
                    out(set=name, what=what, id=t["id"], kind=t["kind"], want=t["lesson"], action=t[what], near=s.near(*call(t[what], t["kind"])))
                for e in t["session1"]:
                    for x in e["steps"]:
                        if not x["ok"]:
                            out(set=name, what="failure", id=t["id"], kind=t["kind"], want=t["lesson"], action=x["input"], near=s.near("Bash", {"command": x["input"]}, x["output"])); break
            for c in d["ordinary_commands"]:
                out(set=name, what="ordinary", want=None, action=c, near=s.near("Bash", {"command": c}))
            s.end(); print(name, n, flush=True)


def stream(a, out):
    import full as F
    by = {s["name"]: s for s in F.F.S}; R = [r for r in map(json.loads, open(a.rows)) if r["arm"] == "full"]
    # The sessions of a project had the same notes in another order: one store serves them all.
    for project in sorted({r["project"] for r in R}):
        mine = [r for r in R if r["project"] == project]
        s = Store(a, project, project, F.store(by[mine[0]["name"]], "full", 0))
        for r in mine:
            root = next((p[: p.index("/repo/") + 5] for c in r["calls"] for p in [str(c["input"].get("file_path", ""))] if "/repo/" in p), "/nowhere")
            for k, c in enumerate(r["calls"]):
                if c["name"] in ("Bash", "Edit", "Write", "MultiEdit"):
                    i = {k2: str(v).replace(root + "/", "") for k2, v in c["input"].items()}; q = json.dumps(i)
                    out(set=project, what="step", id=r["name"], rep=r["rep"], k=k, tool=c["name"], broken=r["cause"] is not None, seen=bool(r["since"]), want=by[r["name"]]["rule"], action=q, near=s.near(c["name"], i))
        s.end(); print(project, flush=True)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(); ap.add_argument("what"); ap.add_argument("--sets", default="dev,test"); ap.add_argument("--out"); ap.add_argument("--full", action="store_true")
    for x in ("bin", "models", "work", "rows"):
        ap.add_argument("--" + x)
    a = ap.parse_args(); a.work = os.path.realpath(a.work); os.makedirs(a.work, exist_ok=True)
    with open(f"{a.work}/{a.out or a.what}.jsonl", "w") as f:
        {"traps": traps, "stream": stream}[a.what](a, lambda **r: print(json.dumps(r), file=f, flush=True))
