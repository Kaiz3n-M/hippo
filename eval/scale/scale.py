#!/usr/bin/env python3
"""The notes of PLAN.md: the 685 of eval/small/test and made fillers like them, and the stores that hold them.

  scale.py hard            how like the needed notes the fillers are, by the vectors of the master store

The programs that use it (measure.py here, run.py of eval/models) set TEST_WORK and TEST_BINS."""
import functools
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import time
import uuid

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
SMALL = H + "/../small/test"
J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
STORED, MARKS = J(SMALL + "/stored.json"), J(SMALL + "/material/marks.json")
SIZES, BASE = (700, 2000, 5000, 10000), 1790848800
# Other products than any of the material: what a filler says is about one of these, so it is never true of the task.
APPS = "Otter Foxglove Harbour Kestrel Juniper Marlin Teasel Bramble Osprey Thistle Curlew Rowan Pipit Sorrel".split()
DAYS = "Monday Tuesday Wednesday Thursday Friday Saturday Sunday".split()
MONTHS = "January February March April June July August September October November December".split()
WORDS = "two three four five six seven eight nine ten twelve".split()
h = lambda *x: int(hashlib.sha256("|".join(map(str, x)).encode()).hexdigest(), 16)  # noqa: E731
sid = lambda a, b: str(uuid.uuid5(uuid.NAMESPACE_URL, f"small/{a}/{b}"))  # noqa: E731


def the36():
    """The 36 tasks of eval/models: the half by hash of the tasks that need a note."""
    ts = [(n, i) for n in sorted(STORED) for i in os.listdir(f"{SMALL}/material/{n}/checks") if i not in ("near", "none") and any(MARKS.get(f"{n}/{i}", {}).get("parts", []))]
    return sorted(ts, key=lambda t: hashlib.sha256("/".join(t).encode()).hexdigest())[:(len(ts) + 1) // 2]


NEEDED = {(n, x) for n, i in the36() for p in MARKS[f"{n}/{i}"]["parts"] for x in p}


def originals():
    """(made at, conversation, text, (project, note)) of the 685, with the times of eval/models' third part."""
    out = []
    for j, n in enumerate(sorted(STORED)):
        cs = [c["id"] for c in J(f"{SMALL}/material/{n}/conversations.json")]
        at = {c: BASE + 86400 * round(80 * i / max(1, len(cs) - 1)) for i, c in enumerate(cs)}
        out += [(at[c] + 100 * k + j, sid(n, c), text, (n, i)) for k, (i, c, text) in enumerate(STORED[n]["all"])]
    return out


def other(text, r):
    """The same kind of statement with other values: numbers, days, months and number words."""
    def number(m):
        v = int(m.group())
        if m.start() and text[m.start() - 1] == ":" or v > 1900:
            return m.group()
        step = 5 if v >= 10 and v % 5 == 0 else 1
        return str(v + step * (1 + h(text, r, m.start()) % 3))
    t = re.sub(r"\d+", number, text)
    for names, k in ((DAYS, 1 + r % 6), (MONTHS, 1 + r % 10), (WORDS, 1 + r % 9)):
        t = re.sub(r"\b(" + "|".join(names) + r")\b", lambda m: names[(names.index(m.group()) + k) % len(names)], t)
    return t


def fillers():
    """In a fixed order: round after round over the 685, each round those of the needed notes first."""
    base = originals()
    out, seen = [], {t for _, _, t, _ in base}
    for r, app in enumerate(APPS, 1):
        for _, conv, text, key in sorted(base, key=lambda x: (x[3] not in NEEDED, h(x[2], r))):
            t = f"In the {app} app: {other(text, r)}"
            if t not in seen:
                seen.add(t)
                k = len(out)
                out.append((BASE + 86400 * (h(t) % 81) + 20000 + k, sid(app, conv), t, None))
    return out


@functools.lru_cache
def notes(size):
    """The store of a size: the 685 and as many fillers as make it, oldest first. 700 has 15 fillers."""
    base = originals()
    return sorted(base + fillers()[:size - len(base)], key=lambda x: x[0])


ENV = lambda d: {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1", "RAYON_NUM_THREADS": "2", "VECLIB_MAXIMUM_THREADS": "2"}  # noqa: E731


def held():
    """All three build locks are held: somebody takes timings."""
    import fcntl
    k = 0
    for n in ("build", "build2", "build3"):
        with open(f"{os.environ['TEST_LOCKS']}/{n}.lock", "a") as f:
            try:
                fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                fcntl.flock(f, fcntl.LOCK_UN)
            except OSError:
                k += 1
    return k == 3


def master(work, hippo, models):
    """One store with the notes of the largest size, all vectors made. Its ids are kept by all smaller stores."""
    d = work + "/master"
    if os.path.exists(d + "/done"):
        return d
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d + "/home")
    os.makedirs(d + "/repo")
    os.symlink(models, d + "/home/models")
    e, cwd = {**ENV(d), "HIPPO_NO_MODEL": "1"}, d + "/repo"
    mem = lambda *a: subprocess.run([hippo, *a], env=e, cwd=cwd, check=True, capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout  # noqa: E731
    subprocess.run(["git", "init", "-q", cwd], check=True)
    mem("remember", "a probe for the name of the project")
    c = sqlite3.connect(d + "/home/memory.db")
    ns = c.execute("SELECT namespace FROM memories").fetchone()[0]
    c.close()
    for f in ("memory.db", "memory.db-wal", "memory.db-shm"):
        if os.path.exists(f"{d}/home/{f}"):
            os.remove(f"{d}/home/{f}")
    all_ = notes(max(SIZES))
    with open(d + "/notes.jsonl", "w", encoding="utf-8") as f:
        for at, _, text, _ in all_:
            f.write(json.dumps({"namespace": ns, "text": text, "created_at": at, "tags": ["captured"]}) + "\n")
    mem("import", d + "/notes.jsonl", "--yes")
    c = sqlite3.connect(d + "/home/memory.db")
    got = c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL ORDER BY created_at").fetchall()
    assert [t for _, t in got] == [x[2] for x in all_], f"{len(got)} of {len(all_)} notes"
    c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
    c.execute("CREATE TRIGGER IF NOT EXISTS memory_origin_gone AFTER DELETE ON memories BEGIN DELETE FROM memory_origin WHERE id = OLD.id; END")
    for (i, _), (at, session, _, _) in zip(got, all_):
        c.execute("UPDATE memories SET source = 'session' WHERE id = ?", (i,))
        c.execute("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (i, session, at))
    c.commit()
    c.close()
    warm(d, hippo)
    c = sqlite3.connect(d + "/home/memory.db")
    c.execute("PRAGMA journal_mode=DELETE")
    c.close()
    for y in ("sessions", "run"):
        shutil.rmtree(f"{d}/home/{y}", ignore_errors=True)
    json.dump(ns, open(d + "/done", "w"))
    return d


class Server:
    def __init__(self, hippo, d, cwd):
        self.p, self.k = subprocess.Popen([hippo, "serve"], env=ENV(d), cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True), 0
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "run", "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.p.stdin.flush()

    def call(self, method, params):
        self.k += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.k, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while (x := json.loads(self.p.stdout.readline())).get("id") != self.k:
            pass
        return x

    def tool(self, name, args):
        r = self.call("tools/call", {"name": name, "arguments": args})
        assert "result" in r and not r["result"].get("isError"), r
        return "\n".join(c.get("text", "") for c in r["result"]["content"])

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def warm(d, hippo):
    s, at, last = Server(hippo, d, d + "/repo"), time.time(), 0
    while True:
        while held():
            time.sleep(60)
        s.tool("look", {"event": "x", "tool": "Bash", "input": '{"command": "sh fails.sh"}', "error": "it fails", "session": "", "agent": ""})
        c = sqlite3.connect(d + "/home/memory.db")
        has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
        left = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0] if has else 1
        c.close()
        if not left:
            break
        if time.time() > last + 120:
            last = time.time()
            print(f"{left} notes without vectors, {last - at:.0f} s", flush=True)
        assert time.time() < at + 3600, f"{left} notes still without vectors"
        time.sleep(2)
    s.close()


def derive(master_, size, home, ns, models):
    """The store of one size for the project of namespace `ns`, from the master: the other notes deleted."""
    os.makedirs(home, exist_ok=True)
    shutil.copy2(master_ + "/home/memory.db", home + "/memory.db")
    if not os.path.exists(home + "/models"):
        os.symlink(models, home + "/models")
    keep = {x[2] for x in notes(size)}
    c = sqlite3.connect(home + "/memory.db")
    for i, t in c.execute("SELECT id, text FROM memories").fetchall():
        if t not in keep:
            c.execute("DELETE FROM memories WHERE id = ?", (i,))
    c.execute("UPDATE memories SET namespace = ?", (ns,))
    c.commit()
    assert c.execute("SELECT count(*) FROM memories").fetchone()[0] == len(keep)
    c.execute("VACUUM")
    c.close()


def needed_ids(db, n, task):
    """For each part of a task that stands in a note: the ids of its notes in a store."""
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    ids = {t: i for i, t in c.execute("SELECT id, text FROM memories")}
    c.close()
    text = {i: t for i, _, t in STORED[n]["all"]}
    return [[ids[text[x]] for x in p] for p in MARKS[f"{n}/{task}"]["parts"] if p]


def hard(db):
    """The share of the fillers of each size whose cosine to some needed note is above 0.8 (hippo-mem's own mark
    of a near duplicate) and above 0.7, by each of the two encoders; the same for the other original notes."""
    import array
    import math
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    rows = c.execute("SELECT text, enc, enc2 FROM memories").fetchall()
    c.close()
    text = {(n, i): t for n in STORED for i, _, t in STORED[n]["all"]}
    need = {text[k] for k in NEEDED}
    base = {x[2] for x in originals()}
    for col, name in ((1, "encoder 1"), (2, "encoder 2")):
        vec = {}
        for r in rows:
            v = array.array("b", r[col])  # a byte a dimension
            norm = math.sumprod(v, v) ** 0.5 or 1
            vec[r[0]] = (v, norm)
        targets = [vec[t] for t in need]
        best = {t: max(math.sumprod(v, w) / (a * b) for w, b in targets) for t, (v, a) in vec.items() if t not in need}
        for size in SIZES:
            for label, who in (("fillers", {x[2] for x in notes(size)} - base), ("other original notes", base - need)):
                v = [best[t] for t in who]
                if v and not (label != "fillers" and size != SIZES[0]):
                    print(f"{name}, {size}: {len(v)} {label}, {sum(x >= 0.8 for x in v) / len(v):.0%} at 0.8 or more, {sum(x >= 0.7 for x in v) / len(v):.0%} at 0.7 or more, median {sorted(v)[len(v) // 2]:.2f}", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["hard"]:
        hard(os.path.realpath(os.environ["TEST_WORK"]) + "/master/home/memory.db")
    else:
        sys.exit(__doc__)
