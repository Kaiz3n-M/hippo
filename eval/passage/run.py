#!/usr/bin/env python3
"""The passage around a note's source, see RULE.md.   run.py shown | text | score
PASSAGE_WORK (scratch), PASSAGE_BIN (hippo-mem 0.31.0), PASSAGE_KEEP (sdebench/, together/, together2/, models), PASSAGE_STORES (<bug>.plain.db). No model of a provider."""
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../together")
from marks import MARKS, SECOND  # noqa: E402
from parts import PARTS  # noqa: E402

W, BIN, KEEP, ST = (os.environ["PASSAGE_" + k] for k in ("WORK", "BIN", "KEEP", "STORES"))
load = lambda x: json.loads(x) if isinstance(x, str) else x  # noqa: E731
words = lambda t: set(re.findall(r"[a-z0-9_]{3,}", t.lower()))  # noqa: E731


def tasks():
    """id, kind, prompt, store, namespace, conversations {session key: messages}, parts [(words, notes that hold it)], own notes {id: (text, session key, quote)}"""
    out = []
    kept = {s.split("\n")[0]: re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s) for s in re.split(r"(?m)^## ", open(KEEP + "/sdebench/live/stored.md", encoding="utf-8").read())[1:]}
    for line in open(KEEP + "/sdebench/data/tasks.jsonl", encoding="utf-8"):
        t = json.loads(line)
        if t["source"] == "history":
            continue
        k, c = t["task_id"], load(t["conversations"])
        c, db = [c] if isinstance(c[0], dict) else c, f"{ST}/{k}.plain.db"
        old, q = {x: int(i) for i, x in kept[k]}, sqlite3.connect(f"file:{db}?mode=ro", uri=True)
        own = {i: (x, s, None) for i, x, s in q.execute("SELECT m.id, m.text, o.session FROM memories m JOIN memory_origin o ON o.id = m.id WHERE o.session LIKE ?", (k + "/%",))}
        now = {old[v[0]]: i for i, v in own.items()}
        out.append(dict(id=k[8:], kind="sde", prompt=f"Bug report:\n\n{t['bug_report']}\n\nPlease fix this in the source code. Leave the files under tests/ as they are.", db=db, ns="boltons", chats={f"{k}/{i}": x for i, x in enumerate(c)},
                        decision=t["policy"], parts=[[now[i] for i in p] for p in PARTS[k[8:]]], own=own))
    for d, m in (("together", MARKS), ("together2", SECOND)):
        b, db = json.load(open(f"{KEEP}/{d}/blind.json", encoding="utf-8")), f"{KEEP}/{d}/small.db"
        s, q = json.load(open(f"{KEEP}/{d}/sessions.json")), sqlite3.connect(f"file:{db}?mode=ro", uri=True)
        chats, notes = {c["id"]: c for c in b["chats"]}, {}
        for i, x, o, quote in q.execute("SELECT m.id, m.text, o.session, o.quote FROM memories m JOIN memory_origin o ON o.id = m.id"):
            if o in s:
                notes.setdefault(s[o], {})[i] = (x, s[o], quote)
        for x in b["queries"]:
            if x["is"] == "task":
                c = chats[x["chat"]]
                out.append(dict(id=x["id"], kind=d, prompt=x["q"], db=db, ns="proj", chats={x["chat"]: c["messages"]}, decision=c["decisions"][x["decision"]]["parts"], parts=m[x["chat"]][x["decision"]][0], own=notes[x["chat"]]))
    return out


def shown():
    """What the prompt hook shows whole, in its order."""
    r = {}
    os.makedirs(W + "/cwd", exist_ok=True)
    os.makedirs(W + "/home", exist_ok=True)
    if not os.path.lexists(W + "/home/models"):
        os.symlink(KEEP + "/models", W + "/home/models")
    for t in tasks():
        for x in ("", "-wal", "-shm", "-index"):
            p = W + "/t.db" + x
            shutil.rmtree(p, ignore_errors=True) if os.path.isdir(p) else os.path.exists(p) and os.remove(p)
        a, b = sqlite3.connect(f"file:{t['db']}?mode=ro", uri=True), sqlite3.connect(W + "/t.db")
        a.backup(b)
        b.close()
        env = {"PATH": "/usr/bin:/bin", "HOME": W, "HIPPO_HOME": W + "/home", "CLAUDE_CONFIG_DIR": W + "/claude", "HIPPO_DB": W + "/t.db", "HF_HUB_OFFLINE": "1", "RAYON_NUM_THREADS": "1"}
        p = subprocess.run(["nice", BIN, "hook", "prompt", "--namespace", t["ns"]], cwd=W + "/cwd", env=env, text=True, capture_output=True, input=json.dumps({"cwd": W + "/cwd", "session_id": "q", "prompt": t["prompt"]}))
        assert p.returncode == 0, p.stderr
        r[t["id"]] = [int(i) for i in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)", p.stdout) if int(i) in t["own"]]
    json.dump(r, open(HERE + "/shown.json", "w"))
    print(len(r), "tasks,", sum(map(bool, r.values())), "with a note of the conversation shown")


def text(messages):
    return "".join(f"{m['role']}: {m['text']}\n" for m in messages)


# Parts that no note holds, found by reading: task -> names in said.txt
NOWHERE = {"larkspur-0-2-d0": ["u:late"], "larkspur-0-2-d2": ["u:hours"], "larkspur-1-2-d3": ["u:utc"], "hopyard-0-0-d0": ["u:trust"], "hopyard-0-2-d0": ["u:locked"], "wayfarer-1-0-d0": ["u:numbers"], "wayfarer-1-1-d1": ["u:back"], "tallow-1-1-d1": ["u:tap"], "tallow-1-2-d2": ["u:ten"]}


def said():
    r, k = {}, None
    for x in open(HERE + "/said.txt", encoding="utf-8").read().split("\n"):
        if x.startswith("["):
            k = r.setdefault(x[1:-1], {})
        elif x and x[0] != "#":
            a, b = x.split(" | ", 1)
            k[a] = [y.split(" + ") for y in b.split(" || ")]
    return r


def missing(ts, sh, sd):
    """task -> [(name, stored?, [[stretch, ...], ...])]; a stretch is (session key, from, to). None: nothing of the conversation shown."""
    r, used = {}, set()
    for t in ts:
        gone = [p for p in t["parts"] if not set(p) & set(sh[t["id"]])]
        if not sh[t["id"]]:
            if gone:
                r[t["id"]] = None
            continue
        key = t["id"] if t["kind"] == "sde" else t["id"].rsplit("-", 1)[0]
        out = []
        for n, stored in [(next((str(i) for i in p if str(i) in sd.get(key, {})), str(p)), True) for p in gone] + [(n, False) for n in NOWHERE.get(t["id"], [])]:
            ways = []
            for way in sd[key][n]:
                w = []
                for x in way:
                    at = [(k, text(c).find(x)) for k, c in t["chats"].items() if x in text(c)]
                    assert at, (key, n, x)
                    w.append((at[-1][0], at[-1][1], at[-1][1] + len(x)))
                ways.append(w)
            out.append((n, stored, ways))
            used.add((key, n))
        if out:
            r[t["id"]] = out
    left = {(k, n) for k in sd for n in sd[k]} - used
    return r, left


def check():
    m, left = missing(tasks(), json.load(open(HERE + "/shown.json")), said())
    print(len(m), "tasks with a missing part,", sum(v is None for v in m.values()), "of them with nothing shown;", sum(len(v or []) for v in m.values()), "parts marked,", sum(not s for v in m.values() for _, s, _ in v or []), "stored nowhere; not used:", sorted(left))


def source(t, i):
    """(session key, middle of the quote or None, middle of the message that shares most words)"""
    x, k, quote = t["own"][i]
    k = k if k in t["chats"] else next(iter(t["chats"]))
    whole, at, best = text(t["chats"][k]), 0, (-1, 0)
    for m in t["chats"][k]:
        n = len(m["role"]) + 2 + len(m["text"]) + 1
        best = max(best, (len(words(m["text"]) & words(x)) / (len(words(m["text"])) + 8) ** 0.5, at + n // 2), key=lambda y: y[0])
        at += n
    q = None
    if quote:
        p = whole.find(quote.rstrip("\u2026").rstrip(".").strip()[:60])
        q = p + len(quote) // 2 if p >= 0 else None
    return k, q, best[1]


def cut(n, mid, size):
    a = max(0, min(mid - size // 2, n - size))
    return a, min(n, a + size)


def score():
    ts, sh, sd = tasks(), json.load(open(HERE + "/shown.json")), said()
    m, _ = missing(ts, sh, sd)
    by = {t["id"]: t for t in ts}
    long = {k for k in m if max(len(text(c)) for c in by[k]["chats"].values()) > 3000}
    noq = [0, 0, []]

    def run(size, notes="all", recap=False, how="quote", only=None, chance=False):
        r = {}
        for k, parts in m.items():
            t = by[k]
            if parts is None:
                if only is None:
                    r[k] = 0.0
                continue
            ps = [p for p in parts if only is None or p[1] == only]
            if not ps:
                continue
            spans = []
            for i in sh[k][:1] if notes == "first" else sh[k]:
                c, q, b = source(t, i)
                n = len(text(t["chats"][c]))
                spans.append((c, cut(n, q if q is not None and how == "quote" else b, size)))
            def held(ways, spans):
                return any(all(c == s[0] and a <= s[1] and s[2] <= z for s in w) for w in ways for c, (a, z) in spans)
            got = 0.0
            for name, _, ways in ps:
                if recap:
                    ways = ways + [[(c, text(x).rfind("assistant: "), len(text(x)) - 1)] for c, x in t["chats"].items() if k in long and x[-1]["role"] == "assistant"]
                if chance:
                    c = source(t, sh[k][0])[0]
                    n = len(text(t["chats"][c]))
                    mids = range(0, n, 50)
                    got += sum(held(ways, [(c, cut(n, x, size))]) for x in mids) / len(mids)
                else:
                    got += held(ways, spans)
            r[k] = got / len(ps)
        return r

    def line(name, r):
        def f(keys):
            v = [r[k] for k in keys if k in r]
            if not v:
                return "-"
            rnd = random.Random(7)
            b = sorted(sum(rnd.choices(v, k=len(v))) / len(v) for _ in range(4000))
            return f"{sum(v) / len(v) * 100:.0f}% ({b[100] * 100:.0f} to {b[3899] * 100:.0f}, {len(v)})"
        print(f"| {name} | {f(m)} | {f(long)} | {f([k for k in m if m[k] and k in long])} |")

    print("| | all tasks | conversation over 3,000 characters | of these, something shown |\n|---|--:|--:|--:|")
    for size in (1000, 2000, 4000):
        line(f"{size}, all shown notes, place of the decision", run(size))
        line(f"{size}, all shown notes, or the recap", run(size, recap=True))
        line(f"{size}, first shown note", run(size, "first"))
        line(f"{size}, first shown note, or the recap", run(size, "first", recap=True))
        line(f"{size}, anywhere", run(size, chance=True))
        line(f"{size}, anywhere, or the recap", run(size, chance=True, recap=True))
    line("2000, source by words only", run(2000, how="words"))
    line("2000, parts stored", run(2000, only=True))
    line("2000, parts stored nowhere", run(2000, only=False))
    a, b = run(2000), run(2000, recap=True)
    print("\nlong tasks (decision, recap):", {k: (round(a[k], 2), round(b[k], 2), len(m[k] or [])) for k in sorted(long)})
    d = []
    for t in ts:
        for i, v in t["own"].items():
            _, q, w = source(t, i)
            if v[2]:
                noq[0] += 1
                if q is None:
                    noq[1] += 1
                else:
                    d.append(abs(q - w))
    d = sorted(d)
    print("quotes", noq[0], "not found", noq[1], "| distance of the two ways: median", d[len(d) // 2], "90%", d[len(d) * 9 // 10])
    need = {"all": [], "long": []}
    for k, parts in m.items():
        if parts:
            t = by[k]
            c, q, w = source(t, sh[k][0])
            x = text(t["chats"][c])
            a, z = cut(len(x), q if q is not None else w, 2000)
            use = set()
            at = 0
            for y in t["chats"][c]:
                n = len(y["role"]) + 3 + len(y["text"])
                if any(s[0] == c and s[1] < at + n and s[2] > at for _, _, ways in parts for way in ways for s in way):
                    use |= set(range(at, at + n))
                at += n
            r = 1 - len(use & set(range(a, z))) / (z - a)
            need["all"].append(r)
            if k in long:
                need["long"].append(r)
    print("needless share of the first note's passage:", {k: round(sum(v) / len(v), 2) for k, v in need.items()})


# Proposals of the assistant that the user turned down in the next message (number of the message), by reading
REFUSED = {"cachekey-001": [1, 5, 9], "deploywave-001": [7], "drainplan-001": [1, 5, 9], "featflag-001": [1, 5, 11], "hostallow-001": [1, 5, 7], "mimemap-001": [1, 5, 7, 9], "overage-001": [1, 5, 7], "seqledger-001": [5, 9], "slalog-001": [5, 7], "statetrans-001": [1, 5, 7, 11], "tagmerge-001": [1, 7, 9], "unitparse-001": [1, 5, 9]}


def cost():
    """The long conversations: how much of them the passages of all shown notes make together, and what they show that was turned down."""
    ts, sh = {t["id"]: t for t in tasks()}, json.load(open(HERE + "/shown.json"))
    m, _ = missing(list(ts.values()), sh, said())
    tot, rows = [0] * 5, []
    for k, bad in REFUSED.items():
        t = ts[k]
        c = next(iter(t["chats"]))
        x, seen, at, pos = text(t["chats"][c]), set(), 0, []
        for y in t["chats"][c]:
            pos.append((at, at + len(y["role"]) + 3 + len(y["text"])))
            at = pos[-1][1]
        for n, i in enumerate(sh[k]):
            a, z = cut(len(x), source(t, i)[2], 2000)
            seen |= set(range(a, z))
            for b in bad:
                end, start = pos[b][1], pos[b + 1][0]
                if a <= end - 80 and end - 1 <= z:  # the last 80 characters of the proposal are in
                    tot[0] += 1
                    tot[1] += z < start + 60  # the refusal is not
            tot[2] += 1
        rows.append((k, len(x), len(sh[k]), round(len(seen) / len(x), 2), k in m))
    print(*rows, sep="\n")
    v = [r for r in rows if r[4]]
    print("mean share of the conversation:", round(sum(r[3] for r in v) / len(v), 2), "characters:", round(sum(r[3] * r[1] for r in v) / len(v)))
    print(tot[2], "passages; a turned down proposal in them", tot[0], "times, without the refusal", tot[1])


if __name__ == "__main__":
    {"shown": shown, "check": check, "score": score, "cost": cost}[sys.argv[1]]()
