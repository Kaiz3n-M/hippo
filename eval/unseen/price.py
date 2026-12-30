"""What the trials cost in time, at 655, 1,655 and 10,000 notes, every vector made before.   price.py KEEP WORK BIN [warm] [ask] [prompt] [first]

Prompt: from its start until all hooks are done, as Claude Code waits for them; without the trial, with the server asked beside (`ask`) and in the hook's own process (`prompt`); for messages with something to
look at and for those without. After a call: the running server, for the first file read (a). In turns, so that a busy moment hits all alike. `warm` only makes the stores. Take the build locks first."""
import json
import os
import re
import sqlite3
import statistics
import subprocess
import sys
import threading
import time

sys.dont_write_bytecode = True
sys.argv.append("-")
from built import BIN, Server, hook, put, warmed  # noqa: E402
from files import MODULES  # noqa: E402
from replay import K, W, home, store  # noqa: E402

WORDS = ("north", "south", "east", "west", "upper", "lower", "inner", "outer")


def many():
    """10,000: the large store as it is, with where its notes came from, and the notes of the other set in several wordings. Copies of its own notes would crowd out the ones that belong together: with them only 3 of 144 messages had something to look at."""
    out = W + "/st/ten-other.db"
    if not os.path.exists(out):
        os.makedirs(W + "/st", exist_ok=True)
        a, b = sqlite3.connect(warmed("together-large", f"{K}together/large.db", "proj")), sqlite3.connect(out + ".new")
        a.backup(b)
        n = b.execute("SELECT count(*) FROM memories").fetchone()[0]
        rows = sqlite3.connect(f"file:{K}together2/large.db?mode=ro&immutable=1", uri=True).execute("SELECT text, created_at FROM memories").fetchall()
        texts = [(f"{t} (service {w}, {i})", at) for w in WORDS for i, (t, at) in enumerate(rows)][: 10000 - n]
        b.close(), a.close()
        h = home("ten-other", out + ".new")
        with open(h + "/notes.jsonl", "w") as f:
            f.writelines(json.dumps({"namespace": "proj", "text": t, "created_at": at, "tags": []}) + "\n" for t, at in texts)
        from replay import env
        subprocess.run([BIN, "import", h + "/notes.jsonl"], cwd=h + "/cwd", env=env(h), check=True, capture_output=True)
        a, b = sqlite3.connect(h + "/hippo/memory.db"), sqlite3.connect(out)
        a.backup(b)
        b.close(), a.close()
    return warmed("ten-other", out, "proj")


def say(name, took):
    took = sorted(took)
    print(f"   {name}: {statistics.median(took):.1f} ms at the median, {took[int(0.95 * len(took))]:.1f} at 95%, {len(took)} times", flush=True)


def prompt(h, session, text, way=None, server=None):
    """Both hooks at once, as Claude Code starts them; until the later is done. (ms, what the server adds)"""
    said, at = [""], time.perf_counter()
    t = threading.Thread(target=lambda: said.__setitem__(0, server.asked(session, text))) if server else None
    if t:
        t.start()
    hook(BIN, h, "prompt", "proj", session, text, way)
    if t:
        t.join()
    return 1e3 * (time.perf_counter() - at), said[0]


def waits(h, session):
    return "rest" in json.load(open(f"{h}/hippo/sessions/{session}.json"))


def main():
    dbs = [warmed("together-small", f"{K}together/small.db", "proj"), warmed("together-large", f"{K}together/large.db", "proj"), many()]
    if "warm" in sys.argv:
        return
    ways = [w for w in ("ask", "prompt") if w in sys.argv] or ["ask"]
    qs = [q for d in ("together", "together2") for q in json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))["queries"] if q["id"] in MODULES and q["id"] != "millrace-1-2-d0"]
    for db in dbs:
        h = home("price", db)
        subprocess.run(["git", "init", "-q", h + "/cwd"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": h})
        n = sqlite3.connect(db).execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL").fetchone()[0]
        # Which messages have something to look at; the store holds the first of the two sets.
        some, none = [], []
        for q in qs:
            hook(BIN, h, "prompt", "proj", "x" + q["id"], q["q"], "read")
            (some if waits(h, "x" + q["id"]) else none).append(q)
        some, none = some[:25], none[:25]
        print(f"{n} notes, load {os.getloadavg()[0]:.1f}; something to look at: {len(some)} messages, nothing: {len(none)}", flush=True)
        s, ask, took, told = Server(h, "proj"), Server(h, "proj", "ask"), {}, set()
        s.ready(h + "/hippo/memory.db")
        ask.ready(h + "/hippo/memory.db")
        for r in range(-1, 3) if "first" not in sys.argv else ():
            for q in [x for y in zip(some, none) for x in y] + some[len(none):] + none[len(some):]:
                kind = "something" if q in some else "nothing"
                hook(BIN, h, "prompt", "proj", f"{q['id']}-{r}-read", q["q"], "read")
                for way in (None, *ways) if r % 2 else (*ways, None):
                    ms, more = prompt(h, f"{q['id']}-{r}-{way}", q["q"], way, ask if way == "ask" else None)
                    if more:
                        told.add(q["id"])
                    if r >= 0:  # the first round warms
                        took.setdefault(f"prompt, {way or 'as it is'}, {kind} to look at", []).append(ms)
                path, code = MODULES[q["id"]]
                put(h, path, code * 6)  # real files are longer
                at = time.perf_counter()
                s.look(f"{q['id']}-{r}-read", "Read", {"file_path": f"{h}/cwd/{path}"})
                if r >= 0:
                    took.setdefault(f"after a file was read, a, {kind} to look at", []).append(1e3 * (time.perf_counter() - at))
        s.close(), ask.close()
        for k in sorted(took, reverse=True):
            say(k, took[k])
        print(f"   the server told something at {len(told)} messages", flush=True)
        # A session's first prompt, so long after the server was started.
        for late in (0, 0.25, 0.5, 1):
            ms, off, n = [], [], 0
            for i, q in enumerate(some[:16]):
                x = Server(h, "proj", "ask")
                time.sleep(late)
                t, more = prompt(h, f"first-{late}-{i}", q["q"], "ask", x)
                ms.append(t)
                off.append(prompt(h, f"first-{late}-{i}-off", q["q"])[0])
                n += bool(more)
                x.close()
            print(f"   first prompt {late} s after the server: {statistics.median(ms):.0f} ms, without {statistics.median(off):.0f}; told {n} of {len(ms)}", flush=True)


if __name__ == "__main__":
    main()
