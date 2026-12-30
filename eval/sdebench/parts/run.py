#!/usr/bin/env python3
"""The measurement of RULE.md here: does the agent mend more bugs when the notes of one conversation are shown together?

    run.py check | stores | hooks | prove | look | smoke | main | report

All of a session, its fence, its container and its grade is ../live/run.py; here are only the two builds, their stores, the order and the figures.
Beside the settings of ../live/run.py: SDE_BIN (the build without), SDE_BIN2 (with), SDE_STORES (<bug>.plain.db)."""
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../live")
import run as L  # noqa: E402

# A session's folder has the arm's name, so the names say nothing.
ARMS, NAME = ("a", "b"), {"a": "without", "b": "with"}
L.ARMS, L.BINS = ARMS, {a: a + "/hippo-mem" for a in ARMS}
L.SMOKE = L.AMENDED[:1]
JOBS, WEEK = 2, 3
STOP = threading.Event()
sha = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest()  # noqa: E731


def setup():
    L.setup()
    said = []
    for a, k in (("a", "SDE_BIN"), ("b", "SDE_BIN2")):
        d, s = f"{L.WORK}/bin/{a}", f"{L.WORK}/setup-{a}"
        shutil.rmtree(s, ignore_errors=True)
        for x in (d, s + "/.claude", s + "/.hippo"):
            os.makedirs(x, exist_ok=True)
        shutil.copy2(os.environ[k], d + "/hippo-mem")
        os.symlink(L.MODELS, s + "/.hippo/models")
        subprocess.run([d + "/hippo-mem", "setup", "claude-code"], capture_output=True, stdin=subprocess.DEVNULL,
                       env={"PATH": "/usr/bin:/bin", "HOME": s, "CLAUDE_CONFIG_DIR": s + "/.claude", "HIPPO_HOME": s + "/.hippo", "HF_HUB_OFFLINE": "1"})
        said.append(open(s + "/.claude/settings.json").read().replace(d + "/", ""))
        print(NAME[a], sha(d + "/hippo-mem"))
    assert said[0] == said[1] == open(L.WORK + "/setup.json").read().replace(L.WORK + "/bin/", ""), "the two builds set themselves up in different ways"


def own(t):
    """The notes of the bug's own conversation, by their number in the store."""
    c = sqlite3.connect(f"file:{L.WORK}/stores/{t}/home/memory.db?mode=ro&immutable=1", uri=True)
    return {i: x for i, x in c.execute("SELECT m.id, m.text FROM memories m JOIN memory_origin o ON o.id = m.id WHERE o.session LIKE ?", (t + "/%",))}


def stores():
    """One store for each bug, checked against what `capture` had kept in the first run. Both arms get copies of these files."""
    kept = {s.split("\n")[0]: [x for x in re.findall(r"(?m)^- #\d+ [\d-]+ (.*)$", s)] for s in re.split(r"(?m)^## ", open(os.environ["SDE_STORED"], encoding="utf-8").read())[1:]}
    for t in L.PLAIN + L.AMENDED[:2]:
        d = f"{L.WORK}/stores/{t}/home"
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
        a, b = sqlite3.connect(f"file:{os.environ['SDE_STORES']}/{t}.plain.db?mode=ro", uri=True), sqlite3.connect(d + "/memory.db")
        a.backup(b)
        b.execute("PRAGMA journal_mode=DELETE")
        b.close()
        os.symlink(L.MODELS, d + "/models")
        o = own(t)
        assert [o[i] for i in sorted(o)] == kept[t], t
        print(t, len(L.memories(f"{L.WORK}/stores/{t}")), "notes,", len(o), "of its own, as in the first run;", sha(d + "/memory.db")[:16])


def shown(row, o):
    text = "\n".join(row[k] for k in ("start", "prompt", "pretool"))
    got = {int(x) for x in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)", text)}
    return len(got & set(o)), len(text)


def hooks():
    """Without a model: what the prompt hook says to each bug report, for both builds, on fresh copies of the same store."""
    n = {a: [0, 0, 0] for a in ARMS}
    for t in L.PLAIN:
        o, r = own(t), {}
        for a in ARMS:
            d = L.WORK + "/u/hook"
            shutil.rmtree(d, ignore_errors=True)
            L.repo(L.TASKS[t], d + "/boltons")
            shutil.copytree(f"{L.WORK}/stores/{t}/home", d + "/home", symlinks=True)
            p = subprocess.run([f"{L.WORK}/bin/{a}/hippo-mem", "hook", "prompt"], cwd=d + "/boltons", capture_output=True, text=True, env={"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "HF_HUB_OFFLINE": "1"},
                               input=json.dumps({"cwd": d + "/boltons", "session_id": "q", "hook_event_name": "UserPromptSubmit", "prompt": L.PROMPT.format(bug=L.TASKS[t]["bug_report"])}))
            assert p.returncode == 0 and "another repository" not in p.stdout, p.stderr
            r[a] = shown({"start": "", "prompt": p.stdout, "pretool": ""}, o)
            for i, x in enumerate((r[a][0], r[a][1], r[a][0] == len(o))):
                n[a][i] += x
            if t == L.PLAIN[0]:
                print(NAME[a], p.stdout)
        print(f"{t[8:]:20} own {len(o):2}  shown without {r['a'][0]} with {r['b'][0]}  characters {r['a'][1]} {r['b'][1]}")
    print({NAME[a]: dict(zip(("own notes shown", "characters", "bugs with all shown"), n[a])) for a in ARMS})


def limits(l):
    """The week is read from the first session on; more than WEEK points up, and nothing new starts."""
    w = (l or {}).get("seven_day")
    if not w:
        return
    p = L.OUT + "/week.json"
    if not os.path.exists(p):
        json.dump(w, open(p, "w"))
    first = json.load(open(p))
    if first[1] == w[1] and round(100 * (w[0] - first[0])) > WEEK:
        STOP.set()
        print(f"STOP: the week rose from {first[0]:.0%} to {w[0]:.0%}", flush=True)


L_wait, L_note = L.wait, L.note


def note(name, row):
    if row["arm"] in ARMS:
        row["own_shown"], row["added"] = shown(row, own(row["task"]))
        row["own"] = len(own(row["task"]))
    L_note(name, row)


def wait(l):
    limits(l)
    if not STOP.is_set():
        L_wait(l)


L.note, L.wait = note, wait


def go(run, tasks, reps):
    """The two arms of a bug and a run stand together, which is first is drawn by the seed; two sessions at once."""
    rnd, jobs = random.Random("hippo-sde-2:" + run), []
    for rep in range(1, reps + 1):
        for t in tasks:
            jobs += [(run, t, a, rep) for a in rnd.sample(ARMS, 2)]
    have = [(r["task"], r["arm"], r["rep"]) for r in L.got(run) if not r["broken"] or r["attempt"] == 2]
    jobs = [j for j in jobs if j[1:] not in have]
    print(run, len(jobs), "sessions to go", time.strftime("%H:%M"), flush=True)
    with ThreadPoolExecutor(JOBS) as ex:
        for f in [ex.submit(lambda j=j: None if STOP.is_set() else L.session(j)) for j in jobs]:
            f.result()
    report(run)


def report(run):
    al = L.got(run)
    last = {(r["task"], r["arm"], r["rep"]): r for r in al}
    ts = [t for t in L.PLAIN + L.AMENDED if any(k[0] == t for k in last)]
    of = {a: [[r for k, r in last.items() if k[:2] == (t, a)] for t in ts] for a in ARMS}
    share = {a: [sum(bool(r.get("solved")) for r in x) / max(1, len(x)) for x in of[a]] for a in ARMS}
    print(f"\n## {run}: {len(ts)} bugs, {len(last)} sessions\n\n| | solved | share (95%, over bugs) | own notes before the agent | all of them | sessions with `recall` | calls | characters added | turns | cost | seconds |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for a in ARMS:
        f = [r for x in of[a] for r in x]
        m = lambda k: sum(r[k] or 0 for r in f) / len(f)  # noqa: E731
        rec = [sum("recall" in x for x in r["tools"]) for r in f]
        print(f"| {NAME[a]} | {sum(bool(r.get('solved')) for r in f)} of {len(f)} | {L.spread(share[a])} | {m('own_shown'):.2f} of {m('own'):.2f} | {sum(r['own_shown'] >= r['own'] for r in f)} | {sum(map(bool, rec))} | {sum(rec)} | {m('added'):.0f} | {m('turns'):.2f} | ${m('usd'):.4f} | {m('wall'):.0f} |")
    diff = [y - x for x, y in zip(share["a"], share["b"])]
    print(f"\n**with minus without: {L.spread(diff)} points**\n\n| bug | own notes | shown without | with | solved without | with | difference |\n|---|---:|---:|---:|---:|---:|---:|")
    for i, t in enumerate(ts):
        x, y = of["a"][i], of["b"][i]
        s = lambda v: "/".join(str(n) for n in sorted({r["own_shown"] for r in v}))  # noqa: E731
        c = lambda v: sum(bool(r.get("solved")) for r in v)  # noqa: E731
        print(f"| {t[8:-4]} | {x[0]['own']} | {s(x)} | {s(y)} | {c(x)} | {c(y)} | {c(y) - c(x):+d} |")
    bad = [r for r in al if r["broken"]]
    print(f"\nbroken: {len(bad)} of {len(al)} started;", [(r["task"], NAME[r["arm"]], r["rep"], r["broken"][:90]) for r in bad])
    print(f"cost ${sum(r['usd'] or 0 for r in al):.2f}; limits first {al[0]['limits']}, last {al[-1]['limits']}")


if __name__ == "__main__":
    what = sys.argv[1]
    if what in ("prove", "stores") or not os.path.exists(L.WORK + "/setup.json"):
        setup()
    {"check": L.check, "stores": stores, "hooks": hooks, "prove": L.prove, "look": lambda: L.look("b"), "smoke": lambda: go("smoke", L.AMENDED[1:2], 1),
     "main": lambda: go("main", L.PLAIN, 3), "report": lambda: report(sys.argv[2])}[what]()
