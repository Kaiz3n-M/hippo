#!/usr/bin/env python3
"""1 and 2 of PLAN.md: what stands before the agent in projects that grow. No model.

    measure.py build | run | check | report | edge

SMALL_WORK (short path: a socket's has 103 bytes at most), SMALL_KEEP (the kept material: unseen/blind, together, together2, sdebench), SMALL_BIN (0.33.0), SMALL_SERVER (the build frozen for eval/first)."""
import json
import os
import random
import re
import sqlite3
import statistics as st
import sys
from collections import defaultdict

sys.dont_write_bytecode = True
E, HERE = os.environ, os.path.dirname(os.path.abspath(__file__))
W, K = E["SMALL_WORK"], E["SMALL_KEEP"].rstrip("/") + "/"
E.update(BLIND_BIN=E["SMALL_SERVER"], BLIND_OLD=E["SMALL_BIN"], BLIND_MODELS=K + "models")
what, sys.argv[1:] = sys.argv[1], ["run", K + "unseen/blind/material", W]
sys.path[:0] = [HERE + "/../first/blind"] if os.path.isdir(HERE + "/../first/blind") else [E["SMALL_RUNNER"]]
sys.path[1:1] = [HERE + "/../together", HERE + "/../sdebench/whole"]
import marks  # noqa: E402
import parts as sde_parts  # noqa: E402
import run as R  # noqa: E402

CLASSES = ((7, 5), (14, 10), (29, 20), (49, 40), (79, 60), (130, 100))
ALL = "24000"
size = lambda n: next((c for m, c in CLASSES if n <= m), None)  # noqa: E731
HOOKS = 1 + -(-int(24000 * 2.7) // (9120 - 300))


def cut(src, dst, keep):
    """`src` with the notes `keep` only, as eval/whole/build.py does it."""
    R.copy(src, dst + ".t")
    d = sqlite3.connect(dst + ".t")
    d.create_function("kept", 1, lambda i: i in keep)
    d.execute("DELETE FROM memories WHERE NOT kept(id)")
    d.execute("DELETE FROM memory_origin WHERE NOT kept(id)")
    d.commit()
    d.execute("VACUUM")
    d.close()
    os.rename(dst + ".t", dst)


def rows(db):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    r = c.execute("SELECT m.id, o.session, m.created_at, m.text FROM memories m LEFT JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL").fetchall()
    c.close()
    return r


def projects():
    """(name, store, conversations in the order of their days: (id, [notes]), decisions: {conversation: [(id, parts, task)]}, messages that need nothing, sessions)"""
    b, m = K + "unseen/blind/", json.load(open(K + "unseen/blind/material/marks.json"))
    done, by, at = {v: k for k, v in json.load(open(b + "work/read.json")).items()}, defaultdict(list), {}
    for i, s, t, _ in rows(b + "work/small.db"):
        if s in done:
            by[done[s]].append(i)
            at[done[s]] = min(t, at.get(done[s], 1e18))
    for n in R.NAMES:
        q, dec = R.load(b + "material", n, "messages.json"), defaultdict(list)
        for t in q["tasks"]:
            dec[f"{n}/{t['decision'][:2]}"].append((f"{n}/{t['decision']}", [p for p in m[f"{n}/{t['decision']}"]["parts"] if p], t["text"]))
        cs = sorted((c for c in by if c.startswith(n + "/")), key=at.get)
        ses = [[(x["text"], x["decision"] and f"{n}/{x['decision']}") for x in s["messages"]] for s in q["sessions"]]
        yield n, b + "work/small.db", [(c, by[c]) for c in cs], dec, q["open"] + q["ordinary"], ses
    for d, mk in (("together", marks.MARKS), ("together2", marks.SECOND)):
        s, q = json.load(open(f"{K}{d}/sessions.json")), json.load(open(f"{K}{d}/blind.json"))["queries"]
        by, at = defaultdict(list), {}
        for i, x, t, _ in rows(f"{K}{d}/small.db"):
            if x in s:
                by[s[x]].append(i)
                at[s[x]] = min(t, at.get(s[x], 1e18))
        for n in sorted({c.split("-")[0] for c in by}):
            dec = defaultdict(list)
            for x in q:
                if x["is"] == "task" and x["chat"].startswith(n):
                    dec[x["chat"]].append((x["id"], mk[x["chat"]][x["decision"]][0], x["q"]))
            none = [x["q"] for x in q if x["is"] != "task" and x["id"].startswith(n)]
            yield n, f"{K}{d}/small.db", [(c, by[c]) for c in sorted((c for c in by if c.startswith(n)), key=at.get)], dec, none, []


def first_run(name):
    """The bug's store with the notes that its own conversation left in the first run (sdebench/live), which the marks are about: the stores kept are of a later reading of it."""
    import subprocess
    from calendar import timegm
    from time import strptime
    dst, src = f"{W}/st/{name}.db", f"{K}sdebench/stores/{name}.plain.db"
    if os.path.exists(dst):
        return dst
    text = next(x for x in re.split(r"(?m)^## ", open(K + "sdebench/live/stored.md").read()) if x.startswith(name + "\n"))
    own = re.findall(r"(?m)^- #(\d+) (\d{4}-\d\d-\d\d) (.*)$", text)
    cut(src, dst + ".n", set())  # in an empty store, or one that is there already in another conversation would not be saved
    h = R.home("b", dst + ".n")
    for _, _, t in own:
        subprocess.run([E["SMALL_BIN"], "remember", "--namespace", "boltons", "--", t], cwd=h + "/cwd", env=R.env(h), check=True, capture_output=True)
    R.copy(src, dst + ".n")
    c = sqlite3.connect(dst + ".n")
    c.execute("DELETE FROM memories WHERE id IN (SELECT id FROM memory_origin WHERE session = ?)", (name + "/0",))
    c.execute("DELETE FROM memory_origin WHERE session = ?", (name + "/0",))
    c.execute("UPDATE memories SET superseded_by = NULL WHERE superseded_by NOT IN (SELECT id FROM memories)")
    for t in ("memory_origin", "memories"):  # out of the way of the numbers of the first run
        c.execute(f"UPDATE {t} SET id = id + 5000 WHERE id > 320")
    c.execute("ATTACH ? AS n", (h + "/hippo/memory.db",))
    names = [r[1] for r in c.execute("PRAGMA table_info(memories)")]
    for i, d, t in own:
        at = timegm(strptime(d + " 12", "%Y-%m-%d %H"))
        new = {"id": int(i), "created_at": at, "tags": "'captured'", "source": "'import'", "superseded_by": "NULL"}
        got = c.execute(f"INSERT INTO memories ({', '.join(names)}) SELECT {', '.join(str(new.get(x, x)) for x in names)} FROM n.memories WHERE text = ?", (t,))
        assert got.rowcount == 1, (name, i, got.rowcount)
        c.execute("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (int(i), name + "/0", at))
    c.commit()
    c.close()
    cut(dst + ".n", dst, {i for i, _, _, _ in rows(dst + ".n")})
    os.remove(dst + ".n")
    return dst


def bugs():
    t = {x["task_id"]: x for x in map(json.loads, open(K + "sdebench/data/tasks.jsonl"))}
    p = "Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
    for name, need in sorted(sde_parts.PARTS.items()):
        db = first_run("boltons-" + name)
        by = defaultdict(list)
        for i, s, _, _ in rows(db):
            by[s].append(i)
        own = f"boltons-{name}/0"
        assert {i for x in need for i in x} <= set(by[own]), name
        rest = sorted((s for s in by if s != own), key=str)
        random.Random(name).shuffle(rest)
        yield "sde-" + name, db, own, by, rest, need, p.format(t["boltons-" + name]["bug_report"])


def build():
    os.makedirs(W + "/st", exist_ok=True)
    jobs = []
    for n, db, cs, dec, none, ses in projects():
        keep = []
        for k, (c, ids) in enumerate(cs, 1):
            keep += ids
            f = f"{W}/st/{n}.{k}.db"
            there = {x for x, _ in cs[:k]}
            jobs.append({"id": f"{n}.{k}", "project": n, "of": "invented", "db": f, "notes": len(keep), "last": ids, "tasks": [t for x in there for t in dec[x]], "none": none,
                         "sessions": [s for s in ses if all(d is None or d.rstrip("abcd") in there for _, d in s)], "order": [i for _, i in cs[:k]]})
            if not os.path.exists(f):
                cut(db, f, set(keep))
    for n, db, own, by, rest, need, text in bugs():
        for want in (10, 20, 40, 60, 100):
            keep, used = list(by[own]), [own]
            for s in rest:
                if len(keep) >= want - 2:
                    break
                if len(keep) + len(by[s]) <= want + 4:
                    keep += by[s]
                    used.append(s)
            f = f"{W}/st/{n}.{want}.db"
            jobs.append({"id": f"{n}.{want}", "project": n, "of": "sde-bench", "db": f, "notes": len(keep), "last": [], "tasks": [(n, need, text)], "none": [], "sessions": [], "order": []})
            if not os.path.exists(f):
                cut(db, f, set(keep))
    json.dump(jobs, open(W + "/jobs.json", "w"))
    for j in jobs:
        assert len(rows(j["db"])) == j["notes"], j["id"]
    print(len(jobs), "stores", sum(len(j["tasks"]) for j in jobs), "tasks", sorted((c, sum(size(j["notes"]) == c for j in jobs)) for _, c in CLASSES))


def ns(db):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    r = c.execute("SELECT namespace FROM memories GROUP BY 1").fetchall()
    c.close()
    return next(x for (x,) in r if x != "global")


def case(way, h, sid, texts, more):
    """What the hooks said: at the start, and at each message."""
    import subprocess
    exe = E["SMALL_SERVER"] if way == "server" else E["SMALL_BIN"]
    if way != "all":
        first = R.hook(exe, h, "session-start", sid, **more)
    else:
        ask = json.dumps({"cwd": h + "/cwd", "session_id": sid, "prompt": "", "source": "startup"})
        ps = [subprocess.Popen([exe, "hook", "session-start", "--namespace", R.NS, "--all-notes", ALL, *(["--part", str(p)] if p > 1 else [])], cwd=h + "/cwd", env=R.env(h), text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE) for p in range(1, HOOKS + 1)]
        first = "\n".join(p.communicate(ask)[0] for p in ps)
    return [first] + [R.hook(exe, h, "prompt", sid, t, **more) for t in texts]


def prepare(way, h):
    if way == "all":
        hk = lambda p: {"hooks": [{"type": "command", "command": f"{E['SMALL_BIN']} hook session-start --all-notes {ALL}" + (f" --part {p}" if p > 1 else "")}]}  # noqa: E731
        json.dump({"hooks": {"SessionStart": [hk(p) for p in range(1, HOOKS + 1)]}}, open(h + "/claude/settings.json", "w"))


def run():
    out = f"{W}/out"
    os.makedirs(out, exist_ok=True)
    for j in json.load(open(W + "/jobs.json")):
        f = f"{out}/{j['id']}.json"
        if os.path.exists(f):
            continue
        R.NS = ns(j["db"])
        full = j["id"].endswith(".6") or j["id"].endswith(".3")
        cs = [("task", i, [(t, i)]) for i, _, t in j["tasks"]] + [("none", f"none{n}", [(t, None)]) for n, t in enumerate(j["none"] if full else [])] + [("session", f"session{n}", s) for n, s in enumerate(j["sessions"])]
        res = []
        for way in ("today", "server", "all"):
            h = R.home(way[0], j["db"])
            prepare(way, h)
            s = R.Server(h).ready() if way == "server" and j["notes"] >= 1 else None
            for n, (kind, i, texts) in enumerate(cs):
                if kind == "session" and way != "server":  # a message can save something
                    h = R.home(way[0], j["db"])
                    prepare(way, h)
                res.append({"way": way, "is": kind, "id": i, "of": [d for _, d in texts], "said": case(way, h, f"s{n}", [t for t, _ in texts], {})})
            if s:
                s.close()
        json.dump(res, open(f + ".t", "w"))
        os.rename(f + ".t", f)
        print(j["id"], j["notes"], len(res), flush=True)


def ids(t):
    return {int(x) for x in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown;)", t)}


def has(parts, seen):
    return sum(bool(set(p) & seen) for p in parts) / len(parts)


def spread(d, n=4000):
    """Mean and 95% range of {group: [values]}, groups drawn again."""
    g, r = [v for v in d.values() if v], random.Random(1)
    v = sorted(sum(map(sum, s)) / sum(map(len, s)) for s in ([r.choice(g) for _ in g] for _ in range(n)))
    return sum(map(sum, g)) / sum(map(len, g)), v[int(n * .025)], v[int(n * .975)]


def pct(d):
    return "{:.0%} ({:.0%} to {:.0%})".format(*spread(d)) if d else "-"


def report():
    jobs = [j for j in json.load(open(W + "/jobs.json")) if os.path.exists(f"{W}/out/{j['id']}.json")]
    T = lambda c: c / 2.7  # noqa: E731
    out = {}
    for of in ("invented", "sde-bench"):
        print(f"\n== {of}")
        for _, c in CLASSES:
            js = [j for j in jobs if j["of"] == of and size(j["notes"]) == c]
            if not js:
                continue
            start, msg, idle, view, full, twice, again = (defaultdict(list) for _ in range(7))
            at0, miss = defaultdict(lambda: defaultdict(list)), defaultdict(lambda: defaultdict(list))
            v0 = defaultdict(lambda: defaultdict(list))
            v1 = defaultdict(lambda: defaultdict(list))
            f1 = defaultdict(lambda: defaultdict(list))
            d1 = defaultdict(lambda: defaultdict(list))
            for j in js:
                parts = {i: p for i, p, _ in j["tasks"] if p}
                res = json.load(open(f"{W}/out/{j['id']}.json"))
                was = {}
                for x in res:
                    w = x["way"]
                    if x["is"] == "session":
                        continue
                    a, b = ids(x["said"][0]), ids(x["said"][1])
                    if x["is"] == "none":
                        idle[w].append(len(x["said"][1]))
                        continue
                    if x["id"] not in parts:
                        continue
                    p = parts[x["id"]]
                    start[w].append(len(x["said"][0]))
                    msg[w].append(len(x["said"][1]))
                    v0[w][j["project"]].append(has(p, a))
                    v1[w][j["project"]].append(has(p, a | b))
                    f1[w][j["project"]].append(float(has(p, a | b) == 1))
                    twice[w].append(len(a & b))
                    was[w, x["id"]] = has(p, a | b)
                for (w, i), v in was.items():
                    if w != "all":
                        d1[w][j["project"]].append(was["all", i] - v)
            ns_ = sorted(j["notes"] for j in js)
            print(f"\n{c} notes: {len(js)} stores of {ns_[0]} to {ns_[-1]} (median {st.median(ns_):.0f}), {len(start['all'])} tasks")
            for w in ("today", "server", "all"):
                print(f"  {w:7} start {st.mean(start[w]):6.0f} ch {T(st.mean(start[w])):5.0f} tok | message {st.mean(msg[w]):5.0f} ch {T(st.mean(msg[w])):4.0f} tok | needs nothing {T(st.mean(idle[w])) if idle[w] else 0:4.0f} tok | parts at start {pct(v0[w])}, and message {pct(v1[w])} | all parts {pct(f1[w])} | twice {st.mean(twice[w]):.1f}" + (f" | all more by {pct(d1[w])}" if w != "all" else ""))
            out[f"{of}/{c}"] = {"notes": st.median(ns_), **{w: [T(st.mean(start[w])), T(st.mean(msg[w])), spread(v0[w])[0], spread(v1[w])[0], spread(f1[w])[0]] for w in ("today", "server", "all")}}
    json.dump(out, open(HERE + "/sizes.json", "w"), indent=1)
    print("\n== sessions of several messages")
    for whole in (True, False):
        need, tok, seen_all, by = defaultdict(lambda: defaultdict(list)), defaultdict(list), defaultdict(lambda: defaultdict(list)), defaultdict(list)
        n = 0
        for j in jobs:
            if not j["sessions"] or j["id"].endswith(".6") != whole:
                continue
            parts = {i: p for i, p, _ in j["tasks"] if p}
            for x in json.load(open(f"{W}/out/{j['id']}.json")):
                if x["is"] != "session":
                    continue
                w, seen, vs = x["way"], ids(x["said"][0]), []
                n += w == "all"
                said = list(seen)
                for k, (d, t) in enumerate(zip(x["of"], x["said"][1:]), 1):
                    said += ids(t)
                    seen |= ids(t)
                    if d in parts:
                        vs.append(has(parts[d], seen))
                        by[w, "first" if k == 1 else "later"].append(vs[-1])
                need[w][j["project"]] += vs
                seen_all[w][j["project"]].append(float(all(v == 1 for v in vs)))
                tok[w].append((len(x["said"][0]), sum(map(len, x["said"][1:])), len(said) - len(set(said)), len(x["of"]), sum(map(bool, x["said"][1:]))))
        print("whole project" if whole else "\nsmaller", n, "sessions")
        for w in ("today", "server", "all"):
            if tok[w]:
                m = [st.mean(v) for v in zip(*tok[w])]
                print(f"  {w:7} start {T(m[0]):5.0f} tok, all {m[3]:.1f} messages {T(m[1]):5.0f} tok (speaks at {m[4]:.1f}), said again {m[2]:.1f} notes | parts in view when needed {pct(need[w])} | nothing missing in the session {pct(seen_all[w])}")
    f = [len(open(j["db"], "rb").read(0)) for j in jobs]  # noqa: F841
    print("\n== tokens of all notes, by number of notes (all invented and sde stores)")
    xs = [(j["notes"], T(next(len(x["said"][0]) for x in json.load(open(f"{W}/out/{j['id']}.json")) if x["way"] == "all"))) for j in jobs]
    k = sum((a - st.mean(a for a, _ in xs)) * (b - st.mean(b for _, b in xs)) for a, b in xs) / sum((a - st.mean(a for a, _ in xs)) ** 2 for a, _ in xs)
    print(f"  {k:.0f} a note + {st.mean(b for _, b in xs) - k * st.mean(a for a, _ in xs):.0f}")
    for lim in (1000, 2000, 3000, 4000, 6000, 8000):
        print(f"  {lim}: about {(lim - (st.mean(b for _, b in xs) - k * st.mean(a for a, _ in xs))) / k:.0f} notes")


def edge():
    """A project just over the limit: today, against the newest whole conversations up to it with today's prompt hook. Reckoned from what was shown."""
    for lim in (1000, 1500, 2000, 2500):
        a, b, c, n = defaultdict(list), defaultdict(list), defaultdict(list), 0
        for j in json.load(open(W + "/jobs.json")):
            if j["of"] != "invented":
                continue
            res = json.load(open(f"{W}/out/{j['id']}.json"))
            whole = next(x["said"][0] for x in res if x["way"] == "all")
            if not lim < len(whole) / 2.7 <= 1.5 * lim:
                continue
            n += 1
            long = {int(l[1:].split(" ")[0]): len(l) + 1 for l in whole.splitlines() if re.match(r"#\d+ ", l)}
            keep, used = set(), 350
            for conv in reversed(j["order"]):
                size_ = sum(long.get(i, 0) for i in conv) + 35
                if used + size_ > lim * 2.7:
                    break
                keep |= set(conv)
                used += size_
            parts = {i: p for i, p, _ in j["tasks"] if p}
            for x in res:
                if x["way"] == "today" and x["is"] == "task" and x["id"] in parts:
                    p, s, m = parts[x["id"]], ids(x["said"][0]), ids(x["said"][1])
                    a[j["project"]].append(has(p, s | m))
                    b[j["project"]].append(has(p, keep | m))
                    c[j["project"]].append(has(p, keep | m) - has(p, s | m))
        print(f"limit {lim}: {n} stores up to 1.5 times it: today {pct(a)}, newest whole conversations {pct(b)}, more by {pct(c)}")


def check():
    """How often the server, and not the hook, chose: some stores again, with the receipts read."""
    by = defaultdict(lambda: [0, 0, 0, 0])
    for j in json.load(open(W + "/jobs.json"))[::6]:
        R.NS, v = ns(j["db"]), by[size(j["notes"])]
        old = {x["id"]: x["said"] for x in json.load(open(f"{W}/out/{j['id']}.json")) if x["way"] == "server" and x["is"] == "task"}
        h = R.home("c", j["db"])
        s = R.Server(h).ready()
        for n, (i, _, t) in enumerate(j["tasks"]):
            a = case("server", h, f"s{n}", [t], {})
            c = sqlite3.connect(h + "/hippo/memory.db")
            r = c.execute("SELECT flags FROM receipts WHERE via = 'prompt' AND session = ?", (f"s{n}",)).fetchall()
            c.close()
            v[0] += 1
            v[1] += bool(a[1])
            v[2] += bool(a[1] and r and "v" in r[-1][0])
            v[3] += a == old[i]
        s.close()
    for c, v in sorted(by.items()):
        print(f"{c} notes: {v[0]} tasks, {v[1]} with notes, {v[2]} of these chosen by the server; {v[3]} the same as in the run")


if __name__ == "__main__":
    {"build": build, "run": run, "report": report, "check": check, "edge": edge}[what]()
