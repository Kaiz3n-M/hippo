"""Long messages asked with long messages: is the sentence that states the rule in what hippo gives?   (gen.py writes the material, README.md has the rule)

    find.py stores DATA.json W --bin BIN            a store for each project ("own") and one with the notes of all ("all")
    find.py run    DATA.json W --bin BIN --tag T    every question to the prompt hook and to `recall`, in both stores; W/rows-T.jsonl
    find.py score  DATA.json W --tags OLD NEW       tables, differences with intervals, plain text search (SQLite FTS5) at the same length
    find.py times  DATA.json W --bins OLD NEW --db DB    both by turns, in a big store (that of ../hops with 10,000 notes)

$HIPPO_MODELS is a folder with hippo's models. Everything resumes. Stdlib only.
"""
import argparse
import collections
import json
import os
import pathlib
import random
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(E / "hops"))
from hops import TODAY, Server  # noqa: E402

LOCK = threading.Lock()
flat = lambda s: re.sub(r"\W+", " ", s).lower().strip()  # noqa: E731
STORES = ("own", "all")


def load(path):
    d = json.load(open(path, encoding="utf-8"))
    d["notes"] = [n for n in d["notes"] if n["stored"]]
    return d, list(dict.fromkeys(q["world"] for q in d["asks"]))


def notes_of(d, w, store):
    return [n for n in d["notes"] if store == "all" or n["world"] == w]


def asks_of(d, worlds, w):
    """Those of the project, and as many from two others, which nothing in it answers."""
    own = [q for q in d["asks"] if q["world"] == w]
    i = worlds.index(w)
    other = [q for q in d["asks"] if q["world"] in (worlds[(i + 1) % len(worlds)], worlds[(i + 2) % len(worlds)]) and q["stored"] and sum(map(ord, q["id"])) % 4 == 0]
    return [(q, "stored" if q["stored"] else "nothing") for q in own] + [(q, "foreign") for q in other]


def db(a, w, store):
    return f"{a.w}/stores/{w if store == 'own' else 'all'}.db"


def stores(a, d, worlds):
    def one(w):
        to = db(a, w, "own" if w != "all" else "all")
        if os.path.exists(to + ".done"):
            return
        for f in pathlib.Path(to).parent.glob(pathlib.Path(to).name + "*"):
            f.unlink()
        s, odd = Server(a.w, a.bin, to, "proj"), 0
        for n, m in enumerate(notes_of(d, w, "all" if w == "all" else "own")):
            s.day(m["date"], n % 600)
            odd += not s.call("remember", text=m["text"]).startswith("saved #")
        s.day(TODAY)
        s.ready().close()
        c = sqlite3.connect(to)
        c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        print(w, c.execute("SELECT count(*) FROM memories").fetchone()[0], "notes;", odd, "with another reply", flush=True)
        c.close()
        open(to + ".done", "w").close()
    os.makedirs(f"{a.w}/stores", exist_ok=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(one, [*worlds, "all"]))


def hook(s, binary, prompt, session):
    p = subprocess.run([os.path.abspath(binary), "hook", "prompt", "--namespace", "proj"], cwd=s.cwd, env=s.env, text=True, capture_output=True, input=json.dumps({"cwd": s.cwd, "session_id": session, "prompt": prompt}))
    if p.returncode:
        raise SystemExit(p.stderr)
    return "".join(re.findall(r"<hippo-memory>.*?</hippo-memory>\n?", p.stdout, re.S))


def run(a, d, worlds):
    path, done = f"{a.w}/rows-{a.tag}.jsonl", set()
    if os.path.exists(path):
        done = {(r["world"], r["store"], r["id"]) for r in map(json.loads, open(path))}

    def one(job):
        w, store = job
        todo = [(q, k) for q, k in asks_of(d, worlds, w) if (w, store, q["id"]) not in done and (store == "own" or k != "foreign")]
        if not todo:
            return
        # A copy, as the hook may save what a prompt states; it goes back after each.
        mine = f"{a.w}/tmp/{a.tag}-{w}-{store}.db"
        os.makedirs(f"{a.w}/tmp", exist_ok=True)

        def fresh(to):
            for x in ("", "-wal", "-shm"):
                pathlib.Path(to + x).unlink(missing_ok=True)
            subprocess.run(["cp", "-c", db(a, w, store), to], check=True)
        fresh(mine)
        s = Server(a.w, a.bin, mine, "proj", a.env)
        s.ready()
        h = dict(s.env, HIPPO_DB=mine + ".hook")
        for q, kind in todo:
            r = s.call("recall", query=q["q"])
            fresh(mine + ".hook")
            o = argparse.Namespace(cwd=s.cwd, env=h)
            got = hook(o, a.bin, q["q"], f"{a.tag}-{w}-{store}-{q['id']}")
            with LOCK, open(path, "a") as f:
                f.write(json.dumps({"world": w, "store": store, "id": q["id"], "is": kind, "recall": r, "hook": got}) + "\n")
        s.close()
    with ThreadPoolExecutor(a.jobs) as ex:
        list(ex.map(one, [(w, z) for z in STORES for w in worlds]))
    shutil.rmtree(f"{a.w}/tmp", ignore_errors=True)


class Bm25:
    def __init__(self, notes):
        self.c = sqlite3.connect(":memory:")
        self.c.execute("CREATE VIRTUAL TABLE n USING fts5(text, tokenize='porter unicode61')")
        self.c.executemany("INSERT INTO n(text) VALUES (?)", [(x["text"],) for x in notes])

    def rank(self, q, k=60):
        w = list(dict.fromkeys(re.findall(r"\w+", q.lower())))
        return [r[0] for r in self.c.execute("SELECT text FROM n WHERE n MATCH ? ORDER BY bm25(n), rowid LIMIT ?", (" OR ".join(f'"{x}"' for x in w), k))]


def fill(texts, room, most, first=True):
    """The best notes that fit; the first in any case, if `first`."""
    out, used = [], 0
    for t in texts:
        if len(out) < most and (first and not out or used + len(t) <= room):
            out.append(t)
            used += len(t)
    return "\n".join(out)


def spread(rows, f, n=4000):
    """Mean of `f` with its 95% range: the places in the code are drawn again, not the questions."""
    by = collections.defaultdict(list)
    for r in rows:
        by[r["case"]].append(f(r))
    g = [(sum(v), len(v)) for v in by.values()]
    if not g:
        return "-"
    r = random.Random(1)
    m = sorted(sum(x[0] for x in s) / sum(x[1] for x in s) for s in (r.choices(g, k=len(g)) for _ in range(n)))
    return f"{100 * sum(x[0] for x in g) / sum(x[1] for x in g):+.1f} ({100 * m[int(n * .025)]:+.1f} to {100 * m[int(n * .975)]:+.1f})"


def read(a, d, worlds, tags):
    """One row for each question and store: what each way gave, and whether the rule is in it."""
    asks = {q["id"]: q for q in d["asks"]}
    got = {t: {(r["world"], r["store"], r["id"]): r for r in map(json.loads, open(f"{a.w}/rows-{t}.jsonl"))} for t in tags}
    keys = [k for k in got[tags[0]] if all(k in got[t] for t in tags)]
    room = {z: statistics.mean(len(got[tags[-1]][k]["recall"]) for k in keys if k[1] == z and got[tags[0]][k]["is"] == "stored") for z in STORES if any(k[1] == z for k in keys)}
    index = {}
    out = []
    for k in keys:
        w, z, i = k
        q = asks[i]
        x = w if z == "own" else "all"
        if x not in index:
            index[x] = Bm25(notes_of(d, w, z))
        best = index[x].rank(q["q"])
        say = {f"{way}-{t}": got[t][k][way] for t in tags for way in ("recall", "hook")}
        say |= {"recall-bm25": fill(best, room[z], 10), "hook-bm25": fill(best, 1000, 3), "hook-bm25-strict": fill(best, 1000, 3, False)}
        r = {"world": w, "store": z, "id": i, "is": got[tags[0]][k]["is"], "kind": q["kind"], "form": q["form"], "case": q["case"], "later": bool(q["later"]), "say": say}
        rule, later = flat(q["rule"]), flat(q["later"] or "")
        r["has"] = {n: (later or rule) in flat(s) for n, s in say.items()}
        r["old"] = {n: bool(later) and rule in flat(s) for n, s in say.items()}
        out.append(r)
    return out


def score(a, d, worlds):
    rows = read(a, d, worlds, a.tags)
    old, new = a.tags[0], a.tags[-1]
    ways = list(rows[0]["say"])
    for z in STORES:
        R = [r for r in rows if r["store"] == z]
        S = [r for r in R if r["is"] == "stored"]
        if not S:
            continue
        print(f"\n## store {z}: {len(S)} questions with an answer, {len({r['case'] for r in S})} places\n")
        print("| | all | " + " | ".join(("report", "log", "long", "short", "commit", "talk", "note", "changed later")) + " | characters | " + " | ".join(f"shown, {k}" for k in ("nothing stored", "foreign")) + " |\n|---|" + "---:|" * 12)
        for w in ways:
            pc = lambda v: f"{100 * statistics.mean(r['has'][w] for r in v):.0f}" if v else "-"  # noqa: E731
            cells = [f"**{pc(S)}**"] + [pc([r for r in S if r["kind"] == k]) for k in ("report", "log", "long", "short")] + [pc([r for r in S if r["form"] == k]) for k in ("commit", "talk", "note")] + [pc([r for r in S if r["later"]])]
            said = [f"{100 * statistics.mean(bool(r['say'][w]) for r in v):.1f} of {len(v)}" if v else "-" for v in ([r for r in R if r["is"] == "nothing"], [r for r in R if r["is"] == "foreign"])]
            print(f"| {w} | " + " | ".join(cells) + f" | {statistics.mean(len(r['say'][w]) for r in S):.0f} | " + " | ".join(said) + " |")
        print()
        for way in ("recall", "hook"):
            for b in (old, "bm25"):
                if b != new:
                    print(f"{way}: {new} - {b}: " + spread(S, lambda r: r["has"][f"{way}-{new}"] - r["has"][f"{way}-{b}"]), "; long ones only:", spread([r for r in S if r["kind"] != "short"], lambda r: r["has"][f"{way}-{new}"] - r["has"][f"{way}-{b}"]))
        N = [r for r in R if r["is"] != "stored"]
        if N:
            print("hook, something shown where nothing is stored: " + spread(N, lambda r: bool(r["say"][f"hook-{new}"]) - bool(r["say"][f"hook-{old}"])))
        L = [r for r in S if r["later"]]
        for w in ways:
            both = [r for r in L if r["has"][w] and r["old"][w]]
            if L and w.startswith("recall"):
                first = sum(flat(r["say"][w]).find(flat(next(q for q in d["asks"] if q["id"] == r["id"])["later"])) < flat(r["say"][w]).find(flat(next(q for q in d["asks"] if q["id"] == r["id"])["rule"])) for r in both)
                print(f"{w}, changed later: new rule {sum(r['has'][w] for r in L)} of {len(L)}, both {len(both)}, the new one first {first}, only the old one {sum(r['old'][w] and not r['has'][w] for r in L)}")


def times(a, d, worlds):
    """Median milliseconds of the hook and of `recall`, old and new by turns, three rounds of 20 prompts of each length."""
    ns = sqlite3.connect(a.db).execute("SELECT namespace FROM memories GROUP BY 1 ORDER BY count(*) DESC").fetchone()[0]
    s = []
    for i, b in enumerate(a.bins):
        os.makedirs(f"{a.w}/time{i}", exist_ok=True)
        subprocess.run(["cp", "-c", a.db, f"{a.w}/time{i}/m.db"], check=True)
        s.append(Server(f"{a.w}/time{i}", b, f"{a.w}/time{i}/m.db", ns).ready())
    for name, of in (("short", ("short",)), ("long", ("report", "log", "long"))):
        q = [q["q"] for q in d["asks"] if q["kind"] in of]
        q = q[::max(1, len(q) // 20)][:20]
        ms = {(w, i): [] for w in ("hook", "recall") for i in (0, 1)}
        for r in range(4):
            for n, x in enumerate(q):
                for i in ((0, 1) if (n + r) % 2 else (1, 0)):
                    for w in ("hook", "recall"):
                        t = time.perf_counter()
                        if w == "hook":
                            subprocess.run([os.path.abspath(a.bins[i]), "hook", "prompt", "--namespace", ns], cwd=s[i].cwd, env=s[i].env, text=True, capture_output=True, input=json.dumps({"cwd": s[i].cwd, "session_id": f"{name}{r}{n}", "prompt": x}))
                        else:
                            s[i].call("recall", query=x)
                        if r:
                            ms[w, i].append(1e3 * (time.perf_counter() - t))
        for w in ("hook", "recall"):
            m = [statistics.median(ms[w, i]) for i in (0, 1)]
            print(f"{w}, {name} prompts: {m[0]:.0f} -> {m[1]:.0f} ms ({100 * (m[1] / m[0] - 1):+.0f}%); load {os.getloadavg()[0]:.1f}", flush=True)
    for x in s:
        x.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=("stores", "run", "score", "times"))
    ap.add_argument("data")
    ap.add_argument("w")
    ap.add_argument("--bin")
    ap.add_argument("--bins", nargs=2)
    ap.add_argument("--db")
    ap.add_argument("--tag")
    ap.add_argument("--tags", nargs="+")
    ap.add_argument("--env", nargs="*", default=[])
    ap.add_argument("--jobs", type=int, default=3)
    a = ap.parse_args()
    a.w = os.path.realpath(a.w)
    globals()[a.do](a, *load(a.data))


if __name__ == "__main__":
    main()
