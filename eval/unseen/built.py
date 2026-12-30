"""The two trials of src/rest.rs as built, side by side: the hooks and the server themselves, no search for development.   built.py KEEP WORK BIN OLD

BIN is the build, OLD the one it came from: with HIPPO_REST unset both must say the same. Every set of ../together in both sizes, then the bugs of sde-bench with their real modules.
a: HIPPO_REST=read, the message, then the file read. b: HIPPO_REST=prompt, the message alone. An ordinary message names no file, but an agent working on it reads one: a module of the same project stands in.
Writes WORK/built.json; counted.py reads it."""
import json
import os
import re
import sqlite3
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from files import MODULES  # noqa: E402
from replay import FULL, K, W, env, home, jobs  # noqa: E402
from ways import lacking  # noqa: E402

BIN, OLD = sys.argv[3], sys.argv[4]


def hook(bin_, h, event, ns, session, prompt="", way=None):
    e = env(h) | ({"HIPPO_REST": way} if way else {})
    p = subprocess.run([bin_, "hook", event, "--namespace", ns], cwd=h + "/cwd", env=e, text=True, capture_output=True, input=json.dumps({"cwd": h + "/cwd", "session_id": session, "prompt": prompt, "source": "startup"}))
    assert p.returncode == 0 and "UNSEEN" not in p.stdout, p.stderr
    return p.stdout


class Server:
    def __init__(self, h, ns, way="read"):
        self.p = subprocess.Popen([BIN, "serve", "--namespace", ns], cwd=h + "/cwd", env=env(h) | {"HIPPO_REST": way, "HIPPO_LOOK_DUMP": "1"}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "x", "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

    def call(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            d = json.loads(self.p.stdout.readline())
            if d.get("id") == self.n:
                return d

    def look(self, session, tool, given, event="PostToolUse", error=""):
        d = self.call("tools/call", {"name": "look", "arguments": {"event": event, "tool": tool, "input": json.dumps(given), "error": error, "session": session, "agent": ""}})
        return json.loads(d["result"]["content"][0]["text"]).get("hookSpecificOutput", {}).get("additionalContext", "")

    def asked(self, session, prompt):
        """The trial's hook beside the prompt hook."""
        d = self.call("tools/call", {"name": "look", "arguments": {"event": "UserPromptSubmit", "input": prompt, "session": session}})
        return json.loads(d["result"]["content"][0]["text"]).get("hookSpecificOutput", {}).get("additionalContext", "")

    def ready(self, db):
        """Until every note has its vectors of all three encoders, and then the same answer eight times over two seconds."""
        was, same = None, 0
        for _ in range(2400):
            now = self.call("tools/call", {"name": "look", "arguments": {"tool": "Bash", "input": '{"command": "make test"}', "error": "", "dump": "1"}})["result"]["content"][0]["text"]
            now = [(x["id"], x["f"]) for x in json.loads(now).get("top") or []]
            same, was = same + 1 if now and now == was and not lacking(db) else 0, now
            if same == 8:
                return
            time.sleep(0.25)
        raise SystemExit("the encoders never came")

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def put(h, path, code):
    os.makedirs(os.path.dirname(f"{h}/cwd/{path}") or ".", exist_ok=True)
    open(f"{h}/cwd/{path}", "w", encoding="utf-8").write(code)


def warmed(tag, db, ns):
    """The store with every vector made, as a user's is."""
    out = f"{W}/st/{tag}-warm.db"
    if not os.path.exists(out):
        os.makedirs(W + "/st", exist_ok=True)
        h = home("warm-" + tag, db)
        s = Server(h, ns)
        s.ready(h + "/hippo/memory.db")
        s.close()
        a, b = sqlite3.connect(h + "/hippo/memory.db"), sqlite3.connect(out + ".new")
        a.backup(b)
        b.close(), a.close()
        os.rename(out + ".new", out)
    return out


def apart(tag, db, ns, asks):
    """One store for all messages, but a store of its own for each that hippo-mem saves something from: the next would find it."""
    db, h = warmed(tag, db, ns), home("saves-" + tag, db)
    alone = [x for x in asks if re.search(r"(?m)^hippo (saved|keeps)", hook(OLD, h, "prompt", ns, x[0], x[1]))]
    out = run(tag, db, ns, [x for x in asks if x not in alone])
    for x in alone:
        out |= run(tag + "-alone", db, ns, [x])
    print(tag, "apart:", [x[0] for x in alone], flush=True)
    return out


def run(tag, db, ns, asks):
    """asks: [(id, prompt, file, what is in it)]"""
    h, out = home("built-" + tag, db), {}
    subprocess.run(["git", "init", "-q", h + "/cwd"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": h})
    s = Server(h, ns)
    s.ready(h + "/hippo/memory.db")
    for i, prompt, path, code in asks:
        put(h, path, code)
        for again in range(4):
            said, name = {}, f"{i}-{again}-"
            for way in ("old", "off", "prompt", "read"):
                b, w = (OLD if way == "old" else BIN), (None if way in ("old", "off") else way)
                start = hook(b, h, "session-start", ns, name + way, way=w)
                said[way] = (start, hook(b, h, "prompt", ns, name + way, prompt, w))
            if said["old"] == said["off"] == said["read"] and said["prompt"][1].startswith(said["off"][1]):
                break
            print(i, "differs:", [k for k in said if said[k] != said["old"]], [(len(x), len(y)) for x, y in said.values()], flush=True)
            json.dump(said, open(f"{W}/differs-{i}-{again}.json", "w"))
        else:
            raise SystemExit(f"{i}: never the same bytes")
        start, base = said["off"]
        assert said["prompt"][0] == start and said["prompt"][1].startswith(base), i
        b = said["prompt"][1][len(base):]
        a = s.look(name + "read", "Read", {"file_path": f"{h}/cwd/{path}"})
        more = s.look(name + "read", "Read", {"file_path": f"{h}/cwd/{path}"})
        assert not more, i
        ids = lambda t: [int(x) for x in FULL.findall(t)]  # noqa: E731
        out[i] = {"shown": sorted({*ids(start), *ids(base)}), "at prompt": ids(base), "a": ids(a), "b": ids(b), "a chars": len(a), "b chars": len(b)}
    s.close()
    return out


def main():
    out = {}
    for size in ("small", "large"):
        for d in ("together", "together2"):
            qs = json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))["queries"]
            mine = {}
            for q in qs:
                if q["id"] in MODULES:
                    mine.setdefault(q["id"].split("-")[0], []).append(MODULES[q["id"]])
            asks = []
            for n, q in enumerate(qs):
                path, code = MODULES.get(q["id"]) or mine[q["id"].split("-")[0]][n % len(mine[q["id"].split("-")[0]])]
                asks.append((q["id"], q["q"], path, code))
            for i, r in apart(f"{d}-{size}", f"{K}{d}/{size}.db", "proj", asks).items():
                out[f"{size}.{i}"] = r
            print(d, size, len(out), flush=True)
            json.dump(out, open(W + "/built.json", "w"))
    tasks = {t["task_id"]: t for t in map(json.loads, open(K + "sdebench/data/tasks.jsonl", encoding="utf-8"))}
    seen = set()
    for _, db, _, prompt, _ in jobs():
        b = re.search(r"/boltons-([^/]+)\.plain\.db$", db)
        if not b or db in seen:
            continue
        seen.add(db)
        x = tasks["boltons-" + b[1]]
        out["sde." + b[1]] = apart("sde-" + b[1], db, "boltons", [(b[1], prompt, x["module"], x["head_module_source"] or "")])[b[1]]
        json.dump(out, open(W + "/built.json", "w"))
    print("sde", len(seen), flush=True)


if __name__ == "__main__":
    main()
