"""The blind test of eval/cues-read: new worlds, memories saved with cues, the same calls to every build, answers read by Haiku.

    blind.py write  --work DIR                              worlds.json: Sonnet writes notes and questions, Haiku the unrelated notes
    blind.py cues   --work DIR --bin OLD --home DIR         Haiku writes the cues of every note from remember's own definition
    blind.py calls  --work DIR --bin OLD --home DIR         Haiku writes the call of each question from recall's own definition
    blind.py stores --work DIR --bin OLD --home DIR         one database a project and size, filled by OLD's server, with and without cues
    blind.py replay --work DIR --bin BIN --home DIR --arm NAME [--bare]
    blind.py time   --work DIR --bins OLD=..,NEW=.. --home DIR
    blind.py read   --work DIR --arms old,cue,..            where the arms' replies differ
    blind.py report --work DIR --arms old,cue,..            each arm against the first

The writers are told nothing of a memory tool, the writer of cues sees no question. One note in ten is saved without cues, as agents
do. Everything asked of a model is cached in DIR. Stdlib only, but report (numpy).
"""
import argparse
import collections
import hashlib
import json
import math
import os
import pathlib
import re
import shutil
import sqlite3
import statistics
import sys
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "also"), str(E / "ask2"), str(E / "closest"), str(E / "reach")]
import calls as also  # noqa: E402
import run as closest  # noqa: E402
from run import HAIKU, SONNET, Claude  # noqa: E402
import ours  # noqa: E402

spec = also.module(E / "reach" / "blind.py")
# eval/recall3 makes a server's start wait for the vectors of the text alone, which a build that reads cues does not make for all.
Server = ours.Server.__mro__[1]
SYS, NOTES, QS, FILL, READ = spec.SYS, spec.NOTES, spec.QS, spec.FILL, spec.READ
PROJECTS = {
    "pebblewick": "the software and operations of a chain of launderettes: machine payments, a mobile app, repairs, leases; six people",
    "marlowgate": "a regional theatre's ticket shop, stage planning tool and touring schedule; four staff and freelancers",
    "fernhollow": "a plant nursery with greenhouses, a web shop, sensors and wholesale customers; nine people",
    "duskrunner": "an indie video game studio making a stealth game: engine, art, sound, publishing, community; seven people",
    "copperline": "a bicycle courier cooperative: dispatch software, riders, insurance, customers, workshop; twenty members",
    "windlestraw": "a small observatory open to the public: telescope control software, bookings, research nights, repairs",
    "hazelmere": "a language school with an own learning platform: teachers, courses, exams, payments, video lessons",
    "ironquay": "a harbour's crane and container planning software: safety rules, sensors, shifts, suppliers; a team of ten",
    "thistledown": "a wool mill and knitting pattern shop: dye recipes, machines, orders, a pattern editor app; eight people",
    "larkfield": "a rural school bus operator: routes, drivers, a parents' app, vehicles, council contracts",
    "emberstone": "a pottery studio with kilns, classes, memberships and a self-written booking and firing log",
    "quillbrook": "a small publisher of audiobooks: recordings, narrators, rights, distribution, a production tracker",
    "saltgrass": "a veterinary practice for farm animals: rounds, medicines, lab results, an on-call rota, in-house software",
    "nettlecombe": "an open-source mapping library and its paid hosting: releases, contributors, servers, customers, funding",
    "user": "the private life of one person: family, friends, home, health, money, travel, hobbies, pets, habits, work preferences",
}
THEMES = spec.THEMES
WITHOUT = 10  # one in so many notes is saved without cues
CUES = ("You are a coding assistant working in a project folder. This is the definition of the tool with which you save facts:\n\n%s\n\n"
        "The user gives numbered facts. You save each with a call of its own. Do not call anything now: write down, as JSON, the `cues` "
        "argument of every one of those calls.")
ASK = '\n\nReply with one JSON object, from each number to its list of strings, e.g. {"1": ["...", "..."], "2": [...]}. Nothing else.'
load, dump, held = spec.load, spec.dump, spec.held


class Three(Claude):
    """Never more than three calls at once, the judges' too."""

    def many(self, jobs):
        with ThreadPoolExecutor(3) as ex:
            return list(ex.map(lambda j: self(*j), jobs))


def need(t):
    return json.loads(re.search(r"\[.*\]", t, re.S).group(0))


def write(a, c):
    out = {"memories": [], "queries": []}
    names = [p for p in PROJECTS if p != "user"]

    def world(ns):
        what, user = PROJECTS[ns], ns == "user"
        for rep in range(3):  # a reply that is no JSON is asked for again
            try:
                mem = need(c(SONNET, SYS, NOTES.format(what=what, n=50 if user else 60), rep, "low"))
                break
            except (AttributeError, ValueError):
                pass
        notes = "\n".join(f"{i}. {m['text']}" for i, m in enumerate(mem, 1))
        k = dict(a=12, b=45, c=0, d=20) if user else dict(a=15, b=55, c=9, d=22)
        for rep in range(3):
            try:
                return ns, mem, need(c(SONNET, SYS, QS.format(what=what, notes=notes, **k), rep, "low"))
            except (AttributeError, ValueError):
                pass
        raise SystemExit(f"{ns}: no questions")

    with ThreadPoolExecutor(3) as ex:
        for ns, mem, qs in ex.map(world, PROJECTS):
            for i, m in enumerate(mem, 1):
                out["memories"].append({"id": f"{ns}{i}", "text": m["text"], "key": m.get("key") or None, "namespace": "global" if ns == "user" else ns})
            for i, q in enumerate(qs):
                if any(not 1 <= n <= len(mem) for n in q["needed"]) or (q["kind"] == "nearmiss") != (not q["needed"]):
                    continue
                home = names[i % len(names)] if ns == "user" else ns
                out["queries"].append({"q": q["q"], "kind": q["kind"], "of": ns, "namespace": home, "expected": [f"{ns}{n}" for n in q["needed"]], "answer": q["answer"]})
            print(ns, len(mem), len(qs), f"${c.spent():.2f}", flush=True)
    for i, p in enumerate(names):  # another project's questions: nothing stored here answers them
        for q in [q for q in out["queries"] if q["of"] == p and q["kind"] == "plain"][:7]:
            out["queries"].append({**q, "kind": "wrongstore", "namespace": names[(i + 1) % len(names)], "expected": [], "answer": ""})

    def some(i):
        try:
            return need(c(HAIKU, SYS, FILL.format(n=40, theme=THEMES[i % 20]), i))
        except (AttributeError, ValueError):
            return []
    with ThreadPoolExecutor(3) as ex:
        fill = list(dict.fromkeys(t for g in ex.map(some, range(28)) for t in g if isinstance(t, str)))[:1000]
    out["fill"] = [{"id": f"fill{i}", "text": t} for i, t in enumerate(fill)]
    dump(a, out, "worlds.json")
    print(len(out["memories"]), len(fill), collections.Counter(q["kind"] for q in out["queries"]), f"${c.spent():.2f}")


def tool_of(a, name):
    s = Server(a.bin, a.home, f"{a.work}/tool.db", "tool")
    t = {k: s.tools[name][k] for k in ("name", "description", "inputSchema")}
    s.close()
    return t


def cues(a, c, d):
    system = CUES % json.dumps(tool_of(a, "remember"))
    texts = list(dict.fromkeys(m["text"] for m in d["fill"] + d["memories"]))
    out = {}
    for rep in range(3):
        todo = [t for t in texts if t not in out]

        def go(b):
            r = c(HAIKU, system, "\n".join(f"{j}. {x}" for j, x in enumerate(b, 1)) + ASK, rep)
            try:
                got = json.loads(re.search(r"\{.*\}", r, re.S).group(0))
            except (AttributeError, ValueError):
                return {}
            return {b[int(k) - 1]: v for k, v in got.items() if k.isdigit() and 0 < int(k) <= len(b) and isinstance(v, list)}
        with ThreadPoolExecutor(3) as ex:
            for g in ex.map(go, [todo[i:i + 20] for i in range(0, len(todo), 20)]):
                out.update(g)
    for t in texts:
        if int(hashlib.sha256(t.encode()).hexdigest(), 16) % WITHOUT == 0:
            out[t] = []
    d["cues"] = out
    dump(a, d, "worlds.json")
    print(len(texts), "notes,", sum(bool(out.get(t)) for t in texts), "with cues,", statistics.mean(len(v) for v in out.values() if v), f"each; ${c.spent():.2f}")


ENC = ("enc", "enc_model", "enc2", "enc2_model")


def seed(db, known):
    """Vectors of texts already encoded in another store: the same model reads the same text once."""
    c = sqlite3.connect(db, timeout=60)
    for i, t, k in c.execute("SELECT id, text, key FROM memories WHERE enc IS NULL OR enc2 IS NULL").fetchall():
        if (t, k) in known:
            c.execute("UPDATE memories SET enc = ?, enc_model = ?, enc2 = ?, enc2_model = ? WHERE id = ?", (*known[t, k], i))
    c.commit()
    c.close()


def wait(db, sql, most=1800):
    t = time.time()
    while True:
        c = sqlite3.connect(db, timeout=60)
        n = c.execute(sql).fetchone()[0]
        c.close()
        if not n:
            return time.time() - t
        if time.time() - t > most:
            sys.exit(f"{db}: no vectors")
        time.sleep(1)


PLAIN = "SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)"


def namespaces(d):
    return sorted({q["namespace"] for q in d["queries"]})


def stores(a, d):
    known = {}
    for kind in ("cues", "bare"):
        for st in ("large", "small"):
            for ns in namespaces(d):
                db = f"{a.work}/st/{kind}.{st}/{ns}.db"
                os.makedirs(os.path.dirname(db), exist_ok=True)
                if not os.path.exists(db + ".done"):
                    mems = (d["fill"] if st == "large" else []) + [m for m in d["memories"] if m["namespace"] in (ns, "global")]
                    s, t, odd = Server(a.bin, a.home, db, ns), time.time(), 0
                    for m in mems:
                        r = s.call("remember", text=m["text"], key=m.get("key"), namespace=m.get("namespace", ns), cues=(d["cues"].get(m["text"]) or None) if kind == "cues" else None)
                        odd += not r.startswith("saved #")
                    s.close()
                    seed(db, known)
                    s = Server(a.bin, a.home, db, ns)
                    w = wait(db, PLAIN)
                    s.close()
                    print(kind, st, ns, len(mems), "saved,", odd, f"not; {time.time() - t:.0f} s, {w:.0f} waiting", flush=True)
                    open(db + ".done", "w").close()
                c = sqlite3.connect(db)
                known.update({(r[0], r[1]): r[2:] for r in c.execute(f"SELECT text, key, {', '.join(ENC)} FROM memories WHERE enc IS NOT NULL AND enc2 IS NOT NULL")})
                c.close()


LATE = ("SELECT count(*) FROM memories m LEFT JOIN cue_vectors v ON v.id = m.id WHERE m.superseded_by IS NULL AND coalesce(m.cues, '') <> '' "
        "AND (v.enc IS NULL OR v.enc2 IS NULL)")


def upgraded(a, arm, kind, st, ns, known, bin_):
    """The arm's own copy of a store: a build that reads cues makes its vectors in the background, as after an update."""
    db = f"{a.work}/arm/{arm}/{kind}.{st}/{ns}.db"
    os.makedirs(os.path.dirname(db), exist_ok=True)
    if not os.path.exists(db + ".done"):
        shutil.copy(f"{a.work}/st/{kind}.{st}/{ns}.db", db)
        s = Server(bin_, a.home, db, ns)
        c = sqlite3.connect(db, timeout=60)
        has = c.execute("SELECT 1 FROM sqlite_master WHERE name = 'cue_vectors'").fetchone()
        if has:
            for i, t, k, q in c.execute("SELECT id, text, key, cues FROM memories WHERE coalesce(cues, '') <> ''").fetchall():
                if (t, k, q) in known:
                    c.execute("INSERT OR REPLACE INTO cue_vectors (id, enc, enc_model, enc2, enc2_model) VALUES (?, ?, ?, ?, ?)", (i, *known[t, k, q]))
            c.commit()
            c.close()
            wait(db, LATE)
            c = sqlite3.connect(db, timeout=60)
            known.update({(r[0], r[1], r[2]): r[3:] for r in c.execute("SELECT m.text, m.key, m.cues, v.enc, v.enc_model, v.enc2, v.enc2_model FROM memories m JOIN cue_vectors v ON v.id = m.id")})
        c.close()
        s.close()
        open(db + ".done", "w").close()
    return db


def ask(s, q, call):
    r = also.raw(s, "recall", call)
    return also.raw(s, "recall", {"query": q["q"]}) if r is None else r


def replay(a, d):
    out, known, kind = {}, {}, "bare" if a.bare else "cues"
    for st in ("large", "small"):
        out[st] = [None] * len(d["queries"])
        for ns in namespaces(d):
            s = Server(a.bin, a.home, upgraded(a, a.arm, kind, st, ns, known, a.bin), ns)
            s.call("recall", query="warm up")
            mine = [n for n, q in enumerate(d["queries"]) if q["namespace"] == ns]
            for n in mine + mine[:5]:  # the first ones again: the encoders load while a server already answers
                out[st][n] = ask(s, d["queries"][n], d["calls"][n])
            s.close()
        print(a.arm, kind, st, "one memory:", sum(held(q, {m["id"]: m["text"] for m in d["memories"]}, r) for q, r in zip(d["queries"], out[st]) if len(q["expected"]) == 1), flush=True)
    dump(a, out, f"{a.arm}{'.bare' if a.bare else ''}.json")


def timing(a, d):
    bins = dict(b.split("=") for b in a.bins.split(","))
    for st in ("large", "small"):
        ms = {b: [] for b in bins}
        for ns in namespaces(d)[:4]:
            ss = {b: Server(p, a.home, f"{a.work}/arm/{b}/cues.{st}/{ns}.db", ns) for b, p in bins.items()}
            for s in ss.values():
                s.call("recall", query="warm up")
            for n, q in [x for x in enumerate(d["queries"]) if x[1]["namespace"] == ns][:50]:
                for b in sorted(ss, key=lambda b: hash((b, n))):
                    t = time.perf_counter()
                    ask(ss[b], q, d["calls"][n])
                    ms[b].append(1e3 * (time.perf_counter() - t))
            for s in ss.values():
                s.close()
        first = next(iter(bins))
        for b in bins:
            print(st, b, f"median {statistics.median(ms[b]):.1f} ms, paired difference to {first} {statistics.median(x - y for x, y in zip(ms[b], ms[first])):+.1f}, {len(ms[b])} calls")


def read(a, c, d):
    arms, text = a.arms.split(","), {m["id"]: m["text"] for m in d["memories"]}
    r, todo, same = {x: load(a, f"{x}.json") for x in arms}, [], 0
    for st in ("large", "small"):
        for n, q in enumerate(d["queries"]):
            kinds = {r[x][st][n] for x in arms}
            same += len(kinds) == 1
            if len(kinds) > 1:
                todo += [{"n": n, "st": st, "q": q["q"], "call": d["calls"][n], "reply": t, "silent": False, "exp": [text[e] for e in q["expected"]],
                          "type": "answerable" if q["expected"] else "near miss"} for t in sorted(kinds)]
    system = READ % json.dumps(d["tool"])
    go = lambda i: c(HAIKU, system, f"User: {i['q']}\n\n<tool_call>{json.dumps(i['call'])}</tool_call>\n<tool_result>\n{i['reply']}\n</tool_result>\n\n", 0)  # noqa: E731
    with ThreadPoolExecutor(3) as ex:
        for i, t in zip(todo, ex.map(go, todo)):
            i["ans"] = t
    print(len(todo), "replies read,", same, "questions with one reply for all arms", f"${c.spent():.2f}", flush=True)
    for i, x in zip(todo, closest.label(c, todo)):
        i["lab"] = x
    dump(a, todo, "read.json")
    print(f"${c.spent():.2f}")


def report(a, d):
    import numpy as np
    qs, arms, rnd = d["queries"], a.arms.split(","), np.random.default_rng(3)
    text = {m["id"]: m["text"] for m in d["memories"]}
    r = {x: load(a, f"{x}.json") for x in arms}
    lab = {(i["st"], i["n"], i["reply"]): i["lab"] for i in load(a, "read.json")} if os.path.exists(f"{a.work}/read.json") else None

    def line(name, pairs):  # (group, old, new)
        g = collections.defaultdict(list)
        for k, o, n in pairs:
            g[k].append(n - o)
        s, k = np.array([sum(v) for v in g.values()]), np.array([len(v) for v in g.values()])
        i = rnd.integers(0, len(s), (10000, len(s)))
        b = 100 * s[i].sum(1) / k[i].sum(1)
        up, down = sum(n > o for _, o, n in pairs), sum(n < o for _, o, n in pairs)
        p = min(1, 2 * sum(math.comb(up + down, j) for j in range(min(up, down) + 1)) / 2 ** (up + down)) if up + down else 1
        print(f"  {name}: {sum(o for _, o, _ in pairs)} -> {sum(n for _, _, n in pairs)} of {len(pairs)}, {100 * s.sum() / k.sum():+.1f} ({np.percentile(b, 2.5):+.1f} to {np.percentile(b, 97.5):+.1f}), +{up} -{down}, p = {p:.3g}")
    for x in arms[1:]:
        print(f"{x} against {arms[0]}")
        for st in ("large", "small"):
            o, w = r[arms[0]][st], r[x][st]
            some = lambda f: [(n, q) for n, q in enumerate(qs) if f(q)]  # noqa: E731
            for name, f in (("one memory", lambda q: q["expected"] and q["kind"] != "several"), ("  its note has cues", lambda q: q["expected"] and q["kind"] != "several" and d["cues"].get(text[q["expected"][0]])),
                            ("  its note has none", lambda q: q["expected"] and q["kind"] != "several" and not d["cues"].get(text[q["expected"][0]])), ("several, all of them", lambda q: q["kind"] == "several")):
                line(f"{st}, in the reply, {name}", [(q["expected"][0], held(q, text, o[n]), held(q, text, w[n])) for n, q in some(f)])
            if lab:
                for name, want, l in (("right, answerable", True, "R"), ("wrong, answerable", True, "W"), ("wrong, unanswerable", False, "W")):
                    line(f"{st}, {name} (the same reply counts as no difference)", [((q["expected"] or [n])[0], lab.get((st, n, o[n]), "-") == l, lab.get((st, n, w[n]), "-") == l) for n, q in some(lambda q: bool(q["expected"]) == want)])
            print(f"  {st}, tokens a reply: {statistics.mean(len(z) / 4 for z in o):.1f} -> {statistics.mean(len(z) / 4 for z in w):.1f}")
        if os.path.exists(f"{a.work}/{x}.bare.json"):
            b0, b1 = load(a, f"{arms[0]}.bare.json"), load(a, f"{x}.bare.json")
            print("  stores without cues, other replies:", {st: sum(i != j for i, j in zip(b0[st], b1[st])) for st in b0}, "of", len(qs))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["write", "cues", "calls", "stores", "replay", "time", "read", "report"])
    ap.add_argument("--work", required=True, type=os.path.abspath)
    ap.add_argument("--bin", type=os.path.abspath)
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--arm")
    ap.add_argument("--arms")
    ap.add_argument("--bins")
    ap.add_argument("--bare", action="store_true")
    ap.add_argument("--max-usd", type=float, default=7)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    c = Three(a.work, a.max_usd)
    if a.do == "write":
        return write(a, c)
    d = load(a, "worlds.json")
    if a.do == "calls":
        tool = tool_of(a, "recall")
        with ThreadPoolExecutor(3) as ex:
            got = list(ex.map(lambda q: also.write(c, HAIKU, tool, q), d["queries"]))
        d["calls"], d["tool"] = [g[0] for g in got], tool
        dump(a, d, "worlds.json")
        return print(collections.Counter(g[1] for g in got), f"${c.spent():.2f}")
    {"cues": lambda: cues(a, c, d), "stores": lambda: stores(a, d), "replay": lambda: replay(a, d), "time": lambda: timing(a, d),
     "read": lambda: read(a, c, d), "report": lambda: report(a, d)}[a.do]()


if __name__ == "__main__":
    main()
