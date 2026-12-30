"""What the encoders, the reranker and today's second look make of every edit: `read.py BIN blind MATERIAL OUT` or `read.py BIN ordinary REPOS.json OUT NAME=FOLDER ...`.

BIN: a build with the development calls of src/look.rs. Everything goes to OUT/<repo>.json; `ways.py` tries the rules on that. No model provider is asked.
"""
import datetime
import json
import os
import shutil
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
import edits as E  # noqa: E402

LINES = 8


class Server:
    def __init__(self, binary, home, db, at):
        os.makedirs(home, exist_ok=True)
        if not os.path.exists(f"{home}/models"):
            os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{home}/models")
        env = {"PATH": "/usr/bin:/bin", "HOME": home, "HIPPO_HOME": home, "HIPPO_DB": db, "HF_HUB_OFFLINE": "1", "TZ": "UTC", "HIPPO_LOOK_DUMP": "1", "RAYON_NUM_THREADS": "2", "VECLIB_MAXIMUM_THREADS": "2"}
        self.p = subprocess.Popen(["nice", binary, "serve", "--namespace", "proj"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=at)
        self.n = 0
        self.ask("initialize", protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "eval", "version": "0"})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

    def ask(self, method, **params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.n:
                return r["result"]

    def call(self, name, /, **a):
        return self.ask("tools/call", name=name, arguments=a)["content"][0]["text"]

    def read(self, texts, pairs=()):
        return json.loads(self.call("look", dump="read", input=json.dumps({"texts": texts, "pairs": pairs})))

    def ready(self):
        """The encoders and the reranker are loaded behind the server's back."""
        import time
        for _ in range(600):
            r = self.read(["warm"], [["warm", 1]])
            # With one encoder a note is 0.7 or more close to anything, with all three at most 0.6.
            if r["texts"][0] and r["texts"][0][0][0] < 0.65 and r["pairs"] and r["pairs"][0] is not None:
                return self
            time.sleep(0.2)
        raise SystemExit("no encoders")

    def end(self):
        self.p.stdin.close()
        self.p.wait()


def store(binary, home, db, notes, at):
    """notes: (text, unix time), numbered from 1."""
    s = Server(binary, home, db, at)
    for i, (t, _) in enumerate(notes, 1):
        said = s.call("remember", text=t)
        assert said.startswith(f"saved #{i}"), said
    s.end()
    c = sqlite3.connect(db)
    c.executemany("UPDATE memories SET created_at = ? WHERE id = ?", [(d, i) for i, (_, d) in enumerate(notes, 1)])
    c.execute("UPDATE memories SET superseded_by = NULL")
    c.commit()
    c.close()


def look(s, es):
    """Each edit with what every way needs."""
    out = []
    for e in es:
        ch = E.changed(e)[:LINES if not e["moved"] else 40]
        row = {"path": e["path"], "moved": e["moved"], "old": e["old"], "new": e["new"], "lines": [], "today": None}
        d = json.loads(s.call("look", dump="1", tool="Edit", input=json.dumps({"file_path": e["path"], "old_string": e["old"], "new_string": e["new"]})))
        if d.get("may"):
            row["today"] = [[t["id"], t["f"], t["kept"]] for t in d["top"]]
        if ch:
            w = [E.where(e, n) for *_, n in ch]
            head = [f"{e['path']}: {x}: " if x else f"{e['path']}: " for x in w]
            texts = [h + o for h, (o, *_) in zip(head, ch)] + [h + n for h, (_, n, _) in zip(head, ch)] + [o for o, *_ in ch] + [h + E.cut(o, n) for h, (o, n, _) in zip(head, ch)]
            texts.append(head[0] + " ".join(o for o, *_ in ch) + " " + " ".join(n for _, n, _ in ch))
            r = s.read(texts)["texts"]
            r = [{i: round(v, 4) for v, i in x} for x in r]
            k = len(ch)
            row["together"] = r[-1]
            for j, (o, n, at) in enumerate(ch):
                top = sorted(r[j], key=lambda i: -r[j][i])[:4]
                p = s.read([], [[q, i] for i in top for q in (texts[j], texts[k + j], o, E.cut(o, n) or w[j] or e["path"])])["pairs"]
                row["lines"].append({"old": o, "new": n, "at": at, "where": w[j], "o": r[j], "n": r[k + j], "bare": r[2 * k + j], "cut": r[3 * k + j], "read": {i: p[4 * x:4 * x + 4] for x, i in enumerate(top)}})
        out.append(row)
    return out


def blind(binary, material, out):
    env = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
    subprocess.run(["bash", f"{material}/build.sh", f"{out}/repos"], check=True, env=env, stdout=subprocess.DEVNULL)
    notes = [json.loads(x) for x in open(f"{material}/notes.jsonl", encoding="utf-8")]
    for repo in sorted({n["repo"] for n in notes}):
        at, ns = f"{out}/repos/{repo}", sorted((n for n in notes if n["repo"] == repo), key=lambda n: n["saved_at"])
        for i, n in enumerate(ns, 1):
            n["n"], n["day"] = i, int(datetime.datetime.fromisoformat(n["saved_at"]).timestamp())
        db = f"{out}/{repo}.db"
        store(binary, f"{out}/home", db, [(n["text"], n["day"]) for n in ns], at)
        cs = E.commits(at, None)
        for n in ns:
            if n["truth"] == "outdated":
                n["by"] = E.brought(at, [c for c, t in cs if t > n["day"]], n["file"], n["now"])
                assert n["by"], n
        rows = []
        for c, t in cs[1:]:
            here = f"{out}/at.db"
            for x in ("", "-wal", "-shm"):
                if os.path.exists(here + x):
                    os.remove(here + x)
            shutil.rmtree(here + "-index", ignore_errors=True)
            shutil.copyfile(db, here)
            if os.path.isdir(db + "-index"):
                shutil.copytree(db + "-index", here + "-index")
            q = sqlite3.connect(here)
            q.execute("DELETE FROM memories WHERE created_at >= ?", (t,))
            q.commit()
            left = q.execute("SELECT count(*), min(id) FROM memories").fetchone()
            q.close()
            if left[0] < 3:
                continue
            s = Server(binary, f"{out}/home", here, at).ready()
            rows.append({"commit": c, "time": t, "says": E.git(at, "log", "-1", "--format=%s", c).strip(), "edits": look(s, E.edits(at, c))})
            s.end()
        json.dump({"repo": repo, "notes": ns, "commits": rows}, open(f"{out}/{repo}.json", "w", encoding="utf-8"), ensure_ascii=False)
        print(repo, len(rows), "commits", sum(len(r["edits"]) for r in rows), "edits", flush=True)


def ordinary(binary, repos, out, folders, most=200):
    for r in json.load(open(repos, encoding="utf-8"))["repos"]:
        if r["name"] not in folders:
            continue
        at, db = folders[r["name"]], f"{out}/{r['name']}.db"
        t0 = int(E.git(at, "log", "-1", "--format=%ct", r["from"]))
        store(binary, f"{out}/home", db, [(t, t0) for t in r["notes"]], out)
        cs = E.commits(at, r["from"], r.get("to", "HEAD"))
        step = max(1, len(cs) // most)
        s, rows = Server(binary, f"{out}/home", db, out).ready(), []
        for c, t in cs[step // 2::step]:
            rows.append({"commit": c, "time": t, "says": E.git(at, "log", "-1", "--format=%s", c).strip(), "edits": look(s, E.edits(at, c)[:60])})
            if len(rows) % 50 == 0:
                print(r["name"], len(rows), flush=True)
        s.end()
        json.dump({"repo": r["name"], "notes": [{"n": i, "text": t} for i, t in enumerate(r["notes"], 1)], "commits": rows}, open(f"{out}/{r['name']}.json", "w", encoding="utf-8"), ensure_ascii=False)
        print(r["name"], len(rows), "commits", sum(len(x["edits"]) for x in rows), "edits", flush=True)


if __name__ == "__main__":
    binary, what, material, out = os.path.abspath(sys.argv[1]), sys.argv[2], os.path.abspath(sys.argv[3]), os.path.abspath(sys.argv[4])
    if os.path.exists(out):
        raise SystemExit(f"{out} is there already")
    os.makedirs(out)
    if what == "blind":
        blind(binary, material, out)
    else:
        ordinary(binary, material, out, dict(x.split("=", 1) for x in sys.argv[5:]))
