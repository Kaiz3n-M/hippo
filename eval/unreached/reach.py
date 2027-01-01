#!/usr/bin/env python3
"""PLAN.md: which stored notes would nothing bring up. No model is called.

    reach.py first | second       replay probes and tasks through the prompt hook
    reach.py choose | run         the settings on half of the projects; one run on the other half and on the second material
    reach.py reword               the second question, on the held-out projects
    reach.py after                looked at after the run, no bar: every setting on the held-out half, and the rewording with code files only

REACH_WORK (a scratch folder), REACH_BIN (released 0.39.0), REACH_MODELS, REACH_STORES (the captured stores of eval/small/test, <name>/home/memory.db),
REACH_SDE (the kept sde-bench folder: data, src/boltons, live/stored.md, stores/<bug>.plain.db)."""
import ast
import collections
import fnmatch
import hashlib
import json
import math
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E, HERE = os.environ, os.path.dirname(os.path.abspath(__file__))
TEST = HERE + "/../small/test"
W, BIN = os.path.realpath(E["REACH_WORK"]), E["REACH_BIN"]
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
JOBS, CHARS = 4, 400
SOURCES = {"names": ("names",), "prose": ("prose",), "all": ("names", "prose", "commits")}
TIMES = (0, 1, 2, 3, 5, 8)
load = lambda f: json.load(open(f, encoding="utf-8"))  # noqa: E731
MARKS = load(TEST + "/material/marks.json")
NAMES = sorted(load(TEST + "/stored.json"), key=lambda n: hashlib.sha256(n.encode()).hexdigest())
HALVES = {"choose": NAMES[:10], "run": NAMES[10:]}


# ---------------------------------------------------------------- hippo-mem in a home of its own

def env(d):
    return {"PATH": "/usr/bin:/bin", "HOME": d + "/home", "USERPROFILE": d + "/home", "HIPPO_HOME": d + "/hippo", "CLAUDE_CONFIG_DIR": d + "/config", "HF_HUB_OFFLINE": "1",
            "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


def hippo(d, cwd, *args, stdin=None):
    p = subprocess.run(["nice", "-n", "15", BIN, *args], cwd=cwd, env=env(d), input=stdin, capture_output=True, text=True, timeout=120)
    assert p.returncode == 0, (args, p.stderr)
    return p.stdout


def home(d, db, cwd, pause=True):
    shutil.rmtree(d, ignore_errors=True)
    for x in ("home", "hippo", "config"):
        os.makedirs(f"{d}/{x}")
    os.symlink(E["REACH_MODELS"], d + "/hippo/models")
    src, dst = sqlite3.connect(f"file:{db}?mode=ro", uri=True), sqlite3.connect(d + "/hippo/memory.db")
    src.backup(dst)
    src.close()
    dst.close()
    if pause:
        hippo(d, cwd, "pause")
    return d


def shown(out):
    try:
        out = json.loads(out)["hookSpecificOutput"]["additionalContext"]
    except (ValueError, KeyError):
        pass
    return sorted({int(x) for x in FULL.findall(out)})


def ask(d, cwd, prompt, session=None):
    i = {"cwd": cwd, "prompt": prompt, **({"session_id": session} if session else {})}
    return shown(hippo(d, cwd, "hook", "prompt", stdin=json.dumps(i)))


def brief(d, cwd):
    return shown(hippo(d, cwd, "hook", "session-start", stdin=json.dumps({"cwd": cwd, "source": "startup", "session_id": "brief"})))


def notes(db):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    r = dict(c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL ORDER BY id"))
    c.close()
    return r


# ---------------------------------------------------------------- probes, from the project's files only

def words(name):
    return " ".join(w.lower() for w in re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+|\d+", name))


def files(repo):
    for base, dirs, fs in os.walk(repo):
        dirs[:] = sorted(d for d in dirs if d not in (".git", "__pycache__", ".pytest_cache"))
        for f in sorted(fs):
            p = os.path.join(base, f)
            try:
                yield os.path.relpath(p, repo), open(p, encoding="utf-8").read()
            except UnicodeDecodeError:
                pass


def parsed(path, text):
    """(names of functions and classes, docstrings and comments or paragraphs)"""
    names, prose = [], []
    if path.endswith(".py"):
        try:
            for n in ast.walk(ast.parse(text)):
                if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                    names.append(n.name)
                if isinstance(n, (ast.Module, ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)) and ast.get_docstring(n):
                    prose.append(ast.get_docstring(n))
        except SyntaxError:
            pass
        prose += [re.sub(r"(?m)^\s*#+", "", m) for m in re.findall(r"(?m)(?:^[ \t]*#[^!\n].*\n)+", text)]
    elif path.endswith((".js", ".ts", ".mjs", ".cjs")):
        names = re.findall(r"\b(?:function|class)\s+(\w+)|\b(?:const|let)\s+(\w+)\s*=\s*(?:async\s*)?(?:\(|function)", text)
        names = [a or b for a, b in names]
        prose = [re.sub(r"(?m)^\s*(//|/\*+|\*+/?)", "", m) for m in re.findall(r"(?:^[ \t]*//.*\n)+|/\*[\s\S]*?\*/", text, re.M)]
    elif path.endswith((".md", ".rst", ".txt")):
        prose = [re.sub(r"(?m)^[#=\-~^* ]+", "", p) for p in re.split(r"\n\s*\n", text)]
    return names, prose


def probes(repo):
    out = []
    for path, text in files(repo):
        stem = words(os.path.splitext(os.path.basename(path))[0]) or "file"
        out.append(("names", f"{stem} in {path}"))
        names, prose = parsed(path, text)
        out += [("names", f"{words(n)} in {path}") for n in names if words(n)]
        out += [("prose", " ".join(p.split())[:CHARS]) for p in prose]
    if subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", "HEAD"], capture_output=True).returncode == 0:
        log = subprocess.run(["git", "-C", repo, "log", "--format=%s", "--", "."], capture_output=True, text=True, check=True).stdout
        out += [("commits", s[:CHARS]) for s in log.splitlines()]
    seen, once = set(), []
    for k, p in out:
        if p not in seen and len(p.split()) >= 3:
            seen.add(p)
            once.append((k, p))
    return once


# ---------------------------------------------------------------- the two materials

def project(name):
    """small/test: the repository in a folder of its name, the captured store, the tasks with the notes they need."""
    repo = f"{W}/repo/{name}"
    if not os.path.isdir(repo):
        shutil.copytree(f"{TEST}/material/{name}/files", repo)
        subprocess.run(["git", "init", "-q", repo], check=True)
    db = f"{E['REACH_STORES']}/{name}/home/memory.db"
    want = {r[0]: r[2] for r in load(TEST + "/stored.json")[name]["all"]}
    assert want.items() <= notes(db).items(), name  # six stores got one line read from a manifest in their sessions since
    tasks = []
    for t in load(f"{TEST}/material/{name}/tasks.json"):
        m = MARKS.get(f"{name}/{t['id']}", {})
        if "parts" in m:
            tasks.append({"id": t["id"], "messages": t["messages"], "need": sorted({i for p in m["parts"] for i in p})})
    return repo, db, tasks


def boltons():
    """One repository with every bug's module, one store with the background notes and each bug's own, matched by their text."""
    k, repo, db = E["REACH_SDE"], f"{W}/repo/boltons", f"{W}/boltons.db"
    sys.path.insert(0, HERE + "/../sdebench/whole")
    from needs import NEEDS
    tasks = {t["task_id"]: t for t in map(json.loads, open(k + "/data/tasks.jsonl", encoding="utf-8"))}
    bugs = [b for b in NEEDS if "amended" not in b]
    bugs += [b[len("boltons-"):] for b in tasks if "history" not in b and b[len("boltons-"):] not in bugs and "amended" not in b and os.path.exists(f"{k}/stores/{b}.plain.db")]
    if not os.path.isdir(repo):
        subprocess.run(["git", "clone", "-q", "--no-hardlinks", k + "/src/boltons", repo], check=True)
        subprocess.run(["git", "-C", repo, "checkout", "-q", "979fa9b"], check=True)
        for b in bugs:
            t = tasks["boltons-" + b]
            if t["head_module_source"]:
                for p, text in ((t["planted_pkg"] + "/__init__.py", t["planted_init"]), (t["module"], t["head_module_source"])):
                    os.makedirs(os.path.dirname(f"{repo}/{p}"), exist_ok=True)
                    open(f"{repo}/{p}", "w", encoding="utf-8").write(text or "")
    first = re.split(r"(?m)^## ", open(k + "/live/stored.md", encoding="utf-8").read())
    first = {s.split("\n")[0]: {int(i): t for i, t in re.findall(r"(?m)^- #(\d+) \S+ (.*)$", s)} for s in first[1:]}
    new, missing = {}, []
    if os.path.exists(db):
        os.remove(db)
    for n, b in enumerate(bugs):
        src = f"{k}/stores/boltons-{b}.plain.db"
        if not os.path.exists(src):
            missing.append(b)
            continue
        if not os.path.exists(db):
            shutil.copy(src, db)
            c = sqlite3.connect(db)
            own = f"SELECT id FROM memory_origin WHERE session = 'boltons-{b}/0'"
            c.execute(f"CREATE TEMP TABLE o AS {own}")
            c.execute("DELETE FROM memories WHERE id IN (SELECT id FROM o)")
            c.execute("DELETE FROM memory_origin WHERE id IN (SELECT id FROM o)")
            c.commit()
            c.close()
        c = sqlite3.connect(db)
        c.execute("ATTACH ? AS s", (src,))
        cols = [r[1] for r in c.execute("PRAGMA table_info(memories)")]
        rows = c.execute(f"SELECT {', '.join(cols)} FROM s.memories WHERE id IN (SELECT id FROM s.memory_origin WHERE session = ?) ORDER BY id", (f"boltons-{b}/0",)).fetchall()
        for i, row in enumerate(rows):
            r = dict(zip(cols, row))
            old, r["id"] = r["id"], 1000 + 100 * n + i
            r["superseded_by"] = None
            c.execute(f"INSERT INTO memories ({', '.join(cols)}) VALUES ({', '.join('?' * len(cols))})", [r[x] for x in cols])
            oc = [x[1] for x in c.execute("PRAGMA table_info(memory_origin)")]
            o = dict(zip(oc, c.execute("SELECT * FROM s.memory_origin WHERE id = ?", (old,)).fetchone()))
            o["id"] = r["id"]
            c.execute(f"INSERT INTO memory_origin ({', '.join(oc)}) VALUES ({', '.join('?' * len(oc))})", [o[x] for x in oc])
            new[(b, r["text"])] = r["id"]
        c.commit()
        c.close()
    out, lost = [], 0
    p = "Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
    for b in NEEDS:
        if "amended" in b or b not in bugs or b in missing:
            continue
        need = set()
        for _, ids in NEEDS[b]:
            for i in ids:
                x = new.get((b, first["boltons-" + b][i]))
                need.add(x) if x else None
                lost += not x
        out.append({"id": b, "messages": [p.format(tasks["boltons-" + b]["bug_report"])], "need": sorted(need)})
    print("boltons: bugs", len(bugs), "without a store", missing, "needed notes not found by text", lost)
    return repo, db, out


def replay(name, repo, db, tasks):
    d = home(f"{W}/h/{name}", db, repo)
    b = brief(d, repo)
    for t in tasks:
        t["shown"] = sorted({i for m in t["messages"] for i in ask(d, repo, m, "task-" + t["id"])})
    ps = probes(repo)

    def part(j):
        h = home(f"{W}/h/{name}.{j}", db, repo)
        return [(j + JOBS * n, ask(h, repo, p)) for n, (_, p) in enumerate(ps[j::JOBS])]

    with ThreadPoolExecutor(JOBS) as x:
        got = dict(r for rs in x.map(part, range(JOBS)) for r in rs)
    json.dump({"notes": notes(d + "/hippo/memory.db"), "brief": b, "tasks": tasks, "probes": [(k, p, got[i]) for i, (k, p) in enumerate(ps)]}, open(f"{W}/{name}.json", "w"))
    print(name, "notes", len(notes(db)), "probes", dict(collections.Counter(k for k, _ in ps)), "brief", len(b), flush=True)


# ---------------------------------------------------------------- flags and figures

def data(name):
    r = load(f"{W}/{name}.json")
    r["notes"] = {int(i): t for i, t in r["notes"].items()}
    return r


def reach(r, source, t):
    n = collections.Counter(i for k, _, s in r["probes"] if k in SOURCES[source] for i in s)
    return {i for i in r["notes"] if i not in r["brief"] and n[i] <= t}


def bag(text):
    return collections.Counter(re.findall(r"[a-z0-9]{2,}", re.sub(r"([a-z])([A-Z])", r"\1 \2", text).lower()))


def tfidf(bags):
    df = collections.Counter(w for b in bags.values() for w in b)
    v = {k: {w: c * math.log((len(bags) + 1) / df[w]) for w, c in b.items()} for k, b in bags.items()}
    for k, x in v.items():
        s = math.sqrt(sum(a * a for a in x.values())) or 1
        v[k] = {w: a / s for w, a in x.items()}
    return v


def free(rs, how, count):
    """The same number of flags by a rule that costs nothing, over the projects taken together."""
    scores = []
    for name, r in rs.items():
        if how == "near":
            v = tfidf({i: bag(t) for i, t in r["notes"].items()})
        for i, t in r["notes"].items():
            if i not in r["brief"]:
                s = len(t) if how == "length" else max((sum(a * v[j].get(w, 0) for w, a in v[i].items()) for j in v if j != i), default=0)
                scores.append((s, name, i))
    scores.sort(key=lambda x: (-x[0], x[1], x[2]))
    out = {n: set() for n in rs}
    for _, name, i in scores[:count]:
        out[name].add(i)
    return out


def counts(r, flagged):
    """(missed and flagged, missed, arrived and flagged, arrived)"""
    a = b = c = d = 0
    for t in r["tasks"]:
        for i in t["need"]:
            if i in r["brief"]:
                continue
            if i in t["shown"]:
                c, d = c + (i in flagged), d + 1
            else:
                a, b = a + (i in flagged), b + 1
    return a, b, c, d


def ratio(cs):
    a, b, c, d = map(sum, zip(*cs))
    return ((a + 0.5) / (b + 1)) / ((c + 0.5) / (d + 1))


def figures(rs, flags, boot=True):
    cs = [counts(r, flags[n]) for n, r in rs.items()]
    a, b, c, d = map(sum, zip(*cs))
    total = sum(len(r["notes"]) for r in rs.values())
    k = sum(len(f) for f in flags.values())
    out = {"R": ratio(cs), "missed flagged": f"{a}/{b}", "arrived flagged": f"{c}/{d}", "flags": k, "notes": total, "share": k / total}
    if boot and len(cs) > 1:
        rng = random.Random(1)
        xs = sorted(ratio([rng.choice(cs) for _ in cs]) for _ in range(10000))
        out["range"] = (xs[250], xs[9749])
    return out


def show(label, f):
    r = f" ({f['range'][0]:.2f} to {f['range'][1]:.2f})" if "range" in f else ""
    print(f"{label:28} R {f['R']:.2f}{r}  missed flagged {f['missed flagged']:>8}  arrived flagged {f['arrived flagged']:>8}  flags {f['flags']}/{f['notes']} = {f['share']:.0%}")


def table(rs, source, t, label):
    flags = {n: reach(r, source, t) for n, r in rs.items()}
    k = sum(map(len, flags.values()))
    out = {"replay": figures(rs, flags), "length": figures(rs, free(rs, "length", k)), "near": figures(rs, free(rs, "near", k))}
    for x, f in out.items():
        show(f"{label} {x}", f)
    return out


def choose():
    rs = {n: data(n) for n in HALVES["choose"]}
    best = None
    for source in SOURCES:
        for t in TIMES:
            f = figures(rs, {n: reach(r, source, t) for n, r in rs.items()}, boot=False)
            show(f"{source} t={t}", f)
            if 0.05 <= f["share"] <= 0.30 and (best is None or (f["R"], -f["flags"]) > (best[0], -best[1])):
                best = (f["R"], f["flags"], source, t)
    assert best, "no setting flags between 5% and 30%"
    json.dump({"source": best[2], "t": best[3]}, open(W + "/chosen.json", "w"))
    print("chosen:", best[2], "t =", best[3])
    table(rs, best[2], best[3], "choosing half:")


def run():
    s = load(W + "/chosen.json")
    out = {"setting": s, "held out": table({n: data(n) for n in HALVES["run"]}, s["source"], s["t"], "held out:"),
           "second": table({"boltons": data("boltons")}, s["source"], s["t"], "boltons:")}
    json.dump(out, open(HERE + "/results.json", "w"), indent=1)


# ---------------------------------------------------------------- the second question

def reworded(repo, ends=""):
    """For each file: its path, its words, and the names in it."""
    fs = {p: t for p, t in files(repo) if p.endswith(ends)}
    vec = tfidf({p: bag(p + " " + t) for p, t in fs.items()})
    names = {p: [n for n in parsed(p, t)[0] if not n.startswith(("test", "_"))] + re.findall(r'"([A-Za-z_]{4,})"\s*:', t) for p, t in fs.items()}
    return vec, names


def reword(ends="", keep=True):
    s = load(W + "/chosen.json")
    rs = {n: data(n) for n in HALVES["run"]}
    flags = {n: reach(r, s["source"], s["t"]) for n, r in rs.items()}
    tot = collections.Counter()
    per = []
    for name, r in rs.items():
        repo, db, tasks = project(name)
        vec, names = reworded(repo, ends)
        best = {}
        for i in sorted(flags[name]):
            b = bag(r["notes"][i])
            path = max(sorted(vec), key=lambda p: sum(c * vec[p].get(w, 0) for w, c in b.items()))
            new = []
            for n in dict.fromkeys(names[path]):
                if n.lower() not in r["notes"][i].lower() and len(new) < 4:
                    new.append(n)
            best[i] = (path, new)
        got = {}
        for arm in ("words", "control"):
            d = home(f"{W}/h/{name}.{arm}", db, repo, pause=False)
            ids = {}
            for i, (path, new) in best.items():
                text = r["notes"][i] + (f" ({path}: {', '.join(new)})" if arm == "words" else " (kept)")
                out = hippo(d, repo, "remember", "--replaces", str(i), "--path", path, "--", text)
                m = re.search(r"#(\d+)", out)
                assert m, out  # "already known as #i": a mere restatement keeps the note, with the path
                ids[int(m[1])] = i
            assert len(notes(d + "/hippo/memory.db")) == len(r["notes"]), name
            hippo(d, repo, "pause")
            brief(d, repo)
            got[arm] = {t["id"]: {ids.get(x, x) for m in t["messages"] for x in ask(d, repo, m, "task-" + t["id"])} for t in tasks}
        c = collections.Counter()
        for t in tasks:
            changed = set()
            right = f"{TEST}/material/{name}/checks/{t['id']}/right"
            if os.path.isdir(right):
                changed = {p for p, _ in files(right)}
            old = set(r["tasks"][[x["id"] for x in r["tasks"]].index(t["id"])]["shown"])
            for i in t["need"]:
                if i in r["brief"]:
                    continue
                c["pairs"] += 1
                c["before"] += i in old
                c["control"] += i in got["control"][t["id"]]
                c["words"] += i in got["words"][t["id"]]
                if i in flags[name] and i not in old:
                    c["flagged missed"] += 1
                    c["of them, words"] += i in got["words"][t["id"]]
                    c["of them, control"] += i in got["control"][t["id"]]
                    c["of them, path"] += best[i][0] in changed
        tot += c
        per.append(c)
    rng = random.Random(1)
    diff = lambda cs: 100 * sum(c["words"] - c["control"] for c in cs) / max(1, sum(c["pairs"] for c in cs))  # noqa: E731
    xs = sorted(diff([rng.choice(per) for _ in per]) for _ in range(10000))
    keys = ("pairs", "before", "control", "words", "flagged missed", "of them, words", "of them, control", "of them, path")
    out = {**{k: tot[k] for k in keys}, "words minus control, points": round(diff(per), 1), "range": [round(xs[250], 1), round(xs[9749], 1)]}
    print(json.dumps(out))
    if not keep:
        return
    res = load(HERE + "/results.json")
    res["reworded"] = out
    json.dump(res, open(HERE + "/results.json", "w"), indent=1)


def after():
    rs = {n: data(n) for n in HALVES["run"]}
    for source in SOURCES:
        for t in TIMES:
            show(f"held out {source} t={t}", figures(rs, {n: reach(r, source, t) for n, r in rs.items()}))
    reword((".py", ".js", ".json"), keep=False)


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "first":
        os.makedirs(W + "/repo", exist_ok=True)
        for n in sys.argv[2:] or NAMES:
            replay(n, *project(n))
    elif what == "second":
        os.makedirs(W + "/repo", exist_ok=True)
        replay("boltons", *boltons())
    else:
        {"choose": choose, "run": run, "reword": reword, "after": after}[what]()
