#!/usr/bin/env python3
"""Step 1 of PLAN.md: the hook as it is, a second search with what the code says, merged outside the program. No model but hippo-mem's own.

    replay.py build | run choose | report choose | after choose

CQ_WORK (a short path), CQ_BIN (the released program), CQ_MODELS (hippo-mem's models)."""
import itertools
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
import time

sys.dont_write_bytecode = True
E, HERE = os.environ, os.path.dirname(os.path.abspath(__file__))
W, BIN = E["CQ_WORK"], E["CQ_BIN"]
MAT = HERE + "/../small/test/material"
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
NAMES = sorted(n for n in os.listdir(MAT) if os.path.isdir(f"{MAT}/{n}"))
CHOOSE = sorted(random.Random(1).sample(NAMES, 10))
HALF = {"choose": CHOOSE, "held": sorted(set(NAMES) - set(CHOOSE))}
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown).*$")
lines = lambda out: [(int(m.group(1)), m.group(0)) for m in FULL.finditer(out)]  # noqa: E731

SOURCE = (".py", ".js", ".cjs", ".mjs", ".ts", ".tsx", ".rs", ".go", ".java", ".rb")
FILE = re.compile(r"[\w./-]*\w\.(?:py|js|cjs|mjs|tsx?|rs|go|java|rb|json|toml|ya?ml|md|csv|txt|ini|cfg|sh)\b")
SYMBOL = re.compile(r"\b([A-Za-z_]\w*)(?=\()|\b([a-z0-9]+(?:_[a-z0-9]+)+|_\w+|[a-z]+(?:[A-Z][a-z0-9]*)+|(?:[A-Z][a-z0-9]+){2,})\b|`([A-Za-z_]\w*)`")
NOISE = set("self def return import from class if else elif for in not and or none true false const let var function require module exports new this with as is try except raise pass lambda yield while break continue int str float list dict set len range".split())


def env(h, **more):
    return {"PATH": "/usr/bin:/bin", "HOME": h, "USERPROFILE": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "HF_HUB_OFFLINE": "1", "TZ": "UTC", "HIPPO_NO_MANIFEST": "1", **more}


def home(h, db=None):
    shutil.rmtree(h, ignore_errors=True)
    for x in ("hippo", "claude"):
        os.makedirs(f"{h}/{x}")
    os.symlink(os.path.realpath(E["CQ_MODELS"]), h + "/hippo/models")
    if db:
        shutil.copy(db, h + "/hippo/memory.db")
    return h


def repo(name, files):
    """A copy of a project's files, as a repository."""
    r = f"{W}/repo/{name}"
    shutil.rmtree(r, ignore_errors=True)
    shutil.copytree(files, r, ignore=shutil.ignore_patterns("__pycache__"))
    g = lambda *a: subprocess.run(["git", "-C", r, *a], check=True, env={"PATH": "/usr/bin:/bin", "HOME": W}, capture_output=True)  # noqa: E731
    g("init", "-q")
    g("add", "-A")
    return r


def run_bin(h, cwd, args, stdin="", **more):
    p = subprocess.run([BIN, *args, "--namespace", "proj"], cwd=cwd, env=env(h, CLAUDE_PROJECT_DIR=cwd, **more), text=True, capture_output=True, input=stdin, timeout=120)
    assert p.returncode == 0, p.stderr
    return p.stdout


def hook(h, cwd, event, prompt="", sid="s"):
    return run_bin(h, cwd, ["hook", event], json.dumps({"cwd": cwd, "session_id": sid, "prompt": prompt, "source": "startup"}))


# ---------------------------------------------------------------- the store

def vectors(h, cwd):
    """A server over the store until every note has the vectors of all encoders."""
    p = subprocess.Popen([BIN, "serve", "--namespace", "proj"], cwd=cwd, env=env(h, CLAUDE_PROJECT_DIR=cwd), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    say = lambda d: (p.stdin.write(json.dumps({"jsonrpc": "2.0", **d}) + "\n"), p.stdin.flush())  # noqa: E731
    say({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "1"}}})
    p.stdout.readline()
    say({"method": "notifications/initialized"})
    for n in range(2, 3000):
        say({"id": n, "method": "tools/call", "params": {"name": "recall", "arguments": {"query": "how are the tests run"}}})
        p.stdout.readline()
        c = sqlite3.connect(h + "/hippo/memory.db")
        has = {"enc", "enc2"} <= {r[1] for r in c.execute("PRAGMA table_info(memories)")}
        left = c.execute("SELECT count(*) FROM memories WHERE enc IS NULL OR enc2 IS NULL").fetchone()[0] if has else -1
        c.close()
        if left == 0:
            break
        time.sleep(0.2)
    assert left == 0, left
    p.stdin.close()
    p.wait()


def store(out, conversations):
    """One store under one project name. `conversations`: (key, at, [(key of note, text)]); the key of each note -> its number."""
    os.makedirs(W, exist_ok=True)
    h = home(W + "/h.build")
    cwd = h + "/cwd"
    os.makedirs(cwd)
    rows = [(k, at + i, n, text) for k, at, notes in conversations for i, (n, text) in enumerate(notes)]
    with open(h + "/notes.jsonl", "w", encoding="utf-8") as f:
        for _, at, _, text in rows:
            f.write(json.dumps({"namespace": "proj", "text": text, "created_at": at}) + "\n")
    run_bin(h, cwd, ["import", h + "/notes.jsonl"])
    c = sqlite3.connect(h + "/hippo/memory.db")
    c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
    by_text = {t: i for i, t in c.execute("SELECT id, text FROM memories")}
    new = {}
    for k, at, n, text in rows:
        i = by_text.get(text)
        assert i, text
        new[n] = i
        c.execute("INSERT OR IGNORE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (i, k, at))
    c.commit()
    c.close()
    vectors(h, cwd)
    a, b = sqlite3.connect(h + "/hippo/memory.db"), sqlite3.connect(out)
    a.backup(b)
    b.execute("PRAGMA journal_mode=DELETE")
    b.close(), a.close()
    return new, len(by_text)


def build():
    stored, cs = load(HERE, "../small/test/stored.json"), []
    for n in NAMES:
        by = {}
        for i, conv, text in stored[n]["all"]:
            by.setdefault(conv, []).append(((n, i), text))
        order = sorted(by, key=lambda c: int(c[1:]))
        r = random.Random("day/" + n)
        # 1 October to 20 December 2026, as in the test.
        cs += [(f"{n}/{c}", 1790848800 + 86400 * round(80 * (k + r.random()) / len(order)), by[c]) for k, c in enumerate(order)]
    if os.path.exists(W + "/store.db"):
        os.remove(W + "/store.db")
    new, count = store(W + "/store.db", sorted(cs, key=lambda x: (x[1], x[0])))
    marks = load(MAT, "marks.json")
    tasks = []
    for n in NAMES:
        for t in load(MAT, n, "tasks.json"):
            m = marks.get(f"{n}/{t['id']}") or {}
            kind = t["id"] if t["id"] in ("near", "none") else "decision"
            tasks.append({
                "id": f"{n}/{t['id']}", "project": n, "kind": kind, "text": t["messages"][-1],
                "parts": [[new[n, i] for i in p] for p in m.get("parts", ()) if p] if kind == "decision" else [],
                "near": [new[n, i] for i in m.get("notes", ())] if kind == "near" else [],
            })
    json.dump({"tasks": tasks, "of": {str(i): n for (n, _), i in new.items()}}, open(W + "/tasks.json", "w"))
    for n in NAMES:
        repo(n, f"{MAT}/{n}/files")
    print(count, "notes,", len(tasks), "tasks; choose:", " ".join(CHOOSE))


# ---------------------------------------------------------------- what the code says

def words(name):
    """`load_fabrics`, `cutList` -> their words."""
    return [w.lower() for w in re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+|[0-9]+", name)]


def named(message, root):
    """The files of the repository and the symbols that the message names."""
    every = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True, check=True, env={"PATH": "/usr/bin:/bin", "HOME": W}).stdout.split()
    files, said = [], []
    for m in FILE.finditer(message):
        x = m.group(0).removeprefix("./")
        hit = [f for f in every if f == x or f.endswith("/" + x)]
        said.append(x)
        if len(hit) == 1 and hit[0] not in files:
            files.append(hit[0])
    rest = FILE.sub(" ", message)
    symbols = list(dict.fromkeys(next(g for g in m.groups() if g) for m in SYMBOL.finditer(rest)))
    return files, said, [s for s in symbols if len(s) > 2 and s.lower() not in NOISE], [f for f in every if f.endswith(SOURCE)]


def block(text, name):
    """The definition of `name` in `text`, with the comment above it; None if there is none."""
    n = re.escape(name)
    start = re.compile(rf"^\s*(?:(?:export|pub|async|static)\s+)*(?:(?:def|class|function|fn|struct|enum|trait|func)\s+{n}\b|(?:(?:const|let|var)\s+)?{n}\s*=(?!=)|{n}\s*\([^)]*\)\s*\{{)")
    ls = text.splitlines()
    at = next((i for i, l in enumerate(ls) if start.match(l)), None)
    if at is None:
        return None
    ind = lambda l: len(l) - len(l.lstrip())  # noqa: E731
    base, end = ind(ls[at]), at + 1
    while end < len(ls) and (not ls[end].strip() or ind(ls[end]) > base or ls[end].lstrip()[:1] in ")]}"):
        end += 1
    while at and ls[at - 1].lstrip().startswith(("#", "//", "/*", "*", "@")):
        at -= 1
    return "\n".join(ls[at:end])


def told(code, cap):
    """Comments and docstrings as they are, then the identifiers split into words."""
    prose = []
    for m in re.finditer(r'"""(.*?)"""|\'\'\'(.*?)\'\'\'|/\*(.*?)\*/|(?:#|//)([^\n]*)', code, re.S):
        prose.append(" ".join(next(g for g in m.groups() if g is not None).replace("*", " ").split()))
    bare = re.sub(r'"""(.*?)"""|\'\'\'(.*?)\'\'\'|/\*(.*?)\*/|(?:#|//)[^\n]*', " ", code, flags=re.S)
    seen = dict.fromkeys(w for i in re.findall(r"[A-Za-z_]\w*", bare) for w in words(i) if len(w) > 2 and w not in NOISE)
    return (" ".join(p for p in prose if p) + " " + " ".join(seen)).strip()[:cap].strip()


def definitions(files, symbols, sources, root, fallback):
    read = lambda f: open(os.path.join(root, f), encoding="utf-8", errors="replace").read(200_000)  # noqa: E731
    got, found = [], set()
    # In the files the message names; a symbol that none of them has, wherever it is defined.
    for s in symbols:
        for f in [f for f in files if f.endswith(SOURCE)] + [f for f in sources if f not in files][:500]:
            b = block(read(f), s)
            if b:
                got.append(b)
                found.add(f)
                break
    if fallback:
        got += [read(f) for f in files if f not in found]
    return "\n".join(got)


def wordings(message, root):
    files, said, symbols, sources = named(message, root)
    if not (files or symbols or said):
        return {}
    names = " ".join(dict.fromkeys(w for x in [re.sub(r"\.\w+$", "", f) for f in said] + symbols for w in words(x)))
    out = {"names": names}
    for fb, cap in itertools.product(("file", "nofile"), (700, 1500)):
        d = told(definitions(files, symbols, sources, root, fb == "file"), cap)
        out[f"def.{cap}.{fb}"] = d
        out[f"both.{cap}.{fb}"] = f"{names}. {d}".strip()[:cap] if d else names
    return out


# ---------------------------------------------------------------- the searches

def searches(db, cwd, message, whole=True):
    """The hook as it is, and for each wording the three other searches."""
    h = home(W + "/h", db)
    start = hook(h, cwd, "session-start")
    base = hook(h, cwd, "prompt", message)
    out = {"brief": [i for i, _ in lines(start)], "base": lines(base), "raw": base, "by": {}}
    done = {}
    for name, q in (wordings(message, cwd).items() if whole else ()):
        if not q:
            continue
        if q not in done:
            h = home(W + "/h", db)
            r = {"hook": [i for i, _ in lines(hook(h, cwd, "prompt", q))]}
            for how, more in (("recall", []), ("bare", ["--no-rerank"])):
                h = home(W + "/h", db)
                d = json.loads(run_bin(h, cwd, ["recall", "-k", "10", "--json", *more, q]))
                r[how] = [m["id"] for m in d.get("results", d.get("memories", []))]
            done[q] = r
        out["by"][name] = {"q": q, **done[q]}
    return out


def text_of(db):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    r = {i: f"#{i} {t}" for i, t in c.execute("SELECT id, text FROM memories")}
    c.close()
    return r


def run(half):
    d = load(W, "tasks.json")
    tasks = [t for t in d["tasks"] if t["project"] in HALF[half]]
    out = []
    for t in tasks:
        r = searches(W + "/store.db", f"{W}/repo/{t['project']}", t["text"])
        out.append({**t, **r})
        print(t["id"], len(r["base"]), len(r["by"]), flush=True)
    json.dump(out, open(f"{W}/run.{half}.json", "w"))


# ---------------------------------------------------------------- the merge, and what is counted

def merge(base, other, brief, keep, order, lines_of):
    """As many lines as `base`: its first `keep`, then the other search's and the rest of `base`, `other` first or by turns."""
    n, got = len(base), list(base[:keep])
    have = {i for i, _ in got}
    new = [(i, lines_of[i]) for i in other if i not in brief]
    rest = base[keep:]
    seq = new + rest if order == "first" else [x for p in itertools.zip_longest(new, rest) for x in p if x]
    for i, l in seq:
        if len(got) >= n:
            break
        if i not in have:
            got.append((i, l))
            have.add(i)
    return got


def count(rows, of, pick):
    """`pick(row)`: the notes with the message. Parts in view by project, wrong notes, places, characters."""
    per, wrong, places, chars = {}, 0, 0, 0
    for r in rows:
        got = pick(r)
        ids = {i for i, _ in got}
        places += len(got)
        chars += sum(len(l) for _, l in got)
        if r["kind"] == "decision":
            if r["parts"]:
                seen = ids | set(r["brief"])
                per.setdefault(r["project"], []).append(sum(bool(set(p) & seen) for p in r["parts"]) / len(r["parts"]))
        else:
            wrong += sum(of[str(i)] != r["project"] or i in r["near"] for i in ids)
    return per, wrong, places, chars


def spread(per, n=10000):
    """Mean over all tasks, and its 95% range by project."""
    g, r = list(per.values()), random.Random(1)
    v = sorted(sum(map(sum, s)) / sum(map(len, s)) for s in ([r.choice(g) for _ in g] for _ in range(n)))
    return [100 * x for x in (sum(map(sum, g)) / sum(map(len, g)), v[int(n * .025)], v[int(n * .975)])]


def figures(rows, of, lines_of, name, how, keep, order):
    pick = lambda r: merge(r["base"], r["by"].get(name, {}).get(how, []), set(r["brief"]), keep, order, lines_of)  # noqa: E731
    a, wa, pa, ca = count(rows, of, lambda r: r["base"])
    b, wb, pb, cb = count(rows, of, pick)
    gain = spread({p: [y - x for x, y in zip(a[p], b[p])] for p in a})
    return {"setting": f"{name} {how} keep={keep} {order}", "with": round(spread(b)[0], 1), "gain": [round(x, 1) for x in gain], "wrong": [wa, wb], "places": [pa, pb], "chars": round(100 * (cb / ca - 1), 1)}


def report(half):
    rows = load(W, f"run.{half}.json")
    of, lines_of = load(W, "tasks.json")["of"], text_of(W + "/store.db")
    lines_of = {i: l for i, l in lines_of.items()}
    a = count(rows, of, lambda r: r["base"])
    start = count(rows, of, lambda r: [])
    dec = [r for r in rows if r["kind"] == "decision" and r["parts"]]
    print(f"{half}: {len(rows)} tasks, {len(dec)} with a decision, {sum(bool(r['by']) for r in rows)} name a file or symbol")
    print(f"today: brief alone {spread(start[0])[0]:.1f}%, with the message {spread(a[0])[0]:.1f}% of parts in view; wrong notes {a[1]}; places {a[2]}, silent {sum(not r['base'] for r in rows)}")
    names = sorted({n for r in rows for n in r["by"]})
    got = [figures(rows, of, lines_of, n, how, k, o) for n in names for how in ("hook", "recall", "bare") for k in (1, 2, 3) for o in ("first", "turns")]
    got.sort(key=lambda f: (-f["gain"][0], f["chars"]))
    show = lambda f: print(f"{f['setting']:40} {f['with']:5}  +{f['gain'][0]:5} ({f['gain'][1]:+.1f} to {f['gain'][2]:+.1f})  wrong {f['wrong'][0]}->{f['wrong'][1]}  chars {f['chars']:+.1f}%")  # noqa: E731
    ok = [f for f in got if f["wrong"][1] <= f["wrong"][0] and f["chars"] <= 2]
    print("\nbest 10 with no more wrong notes and at most 2% more characters:")
    for f in ok[:10]:
        show(f)
    print("\nbest of each wording, any wrong notes:")
    for n in names:
        show(next(f for f in got if f["setting"].split()[0] == n))
    print("\nbest 5 of all:")
    for f in got[:5]:
        show(f)
    json.dump({"today": {"brief": spread(start[0]), "message": spread(a[0]), "wrong": a[1]}, "chosen": ok[0] if ok else None, "all": got}, open(f"{HERE}/{half}.json", "w"), indent=0)


def after(half):
    """Added when step 1 had said no, without a bar: the same second search with the message's own words, and what each search would add beyond today's places."""
    rows, of, L = load(W, f"run.{half}.json"), load(W, "tasks.json")["of"], text_of(W + "/store.db")
    for r in rows:
        own = {}
        for how, more in (("recall", []), ("bare", ["--no-rerank"])):
            h = home(W + "/h", W + "/store.db")
            d = json.loads(run_bin(h, f"{W}/repo/{r['project']}", ["recall", "-k", "10", "--json", *more, r["text"]]))
            own[how] = [m["id"] for m in d.get("results", d.get("memories", []))]
        r["by"]["message"] = own
    dec = [r for r in rows if r["kind"] == "decision" and r["parts"]]

    def view(extra):
        per = {}
        for r in dec:
            seen = set(r["brief"]) | {i for i, _ in r["base"]} | set(extra(r))
            per.setdefault(r["project"], []).append(sum(bool(set(p) & seen) for p in r["parts"]) / len(r["parts"]))
        return per

    a, out = view(lambda r: []), {"added": {}, "same number": {}}
    for name in ("message", "names", "def.1500.nofile", "both.1500.nofile"):
        for how in ("recall", "bare", "hook"):
            if name == "message" and how == "hook":
                continue
            for n in (2, 10):
                def new(r):
                    there = set(r["brief"]) | {i for i, _ in r["base"]}
                    return [i for i in r["by"].get(name, {}).get(how, []) if i not in there][:n]
                b = view(new)
                gain = spread({p: [y - x for x, y in zip(a[p], b[p])] for p in a})
                more = sum(len(new(r)) for r in rows) / len(rows)
                out["added"][f"{name} {how} +{n}"] = [round(x, 1) for x in gain] + [round(more, 1)]
            best = max((figures(rows, of, L, name, how, k, o) for k in (1, 2, 3) for o in ("first", "turns")), key=lambda f: f["gain"][0])
            out["same number"][best["setting"]] = [best["gain"], best["wrong"]]
    for k, v in out.items():
        print(k)
        for x, y in v.items():
            print(f"  {x:44} {y}")
    json.dump(out, open(f"{HERE}/{half}.after.json", "w"), indent=0)


if __name__ == "__main__":
    {"build": build, "run": lambda: run(sys.argv[2]), "report": lambda: report(sys.argv[2]), "after": lambda: after(sys.argv[2])}[sys.argv[1]]()
