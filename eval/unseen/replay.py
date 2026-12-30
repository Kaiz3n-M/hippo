"""Which filter or limit keeps a needed note from the agent at the session start and the prompt. No model but hippo-mem's own.

    replay.py KEEP WORK BIN [out.json] [short] [large]        short: without find; large: the sets of together among 1,000 more notes

BIN is a build with trace.patch, which writes what the search went through to stderr (lines "UNSEEN words|read|beside"). Used-up material only: the bugs of
sde-bench, the two blind sets of ../together.
Of ../find the first development set, with its notes as an agent would save them, all 6 projects' in one store and each project's alone."""
import calendar
import collections
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import time
from ast import literal_eval
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path += [HERE + "/../together", HERE]
from marks import MARKS, SECOND  # noqa: E402
from needs import NEEDS  # noqa: E402
from parts import PARTS  # noqa: E402

K, W, BIN = sys.argv[1] + "/", sys.argv[2], sys.argv[3]
flat = lambda t: " ".join(t.split())  # noqa: E731
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
ASK = "Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."


def home(tag, db):
    h = f"{W}/h/{tag}"
    shutil.rmtree(h, ignore_errors=True)
    for x in ("hippo", "cwd", "claude"):
        os.makedirs(f"{h}/{x}")
    os.symlink(K + "models", h + "/hippo/models")
    a, b = sqlite3.connect(f"file:{db}?mode=ro&immutable=1", uri=True), sqlite3.connect(h + "/hippo/memory.db")
    a.backup(b)
    b.close()
    return h


def env(h):
    return {"PATH": "/usr/bin:/bin", "HOME": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "CLAUDE_PROJECT_DIR": h + "/cwd", "HF_HUB_OFFLINE": "1", "TZ": "UTC"}


def hook(h, event, ns, prompt=""):
    p = subprocess.run(["nice", BIN, "hook", event, "--namespace", ns], cwd=h + "/cwd", env=env(h), text=True, capture_output=True, input=json.dumps({"cwd": h + "/cwd", "session_id": "s", "prompt": prompt, "source": "startup"}))
    assert p.returncode == 0, p.stderr
    return p.stdout, p.stderr


def went(err, kind):
    m = re.search(rf"(?m)^UNSEEN {kind} (.*)$", err)
    return m and m.group(1)


def one(tag, db, ns, prompt, parts):
    """For each part (its notes): shown at the start, at the prompt, or what stopped it at the prompt."""
    h = home(tag, db)
    start, prompted = hook(h, "session-start", ns)[0], hook(h, "prompt", ns, prompt)
    out, err = prompted
    a, b = ({int(x) for x in FULL.findall(t)} for t in (start, out))
    c = sqlite3.connect(h + "/hippo/memory.db")
    why = dict(c.execute("SELECT i.id, i.why FROM receipt_items i JOIN receipts r USING (seq) WHERE r.via = 'prompt'"))
    of = dict(c.execute("SELECT id, session FROM memory_origin WHERE session IS NOT NULL")) if c.execute("SELECT 1 FROM sqlite_master WHERE name = 'memory_origin'").fetchone() else {}
    c.close()
    found = collections.Counter(of[i] for i in b if i in of).most_common(1)
    words, read = literal_eval(went(err, "words") or "[]"), literal_eval(went(err, "read") or "[]")
    place = {i: n for n, (i, _) in enumerate(read)}
    beside = went(err, "beside")
    near, order, best = {}, [], []
    if beside:
        best, near, order = (literal_eval(x) for x in re.fullmatch(r"(\[.*?\]) (\[.*?\]) all (\[.*\])", beside).groups())
        near = dict(near)
    rows = []
    for p in parts:
        p = set(p)
        r = {"start": bool(p & a), "prompt": bool(p & b), "long": bool(words)}
        if not (p & a or p & b):
            i = min(p, key=lambda x: (place.get(x, 99), words.index(x) if x in words else 999))
            if words:
                r["stop"] = "silent" if not b and place.get(i, 99) < 8 else "named" if why.get(i) == "begins" else "no room" if why.get(i) == "room" else "read, not among the best 4" if i in place else "words, not among the best 8" if i in words else "no word in common, or far down"
            else:
                r["stop"] = {"check": "silent", "begins": "named", "room": "no room", "outranked": "matched, others better"}.get(why.get(i), "did not match" if b else "silent")
            r["rank"] = words.index(i) + 1 if i in words else None
            r["beside"] = ("no two notes of one conversation shown" if not found or found[0][1] < 2 else "two or more shown, of another conversation" if found[0][0] not in {of.get(i) for i in p} else
                           "two shown, but too far apart, or the prompt asks for many" if not best else "allowed, but only two come along" if p & set(near) else "saved too far from them, or too unlike")
        rows.append(r)
    shutil.rmtree(h)
    return {"tag": tag, "shown": sorted(a | b), "at prompt": sorted(b), "rows": rows}


def jobs():
    tasks = {t["task_id"]: t for t in map(json.loads, open(K + "sdebench/data/tasks.jsonl", encoding="utf-8"))}
    said = {s.split("\n")[0]: [(int(i), flat(x)) for i, x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s)] for s in re.split(r"(?m)^## ", open(K + "sdebench/live/stored.md", encoding="utf-8").read())[1:]}
    for t, notes in said.items():
        b, db = t.removeprefix("boltons-"), f"{K}sdebench/stores/{t}.plain.db"
        c = sqlite3.connect(f"file:{db}?mode=ro&immutable=1", uri=True)
        at = {flat(x): i for i, x in c.execute("SELECT id, text FROM memories")}
        to = {i: at[x] for i, x in notes}
        for name, parts in (("sde", PARTS[b]), ("unused", [n for _, n in NEEDS.get(b, []) if n])):
            if parts:
                yield name + "." + b, db, "boltons", ASK.format(tasks[t]["bug_report"]), [[to[i] for i in p] for p in parts]
    for d, marks in (("together", MARKS), ("together2", SECOND)):
        for q in json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))["queries"]:
            task = q["is"] == "task"
            yield f"{d if task else 'ordinary'}.{q['id']}", f"{K}{d}/{'large' if 'large' in sys.argv else 'small'}.db", "proj", q["q"], marks[q["chat"]][q["decision"]][0] if task else []
    if "short" in sys.argv:
        return
    notes = [n for n in json.load(open(K + "find/dev/short.json", encoding="utf-8")) if n["stored"]]
    asks = [q for q in json.load(open(K + "find/dev/dev.json", encoding="utf-8"))["asks"] if q["stored"]]
    for w in [*sorted({n["world"] for n in notes}), "all"]:
        db = store("find-" + w, [n for n in notes if w in (n["world"], "all")])
        c = sqlite3.connect(db)
        at = {flat(x): i for i, x in c.execute("SELECT id, text FROM memories")}
        c.close()
        for q in asks:
            need = sorted((n for n in notes if n["case"] == q["case"] and (n["rule"] or n["later"])), key=lambda n: n["later"])
            if w in (q["world"], "all") and need and flat(need[-1]["text"]) in at:
                yield f"find-{'one' if w == 'all' else 'own'}.{w}.{q['id']}", db, "proj", q["q"], [[at[flat(need[-1]["text"])]]]


def store(name, notes):
    db = f"{W}/st/{name}.db"
    os.makedirs(W + "/st", exist_ok=True)
    if not os.path.exists(db):
        h = f"{W}/h/{name}"
        for x in ("hippo", "cwd", "claude"):
            os.makedirs(f"{h}/{x}", exist_ok=True)
        os.symlink(K + "models", h + "/hippo/models")
        with open(h + "/notes.jsonl", "w") as f:
            f.writelines(json.dumps({"namespace": "proj", "text": n["text"], "created_at": int(calendar.timegm(time.strptime(n["date"], "%Y-%m-%d"))), "tags": []}) + "\n" for n in notes)
        subprocess.run(["nice", BIN, "import", h + "/notes.jsonl"], cwd=h + "/cwd", env=env(h) | {"HIPPO_DB": db}, check=True, capture_output=True)
        c = sqlite3.connect(db)
        c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        c.close()
        shutil.rmtree(h)
    return db


if __name__ == "__main__":
    with ThreadPoolExecutor(3) as ex:
        got = list(ex.map(lambda j: one(*j), jobs()))
    if len(sys.argv) > 4:
        json.dump(got, open(sys.argv[4], "w"), indent=0)
    for s in ("sde", "unused", "together", "together2", "find-own", "find-one")[: 4 if "short" in sys.argv else 6]:
        x = [r for g in got if g["tag"].split(".")[0] == s for r in g["rows"]]
        tasks = [g for g in got if g["tag"].split(".")[0] == s]
        lost = [r for r in x if "stop" in r]
        print(f"\n{s}: {len(tasks)} tasks, {len(x)} parts, shown {len(x) - len(lost)} (at the start {sum(r['start'] for r in x)}, at the prompt {sum(r['prompt'] for r in x)}), not {len(lost)}, at {sum(any('stop' in r for r in g['rows']) for g in tasks)} tasks")
        for k, n in collections.Counter(r["stop"] for r in lost).most_common():
            print(f"   {n:4} {k}   | then: " + ", ".join(f"{m} {b}" for b, m in collections.Counter(r["beside"] for r in lost if r["stop"] == k).most_common()))
