"""Bar 5: how long the hook after an edit takes, and how many instructions, beside the build without the question and a copy of that (the control).

    timing.py NEW OLD RAW OPEN [--count] [--edits N]

RAW is what `read.py BIN ordinary` wrote (the stores and the edits), for edits that are nearly all asked nothing about; OPEN is what `blind.py run` wrote, for questions. $HIPPO_MODELS as there. The servers run as in life: no lower priority, as many threads as they want. Every edit goes to the three
in random order, and after each the server is left until its search is done: in life the next call comes a quarter of a second later at the soonest (late.py). It starts below a load of 4 only, and
stops where a round begins at 4 or more. With --count no time is taken: instructions of the server, which are the same at any load.

Bar 5: nothing to ask: at most 10 ms in the median and 50 ms in nine of ten; with a question at most 100 ms in the median; session start at most +3%.
"""
import argparse
import collections
import ctypes
import glob
import json
import os
import random
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
import edits as E  # noqa: E402
import read  # noqa: E402

LIMIT = 4
lib = ctypes.CDLL(None) if sys.platform == "darwin" else None


def instructions(pid):
    b = ctypes.create_string_buffer(1024)
    if lib.proc_pid_rusage(pid, 4, b):
        raise OSError("proc_pid_rusage")
    return ctypes.cast(ctypes.addressof(b) + 16, ctypes.POINTER(ctypes.c_uint64))[29]


class Server(read.Server):
    def __init__(self, binary, home, db, at):
        was = subprocess.Popen

        def plain(cmd, env, **k):
            env = {a: b for a, b in env.items() if a not in ("RAYON_NUM_THREADS", "VECLIB_MAXIMUM_THREADS")}
            return was(cmd[1:] if cmd[0] == "nice" else cmd, env=env, **k)
        subprocess.Popen = plain
        try:
            super().__init__(binary, home, db, at)
        finally:
            subprocess.Popen = was
        self.binary, self.home, self.db, self.at = binary, home, db, at

    def rest(self):
        """Until the search is done, in ms; None for a build that has none."""
        while True:
            try:
                d = json.loads(self.call("look", dump="later", input="{}"))
            except (ValueError, KeyError):
                return None
            if "busy" not in d:
                return None
            if not d["busy"]:
                return d["ms"]
            time.sleep(0.003)

    def start(self, session):
        env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "HIPPO_HOME": self.home, "HIPPO_DB": self.db, "HF_HUB_OFFLINE": "1", "TZ": "UTC"}
        said = json.dumps({"session_id": session, "cwd": self.at, "source": "startup", "hook_event_name": "SessionStart"})
        t = time.perf_counter()
        subprocess.run([self.binary, "hook", "session-start", "--namespace", "proj"], input=said, capture_output=True, text=True, env=env, cwd=self.at, check=True)
        return 1000 * (time.perf_counter() - t)


def tell(name, v):
    v = sorted(v)
    if v:
        print(f"  {name}: {len(v)}, median {statistics.median(v):.2f}, nine of ten {v[int(.9 * len(v))]:.2f}, most {v[-1]:.1f}")


def sets(raw, opened, most):
    """(name, store, [(commit, edit)])"""
    R = random.Random(1)
    for name in ("hermes-agent", "hippo-mem"):
        d = json.load(open(f"{raw}/{name}.json", encoding="utf-8"))
        edits = [(c["commit"], e) for c in d["commits"] for e in c["edits"] if not e["moved"] and e["old"]]
        yield name, f"{raw}/{name}.db", R.sample(edits, min(most // 2, len(edits)))
    for at in sorted(glob.glob(f"{opened}/repos/*")):
        yield "open", f"{opened}/{os.path.basename(at)}.db", [(c, e) for c, _ in E.commits(at, None)[1:] for e in E.edits(at, c) if not e["moved"] and e["old"]]


def main():
    p = argparse.ArgumentParser()
    for x in ("new", "old", "raw", "open"):
        p.add_argument(x)
    p.add_argument("--count", action="store_true")
    p.add_argument("--edits", type=int, default=600)
    a = p.parse_args()
    count, most = a.count, a.edits
    new, old, raw, opened = map(os.path.abspath, (a.new, a.old, a.raw, a.open))
    load = lambda: os.getloadavg()[0]  # noqa: E731
    if not count and load() >= LIMIT:
        raise SystemExit(f"not measured: load {load():.1f}")
    names = ["old", "copy", "new"]
    got, starts, loads, stopped, other = collections.defaultdict(list), [], [], False, 0
    R = random.Random(3)
    with tempfile.TemporaryDirectory() as work:
        # All three from the same folder: where a program lies tells in how fast it starts.
        for n, b in zip(names, (old, old, new)):
            shutil.copy(b, f"{work}/{n}")
        for name, db, todo in sets(raw, opened, most):
            servers = []
            for n, b in ((n, f"{work}/{n}") for n in names):
                at = os.path.realpath(work) + f"/{os.path.basename(db)}-{n}"
                os.makedirs(f"{at}/in")
                subprocess.run(["git", "init", "-q", f"{at}/in"], check=True)
                shutil.copyfile(db, f"{at}/m.db")
                servers.append(Server(b, f"{at}/home", f"{at}/m.db", f"{at}/in").ready())
            for k, (c, e) in enumerate(todo):
                if k % 20 == 0:
                    loads.append(load())
                    if not count and loads[-1] >= LIMIT:
                        print(f"stopped: load {loads[-1]:.1f}")
                        stopped = True
                        break
                    for _ in range(0 if count else 4):
                        row = [0] * 3
                        for j in R.sample(range(3), 3):
                            row[j] = servers[j].start(f"start{len(starts)}")
                        starts.append(row)
                row, words = [None] * 3, [None] * 3
                for j in R.sample(range(3), 3):
                    s = servers[j]
                    p = f"{s.at}/{e['path']}"
                    os.makedirs(os.path.dirname(p), exist_ok=True)
                    with open(p, "w", encoding="utf-8") as f:
                        f.write("\n".join(e["file"]) if "file" in e else e["new"] + "\n")
                    said = {"event": "PostToolUse", "tool": "Edit", "error": "", "agent": "", "session": f"{c[:12]}-{len(loads)}-{k}", "input": json.dumps({"file_path": p, "old_string": e["old"], "new_string": e["new"]})}
                    before = instructions(s.p.pid) if count else 0
                    t = time.perf_counter()
                    r = s.call("look", **{x: y for x, y in said.items() if x != "tool"}, tool="Edit")
                    ms = 1000 * (time.perf_counter() - t)
                    then = instructions(s.p.pid) if count else 0
                    took = s.rest()
                    if count:
                        ms, took = (then - before) / 1e6, (instructions(s.p.pid) - then) / 1e6
                    row[j], words[j] = ms, r
                    what = "tells" if r != "{}" else "silent"
                    if name != "open":
                        got[names[j], what].append(ms)
                    if j == 2:
                        if name != "open":
                            got["new", "search"].append(took or 0)
                        # What waits is asked with the next call, which here is a command that no note is near to.
                        if os.path.exists(f"{s.home}/sessions/{said['session']}.asks"):
                            nothing = dict(said, input=json.dumps({"command": "ls"}))
                            before = instructions(s.p.pid) if count else 0
                            t = time.perf_counter()
                            q = s.call("look", **{x: y for x, y in nothing.items() if x != "tool"}, tool="Bash")
                            ms = (instructions(s.p.pid) - before) / 1e6 if count else 1000 * (time.perf_counter() - t)
                            got["new", "asks" if "You changed" in q else "does not ask"].append(ms)
                other += words[0] != words[2]
                if name != "open":
                    got["row", ""].append(row)
            for s in servers:
                s.end()
            if stopped:
                break
    rows = got.pop(("row", ""), [])
    if not rows:
        raise SystemExit("nothing measured")
    print(f"{len(rows)} edits, load {min(loads):.1f} to {max(loads):.1f};", "millions of instructions" if count else "ms")
    print(f"  the hook of an edit says something else than the old build: {other} times")
    for n in names:
        for what in ("silent", "tells"):
            tell(f"{n}, {what}", got[n, what])
    tell("new, a call that brings a question", got["new", "asks"])
    tell("new, the search after the hook has answered (nobody waits)", got["new", "search"])
    R = random.Random(2)
    for n, k in (("copy", 1), ("new", 2)):
        diff = [r[k] - r[0] for r in rows]
        b = sorted(statistics.median(R.choices(diff, k=len(diff))) for _ in range(1000))
        print(f"  {n} against old, the same edit: median {statistics.median(diff):+.3f} ({b[25]:+.3f} to {b[974]:+.3f}), mean {statistics.mean(diff):+.3f}")
    for n, k in (("copy", 1), ("new", 2)) if starts else ():
        rel = lambda g: 100 * (statistics.median(r[k] for r in g) / statistics.median(r[0] for r in g) - 1)  # noqa: E731, B023
        b = sorted(rel(R.choices(starts, k=len(starts))) for _ in range(1000))
        print(f"  session start, {n} against old: {rel(starts):+.1f}% ({b[25]:+.1f} to {b[974]:+.1f}), {len(starts)} each")
    if not count:
        v, w = sorted(got["new", "silent"] + got["new", "tells"]), got["new", "asks"]
        print(f"bar 5: nothing asked {statistics.median(v):.1f} (10) and {v[int(.9 * len(v))]:.1f} (50); a question {statistics.median(w) if w else float('nan'):.1f} (100)")


main()
