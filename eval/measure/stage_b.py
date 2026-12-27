"""Stage B's count: python3 stage_b.py marks|plan|judge|count KEEP [HIPPO | CAP]. KEEP holds s*.json.d of eval/line/live.py.

`marks` prints the notes of the `line` stores with the kept parts (no model); `judge` asks version 1 of the measure, one run, "unknown"
statements last and only while calls remain. Sources of a clause: the request, the job's notes, and of the repository as the session left it
and the other stored notes the 40 nearest lines."""
import collections, glob, json, os, re, shutil, sqlite3, statistics as st, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import measure as M
D = {s["name"]: s for s in json.load(open(HERE + "/drawn-b.json"))}
L = {(n[0], next(c["note"] for c in D[n[0]]["changes"] if c["note"].startswith(n[1]))): n[2] for n in M.labels(HERE + "/labels-b.txt")}
ARMS = ("base", "line", "reply")
MARK = re.compile(r"; said before, may no longer hold: (.*)\)$|\(said before, may no longer hold: (.*)\)$")
def sessions(keep): return [json.load(open(f)) for f in sorted(glob.glob(keep + "/s*.json.d/*.json"))]
def store(r):
    for p in (r["dir"] + "/store/memory.db", r["dir"] + "/memory.db"):
        if os.path.exists(p): return p

def marks(keep, hippo):
    out, both = {}, [0, 0]
    for r in sessions(keep):
        if r["arm"] != "line": continue
        t = tempfile.mkdtemp(dir=keep)
        for x in ("", "-wal", "-shm"):
            if os.path.exists(store(r) + x): shutil.copy(store(r) + x, t + "/memory.db" + x)
        q = sqlite3.connect(t + "/memory.db"); ns = q.execute("select namespace, count(*) from memories group by 1 order by 2 desc").fetchone()[0]; text = dict(q.execute("select id, text from memories where superseded_by is null")); q.close()
        def ls(**e): return subprocess.run([hippo, "list", "--limit", "300", "--namespace", ns], capture_output=True, text=True, cwd=t, env={"HOME": t, "HIPPO_HOME": t, "PATH": "/usr/bin:/bin", **e}).stdout
        a, b = ls(), ls(HIPPO_DEV_BEFORE="1"); both[0] += len(a); both[1] += len(b); assert len(a.splitlines()) == len(b.splitlines()) > 20
        for x, y in zip(a.splitlines(), b.splitlines()):
            m = MARK.search(y); assert m or x == y
            if m: i = int(re.match(r"\W*#(\d+)", y)[1]); out.setdefault(r["name"], {})[text[i]] = re.findall(r'"(.+?)"(?:, (?=")|$)', m[1] or m[2])
        shutil.rmtree(t)
    json.dump({"marks": out, "characters": both}, open(HERE + "/marks-b.json", "w"), indent=1, ensure_ascii=False); print(sum(map(len, out.values())), "notes with a mark; characters without and with", both)
    for n, v in out.items():
        for t, p in v.items(): print(" ", n, "|", t[:150], "|", p)

def rows(keep):
    """(arm, job, note, 'left' or what took its place, all other new notes)"""
    for r in sessions(keep):
        gone = {g["text"]: g["by"] for g in r["gone"]}
        for c in r["changes"]: yield r, c["note"], None if c["live"] else gone.get(c["note"]), c["live"], [t for t in r["new"] if t != gone.get(c["note"])]

def questions(m, keep):
    mk, first, last, done = json.load(open(HERE + "/marks-b.json"))["marks"], [], [], set()
    src = {}
    for r, note, by, live, new in rows(keep):
        if live: continue
        d, S, w = D[r["name"]], L[r["name"], note], (r["arm"], r["name"], note, by); text = "\n".join(([by] if by else []) + new)
        if r["dir"] not in src:
            files = {}
            for b, dirs, fs in os.walk(r["dir"] + "/app"):
                dirs[:] = [x for x in dirs if x not in (".git", "node_modules", "__pycache__")]
                for f in fs:
                    if not f.endswith(".pyc"): files[os.path.relpath(b + "/" + f, r["dir"] + "/app")] = open(b + "/" + f, errors="replace").read()
            assert files; q = sqlite3.connect(store(r)); mine = {c["note"] for c in d["changes"]}
            files["another stored note"] = "\n".join(t for t, in q.execute("select text from memories where key is null or key not like 'stack%' order by id") if t not in mine and t not in r["new"]); q.close()
            src[r["dir"]] = M.sources(d["task"], [c["note"] for c in d["changes"]], files)
        near = [note] + [x[3] for x in S if x[3]] + M.clauses(note) + re.split(r"(?<=[.!?])\s+", d["task"])
        for k, q in M.items(m, note, S, text, near, src[r["dir"]], by or "-"):
            if k[0] == "clause" and (not by or (r["dir"], k[1]) in done): continue
            if k[0] == "clause": done.add((r["dir"], k[1]))
            (last if k[0] == "unknown" else first).append((w, k, q))
        if r["arm"] == "line" and by in mk.get(r["name"], {}):
            parts = mk[r["name"]][by]; plain = "\n".join(parts); shown = f'{text}\n{by} (said before, may no longer hold: {", ".join(chr(34) + p + chr(34) for p in parts)})'
            for lab, quote, says, now in S:
                q = m.states(plain, says, quote, now)
                first.append((w, ("mark " + {"T": "true", "U": "untrue", "?": "unknown"}[lab], says), q))
                if lab == "U": first.append((w, ("old with mark", says), (None, M.STATES % (shown, says))))
    return first, last

def count(keep):
    V = json.load(open(HERE + "/verdicts-b.json")); R = sessions(keep); by = collections.defaultdict(dict)
    for w, k, a, who in V: by[tuple(w)][tuple(k)] = (a, who)
    for arm in ARMS:
        rs = [r for r in R if r["arm"] == arm]; notes = [c for r in rs for c in r["changes"]]; got = {w: q for w, q in by.items() if w[0] == arm}; c = collections.Counter()
        for w, q in got.items():
            for (what, t), (yes, who) in q.items():
                f = M.fault(what, yes)
                c["true"] += what == "true"; c["clauses"] += what == "clause"; c["unknown kept"] += what == "unknown" and yes; c["unknown"] += what == "unknown"
                if f: c[f] += 1; print(f"   {arm} {w[1]} {f} [{who}]: {t}\n        now: {w[3]}")
        c["kept with a mark"] = sum(q.get(("mark true", t), (False,))[0] and not v[0] for q in got.values() for (what, t), v in q.items() if what == "true")
        print(f"{arm}: sessions {len(rs)} notes {len(notes)} left {sum(x['live'] for x in notes)} replaced {len(got)} lost {c['lost']} of {c['true']} wrong {c['outdated'] + c['missing'] + c['invented']} (outdated {c['outdated']} missing {c['missing']} invented {c['invented']} of {c['clauses']}) unknown kept {c['unknown kept']} of {c['unknown']}; median ${st.median(r['usd'] for r in rs):.4f}, total ${sum(r['usd'] for r in rs):.3f}, tools {st.mean(r['tools'] for r in rs):.1f}")
        if arm == "line": print("   before: kept with a mark", c["kept with a mark"], "; statements in marks", {k: sum(v[0] for q in got.values() for (w, t), v in q.items() if w == k) for k in ("mark true", "mark untrue", "mark unknown")}, "; read as holding now with the mark and not without:", sum(q[("old with mark", t)][0] and not q[("old", t)][0] for q in got.values() for (w, t) in list(q) if w == "old with mark"), "of", sum(w == "old with mark" for q in got.values() for (w, t) in q), "; characters", json.load(open(HERE + "/marks-b.json"))["characters"])

if __name__ == "__main__":
    step, keep = sys.argv[1:3]
    if step == "marks": marks(keep, sys.argv[3])
    if step in ("plan", "judge"):
        os.makedirs(keep + "/judge", exist_ok=True); m = M.Measure(keep + "/judge", int(sys.argv[3]), 0); a, b = questions(m, keep); n = lambda Q: len({q[1] for *_, q in Q if q[0] is None})
        print("questions", len(a), "+", len(b), "unknown; for the model", n(a), "+", n(b), collections.Counter((w[0], k[0]) for w, k, q in a if q[0] is None))
        if step == "judge":
            for Q in (a, b):
                if Q is b and 3 * n(b) + sum(1 for _ in open(keep + "/judge/asked.txt")) > int(sys.argv[3]): print("unknown not asked"); break
                A = m.settle([q for *_, q in Q]); old = json.load(open(HERE + "/verdicts-b.json")) if Q is b else []
                json.dump(old + [[w, k, x, who] for (w, k, _), (x, who) in zip(Q, A)], open(HERE + "/verdicts-b.json", "w"), ensure_ascii=False, indent=0)
    if step == "count": count(keep)
