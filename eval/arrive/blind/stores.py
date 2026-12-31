#!/usr/bin/env python3
"""The notes and the stores of the blind test (PLAN.md), with the rule off. Settings: common.py.

    stores.py capture        `hippo-mem capture` reads each project's conversations (model calls; their price is printed)
    stores.py tomark         DATA/to-mark/NAME.md: the parts and the notes, for marks.py
    stores.py pool           the fillers: the captured notes of the 42 projects of the second blind test and of eval/small/test
    stores.py master         one store of all notes, with the vectors of every encoder, made once
    stores.py mix            for each project its store of 2,500 and of 700 notes, checked by mix.py; DATA/stores/"""
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

from common import ARMS, DATA, E, H, KEEP, MAT, NAMES, R, SET, decisions, load, tested
import mix as X

SIZES = (2500, 700)
FIRST, DAY = 1790848800, 86400
sid = lambda n, c: str(R.uuid.uuid5(R.uuid.NAMESPACE_URL, f"small/{n}/{c}"))  # noqa: E731
talks = lambda n: load(MAT, n, "conversations.json")  # noqa: E731
day = lambda n: {c["id"]: round(80 * i / max(1, len(talks(n)) - 1)) for i, c in enumerate(talks(n))}  # noqa: E731
ready = lambda: E.update(TEST_BINS=os.path.realpath(E["TEST_BINS"]))  # noqa: E731


def capture(n):
    """eval/small/test's `capture`: the conversations as Claude Code's own transcripts, read by `capture past` in the fence."""
    d = f"{R.WORK}/capture/{n}"
    out = f"{DATA}/notes/{n}.json"
    if os.path.exists(out):
        return 0
    R.wait()
    if R.STOP.is_set():
        return 0
    shutil.rmtree(d, ignore_errors=True)
    cwd, home, cfg = f"{d}/{n}", d + "/home", d + "/claude"
    for x in ("home", "claude", "bin"):
        os.makedirs(f"{d}/{x}")
    R.repo(n, cwd)
    os.symlink(R.MODELS, home + "/models")
    t = f"{cfg}/projects/" + re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(cwd))
    os.makedirs(t)
    for c in talks(n):
        at = FIRST + DAY * day(n)[c["id"]]
        with open(f"{t}/{sid(n, c['id'])}.jsonl", "w", encoding="utf-8") as f:
            for k, m in enumerate(c["messages"]):
                f.write(json.dumps({"sessionId": sid(n, c["id"]), "cwd": os.path.realpath(cwd), "isSidechain": False, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(at + 60 * k)), "uuid": f"{sid(n, c['id'])}-{k}",
                                    "type": m["role"], "message": {"role": m["role"], "content": m["text"] if m["role"] == "user" else [{"type": "text", "text": m["text"]}]}}, ensure_ascii=False) + "\n")
        os.utime(f"{t}/{sid(n, c['id'])}.jsonl", (at + 60 * len(c["messages"]),) * 2)
    R.shut(d, cwd)
    e = {**R.env(d), "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": cfg, "HIPPO_LLM_COMMAND": R.WORK + "/bin/shim.py", "HIPPO_LLM_MAX_CALLS": "100", "SDE_REAL_HOME": R.HOME, "SDE_REAL_CONFIG": R.CONFIG, "SDE_LOG": d + "/calls.jsonl"}
    want = {sid(n, c["id"]) for c in talks(n)}
    got = []
    for _ in range(3):
        p = subprocess.run(["sandbox-exec", "-f", d + "/guard.sb", R.WORK + "/bin/a/hippo-mem", "capture", "past", "--yes", "--limit", "200"], env=e, cwd=cwd, capture_output=True, text=True, stdin=subprocess.DEVNULL)
        calls = R.rows(d + "/calls.jsonl")
        if calls:
            R.wait({k: tuple(v) for k, v in calls[-1]["limits"].items()})
        c = sqlite3.connect(f"file:{home}/memory.db?mode=ro", uri=True)
        got = c.execute("SELECT m.text, o.session FROM memories m JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL AND o.session IS NOT NULL ORDER BY m.id").fetchall()
        c.close()
        if p.returncode == 0 and {s for _, s in got} >= want:
            break
        time.sleep(5)
    usd = sum(x.get("usd") or 0 for x in R.rows(d + "/calls.jsonl"))
    models = sorted({m for x in R.rows(d + "/calls.jsonl") for m in x.get("models", [])})
    print(f"{n}: {len(got)} notes of {len({s for _, s in got})} of {len(want)} conversations, {len(R.rows(d + '/calls.jsonl'))} calls ${usd:.3f} {models}", flush=True)
    if not {s for _, s in got} >= want:
        print(f"{n}: NOT ALL CONVERSATIONS GAVE NOTES: {p.stdout[-200:]} {p.stderr[-200:]}", flush=True)
        return usd
    back = {sid(n, c["id"]): c["id"] for c in talks(n)}
    json.dump({"usd": usd, "notes": [[i, back[s], t] for i, (t, s) in enumerate(got, 1)]}, open(out, "w"), indent=1, ensure_ascii=False)
    shutil.rmtree(d, ignore_errors=True)
    return usd


def all_captured():
    ready()
    R.setup()
    shutil.copy2(H + "/../../sdebench/live/shim.py", R.WORK + "/bin/shim.py")
    os.chmod(R.WORK + "/bin/shim.py", 0o755)
    os.makedirs(DATA + "/notes", exist_ok=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(capture, NAMES))
    there = [load(DATA, "notes", f"{n}.json") for n in NAMES if os.path.exists(f"{DATA}/notes/{n}.json")]
    print(f"{len(there)} of {len(NAMES)} projects captured, {sum(len(x['notes']) for x in there)} notes, ${sum(x['usd'] for x in there):.2f}")


def tomark():
    os.makedirs(DATA + "/to-mark", exist_ok=True)
    for n in NAMES:
        notes, p, out = load(DATA, "notes", f"{n}.json")["notes"], load(MAT, n, "project.json"), f"# {n}\n"
        for c in talks(n):
            ds = [d for d in c["decisions"] if d["tested"]]
            near = [(k, x) for k, x in enumerate(p["near"], 1) if x["conversation"] == c["id"]]
            if not ds and not near:
                continue
            out += f"\n## {c['id']}\n"
            for d in ds:
                out += f"\n**{n}/{d['id']}**: {d['about']}\n" + "".join(f"{k}. {t}\n" for k, t in enumerate(d["parts"], 1))
            for k, x in near:
                out += f"\n**{n}/near{k}**: {x['said']}\n"
            out += "\nNotes:\n" + "".join(f"- #{i} {t}\n" for i, conv, t in notes if conv == c["id"])
        open(f"{DATA}/to-mark/{n}.md", "w", encoding="utf-8").write(out)
    print(f"{len(NAMES)} files in {DATA}/to-mark")


def pool():
    """{name: {language, notes: [[id, conversation, text]]}} of projects that are no task's subject."""
    out, uf2 = {}, E["BLIND_UF2"]
    for k in range(1, 8):
        said = {v: key for key, v in load(uf2, "w", str(k), "read.json").items()}
        c = sqlite3.connect(f"file:{uf2}/w/{k}/small.db?mode=ro", uri=True)
        for i, t, s in c.execute("SELECT m.id, m.text, o.session FROM memories m JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL ORDER BY m.id"):
            if s not in said:
                continue  # a note of others, or of no known conversation
            n, conv = said[s].split("/")
            if n not in out:
                what = load(uf2, "all", f"set{k}", n, "project.json")["what"]
                at = {lang: m.start() for lang, rx in (("python", r"\bPython\b"), ("node", r"TypeScript|JavaScript|\bNode\b")) if (m := re.search(rx, what))}
                out[n] = {"language": min(at, key=at.get) if at else "other", "notes": []}
            out[n]["notes"].append([i, conv, t])
        c.close()
    import material as S
    for n, x in load(H, "..", "..", "small", "test", "stored.json").items():
        out["small-" + n] = {"language": S.ORDERS[n]["language"] if n in S.ORDERS else "other", "notes": [z for z in x["all"] if z[1]]}
    json.dump(out, open(DATA + "/pool.json", "w"), ensure_ascii=False)
    print(f"{len(out)} projects, {sum(len(x['notes']) for x in out.values())} notes; " + str({k: sum(len(x['notes']) for x in out.values() if x['language'] == k) for k in ('python', 'node', 'other')}))


def import_(d, repo, rows):
    """A store in `d` of these notes, (created_at, text), in their order, without vectors."""
    home = d + "/home"
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(home)
    R.repo(repo, f"{d}/{repo}")
    os.symlink(R.MODELS, home + "/models")
    e = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1", "HIPPO_NO_MODEL": "1"}
    mem = lambda *a: subprocess.run([R.WORK + "/bin/a/hippo-mem", *a], env=e, cwd=f"{d}/{repo}", check=True, capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout  # noqa: E731
    mem("remember", "a probe for the name of the project")
    c = sqlite3.connect(home + "/memory.db")
    ns = c.execute("SELECT namespace FROM memories").fetchone()[0]
    c.close()
    for f in ("memory.db", "memory.db-wal", "memory.db-shm"):
        if os.path.exists(f"{home}/{f}"):
            os.remove(f"{home}/{f}")
    with open(d + "/notes.jsonl", "w", encoding="utf-8") as f:
        f.writelines(json.dumps({"namespace": ns, "text": t, "created_at": at, "tags": ["captured"]}) + "\n" for at, t in rows)
    mem("import", d + "/notes.jsonl", "--yes")
    c = sqlite3.connect(home + "/memory.db")
    got = c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL ORDER BY id").fetchall()
    assert [t for _, t in got] == [t for _, t in rows], f"{len(got)} of {len(rows)} notes came in"
    c.close()
    return home + "/memory.db"


VECTORS = ("embedding", "model", "enc", "enc_model", "enc2", "enc2_model")


def master():
    notes = [t for x in load(DATA, "pool.json").values() for _, _, t in x["notes"]] + [t for n in NAMES for _, _, t in load(DATA, "notes", f"{n}.json")["notes"]]
    # The trial's notes too, so that the vectors are made once and the trial takes this store.
    notes += [t for f in ("ballast", "copperplate") if os.path.exists(x := f"{KEEP}/data/trial/notes/{f}.json") for _, _, t in load(x)["notes"]]
    notes = list(dict.fromkeys(notes))
    d = R.WORK + "/master"
    db = d + "/home/memory.db"

    def texts():
        c = sqlite3.connect(db)
        got = [r[0] for r in c.execute("SELECT text FROM memories WHERE superseded_by IS NULL ORDER BY id")]
        c.close()
        return got
    if not os.path.exists(db) or texts() != notes:  # a run that was stopped goes on with the vectors it has
        db = import_(d, NAMES[0], [(FIRST + k, t) for k, t in enumerate(notes)])
    p = subprocess.Popen(["nice", "-n", "15", R.WORK + "/bin/a/hippo-mem", "serve"], env={"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "CLAUDE_CONFIG_DIR": d, "HF_HUB_OFFLINE": "1"}, cwd=f"{d}/{NAMES[0]}", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    k = 0

    def call(method, params):
        nonlocal k
        k += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": k, "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while (x := json.loads(p.stdout.readline())).get("id") != k:
            pass
    call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "run", "version": "1"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    at, left, said = time.time(), 1, 0
    while left:
        call("tools/call", {"name": "look", "arguments": {"event": "x", "tool": "Bash", "input": '{"command": "sh fails.sh"}', "error": "it fails", "session": "", "agent": ""}})
        c = sqlite3.connect(db)
        has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
        left = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0] if has else 1
        c.close()
        if time.time() > said + 60:
            said = time.time()
            print(f"{left} of {len(notes)} notes without vectors", flush=True)
        assert time.time() < at + 7200, f"{left} notes still without vectors"
        time.sleep(1)
    p.stdin.close()
    p.wait()
    a, b = sqlite3.connect(db), sqlite3.connect(DATA + "/master.db")
    a.backup(b)
    a.close(), b.close()
    print(f"{len(notes)} notes with vectors, {time.time() - at:.0f} s")


def mixed():
    ready()
    pool_ = load(DATA, "pool.json")
    m = sqlite3.connect(f"file:{DATA}/master.db?mode=ro", uri=True)
    vec = {r[0]: r[1:] for r in m.execute(f"SELECT text, {', '.join(VECTORS)} FROM memories")}
    m.close()
    out = {}
    for n in NAMES:
        language = load(MAT, n, "project.json")["language"]
        host = {"language": language, "notes": load(DATA, "notes", f"{n}.json")["notes"], "days": day(n)}
        own = {t for _, _, t in host["notes"]}
        for size in SIZES:
            for seed in range(1, 21):
                got = X.mix(n, host, pool_, size, seed)
                bad = X.giveaways([t for *_, t in got if t in own], [t for *_, t in got if t not in own])
                if not bad:
                    break
                print(f"{n} {size}: seed {seed} has a giveaway {bad[:3]}", flush=True)
            assert not bad, f"{n} {size}: no seed without a giveaway"
            d = f"{R.WORK}/mix/{n}-{size}"
            rows = [(FIRST + DAY * when + k, t) for k, (when, _, _, _, t) in enumerate(got)]
            db = import_(d, n, rows)
            c = sqlite3.connect(db)
            ids = {t: i for i, t in c.execute("SELECT id, text FROM memories")}
            c.executemany(f"UPDATE memories SET {', '.join(v + ' = ?' for v in VECTORS)}, source = 'session' WHERE id = ?", [(*vec[t], i) for t, i in ids.items()])
            c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
            c.execute("CREATE TRIGGER IF NOT EXISTS memory_origin_gone AFTER DELETE ON memories BEGIN DELETE FROM memory_origin WHERE id = OLD.id; END")
            c.executemany("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", [(ids[t], sid(p, conv), FIRST + DAY * when + k) for k, (when, p, conv, _, t) in enumerate(got)])
            c.commit()
            c.execute("PRAGMA journal_mode=DELETE")
            c.close()
            os.makedirs(f"{DATA}/stores", exist_ok=True)
            shutil.copy2(db, f"{DATA}/stores/{n}-{size}.db")
            shutil.rmtree(d)
            out[f"{n}-{size}"] = {"notes": len(got), "own": len(own), "seed": seed, "ids": {t: ids[t] for t in own}}
            print(n, size, len(got), "notes,", len(own), "own, seed", seed, flush=True)
    json.dump(out, open(DATA + "/stores.json", "w"), ensure_ascii=False)


if __name__ == "__main__":
    what = {"capture": all_captured, "tomark": tomark, "pool": pool, "master": lambda: (ready(), master()), "mix": mixed}
    if sys.argv[1:2] and sys.argv[1] in what:
        if sys.argv[1] in ("master", "mix"):
            R.setup()
        what[sys.argv[1]]()
    else:
        sys.exit(__doc__)
