"""Points 3 to 7 of the rule. usage: rest.py POINT HIPPO BASE OLD WORKDIR
POINT: hostile, off, latency, upgrade, servers, slow (with SLOW_LIB, see slow.c), damage. BASE: the build before; OLD: 0.16.0, or several with commas
between. latency is how the first two runs measured point 5; prompt.py came after it."""

import json
import os
import random
import re
import shutil
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

from box import SLOW, Machine, Server, entries, fresh, raw_key, seal

SEED = 20261224


def pair(root, exe):
    a, b = Machine(root, "a", exe), Machine(root, "b", exe)
    b.folder.rmdir()
    b.folder = a.folder
    b.files = a.files
    return a, b


def tree(root, but):
    return {p: (p.lstat().st_mtime_ns, p.lstat().st_size) for p in Path(root).rglob("*")
            if not any(p == b or b in p.parents for b in but)}


# 3 ------------------------------------------------------------------------

def hostile(exe, _base, _old, root):
    r = random.Random(SEED)
    m = Machine(root, "a", exe)
    texts = [f"User keeps the zq{i:03} notebook" for i in range(40)]
    m.run("import", "-", stdin="\n".join(json.dumps({"namespace": "global", "text": t}) for t in texts))
    key = m.turn_on()
    m.run("sync")
    good = m.own().read_bytes()
    ids = [e["id"] for e in entries(key, good)]
    want = m.shown()
    odd = [None, True, -1, 0, 2**31, 2**63, 2**64, 1e308, "", "x" * 5000, "\u0000", "../../../etc/x", [], {}, [None],
           ["../x"], {"a": {"b": []}}, "\ud83d\ude00", "0" * 32, "0" * 16, ["0" * 32], ["0" * 16]]
    fields = ["id", "forgotten", "past", "turn", "replaced_by", "dropped", "back", "heard", "text", "key", "at", "rev", "tags", "cues",
              "avoid", "unknown"]
    slowest, kinds, made = 0, {}, 0

    def line():
        """Well formed or not, but never a real forgetting or replacing of
        what is there: with the key that is a user's word, and holds."""
        e = {f: r.choice(odd) for f in r.sample(fields, r.randrange(1, 9))}
        if r.random() < 0.5:
            e["id"] = r.choice(ids) if r.random() < 0.5 else "%032x" % r.getrandbits(128)
        if e.get("id") in ids:
            for f in ("forgotten", "replaced_by"):
                if e.get(f) in (["0" * 16], ["0" * 32]):
                    e.pop(f)
            if e.get("past"):
                e.pop("past")
        return r.choice([json.dumps(e), json.dumps(e)[: r.randrange(60)], json.dumps([e]), "[" * 3000,
                         "\u2028" * 9, json.dumps(e) * 2])

    while made < 2000:
        placed = []
        for _ in range(20):
            made += 1
            kind = r.choice(["bytes", "cut", "flip", "wrong key", "magic", "lines", "lines", "lines", "no head", "form",
                             "link", "pipe", "folder", "huge"])
            if kind == "huge" and kinds.get("huge", 0) >= 20:
                kind = "lines"
            kinds[kind] = kinds.get(kind, 0) + 1
            p = m.files / (r.choice(["", "x ", "é", "." * 3, "-"]) + "%08x.hippo" % r.getrandbits(32))
            placed.append(p)
            if kind == "bytes":
                p.write_bytes(r.randbytes(r.randrange(5000)))
            elif kind == "cut":
                p.write_bytes(good[: r.randrange(len(good))])
            elif kind == "flip":
                b = bytearray(good)
                for _ in range(r.randrange(1, 5)):
                    b[r.randrange(len(b))] ^= r.randrange(1, 256)
                p.write_bytes(b)
            elif kind == "wrong key":
                p.write_bytes(seal(r.randbytes(32), '{"hippo_sync":1}\n' + "\n".join(
                    json.dumps({"id": i, "forgotten": ["0" * 16]}) for i in ids)))
            elif kind == "magic":
                p.write_bytes(b"hippo sync 1\n" + r.randbytes(r.randrange(40)))
            elif kind == "lines":
                p.write_bytes(seal(key, '{"hippo_sync":1}\n' + "\n".join(line() for _ in range(r.randrange(60)))))
            elif kind == "no head":
                p.write_bytes(seal(key, "\n".join(json.dumps({"id": i, "forgotten": ["0" * 16]}) for i in ids)))
            elif kind == "form":
                p.write_bytes(seal(key, json.dumps({"hippo_sync": r.choice([0, 2, 99, "1", None, -1])}) + "\n" +
                                   "\n".join(json.dumps({"id": i, "forgotten": ["0" * 16]}) for i in ids)))
            elif kind == "link":
                p.symlink_to(r.choice(["/dev/zero", "/etc/hosts", m.db, m.files]))
            elif kind == "pipe":
                os.mkfifo(p)
            elif kind == "folder":
                p.mkdir()
            elif kind == "huge":
                with open(p, "wb") as f:
                    f.truncate(5 << 30)
        before = tree(root, [m.hippo, m.own()])
        t = time.time()
        m.run("sync")
        slowest = max(slowest, time.time() - t)
        after = tree(root, [m.hippo, m.own()])
        changed = {p for p in before.keys() | after.keys() if before.get(p) != after.get(p)} - {m.files}
        assert not changed, changed
        got = m.shown()
        assert not [w for w in want if w not in got], [w for w in want if w not in got][:3]
        new = [g for g in got if g not in want]
        assert not new, new[:3]
        for p in placed:
            p.rmdir() if p.is_dir() and not p.is_symlink() else p.unlink()
    print(json.dumps({"files": made, "kinds": kinds, "slowest_s": round(slowest, 3), "memories kept": len(want)}))


# 4 ------------------------------------------------------------------------

def session(m, exe):
    out = []
    hook = lambda ev, **a: out.append(m.run("hook", ev, exe=exe, cwd=m.repo, stdin=json.dumps(
        {"session_id": "s1", "cwd": str(m.repo), **a})))
    run = lambda *a, **k: out.append(m.run(*a, exe=exe, cwd=m.repo, ok=False, **k))
    hook("session-start", source="startup")
    run("remember", "--global", "User prefers pnpm over npm")
    run("remember", "--global", "--key", "user.city", "User lives in London")
    run("remember", "--global", "--key", "user.city", "User lives in Rome")
    run("remember", "The shop deploys to Fly.io")
    run("remember", "--global", "--expires", "2027-06-01", "For now use the zq rule")
    hook("prompt", prompt="Which package manager do I prefer, pnpm or npm?")
    hook("prompt", prompt="From now on always use tabs in this project")
    s = Server(m, exe)
    out.append(json.dumps(s.call_raw("tools/list", {})))
    out.append(s.tool("remember", text="User prefers dark mode", scope="global", cues=["theme"]))
    out.append(s.tool("remember", text="User lives in Rome", key="user.city", scope="global"))
    out.append(s.tool("recall", query="where does the user live"))
    out.append(s.tool("list"))
    out.append(s.tool("forget", key="user.city", namespace="global"))
    s.stop()
    for a in (["list"], ["-n", "global", "list"], ["tidy"], ["tidy", "--apply"], ["scan"], ["export"], ["stats"],
              ["recall", "package manager", "--scores"], ["forget", "1"], ["forget", "99"], ["project"],
              ["import", "--dry-run"], ["team", "status"]):
        run(*a)
    hook("stop")
    hook("session-start", source="compact")
    return out


def dump(m):
    schema = m.sql("SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name")
    rows = {}
    for (name,) in m.sql("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"):
        cols = [c[1] for c in m.sql(f"PRAGMA table_info({name})")]
        cols = [c for c in cols if c != "rev"]
        rows[name] = sorted(map(repr, m.sql(f"SELECT {','.join(cols)} FROM {name}")))
    rows["hippo_meta"] = [r for r in rows["hippo_meta"] if "epoch" not in r]
    return schema, rows


def off(exe, base, _old, root):
    # Times in seconds are written as T before comparing, and when and where on
    # the disk the repository was made as BIRTH.
    got = {}
    same = fresh(root / "same")
    for name, x in (("base", base), ("new", exe)):
        m = Machine(same, "m", x)
        out = session(m, x)
        got[name] = (out, dump(m))
        shutil.rmtree(same / "m")
    norm = lambda v: re.sub(r"\b1[78]\d{8}\b", "T", re.sub(r"\b\d{19}-\d+", "BIRTH", repr(v)))
    a, b = got["base"], got["new"]
    assert len(a[0]) == len(b[0])
    for x, y in zip(a[0], b[0]):
        assert norm(x) == norm(y), (x, y)
    assert norm(a[1][0]) == norm(b[1][0]), "schema"
    for t in a[1][1]:
        x, y = norm(a[1][1][t]), norm(b[1][1][t])
        assert x == y, (t, x[:3000], y[:3000])
    print(json.dumps({"replies compared": len(a[0]), "bytes": sum(map(len, a[0])),
                      "objects in the schema": len(a[1][0]), "tables": sorted(a[1][1])}))


# 5 ------------------------------------------------------------------------

def latency(exe, base, _old, root):
    a, b = Machine(root, "a", exe), Machine(root, "b", exe)
    lines = "\n".join(json.dumps({"namespace": "global", "text": f"User keeps notebook zq{i:04} about {w} in drawer {i}"})
                      for i, w in enumerate(["ships", "maps", "tea", "owls", "bread"] * 200))
    for m in (a, b):
        m.run("import", "-", stdin=lines)
    plain = Machine(root, "plain", base)
    plain.run("import", "-", stdin=lines)
    key = a.turn_on()
    b.files.mkdir()
    shutil.copy(a.own(), b.files)
    b.turn_on(key)
    other = b.own()
    shutil.copy(other, a.files)
    a.run("sync")

    def timed(m, event, **x):
        inp = json.dumps({"session_id": "s", "cwd": str(m.repo), **x})
        t = time.perf_counter()
        m.run("hook", event, stdin=inp)
        return (time.perf_counter() - t) * 1000

    ask = {"prompt": "Where did I put notebook zq0123 about tea?"}
    out = {}
    for name, event, extra, changed in [("prompt, nothing new", "prompt", ask, False),
                                        ("prompt, a changed file waiting", "prompt", ask, True),
                                        ("session start, nothing new", "session-start", {"source": "startup"}, False),
                                        ("session start, a changed file", "session-start", {"source": "startup"}, True)]:
        on, off_ = [], []
        for i in range(60):
            if changed:
                b.run("remember", "--global", f"User changed thing zz{event[:2]}{i:03}")
                shutil.copy(other, a.files)
            for first in ((0, 1) if i % 2 else (1, 0)):
                (on if first else off_).append(timed(a if first else plain, event, **extra))
        d = [x - y for x, y in zip(on, off_)]
        out[name] = {"base": round(statistics.median(off_), 2), "on": round(statistics.median(on), 2),
                     "median of differences": round(statistics.median(d), 2),
                     "difference of medians": round(statistics.median(on) - statistics.median(off_), 2)}
    print(json.dumps(out, indent=1))


# 6 ------------------------------------------------------------------------

def upgrade(exe, _base, olds, root):
    for i, old in enumerate(olds.split(",")):
        back(exe, old, fresh(root / str(i)))


def back(exe, old, root):
    a, b = pair(root, exe)
    g = lambda m: {t for _, t, *_ in m.shown()}
    for i in range(30):
        a.run("remember", "--global", f"User keeps the zq{i:02} notebook", exe=old)
    a.run("remember", "--global", "--key", "user.city", "User lives in London", exe=old)
    a.run("remember", "--global", "--key", "user.city", "User lives in Rome", exe=old)
    a.run("remember", "The shop deploys to Fly.io", exe=old, cwd=a.repo)
    want = g(a)
    assert len(want) == 31
    key = a.turn_on()
    b.turn_on(key)
    assert g(a) == want == g(b)
    # Two values under one key, for the old one to live with.
    b.run("sync", "off")
    a.run("remember", "--global", "--key", "user.shell", "User's shell is fish")
    b.run("remember", "--global", "--key", "user.shell", "User's shell is nu")
    b.turn_on(key)
    a.run("sync")
    want |= {"User's shell is fish", "User's shell is nu"}
    assert g(a) == want == g(b)
    # Back to 0.16.0.
    assert "zq07" in a.run("-n", "global", "list", "--limit", "99", exe=old)
    assert "shell" in a.run("recall", "which shell does the user use", exe=old)
    a.run("remember", "--global", "User likes green tea", exe=old)
    gone = next(i for i, _, t, s in a.rows() if t.endswith("zq07 notebook") and s is None)
    a.run("forget", gone, exe=old)
    a.run("remember", "--global", "--key", "user.city", "User lives in Oslo", exe=old)
    want = want - {"User keeps the zq07 notebook", "User lives in Rome"} | {"User likes green tea", "User lives in Oslo"}
    assert g(a) == want
    b.run("remember", "--global", "User plays chess")
    # And here again. What the old one was told to forget is back, and said to be: nothing tells it from an accident.
    said = a.run("sync")
    assert "an older hippo" in said, "not noticed"
    assert "1 memory was gone from this machine" in said and "is back" in said, said
    b.run("sync")
    want |= {"User keeps the zq07 notebook", "User plays chess"}
    assert g(a) == want == g(b), (g(a) ^ want, g(b) ^ want)
    a.run("forget", next(i for i, _, t, s in a.rows() if t.endswith("zq07 notebook") and s is None))
    b.run("sync")
    want -= {"User keeps the zq07 notebook"}
    a.run("sync")
    assert g(a) == want == g(b), (g(a) ^ want, g(b) ^ want)
    for m in (a, b):
        held = {e["text"] for e in entries(key, m.own().read_bytes()) if "text" in e}
        assert held == want
    assert "an older hippo" in b.run("sync") and b.config("older") is None
    assert a.run("list", cwd=a.repo).count("Fly.io") == 1
    print(json.dumps({"old": a.run("--version", exe=old).strip(), "memories at the end": len(want)}))


# 7 ------------------------------------------------------------------------

def servers(exe, _base, _old, root):
    a, b = pair(root, exe)
    key = a.turn_on()
    b.turn_on(key)
    s = [Server(a), Server(a)]
    said, forgot, errors, lock = set(), set(), [], threading.Lock()

    def work(n, say, forget):
        try:
            for i in range(50):
                t = f"User keeps the notebook zq{n}x{i:02}"
                say(t, i)
                with lock:
                    said.add(t)
                if i % 3 == 0:
                    forget(t)
                    with lock:
                        forgot.add(t)
        except Exception as e:
            errors.append(repr(e))

    find = lambda t: next(i for i, _, x, _ in a.rows() if x == t)
    jobs = [threading.Thread(target=work, args=(n, lambda t, i, x=x: x.tool("remember", text=t, scope="global"),
                                                lambda t, x=x: x.tool("forget", id=find(t)))) for n, x in enumerate(s)]
    jobs.append(threading.Thread(target=work, args=(
        2, lambda t, i: a.run("remember", "--global", t), lambda t: a.run("forget", find(t)))))
    jobs.append(threading.Thread(target=work, args=(
        3, lambda t, i: b.run("remember", "--global", t), lambda t: b.run("forget", next(
            i for i, _, x, _ in b.rows() if x == t)))))
    jobs.append(threading.Thread(target=lambda: [a.run("sync") for _ in range(50)]))
    for j in jobs:
        j.start()
    for j in jobs:
        j.join()
    for x in s:
        x.stop()
    assert not errors, errors
    held = lambda m: {e["text"] for e in entries(key, m.own().read_bytes()) if "text" in e}
    g = lambda m: {t for _, t, *_ in m.shown()}
    # Before another sync: the last writer must have left all of it.
    assert held(a) >= {t for t in said - forgot if "zq3x" not in t}, "an older file was left behind"
    b.run("sync")
    a.run("sync")
    want = said - forgot
    assert g(a) == want == held(a), (len(g(a)), len(want))
    assert g(b) == want == held(b)
    print(json.dumps({"said": len(said), "forgotten": len(forgot), "live": len(want)}))


# 1, more -------------------------------------------------------------------

def damage(exe, _base, _old, root):
    """Rows deleted by another program, 10 of 10 or 300, 60 in six steps, 100, all: they come back.
    260 forgotten by hippo: they go."""
    few, other = pair(root / "few", exe)
    other.turn_on(few.turn_on())
    for i in range(10):
        few.run("remember", "--global", f"User keeps notebook zq{i:03}")
    other.run("sync")
    had = few.shown()
    other.sql("DELETE FROM memories", write=True)
    assert "10 memories were gone" in other.run("sync")
    few.run("sync")
    assert few.shown() == had == other.shown() and len(had) == 10
    a, b = pair(root, exe)
    b.turn_on(a.turn_on())
    a.run("import", "-", stdin="\n".join(json.dumps({"namespace": "global", "text": f"User keeps notebook zq{i:03}"})
                                          for i in range(300)))
    b.run("sync")
    want = a.shown()
    assert len(want) == 300 and b.shown() == want
    for n in [10] * 6 + [100, 300]:
        b.sql("DELETE FROM memories WHERE id IN (SELECT id FROM memories ORDER BY id LIMIT ?)", n, write=True)
        said = b.run("sync")
        a.run("sync")
        assert a.shown() == want == b.shown() and f"{n} memories were gone" in said, (n, said)
    for i, _, t, _ in b.rows():
        if int(t[-3:]) >= 40:
            b.run("forget", i)
    a.run("sync")
    assert len(a.shown()) == 40 and a.shown() == b.shown()
    print(json.dumps({"deleted and back": 300, "forgotten and gone": 260}))


# 8 ------------------------------------------------------------------------

def slow(exe, _base, _old, root):
    """One process of a machine syncs through a folder that takes seconds; others save meanwhile."""
    a, b = pair(root, exe)
    b.turn_on(a.turn_on())
    a.run("remember", "--global", "User keeps the zq0 notebook")
    longest, errors, held = 0, [], []
    for i in range(3):
        b.run("remember", "--global", f"User plays zqgame{i}")
        lag = {"DYLD_INSERT_LIBRARIES": SLOW, "SLOW_MS": 2500}
        t0 = time.time()
        waits = [threading.Thread(target=lambda: held.append(a.run("sync", **lag))) for _ in range(2)]
        for w in waits:
            w.start()
        for k in range(20):
            time.sleep(0.4)
            t = time.time()
            try:
                a.run("remember", "--global", f"User keeps the zq{i}x{k} notebook")
            except Exception as e:
                errors.append(str(e)[:200])
            longest = max(longest, time.time() - t)
        for w in waits:
            w.join()
        assert time.time() - t0 > 7, "the folder was not slow"
    assert not errors, (len(errors), errors[0], f"longest save {longest:.1f} s")
    assert longest < 2, longest
    a.run("sync")
    b.run("sync")
    want = {t for _, t, *_ in a.shown()}
    assert len(want) == 1 + 3 + 60 and want == {t for _, t, *_ in b.shown()}
    assert {e["text"] for e in entries(b_key(a), a.own().read_bytes()) if "text" in e} == want
    print(json.dumps({"saves": 60, "longest_s": round(longest, 2)}))


def b_key(m):
    return raw_key(m.run("sync", "key"))


if __name__ == "__main__":
    what, exe, base, old, work = sys.argv[1:6]
    root = fresh(Path(work) / what).resolve()
    {"hostile": hostile, "off": off, "latency": latency, "upgrade": upgrade, "servers": servers, "slow": slow, "damage": damage}[what](
        exe, base, old, root)
    shutil.rmtree(root)
    print(f"{what}: ok")
