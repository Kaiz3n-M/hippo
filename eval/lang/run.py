"""What hippo does with memories and questions in several languages.

    python3 run.py WORLDS.json OUT.json --home DIR --bin base=PATH --bin new=PATH [--only cli,mcp,hook,extract,again] [--langs zh,ja]

WORLDS.json is gen.py's. For each language one store: the facts of field "self" are personal (global), all others the project's. Three ways of
asking: LL (memories and questions in the language), EL (English memories, questions in the language), LE (the reverse). Each build fills its own
store through its MCP server. DIR/hippo/models holds the models. The user's own settings are never read. Servers' stderr and exit status are kept
in OUT.json.log. Every hook call runs on a copy of the store, so that nothing it saves is seen by the next. Stdlib only.
"""
import argparse
import importlib.util
import json
import os
import pathlib
import re
import shutil
import sqlite3
import subprocess
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("wide", E / "recall3" / "ours.py")
wide = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wide)
LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")


def wait(db, limit=900):
    """Until every memory has its sentence vectors; recall3's gives up after two minutes, too soon for 1,000 notes on a busy machine."""
    t = time.time()
    while time.time() - t < limit:
        c = sqlite3.connect(db, timeout=10)
        try:
            n = c.execute(LACKING).fetchone()[0]
        except sqlite3.OperationalError:  # no such column: an older hippo
            return
        finally:
            c.close()
        if not n:
            time.sleep(1)
            return
        time.sleep(0.2)
    raise SystemExit(f"{n} memories of {db} still have no vector")


NS, MORE = "work", {}


class Server:
    """An MCP server on stdio, its stderr and exit status kept."""

    def __init__(self, hippo, home, db, log):
        self.db, self.log, self.err, self.n = db, log, tempfile.TemporaryFile("w+"), 0
        self.cwd = tempfile.mkdtemp(prefix="hippo-lang-")
        self.p = subprocess.Popen([hippo, "serve", "--namespace", NS], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err, text=True,
                                  env=env(home, db), cwd=self.cwd)
        self.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

    def rq(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            line = self.p.stdout.readline()
            if not line:
                self.err.seek(0)
                raise RuntimeError(f"server ended, status {self.p.wait()}: {self.err.read()[-800:]}")
            r = json.loads(line)
            if r.get("id") == self.n:
                return r.get("result", r.get("error"))

    def call(self, name, **args):
        r = self.rq("tools/call", {"name": name, "arguments": args})
        return "\n".join(c["text"] for c in r["content"] if c["type"] == "text")

    def close(self):
        self.p.stdin.close()
        code = self.p.wait(60)
        self.err.seek(0)
        self.log.append({"db": self.db, "exit": code, "stderr": self.err.read()})
        shutil.rmtree(self.cwd, ignore_errors=True)


def env(home, db):
    return {"PATH": "/usr/bin:/bin", "HOME": f"{home}/home", "HIPPO_HOME": f"{home}/hippo", "CLAUDE_CONFIG_DIR": f"{home}/claude", "HIPPO_DB": db,
            "HIPPO_NO_MANIFEST": "1", "RAYON_NUM_THREADS": "4", "VECLIB_MAXIMUM_THREADS": "4", **MORE}


def ids_in(text):
    return [int(i) for i in re.findall(r"^#(\d+)\b", text, re.M)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("worlds")
    ap.add_argument("out")
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--bin", action="append", required=True)
    ap.add_argument("--only", default="cli,mcp,hook,extract,again")
    ap.add_argument("--langs")
    ap.add_argument("--ways", default="LL,EL,LE")
    ap.add_argument("--fill", help="a JSON list of unrelated notes, or one per language, saved as the project's")
    ap.add_argument("--env", action="append", default=[], help="NAME=VALUE for every hippo started")
    a = ap.parse_args()
    MORE.update(e.split("=", 1) for e in a.env)
    W, only = json.load(open(a.worlds, encoding="utf-8")), set(a.only.split(","))
    fields, bins = list(W), dict((k, os.path.abspath(v)) for k, v in (b.split("=", 1) for b in a.bin))
    langs = a.langs.split(",") if a.langs else list(W[fields[0]])
    for d in ("home", "claude"):
        os.makedirs(f"{a.home}/{d}", exist_ok=True)
    fill = json.load(open(a.fill, encoding="utf-8")) if a.fill else []
    log, rows = [], []
    tmp = tempfile.mkdtemp(prefix="hippo-lang-run-")
    cwd = f"{tmp}/cwd"
    os.makedirs(cwd)

    def of(lang, key):
        return [x for f in fields for x in (W[f].get(lang, {}).get(key, []) if key in ("off", "keep", "pass") else [y[key] for y in W[f].get(lang, {"facts": []})["facts"]])]

    def run(b, args, db, text=None):
        p = subprocess.run([bins[b], *args], input=text, capture_output=True, text=True, env=env(a.home, db), cwd=cwd, timeout=120)
        if p.returncode:
            log.append({"args": args, "exit": p.returncode, "stderr": p.stderr[-500:]})
        return p.stdout

    def hook(b, db, prompt):
        d = tempfile.mkdtemp(dir=tmp)
        shutil.copy(db + ".asked", f"{d}/m.db")
        out = run(b, ["hook", "prompt", "--namespace", NS], f"{d}/m.db", json.dumps({"prompt": prompt, "cwd": cwd, "session_id": "s"}))
        shutil.rmtree(d)
        return out

    for b in bins:
        dbs = {}
        need = {m for w in a.ways.split(",") for m in ({"LL": langs, "EL": ["en"], "LE": langs}[w])}
        for lang in sorted(need):
            db = dbs[lang] = f"{tmp}/{b}-{lang}.db"
            s = Server(bins[b], a.home, db, log)
            scopes = ["global" if f == "self" else "project" for f in fields for _ in W[f].get(lang, {"facts": []})["facts"]]
            said = [s.call("remember", text=t, scope=c) for t, c in zip(of(lang, "t"), scopes)]
            for t in fill[lang] if isinstance(fill, dict) else fill:
                s.call("remember", text=t, scope="project")
            ids = [int(re.search(r"#(\d+)", r).group(1)) for r in said]
            assert len(set(ids)) == len(ids), f"{b} {lang}: taken for a duplicate: {[r for r in said if 'saved' not in r]}"
            rows.append({"bin": b, "lang": lang, "kind": "saved", "ids": ids, "similar": sum("similar" in r for r in said)})
            dbs[lang, "ids"] = ids
            s.call("recall", query="warm up")
            if "mcp" in only:
                wait(db)
            s.call("recall", query="warm up again")
            for way in a.ways.split(","):
                for q in {"LL": [lang], "LE": ["en"] if lang != "en" else [], "EL": [x for x in langs if x != "en"] if lang == "en" else []}[way]:
                    if "mcp" not in only:
                        continue
                    for i, x in zip(ids, of(q, "q")):
                        t = time.perf_counter()
                        r = s.call("recall", query=x)
                        got = ids_in(r)
                        rows.append({"bin": b, "lang": lang if way != "EL" else q, "way": way, "kind": "mcp", "in": i in got, "first": got[:1] == [i], "n": len(got),
                                     "chars": len(r), "ms": 1e3 * (time.perf_counter() - t), "q": x, "want": i, "got": got[:10]})
            if "again" in only and "LL" in a.ways:
                for i, t, x in zip(ids, of(lang, "t"), of(lang, "again")):
                    same = s.call("remember", text=t, scope=scopes[ids.index(i)])
                    rows.append({"bin": b, "lang": lang, "way": "LL", "kind": "dup", "in": "saved" not in same.split("\n")[0], "got": same[:200]})
            s.close()
            # One file, which nothing opens but to copy it.
            src, dst = sqlite3.connect(db), sqlite3.connect(db + ".asked")
            src.backup(dst)
            dst.execute("PRAGMA journal_mode=DELETE")
            dst.close(), src.close()
            print(b, lang, "stored and asked", flush=True)
        jobs = []
        for way in a.ways.split(","):
            for lang in langs:
                if way != "LL" and lang == "en":
                    continue
                m, q = {"LL": (lang, lang), "EL": ("en", lang), "LE": (lang, "en")}[way]
                for i, x, p in zip(dbs[m, "ids"], of(q, "q"), of(q, "p")):
                    if "cli" in only:
                        jobs.append((b, lang, way, "cli", m, i, x))
                    if "hook" in only:
                        jobs += [(b, lang, way, "hook-q", m, i, x), (b, lang, way, "hook-p", m, i, p)]
                if "hook" in only:
                    jobs += [(b, lang, way, "off", m, None, x) for x in of(q, "off")]

        def one(j):
            b, lang, way, kind, m, i, x = j
            out = run(b, ["recall", x, "--namespace", NS], dbs[m]) if kind == "cli" else hook(b, dbs[m], x)
            shown = out if kind == "cli" else out.split("</hippo-memory>")[0] if "<hippo-memory>" in out else ""
            got = ids_in(shown)
            return {"bin": b, "lang": lang, "way": way, "kind": kind, "in": i in got, "first": got[:1] == [i], "n": len(got), "q": x, "want": i, "got": got[:10]}

        with ThreadPoolExecutor(3) as ex:
            rows += ex.map(one, jobs)
        if "extract" in only:
            for lang in langs:
                for kind in ("keep", "pass"):
                    for x in of(lang, kind):
                        out = run(b, ["extract"], f"{tmp}/none.db", json.dumps(x) + "\n")
                        rows.append({"bin": b, "lang": lang, "way": "LL", "kind": kind, "in": bool(out.strip()), "q": x, "got": out.strip()})
        print(b, "done", flush=True)
    shutil.rmtree(tmp)
    json.dump(rows, open(a.out, "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    json.dump(log, open(a.out + ".log", "w"), indent=1)
    bad = [x for x in log if x["exit"] or x["stderr"].strip()]
    print(len(log), "log entries,", len(bad), "with a non-zero exit or stderr")


if __name__ == "__main__":
    main()
