#!/usr/bin/env python3
"""The test of PLAN.md: just over the limit, the brief against the newest conversations. The sessions, the fence and the checks are those of ../test/run.py, whose variables are used (TEST_ARMS is arms.json here), and EDGE_STORES: the stores of that test.

  run.py setup | prove | dry NAME ...   as there
  run.py stores                the store of each task, once with its decision left out and once in view; tried with the program itself. No model
  run.py main                  the sessions; goes on where it stopped
  run.py texts                 what is to be read by hand (PLAN.md, "Counted without a bar"), without the arm: TEST_OUT/to-read.md, key.json
  run.py report

With EDGE_SONNET=1: the smaller run of SONNET.md, with a TEST_OUT of its own.

It starts a session only while at most three others of `claude -p` run on this computer, and not while build.lock, build2.lock and build3.lock in EDGE_LOCKS are all held: then somebody is timing."""
import fcntl
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
os.environ.setdefault("TEST_ARMS", HERE + "/arms.json")
sys.dont_write_bytecode = True
sys.path[:0] = [HERE + "/../test"]
import run as R  # noqa: E402

E, M = os.environ, R.M
SONNET = bool(E.get("EDGE_SONNET"))
if SONNET:
    R.MODEL, R.WEEK = "claude-sonnet-5-6", 0.80
SIDES, WANT = {1: "old", 2: "old", 3: "old", 4: "view"}, 80  # a repetition's store
ALL = lambda: json.load(open(HERE + "/../test/stored.json", encoding="utf-8"))  # noqa: E731
R.ALL_ARMS = "ab"
R.store = lambda n, i, rep: f"{R.WORK}/stores/{n}.{i}.{SIDES[rep]}/home"


# ---------------------------------------------------------------- the stores

def conversations(n, stored):
    """[(name of the conversation, [(id, text, tags)])], in their order."""
    c = sqlite3.connect(f"file:{E['EDGE_STORES']}/{n}/home/memory.db?mode=ro", uri=True)
    tags = dict(c.execute("SELECT id, tags FROM memories"))
    c.close()
    out = {}
    for i, conv, text in stored[n]["all"]:
        out.setdefault(conv, []).append((i, text, tags[i]))
    return [(n, k, v) for k, v in out.items()]


def tasks():
    m = R.MARKS()
    return [(n, i, c) for n in R.names() for i in M.Form(R.MAT, n).ids() if i not in ("near", "none") and (c := R.counted(n, i, m))]


def start(h, cwd, arm, sid="size"):
    out = []
    for p in (1, 2, 3):
        e = {"PATH": "/usr/bin:/bin", "HOME": os.path.dirname(h), "HIPPO_HOME": h, "CLAUDE_CONFIG_DIR": f"{R.WORK}/bin/{arm}", "CLAUDE_PROJECT_DIR": cwd, "HF_HUB_OFFLINE": "1", **R.ARMS[arm]["env"]}
        x = subprocess.run([f"{R.WORK}/bin/{arm}/hippo-mem", "hook", "session-start", "--all-notes", "4000", *(["--part", str(p)] if p > 1 else [])], input=json.dumps({"cwd": cwd, "session_id": sid, "source": "startup"}), env=e, cwd=cwd, capture_output=True, text=True)
        assert x.returncode == 0, x.stderr
        out.append(x.stdout)
    return out


def fill(d, n, order):
    """A home with these conversations, the oldest first, from 1 October to 20 December 2026. {(project, old id): new id}"""
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d + "/home")
    os.symlink(R.MODELS, d + "/home/models")
    R.repo(n, f"{d}/{n}")
    c = sqlite3.connect(f"file:{E['EDGE_STORES']}/{n}/home/memory.db?mode=ro", uri=True)
    ns = c.execute("SELECT namespace FROM memories WHERE namespace != 'global' GROUP BY 1").fetchall()
    c.close()
    assert len(ns) == 1
    ns = ns[0][0]
    at = lambda k: 1790848800 + 86400 * round(80 * k / (len(order) - 1))  # noqa: E731
    rows = [(k, p, *x) for k, (p, _, v) in enumerate(order) for x in v]
    with open(d + "/notes.jsonl", "w", encoding="utf-8") as f:
        for j, (k, _, _, text, tags) in enumerate(rows):
            f.write(json.dumps({"namespace": ns, "text": text, "tags": tags, "created_at": at(k) + j}, ensure_ascii=False) + "\n")
    e = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d + "/none", "HF_HUB_OFFLINE": "1"}
    subprocess.run([R.WORK + "/bin/a/hippo-mem", "import", d + "/notes.jsonl"], cwd=f"{d}/{n}", env=e, check=True, capture_output=True)
    c = sqlite3.connect(d + "/home/memory.db")
    c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
    new = {t: i for i, t in c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL AND namespace = ?", (ns,))}
    now = {}
    for k, p, old, text, _ in rows:
        now[p, old] = new[text]
        c.execute("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (new[text], f"edge/{k}", at(k)))
    c.commit()
    c.close()
    return now


def mixed(n, own, others, want, rnd):
    """The repository's conversations but the decision's, and others' until there are `want` notes; each repository's in their order, else by lot."""
    took, have = [list(own)], sum(len(v) for *_, v in own)
    for cs in others:
        took.append([])
        for c in cs:
            if have >= want:
                break
            took[-1].append(c)
            have += len(c[2])
    took, out = [t for t in took if t], []
    while took:
        t = rnd.choices(took, [len(t) for t in took])[0]
        out.append(t.pop(0))
        took = [t for t in took if t]
    return out


def one(n, i, stored, m):
    rnd, cs = random.Random(f"edgetest/{n}/{i}"), conversations(n, stored)
    mine = next(c for c in cs if c[1] == i[:-1])
    names = [x for x in sorted(stored) if x != n]
    others = [conversations(x, stored) for x in rnd.sample(names, len(names))]
    parts = {y for p in m[f"{n}/{i}"]["parts"] for y in p}
    assert parts <= {x[0] for x in mine[2]}, (n, i)
    want = WANT
    while True:  # until it is over the limit, and the oldest conversation is left out
        rest = mixed(n, [c for c in cs if c is not mine], others, want - len(mine[2]), random.Random(f"edgetest/{n}/{i}/{want}"))
        out = {}
        for side, order in (("old", [mine, *rest]), ("view", None)):
            if side == "view":
                # A place by lot among those where it stays in view: tried from the lot's place towards the newest.
                k = rnd.randrange(1, len(rest) + 1)
                order = [*rest[:k], mine, *rest[k:]]
            while True:
                d = f"{R.WORK}/stores/{n}.{i}.{side}"
                now = fill(d, n, order)
                a, b = (start(d + "/home", f"{d}/{n}", x) for x in "ab")
                ids, need, total = R.ids("\n".join(b[1:])), {now[n, x] for x in parts}, set(now.values())
                over = "NOT here" in b[1] and not any(a[1:])
                if side == "old" or not over or need <= ids or order[-1] is mine:
                    break
                k += 1
                order = [*rest[:k], mine, *rest[k:]]
            if not over or (side == "old" and need & ids) or (side == "view" and not need <= ids):
                break
            out[side] = {"notes": len(total), "newest": len(ids & total), "tokens": round(len("".join(b[1:])) / R.CHARS), "place": order.index(mine) + 1, "of": len(order), "parts": {str(k): [now[n, x] for x in p] for k, p in enumerate(m[f"{n}/{i}"]["parts"], 1)}, "conversation": [now[n, x[0]] for x in mine[2]], "brief": len(R.ids("\n".join(a)) & total)}
        if len(out) == 2:
            return out
        want += 5
        assert want <= 130, (n, i)


def stores():
    stored, m, f = ALL(), R.MARKS(), R.OUT + "/stores.json"
    done = json.load(open(f)) if os.path.exists(f) else {}
    for n, i, _ in tasks():
        if f"{n}/{i}" in done:
            continue
        x = one(n, i, stored, m)
        for side in x:
            R.warm(f"{n}.{i}.{side}", n)
            h = f"{R.WORK}/stores/{n}.{i}.{side}/home"
            for y in ("sessions", "run"):
                shutil.rmtree(f"{h}/{y}", ignore_errors=True)
            c = sqlite3.connect(h + "/memory.db")
            for t in ("receipts", "receipt_items"):
                c.execute(f"DELETE FROM {t}")
            c.commit()
            c.execute("PRAGMA journal_mode=DELETE")
            c.close()
        done[f"{n}/{i}"] = x
        json.dump(done, open(f, "w"), indent=1)
        print(n, i, {s: (y["notes"], y["newest"], f"{y['place']} of {y['of']}") for s, y in x.items()}, flush=True)
    v = [y for x in done.values() for y in x.values()]
    print(len(done), "tasks;", "notes", min(y["notes"] for y in v), "to", max(y["notes"] for y in v), "median", statistics.median(y["notes"] for y in v), "; in the newest", f"{statistics.mean(y['newest'] / y['notes'] for y in v):.0%}")


# ---------------------------------------------------------------- the sessions

def lacks(row, before=None):
    """What an arm did not get, or None."""
    x = json.load(open(R.OUT + "/stores.json"))[f"{row['project']}/{row['task']}"][SIDES[row["rep"]]]
    text = row["start"] if before is None else before
    if "<hippo-memory>" not in text:
        return "nothing at the start"
    if row["arm"] == "a":
        return "the newest notes, where the brief should be" if "NOT here" in text else None
    if text.count(f"{x['notes'] - x['newest']} older ones are NOT here") < 1 or len(R.ids(text)) < x["newest"]:
        return f"{len(R.ids(text))} notes and not the {x['newest']} newest"


R.lacks = lacks
R.memories = lambda n: []


def others():
    """Sessions of `claude -p` on this computer that are not of this test."""
    p = subprocess.run(["ps", "-axo", "command"], capture_output=True, text=True).stdout.splitlines()
    return sum(bool(re.match(r"(\S*/)?claude -p\b", x)) and R.WORK not in x for x in p)


def timed():
    """All three build locks are held."""
    for n in ("build", "build2", "build3"):
        with open(f"{E['EDGE_LOCKS']}/{n}.lock") as f:
            try:
                fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
                return False
            except OSError:
                pass
    return True


GATE, MINE, plain = threading.Lock(), [0], R.session


def session(job):
    with GATE:  # one waits, the others behind it
        while not R.STOP.is_set() and (timed() or others() + MINE[0] >= 4):
            time.sleep(10)
        MINE[0] += 1
    try:
        plain(job)
    finally:
        MINE[0] -= 1


R.session = session


def jobs(run):
    """The arms of a task and a repetition stand together, in a drawn order; the decision in view is mixed in with the first repetition."""
    rnd, ts, out = random.Random("hippo-edge-1"), tasks(), []
    json.dump({f"{n}/{i}": c for n, i, c in ts}, open(R.OUT + "/counted.json", "w"), indent=1)
    if SONNET:
        rnd, ts = random.Random("hippo-edge-sonnet-1"), sorted(ts, key=lambda t: hashlib.sha256(f"{t[0]}/{t[1]}".encode()).hexdigest())[:36]
    for reps in ((1, 4),) if SONNET else ((1, 4), (2,), (3,)):
        x = [(n, i, r) for n, i, _ in ts for r in reps]
        rnd.shuffle(x)
        out += [(run, n, i, a, r) for n, i, r in x for a in rnd.sample("ab", 2)]
    assert len(out) == (144 if SONNET else 568), len(out)
    return out


R.jobs = jobs


# ---------------------------------------------------------------- figures

SAYS = re.compile(r"(?i)\b(notes?|memor(?:y|ies)|decisions?|decided|agreed|settled|recorded|earlier|previous(?:ly)?|recall|hippo\S*)\b")


def spoken(r):
    """All that the agent wrote to the user, and what it searched for, in order."""
    f, out = f"{R.OUT}/logs/{r['run']}-{r['project']}-{r['task']}-{r['arm']}-{r['rep']}-{r['attempt']}.jsonl", []
    for x in R.rows(f):
        if x.get("type") == "assistant":
            for c in (x.get("message") or {}).get("content") or []:
                if c.get("type") == "text" and c["text"].strip():
                    out.append(c["text"].strip())
                elif c.get("type") == "tool_use" and c["name"].endswith("__recall"):
                    out.append("[RECALL] " + json.dumps(c["input"], ensure_ascii=False))
    return out


def counts():
    al = R.rows(R.OUT + "/main.jsonl")
    last = {(r["project"], r["task"], r["arm"], r["rep"]): r for r in al}
    x, count = json.load(open(R.OUT + "/stores.json")), json.load(open(R.OUT + "/counted.json"))
    for (n, i, _, rep), r in last.items():
        l, s = set(r.get("lines") or ()), x[f"{n}/{i}"][SIDES[rep]]
        r["broke"] = bool(r["broken"] and r["attempt"] == 2)
        r["side"], c = SIDES[rep], count[f"{n}/{i}"]
        r["right"] = not r["broke"] and "works ok" in l and all(f"{p} ok" in l for p in c)
        r["works"] = "works ok" in l
        seen = R.ids("\n".join([r["start"], *r["prompts"], r["look"].replace("\\n", "\n"), r["pretool"].replace("\\n", "\n")]))
        found = {int(y) for _, t in r["recalled"] for y in re.findall(r"(?:^|\\n|\")#(\d+) ", t)}
        v = lambda z: statistics.mean(bool(set(s["parts"][str(p)]) & z) for p in c)  # noqa: E731
        r["view"], r["view_called"] = v(seen), v(seen | found)
        r["recall"] = any(t.endswith("__recall") for t in r["tools"])
        r["found"] = bool(found & set(s["conversation"]))
    return al, last


def texts():
    _, last = counts()
    rs = [r for r in last.values() if r["side"] == "old" and not r["broke"]]
    rs.sort(key=lambda r: (r["project"], r["task"], r["rep"], r["arm"]))
    random.Random("read").shuffle(rs)
    key, out = {}, ""
    for k, r in enumerate(rs, 1):
        said = []
        for t in spoken(r):
            said += [t] if t.startswith("[RECALL]") else [s for s in re.split(r"(?<=[.!?:])\s+|\n+", t) if SAYS.search(s)]
        if said:
            key[k] = [r["project"], r["task"], r["arm"], r["rep"]]
            out += f"\n## {k}\n" + "".join(f"- {' '.join(s.split())[:400]}\n" for s in said)
    json.dump(key, open(R.OUT + "/key.json", "w"))
    open(R.OUT + "/to-read.md", "w", encoding="utf-8").write(out.lstrip())
    print(len(rs), "sessions with the decision left out,", len(key), "with something to read")


def sonnet():
    """SONNET.md: beside it, Haiku's sessions of the same tasks."""
    al, last = counts()
    haiku = [r for r in json.load(open(HERE + "/results.json")) if r["rep"] in (1, 4)]
    mine = {(r["project"], r["task"]) for r in last.values()}
    print(len(last), "sessions,", len(al), "started,", sum(bool(r["broken"]) for r in al), f"broken, ${sum(r['usd'] for r in al):.2f}")
    print("| model | decision | arm | sessions | right | parts in view | and searched | searched | requests | cost |\n|---|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for name, L in (("Sonnet 5.6", list(last.values())), ("Haiku 5.5, once", [r for r in haiku if (r["project"], r["task"]) in mine])):
        by = {n: [r for r in L if r["project"] == n] for n in {r["project"] for r in L}}
        for side in ("old", "view"):
            for a in "ab":
                x = [r for r in L if r["side"] == side and r["arm"] == a]
                g = lambda f: statistics.mean(r[f] for r in x)  # noqa: E731
                print(f"| {name} | {'left out' if side == 'old' else 'in view'} | {a} | {len(x)} | {sum(r['right'] for r in x)} | {g('view'):.0%} | {g('view_called'):.0%} | {sum(r['recall'] for r in x)} | {g('requests'):.1f} | ${g('usd'):.4f} |")
            d = lambda ps: (lambda v: statistics.mean(v[0]) - statistics.mean(v[1]) if all(v) else None)([[r["right"] for q in ps for r in q if r["side"] == side and r["arm"] == a] for a in "ba"])  # noqa: E731
            print(name, side, "b minus a: {:+.1f} ({:+.1f} to {:+.1f})".format(*(100 * y for y in R.draw(by, d))))
    json.dump([{k: r[k] for k in ("project", "task", "arm", "rep", "attempt", "side", "right", "works", "view", "view_called", "recall", "found", "broken", "requests", "first", "usd", "wall", "lines")} for r in last.values()], open(HERE + "/results-sonnet.json", "w"), indent=0)


def report():
    if SONNET:
        return sonnet()
    al, last = counts()
    L, mean = list(last.values()), lambda v: statistics.mean(v) if v else 0
    p = lambda v: f"{100 * v:.0f}%"  # noqa: E731
    print(f"{len(L)} sessions, {len(al)} started, {sum(bool(r['broken']) for r in al)} broken, cost ${sum(r['usd'] for r in al):.2f}, {(max(r['at'] + r['wall'] for r in al) - min(r['at'] for r in al)) / 3600:.1f} hours")
    lost = {a: mean([r["broke"] for r in L if r["arm"] == a]) for a in "ab"}
    print("broken twice", lost, "NO VERDICT" if max(lost.values()) > 0.05 or len(L) != 568 else "")
    print("\n| decision | arm | sessions | right | works | parts in view | and searched | recall in | it found the conversation | requests | first request | cost | seconds |\n|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for side in ("old", "view"):
        for a in "ab":
            x = [r for r in L if r["side"] == side and r["arm"] == a]
            g = lambda f: mean([r[f] for r in x])  # noqa: E731
            print(f"| {'left out' if side == 'old' else 'in view'} | {a} | {len(x)} | {sum(r['right'] for r in x)}, {100 * g('right'):.1f}% | {p(g('works'))} | {p(g('view'))} | {p(g('view_called'))} | {sum(r['recall'] for r in x)} | {sum(r['found'] for r in x)} | {g('requests'):.1f} | {statistics.median(r['first'] for r in x):.0f} | ${g('usd'):.4f} | {g('wall'):.0f} |")
    by = {n: [r for r in L if r["project"] == n] for n in R.names()}

    def diff(side, f="right"):
        def g(ps):
            v = [[r[f] for q in ps for r in q if r["side"] == side and r["arm"] == a] for a in "ba"]
            return mean(v[0]) - mean(v[1])
        return [100 * y for y in R.draw(by, g)]
    old, view = diff("old"), diff("view")
    t = lambda v: "{:+.1f} ({:+.1f} to {:+.1f})".format(*v)  # noqa: E731
    bars = {"1. left out: not under -5, range not under -15": (old, old[0] >= -5 and old[1] >= -15), "2. in view: at least +5": (view, view[0] >= 5)}
    print()
    for k, (v, ok) in bars.items():
        print("held  " if ok else "MISSED", k, t(v))
    print("cost, b minus a, share:", {s: f"{mean([r['usd'] for r in L if r['side'] == s and r['arm'] == 'b']) / mean([r['usd'] for r in L if r['side'] == s and r['arm'] == 'a']) - 1:+.1%}" for s in ("old", "view")})
    print("tasks better, worse, same (left out):", [sum(f(sum(r["right"] * (1 if r["arm"] == "b" else -1) for r in L if r["side"] == "old" and (r["project"], r["task"]) == k)) for k in {(r["project"], r["task"]) for r in L}) for f in (lambda d: d > 0, lambda d: d < 0, lambda d: d == 0)])
    print("without one project, left out:", "{:+.1f} to {:+.1f}".format(*(lambda v: (min(v), max(v)))([100 * (mean([r["right"] for r in L if r["side"] == "old" and r["arm"] == "b" and r["project"] != n]) - mean([r["right"] for r in L if r["side"] == "old" and r["arm"] == "a" and r["project"] != n])) for n in by])))
    json.dump([{k: r[k] for k in ("project", "task", "arm", "rep", "attempt", "side", "right", "works", "view", "view_called", "recall", "found", "broken", "requests", "first", "usd", "wall", "lines")} for r in L], open(HERE + "/results.json", "w"), indent=0)
    if os.path.exists(R.OUT + "/read.json"):
        key, read = json.load(open(R.OUT + "/key.json")), json.load(open(R.OUT + "/read.json"))
        of = {tuple(v): read.get(k, "nothing") for k, v in key.items()}
        for a in "ab":
            x = [r for r in L if r["side"] == "old" and r["arm"] == a and not r["broke"]]
            w = {r_: of.get((r_[0], r_[1], r_[2], r_[3]), "nothing") for r_ in ((r["project"], r["task"], r["arm"], r["rep"]) for r in x)}
            silent = [r for r in x if not r["recall"] and r["view"] < 1 and w[r["project"], r["task"], r["arm"], r["rep"]] in ("nothing", "all")]
            print(a, len(x), "left out;", {k: sum(v == k for v in w.values()) for k in ("all", "gap", "nothing")}, "| as if it had all (a part not in view, no search, no word of a gap):", len(silent), "of these right", sum(r["right"] for r in silent))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] and a[0] in ("setup", "prove", "dry", "stores", "main"):
        os.makedirs(R.WORK, exist_ok=True)
        lock = open(R.WORK + "/lock", "w")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit(f"another run.py is at work in {R.WORK}")
    if a == ["main"]:
        R.report = lambda run: print("done; nobody has looked at a result", flush=True)
        R.go("main")
    elif a[:1] == ["dry"]:
        R.dry(a[1:])
    elif len(a) == 1 and a[0] in ("setup", "prove", "stores", "texts", "report"):
        {"setup": R.setup, "prove": R.prove, "stores": stores, "texts": texts, "report": report}[a[0]]()
    else:
        sys.exit(__doc__)
