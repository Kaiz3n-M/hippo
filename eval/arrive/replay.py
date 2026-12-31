"""What agents asked `recall` for in finished sessions, asked again of one store with the notes of all 20 projects.

  REACH_KEEP (rows of the sessions, the store), REACH_BIN (built with dump.patch), REACH_MODELS, REACH_WORK, REACH_NEAR (tasks of eval/heading/near), REACH_FIRST (stores of the first blind test), REACH_SCALE (eval/scale of p-scale)
  replay.py store | ask | first | scale        No model is asked for anything; the queries are the ones that were recorded.
"""
import json
import os
import pickle
import re
import sqlite3
import subprocess
import sys
import time

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
E, WHAT = os.environ, sys.argv[1]
K, W = E["REACH_KEEP"], E["REACH_WORK"]
E.update(BLIND_BIN=E["REACH_BIN"], BLIND_MODELS=E["REACH_MODELS"])
sys.argv[1:] = ["run", H + "/../first/blind/example", W]
sys.path[:0] = [H + "/../first/blind"]
import run as R  # noqa: E402

env = R.env
R.env = lambda h, **more: env(h, RAYON_NUM_THREADS=E.get("REACH_THREADS", "1"), **more)

MAT = H + "/../small/test/material"
J = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
STORED, MARKS = J(H + "/../small/test/stored.json"), J(MAT + "/marks.json")
flat = lambda t: " ".join(t.split())  # noqa: E731


def notes():
    out = []
    for j, n in enumerate(sorted(STORED)):
        cs = [c["id"] for c in J(f"{MAT}/{n}/conversations.json")]
        at = {c: 1790848800 + 86400 * round(80 * i / max(1, len(cs) - 1)) for i, c in enumerate(cs)}
        out += [(at[c] + 100 * k + j, f"{n}/{c}", text, n, i) for k, (i, c, text) in enumerate(STORED[n]["all"])]
    return sorted(out)


def store():
    h = R.home("make")
    with open(h + "/n.jsonl", "w") as f:
        f.writelines(json.dumps({"namespace": R.NS, "text": t, "created_at": at, "tags": ["captured"]}) + "\n" for at, _, t, _, _ in notes())
    p = subprocess.run([E["BLIND_BIN"], "import", h + "/n.jsonl", "--yes"], cwd=h + "/cwd", env=R.env(h, HIPPO_NO_MODEL="1"), capture_output=True, text=True)
    assert p.returncode == 0, p.stderr
    c = sqlite3.connect(h + "/hippo/memory.db")
    got = c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL ORDER BY created_at").fetchall()
    assert [t for _, t in got] == [x[2] for x in notes()], len(got)
    c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
    c.execute("CREATE TRIGGER IF NOT EXISTS memory_origin_gone AFTER DELETE ON memories BEGIN DELETE FROM memory_origin WHERE id = OLD.id; END")
    for (i, _), (at, s, *_) in zip(got, notes()):
        c.execute("UPDATE memories SET source = 'session' WHERE id = ?", (i,))
        c.execute("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (i, s, at))
    c.commit(), c.close()
    R.Server(h).ready().close()
    R.copy(h + "/hippo/memory.db", K + "/all.db")
    print(len(got), "notes")


def ids(t):
    return [int(x) for x in re.findall(r"(?m)^#(\d+) ", t)]


def sessions():
    for f in ("models3", "models", "pilot", "heading"):
        for l in open(f"{K}/{f}.jsonl", encoding="utf-8"):
            x = json.loads(l)
            q = [a for a, _ in x.get("recalled") or [] if a.get("query")]
            if q and not x["broken"]:
                yield f, x, q


def ask():
    h = R.home("ask", K + "/all.db")
    s, out, t0 = R.Server(h).ready(), [], time.time()
    c = sqlite3.connect(h + "/hippo/memory.db")
    mem = {i: (t, o) for i, t, o in c.execute("SELECT m.id, m.text, o.session FROM memories m JOIN memory_origin o ON o.id = m.id")}
    by = {(o, t): m for m, (t, o) in mem.items()}
    at = {(n, i): by[o, u] for _, o, u, n, i in notes()}
    vec = {i: (a, b) for i, a, b in c.execute("SELECT id, enc, enc2 FROM memories")}
    c.close()
    seen = {}
    for k, (f, x, qs) in enumerate(sessions()):
        n, i = x["project"], x["task"]
        kind = i if i in ("near", "none", "hard") else "need"
        about = f"{E['REACH_NEAR']}/{n}" if i == "hard" else f"{MAT}/{n}"
        if not os.path.exists(about):
            continue
        text = next((t["messages"][0] for t in J(about + "/tasks.json") if t["id"] == i), None)
        if (n, i) not in seen:
            z = f"s{len(seen)}"
            seen[n, i] = (ids(R.hook(E["BLIND_BIN"], h, "session-start", z)), ids(R.hook(E["BLIND_BIN"], h, "prompt", z, text)), json.loads(s.call("tools/call", {"name": "look", "arguments": {"tool": "Reach", "input": json.dumps({"asks": [text[:4000]], "k": 10, "rr": True}), "error": "", "dump": "1"}})))
        calls = []
        for a in qs:
            r = s.call("tools/call", {"name": "recall", "arguments": a})
            d = json.loads(s.call("tools/call", {"name": "look", "arguments": {"tool": "Reach", "input": json.dumps({"asks": [a["query"], *(a.get("also") or [])[:4]], "k": a.get("k") or 10, "rr": True}), "error": "", "dump": "1"}}))
            assert not d.get("wait")
            calls.append({"a": a, "reply": r, "ids": ids(r), "d": d})
        m = MARKS.get(f"{n}/{i}", {"parts": [], "notes": []}) if kind == "need" else {"parts": [], "notes": []}
        out.append({"from": f, "arm": x["arm"], "project": n, "task": i, "kind": kind, "text": text, "start": seen[n, i][0], "prompt": seen[n, i][1], "msg": seen[n, i][2], "calls": calls,
                    "parts": [[at[n, p] for p in ps] for ps in m["parts"]], "notes": [at[n, p] for p in m["notes"]], "reply": x["reply"], "diff": x["diff"]})
        if k % 25 == 0:
            print(k, f, n, i, f"{time.time() - t0:.0f} s", flush=True)
    s.close()
    pickle.dump({"rows": out, "mem": mem, "vec": vec}, open(K + "/asked.pkl", "wb"))
    print(len(out), "sessions")


def first():
    """The messages of the first blind test (eval/first/blind), whose stores and result are known: every signal for every note."""
    B, out = H + "/../first/blind", []
    rec = {(x["store"], x["id"]): x for x in map(json.loads, open(B + "/result/record.jsonl"))}
    marks = J(B + "/material/marks.json")
    for store in ("small", "large"):
        h = R.home("first-" + store, f"{E['REACH_FIRST']}/{store}.db")
        s = R.Server(h).ready()
        c = sqlite3.connect(h + "/hippo/memory.db")
        mem = {i: (t, o) for i, t, o in c.execute("SELECT m.id, m.text, o.session FROM memories m LEFT JOIN memory_origin o ON o.id = m.id WHERE m.superseded_by IS NULL")}
        rows = []
        for n in sorted(os.listdir(B + "/material")):
            if not os.path.isdir(f"{B}/material/{n}"):
                continue
            q = J(f"{B}/material/{n}/messages.json")
            for i, kind, t in [(t["decision"], "task", t["text"]) for t in q["tasks"]] + [(f"open{k}", "open", t["text"]) for k, t in enumerate(q["open"])] + [(f"ordinary{k}", "ordinary", t) for k, t in enumerate(q["ordinary"])]:
                d = json.loads(s.call("tools/call", {"name": "look", "arguments": {"tool": "Reach", "input": json.dumps({"asks": [t[:4000]], "k": 10, "rr": kind == "task"}), "error": "", "dump": "1"}}))
                m = marks.get(f"{n}/{i}", {"parts": [], "notes": []})
                rows.append({"id": f"{n}/{i}", "kind": kind, "text": t, "d": d, "parts": m["parts"], "notes": m["notes"], "rec": rec[store, f"{n}/{i}"]})
            print(store, n, flush=True)
        c.close(), s.close()
        out.append((store, mem, rows))
    pickle.dump(out, open(K + "/first.pkl", "wb"))


def scale(size):
    """All recorded recall calls asked of eval/scale's store of `size` notes (p-scale, 7d17885): the 685 and made fillers."""
    import importlib.util
    sys.path.insert(0, E["REACH_SCALE"])
    spec = importlib.util.spec_from_file_location("scale", E["REACH_SCALE"] + "/scale.py")
    S = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(S)
    h = R.home(f"scale{size}")
    keep = {x[2] for x in S.notes(size)}
    R.copy(K + "/master.db", h + "/hippo/memory.db")
    c = sqlite3.connect(h + "/hippo/memory.db")
    c.executemany("DELETE FROM memories WHERE id = ?", [(i,) for i, t in c.execute("SELECT id, text FROM memories").fetchall() if t not in keep])
    c.execute("UPDATE memories SET namespace = ?", (R.NS,))
    c.commit()
    mem = {i: (t, o) for i, t, o in c.execute("SELECT m.id, m.text, o.session FROM memories m JOIN memory_origin o ON o.id = m.id")}
    c.close()
    of = {t: i for i, (t, _) in mem.items()}
    s, out, t0, rows = R.Server(h).ready(), [], time.time(), []
    for f in ("scale", "models3", "models", "pilot", "heading"):
        rows += [(f, x) for x in map(json.loads, open(f"{K}/{f}.jsonl", encoding="utf-8")) if any(a.get("query") for a, _ in x.get("recalled") or []) and not x["broken"]]
    for k, (f, x) in enumerate(rows):
        n, i, calls = x["project"], x["task"], []
        text = {j: t for j, _, t in STORED[n]["all"]}
        m = MARKS.get(f"{n}/{i}", {"parts": [], "notes": []}) if i not in ("near", "none", "hard") else {"parts": [], "notes": []}
        for a, was in x["recalled"]:
            if not a.get("query"):  # `list`, `remember`: not asked again, but what they brought was in view
                calls.append({"a": a, "ids": [int(z) for z in re.findall(r"#(\d+) ", was)] if f == "scale" else [], "d": None})
                continue
            r = s.call("tools/call", {"name": "recall", "arguments": a})
            d = json.loads(s.call("tools/call", {"name": "look", "arguments": {"tool": "Reach", "input": json.dumps({"asks": [a["query"], *(a.get("also") or [])[:4]], "k": a.get("k") or 10}), "error": "", "dump": "1"}}))
            calls.append({"a": a, "reply": r, "ids": ids(r), "d": d, "was": [int(z) for z in re.findall(r"#(\d+) ", was)] if f == "scale" else None})
        seen = [int(z) for z in re.findall(r"#(\d+) ", x["start"] + " ".join(x["prompts"]) + x["look"])] if f == "scale" else []
        out.append({"from": f, "arm": x["arm"], "project": n, "task": i, "kind": i if i in ("near", "none", "hard") else "need", "start": seen, "prompt": [], "msg": None, "calls": calls,
                    "parts": [[of[text[p]] for p in ps] for ps in m["parts"]], "notes": [of[text[p]] for p in m["notes"]], "lines": x["lines"], "reply": x["reply"], "diff": x["diff"]})
        if k % 50 == 0:
            print(size, k, f, n, i, f"{time.time() - t0:.0f} s", flush=True)
    s.close()
    pickle.dump({"rows": out, "mem": mem}, open(f"{K}/scale{size}.pkl", "wb"))


if __name__ == "__main__":
    {"store": store, "ask": ask, "first": first, "scale": lambda: [scale(n) for n in (5000, 700, 10000, 2000)]}[WHAT]()
