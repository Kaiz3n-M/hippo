"""Long prompts by length of the notes and size of the store.   (gen.py and pair.py write the material, SIZES.md has the rule)

    cells.py store DATA.json SHORT.json W --bin BIN                         one store with every note in both lengths; the cells are cut from it
    cells.py run   DATA.json SHORT.json W --arm TAG=BIN [--share N]         every cell to the prompt hook and to `recall`; W/cells-TAG.jsonl
    cells.py score DATA.json SHORT.json W --tags OLD NEW
    cells.py same  DATA.json SHORT.json W --tags OLD NEW                    after two runs with --ordinary: the short questions, byte by byte

A cell is a place in the code, a size and a form of the notes: `short`, `long`, `mixed-short`, `mixed-long` (half of the places of the store in each length; the
needed note short, or long). $HIPPO_MODELS is a folder with hippo's models. Everything resumes. Stdlib only.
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
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from find import LOCK, Bm25, fill, flat, hook, spread  # noqa: E402
from hops import TODAY, Server  # noqa: E402

SIZES = (5, 30, 100, 300, 1000)
FORMS = ("short", "long", "mixed-short", "mixed-long")
LEAST = 400  # characters of a note that counts as long; shorter ones of the long material are left out


class Material:
    def __init__(self, data, short, also=()):
        d = json.load(open(data, encoding="utf-8"))
        self.short, self.long, self.asks = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
        for n in json.load(open(short, encoding="utf-8")):
            self.short[n["case"]].append(n)
        for n in d["notes"]:
            if len(n["text"]) >= LEAST:
                self.long[n["case"]].append(n)
        for q in d["asks"]:
            self.asks[q["case"]].append(q)
        self.bare = {c for c, q in self.asks.items() if not q[0]["stored"]}
        self.world = {c: q[0]["world"] for c, q in self.asks.items()}
        self.worlds = sorted(set(self.world.values()))
        self.cases = sorted(self.asks)
        self.ordinary = False  # the ordinary short questions instead of the long prompts
        # Notes about still other projects, only to fill the large stores: no prompt is about them.
        self.fill = {"short": [], "long": []}
        if also:
            b = Material(*also)
            self.fill = {k: [n for c in b.cases for n in src[c]] for k, src in (("short", b.short), ("long", b.long))}
        self.is_short = {id(n) for ns in [*self.short.values(), self.fill["short"]] for n in ns}

    def key(self, note):
        return ("s:" if id(note) in self.is_short else "l:") + note["id"]

    def needed(self, case, form):
        """The notes that state the rule, the old and the changed one; the last one is what counts. None if one of them is not there in this length."""
        n = [x for x in (self.short if form == "short" else self.long)[case] if x["rule"] or x.get("later")]
        n.sort(key=lambda x: bool(x.get("later")))
        want = 1 + bool(self.asks[case][0]["later"])
        return n if len(n) == want else None

    def cell(self, case, size, form):
        """(ids of the store, the needed note or None, the prompts with what they are), or None if the cell cannot be made."""
        r = random.Random(f"{case} {size} {form}")
        w = self.world[case]
        mine = "short" if form.endswith("short") else "long"
        away = r.sample([x for x in self.worlds if x != w], 2)
        need = [] if case in self.bare else self.needed(case, mine)
        if need is None:
            return None
        # The project's own first, then the others', so that a small store is about one project.
        near, far = [], []
        for c in self.cases:
            if self.world[c] in away or c == case and case not in self.bare:
                continue
            if c in self.bare and c != case:
                continue
            f = mine if c == case else form if form in ("short", "long") else r.choice(("short", "long"))
            # Of a place without its rule: the talk around it, in every second one.
            ns = (self.short if f == "short" else self.long)[c]
            if c == case:
                ns = [x for x in ns if not x["rule"] and not x.get("later")] if sum(map(ord, case)) % 2 else []
                near[:0] = ns
                continue
            (near if self.world[c] == w else far).extend(ns)
        if form in ("short", "long"):
            fill = self.fill[form]
        else:
            fill = [n for k in ("short", "long") for n in r.sample(self.fill[k], len(self.fill[k]) // 2)]
        fill = r.sample(fill, len(fill))
        own = [] if case in self.bare else [x for x in (self.short if mine == "short" else self.long)[case] if x not in need]
        about = own if case not in self.bare else [x for x in near if x["case"] == case]
        rest = [x for x in near if x["case"] != case]
        r.shuffle(about), r.shuffle(rest), r.shuffle(far)
        notes = need + (about[:max(1, size // 10)] + rest + about[max(1, size // 10):] + far + fill)[:max(0, size - len(need))]
        q = [x for x in self.asks[case] if (x["kind"] == "short") == self.ordinary]
        others = [x for c in self.cases if self.world[c] in away and c not in self.bare for x in self.asks[c] if (x["kind"] == "short") == self.ordinary]
        asks = [(x, "nothing" if case in self.bare else "stored") for x in q] + [(x, "foreign") for x in r.sample(others, 2)]
        return notes, need[-1] if need else None, asks


def store(a, m):
    to = f"{a.w}/both.db"
    if os.path.exists(to + ".json"):
        return
    for f in pathlib.Path(a.w).glob("both.db*"):
        f.unlink() if f.is_file() else shutil.rmtree(f)
    s, ids = Server(a.w, a.bin, to, "proj"), {}
    every = [x for src in (m.short, m.long) for c in src for x in src[c]] + m.fill["short"] + m.fill["long"]
    notes = sorted((x["date"], m.key(x), x["text"]) for x in every)
    for n, (d, i, t) in enumerate(notes):
        s.day(d, n % 600)
        g = re.search(r"#(\d+)", s.call("remember", text=t))
        ids[i] = int(g.group(1))
    s.day(TODAY)
    s.ready().close()
    c = sqlite3.connect(to)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    live = {x[0] for x in c.execute("SELECT id FROM memories WHERE superseded_by IS NULL")}
    c.close()
    print(len(ids), "notes,", len(live), "stored")
    json.dump(ids, open(to + ".json", "w"))


def cut(a, ids, notes, m, to):
    subprocess.run(["cp", "-c", f"{a.w}/both.db", to], check=True)
    keep = {ids[m.key(x)] for x in notes}
    c = sqlite3.connect(to)
    c.execute(f"DELETE FROM memories WHERE id NOT IN ({','.join(map(str, keep))})")
    c.commit()
    c.close()


def cells(a, m):
    out = [(c, z, f) for c in m.cases for z in SIZES for f in FORMS]
    random.Random(7).shuffle(out)
    return [x for x in out[:int(len(out) * a.share)] if not a.only or f"{x[1]}-{x[2]}" in a.only]


def run(a, m):
    tag, binary = a.arm.split("=", 1)
    path, ids, done = f"{a.w}/{'short-' if m.ordinary else ''}cells-{tag}.jsonl", json.load(open(f"{a.w}/both.db.json")), set()
    if os.path.exists(path):
        done = {(r["case"], r["size"], r["form"]) for r in map(json.loads, open(path))}

    def one(job):
        c, z, f = job
        if job in done or not (x := m.cell(*job)):
            return
        notes, need, asks = x
        h = f"{a.w}/cut/{tag}-{c}-{z}-{f}"
        shutil.rmtree(h, ignore_errors=True)
        os.makedirs(h)
        cut(a, ids, notes, m, f"{h}/base.db")

        def fresh(to):
            for x in ("", "-wal", "-shm"):
                pathlib.Path(to + x).unlink(missing_ok=True)
            shutil.rmtree(to + "-index", ignore_errors=True)
            subprocess.run(["cp", "-c", f"{h}/base.db", to], check=True)
        fresh(f"{h}/m.db")
        s = Server(f"{a.w}/homes/{tag}", binary, f"{h}/m.db", "proj", a.env)
        if a.ready:
            s.ready()
        rows = []
        for q, k in asks:
            r = "" if a.hook_only else s.call("recall", query=q["q"])
            fresh(f"{h}/h.db")
            o = argparse.Namespace(cwd=s.cwd, env=dict(s.env, HIPPO_DB=f"{h}/h.db"))
            rows.append({"case": c, "size": z, "form": f, "n": len(notes), "id": q["id"], "is": k, "hook": hook(o, binary, q["q"], f"{c}|{z}|{f}|{q['id']}"), "recall": r})
        s.close()
        with LOCK, open(path, "a") as o:
            o.writelines(json.dumps(r) + "\n" for r in rows)
        shutil.rmtree(h, ignore_errors=True)
    os.makedirs(f"{a.w}/homes/{tag}", exist_ok=True)
    with ThreadPoolExecutor(a.jobs) as ex:
        list(ex.map(one, cells(a, m)))
    shutil.rmtree(f"{a.w}/cut", ignore_errors=True)


def read(a, m):
    """One row for each question of each cell: what each way gave, and whether the needed note's rule is in it."""
    asks = {q["id"]: q for c in m.asks.values() for q in c}
    got = {t: {(r["case"], r["size"], r["form"], r["id"]): r for r in map(json.loads, open(f"{a.w}/cells-{t}.jsonl"))} for t in a.tags}
    keys = [k for k in got[a.tags[0]] if all(k in got[t] for t in a.tags)]
    long = [len(got[a.tags[-1]][k]["recall"]) for k in keys if got[a.tags[-1]][k]["is"] == "stored"]
    room = statistics.mean(long) if long else 0
    cache, out = {}, []
    for k in keys:
        c, z, f, i = k
        if k[:3] not in cache:
            x = m.cell(*k[:3])
            cache[k[:3]] = (x[1], Bm25(x[0]))
        need, index = cache[k[:3]]
        r = got[a.tags[0]][k]
        say = {f"{w}-{t}": got[t][k][w] for t in a.tags for w in ("hook", "recall")}
        best = index.rank(asks[i]["q"])
        say |= {"hook-bm25": fill(best, 1000, 3, False), "hook-bm25-whole": fill(best, 1000, 3), "recall-bm25": fill(best, room, 10)}
        q = asks[i]
        # A short note counts whole; of a long one the sentence that states the rule.
        rule = flat(need["text"] if f.endswith("short") else q["later"] or q["rule"]) if r["is"] == "stored" else None
        out.append({"case": c, "size": z, "form": f, "is": r["is"], "kind": q["kind"], "say": say, "has": {n: rule in flat(s) for n, s in say.items()} if rule else {}})
    return out


def table(rows, tags, name, pick):
    S = [r for r in rows if r["is"] == "stored" and pick(r)]
    F = [r for r in rows if r["is"] == "foreign" and pick(r)]
    N = [r for r in rows if r["is"] == "nothing" and pick(r)]
    if not S:
        return
    pc = lambda R, f: f"{100 * statistics.mean(f(r) for r in R):.0f}" if R else "-"  # noqa: E731
    ways = tags + ["bm25", "bm25-whole"]
    row = [" / ".join(pc(S, lambda r: r["has"][f"hook-{t}"]) for t in ways)]
    row += [" / ".join(pc(R, lambda r: bool(r["say"][f"hook-{t}"])) for t in tags) for R in (F, N)]
    row += [" / ".join(pc(S, lambda r: r["has"][f"recall-{t}"]) for t in tags + ["bm25"])]
    a, b = tags[0], tags[-1]
    d = [spread(S, lambda r: r["has"][f"hook-{b}"] - r["has"][f"hook-{a}"]), spread(F, lambda r: bool(r["say"][f"hook-{b}"]) - bool(r["say"][f"hook-{a}"])),
         spread(N, lambda r: bool(r["say"][f"hook-{b}"]) - bool(r["say"][f"hook-{a}"])), spread(S, lambda r: r["has"][f"recall-{b}"] - r["has"][f"recall-{a}"])]
    print(f"| {name} | {len(S)}, {len(F)}, {len(N)} | " + " | ".join(row) + " | " + " | ".join(d) + " |")


def score(a, m):
    rows = read(a, m)
    print(f"{' / '.join(a.tags)} / BM25 with the same limit / BM25, first note whole\n")
    print("| | answer, other project, nothing | hook: rule shown | hook: other project | hook: nothing stored | `recall` | hook shown, difference | other project | nothing | `recall` |\n|---|" + "---:|" * 9)
    short, long = (lambda r: r["form"].endswith("short")), (lambda r: r["form"].endswith("long"))
    table(rows, a.tags, "all", lambda r: True)
    table(rows, a.tags, "needed note short", short)
    table(rows, a.tags, "needed note long", long)
    for f in FORMS:
        table(rows, a.tags, f, lambda r: r["form"] == f)
    for z in SIZES:
        table(rows, a.tags, f"{z} memories", lambda r: r["size"] == z)
        table(rows, a.tags, f"{z}, needed short", lambda r: r["size"] == z and short(r))
        table(rows, a.tags, f"{z}, needed long", lambda r: r["size"] == z and long(r))
    S = [r for r in rows if r["is"] == "stored"]
    for w in ("hook", "recall"):
        print(f"{w}, mean characters:", ", ".join(f"{t} {statistics.mean(len(r['say'][f'{w}-{t}']) for r in S):.0f}" for t in a.tags + ["bm25"]))


def same(a, m):
    """The ordinary short questions: what differs between two builds, byte by byte."""
    old, new = ({(r["case"], r["size"], r["form"], r["id"]): r for r in map(json.loads, open(f"{a.w}/short-cells-{t}.jsonl"))} for t in a.tags)
    for f in FORMS:
        k = [x for x in new if x in old and x[2] == f]
        hook = [x for x in k if old[x]["hook"] != new[x]["hook"]]
        ids = lambda s: set(re.findall(r"(?m)^\W*#(\d+)", s))  # noqa: E731
        lost = [sum(not ids(old[x][w]) <= ids(new[x][w]) for x in k) for w in ("recall", "hook")]
        print(f"{f}: {len(k)} replies; `recall` differs {sum(old[x]['recall'] != new[x]['recall'] for x in k)}; hook differs {len(hook)}, "
              f"{sum('(shortened' in new[x]['hook'] for x in hook)} of these with a memory shown in part; a note lost: {lost[0]} / {lost[1]}; hook speaks {sum(bool(old[x]['hook']) for x in k)} / {sum(bool(new[x]['hook']) for x in k)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=("store", "run", "score", "same"))
    ap.add_argument("data")
    ap.add_argument("short")
    ap.add_argument("w")
    ap.add_argument("--bin")
    ap.add_argument("--arm")
    ap.add_argument("--tags", nargs="+")
    ap.add_argument("--env", nargs="*", default=[])
    ap.add_argument("--share", type=float, default=1)
    ap.add_argument("--ordinary", action="store_true", help="put the ordinary short questions instead of the long prompts")
    ap.add_argument("--ready", action="store_true", help="let the server load its encoders before the first question (the blind run did not)")
    ap.add_argument("--only", nargs="*", help="only these cells, such as 30-short")
    ap.add_argument("--hook-only", action="store_true")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--also", nargs=2, default=(), metavar=("DATA", "SHORT"), help="material of other projects that fills the large stores")
    a = ap.parse_args()
    a.w = os.path.realpath(a.w)
    m = Material(a.data, a.short, a.also)
    m.ordinary = a.ordinary
    globals()[a.do](a, m)


if __name__ == "__main__":
    main()
