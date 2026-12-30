"""The marks of a build on the material: `run.py BIN WORK/notes.json OUT [--show]`, or `run.py --marks WORK/marks-test.json [--show]` for those of the
test `replay_newer` (src/otherwise.rs), in which git has all the time it needs: a mark that a busy machine leaves out could hide a wrong one.

Every note goes into a scratch store of its repository, with its day, and is read by its number (`recall "#12"`), so the mark stands beside it as an agent
would get it. The notes are put in with SQL: what is measured needs no vectors, no model runs. $HIPPO_MODELS: the folder of the models.
"""
import collections
import json
import os
import pathlib
import re
import shutil
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
MARK = re.compile(r"\(may be outdated: (.*?)\)$", re.M)
OURS = re.compile(r"(\S.*?):(\d+) (?:now has (.*), not (.*)|was changed since); check the file")


def server(binary, home, db, at):
    env = {"PATH": "/usr/bin:/bin", "HOME": home, "HIPPO_HOME": f"{home}/hippo", "HIPPO_DB": db, "HF_HUB_OFFLINE": "1", "TZ": "UTC"}
    p = subprocess.Popen([binary, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=at)
    n = 0

    def ask(method, **params):
        nonlocal n
        n += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while True:
            r = json.loads(p.stdout.readline())
            if r.get("id") == n:
                return r["result"]
    ask("initialize", protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "eval", "version": "0"})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    return p, lambda tool, **a: ask("tools/call", name=tool, arguments=a)["content"][0]["text"]


def flat(s):
    return set(re.findall(r"\w+", str(s).lower().replace(",", "")))


def ask():
    binary, notes, out = map(os.path.abspath, sys.argv[1:4])
    rows, by = json.load(open(notes, encoding="utf-8")), collections.defaultdict(list)
    for r in rows:
        by[r["at"]].append(r)
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(f"{out}/hippo")
    os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{out}/hippo/models")
    for k, (at, rs) in enumerate(by.items()):
        db = f"{out}/{k}.db"
        # A repository that nobody has read yet can take git longer than the hook waits. The rule is measured here, not the disk.
        subprocess.run(["/usr/bin/git", "log", "-p", "--format="], cwd=at, stdout=subprocess.DEVNULL, check=True)
        p, call = server(binary, out, db, at)
        first = call("remember", text="The first note of this store is about nothing.")
        assert first.startswith("saved #"), first
        p.stdin.close()
        p.wait()
        c = sqlite3.connect(db)
        ns = c.execute("SELECT namespace FROM memories").fetchone()[0]
        for r in rs:
            r["id"] = c.execute("INSERT INTO memories (namespace, text, created_at) VALUES (?, ?, ?)", (ns, r["text"], r["day"])).lastrowid
        c.commit()
        c.close()
        p, call = server(binary, out, db, at)
        for r in rs:
            said = call("recall", query=f"#{r['id']}")
            m = MARK.search(said)
            r["mark"] = m[1] if m else None
        p.stdin.close()
        p.wait()
    json.dump(rows, open(f"{out}/marks.json", "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    return rows


def main():
    if sys.argv[1] == "--marks":
        rows = json.load(open(sys.argv[2], encoding="utf-8"))
        for r in rows:
            r["mark"] = r["mark"] and r["mark"].removeprefix("may be outdated: ")
    else:
        rows = ask()
    got = collections.defaultdict(collections.Counter)
    for r in rows:
        m, want = OURS.fullmatch(r["mark"] or ""), r["want"]
        other = r["mark"] and not m
        if want is None or isinstance(want, str):
            k = f"{want or 'holds'}, " + ("MARKED" if m else "other mark" if other else "silent")
        else:
            k = "outdated, " + ("missed" if not m else "right" if m[1] == want[0] and (m[3] is None or flat(want[1]) & flat(m[3])) else "WRONG MARK") + (" (value not shown)" if m and m[3] is None else "")
        got[r["set"]][k] += 1
        if "--show" in sys.argv and (m or k == "outdated, missed"):
            print(f"{k} | {r['set']}/{r['repo']} | {r['text']}\n      want {want} | {r['mark']}")
    for s, c in got.items():
        print("  ", s, dict(sorted(c.items())))
    marks = [len(r["mark"]) + 18 for r in rows if OURS.fullmatch(r["mark"] or "")]
    print("   longest mark", max(marks, default=0), "characters")


if __name__ == "__main__":
    main()
