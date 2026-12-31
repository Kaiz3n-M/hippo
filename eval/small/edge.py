#!/usr/bin/env python3
"""What a session has in view just over the limit of 4,000 tokens (EDGE-PLAN.md). No model, no session.

    edge.py build | run | report

EDGE_WORK, EDGE_BIN (the program of this build), EDGE_STORES (the stores of the test, one folder a project), EDGE_MODELS (hippo-mem's models)."""
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
from collections import defaultdict

sys.dont_write_bytecode = True
E, HERE = os.environ, os.path.dirname(os.path.abspath(__file__))
W, BIN, STORES = E["EDGE_WORK"], E["EDGE_BIN"], E["EDGE_STORES"]
MAT, LIMIT, BYTES, SIZES, DAY = HERE + "/test/material", 4000, 2.7, (60, 80, 100), 86400
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
NAMES = sorted(n for n in os.listdir(MAT) if os.path.isdir(f"{MAT}/{n}"))
ids = lambda t: {int(x) for x in re.findall(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown;)", t)}  # noqa: E731


def conversations(n):
    """The project's conversations in their order, each with its notes (id, text, key, tags)."""
    c = sqlite3.connect(f"file:{STORES}/{n}/home/memory.db?mode=ro", uri=True)
    r = c.execute("SELECT o.session, m.id, m.text, m.key, m.tags, m.created_at FROM memories m JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL AND o.session IS NOT NULL ORDER BY m.created_at, m.id").fetchall()
    c.close()
    by = defaultdict(list)
    for s, *x in r:
        by[s].append(x[:4])
    return [(n, v) for v in by.values()]


def env(h):
    return {"PATH": "/usr/bin:/bin", "HOME": h, "USERPROFILE": h, "HIPPO_HOME": h + "/hippo", "CLAUDE_CONFIG_DIR": h + "/claude", "CLAUDE_PROJECT_DIR": h + "/cwd", "HF_HUB_OFFLINE": "1", "TZ": "UTC"}


def home(h, db=None):
    shutil.rmtree(h, ignore_errors=True)
    for x in ("hippo", "cwd", "claude"):
        os.makedirs(f"{h}/{x}")
    os.symlink(os.path.realpath(E["EDGE_MODELS"]), h + "/hippo/models")
    subprocess.run(["git", "init", "-q", h + "/cwd"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": h})
    if db:
        shutil.copy(db, h + "/hippo/memory.db")
    return h


def mixed(n, want, all_):
    """All conversations of `n` and of others until there are `want` notes, as they could have come: each project's in their order, else by lot."""
    r = random.Random(f"edge/{n}/{want}")
    took, have = [list(all_[n])], sum(len(v) for _, v in all_[n])
    for o in r.sample([x for x in NAMES if x != n], len(NAMES) - 1):
        took.append([])
        for c in all_[o]:
            if have >= want:
                break
            took[-1].append(c)
            have += len(c[1])
    took, out = [t for t in took if t], []
    while took:
        t = r.choices(took, [len(t) for t in took])[0]
        out.append(t.pop(0))
        took = [t for t in took if t]
    return out


def build():
    all_, jobs = {n: conversations(n) for n in NAMES}, []
    os.makedirs(W + "/st", exist_ok=True)
    marks = load(MAT, "marks.json")
    for n in NAMES:
        for want in SIZES:
            cs, h = mixed(n, want, all_), home(W + "/h")
            rows = [(k, p, *x) for k, (p, v) in enumerate(cs) for x in v]
            # 1 October to 20 December 2026, as in the test.
            at = lambda k: 1790848800 + DAY * round(80 * k / (len(cs) - 1))  # noqa: E731
            with open(h + "/notes.jsonl", "w", encoding="utf-8") as f:
                for i, (k, _, _, text, key, tags) in enumerate(rows):
                    f.write(json.dumps({"namespace": "proj", "text": text, "tags": tags, "created_at": at(k) + i}) + "\n")
            subprocess.run([BIN, "import", h + "/notes.jsonl"], cwd=h + "/cwd", env=env(h), check=True, capture_output=True)
            c = sqlite3.connect(h + "/hippo/memory.db")
            c.execute("CREATE TABLE IF NOT EXISTS memory_origin (id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT, theirs INTEGER)")
            new = {(t, a): i for i, t, a in c.execute("SELECT id, text, created_at FROM memories WHERE superseded_by IS NULL AND namespace = 'proj'")}
            now, order = {}, defaultdict(list)
            for i, (k, p, old, text, _, _) in enumerate(rows):
                x = new.get((text, at(k) + i))
                if x is None:  # said in two conversations: kept once
                    x = next((y for (t, _), y in new.items() if t == text), None)
                    assert x, text
                else:
                    c.execute("INSERT OR REPLACE INTO memory_origin (id, session, at) VALUES (?, ?, ?)", (x, f"edge/{k}", at(k)))
                    order[k].append(x)
                now[p, old] = x
            c.commit()
            c.execute("PRAGMA journal_mode=DELETE")
            c.close()
            f = f"{W}/st/{n}.{want}.db"
            shutil.copy(h + "/hippo/memory.db", f)
            tasks = []
            for t in load(MAT, n, "tasks.json"):
                m = marks.get(f"{n}/{t['id']}")
                parts = [[now[n, i] for i in p] for p in (m or {}).get("parts", ()) if p]  # none: a near miss
                if parts:
                    tasks.append((t["id"], parts, t["messages"][-1]))
            jobs.append({"id": f"{n}.{want}", "project": n, "want": want, "db": f, "notes": len(new), "order": [order[k] for k in range(len(cs))], "tasks": tasks})
    json.dump(jobs, open(W + "/jobs.json", "w"))
    print(len(jobs), "stores,", sum(len(j["tasks"]) for j in jobs), "tasks")


def hook(h, sid, event, prompt="", *more):
    p = subprocess.run([BIN, "hook", event, "--namespace", "proj", *more], cwd=h + "/cwd", env=env(h), text=True, capture_output=True, input=json.dumps({"cwd": h + "/cwd", "session_id": sid, "prompt": prompt, "source": "startup"}))
    assert p.returncode == 0, p.stderr
    return p.stdout


def hooks(h, tokens):
    """Claude Code's settings as `setup` writes them for this budget; how many hooks."""
    n = 1 + -(-int(tokens * BYTES) // (9120 - 300))
    one = lambda p: {"hooks": [{"type": "command", "command": f"{BIN} hook session-start --all-notes {tokens}" + (f" --part {p}" if p > 1 else "")}]}  # noqa: E731
    json.dump({"hooks": {"SessionStart": [one(p) for p in range(1, n + 1)]}}, open(h + "/claude/settings.json", "w"))
    return n


def start(h, sid, tokens):
    return "\n".join(hook(h, sid, "session-start", "", "--all-notes", str(tokens), *(["--part", str(p)] if p > 1 else [])) for p in range(1, hooks(h, tokens) + 1))


def run():
    assert not os.path.exists(W + "/out.json"), "one run"
    out = []
    for j in load(W, "jobs.json"):
        h = home(W + "/h", j["db"])
        whole = start(h, "whole", 24000)
        assert "notes that hold for this project" in whole, j["id"]
        res = []
        for i, parts, text in j["tasks"]:
            a = start(h, i, LIMIT)
            res.append({"id": i, "parts": parts, "start": a, "said": hook(h, i, "prompt", text)})
        out.append({**{k: j[k] for k in ("id", "project", "want", "notes", "order")}, "whole": whole, "tasks": res})
        print(j["id"], j["notes"], len(res), flush=True)
    json.dump(out, open(W + "/out.json", "w"))


has = lambda parts, seen: sum(bool(set(p) & seen) for p in parts) / len(parts)  # noqa: E731


def spread(d, n=10000):
    g, r = [v for v in d.values() if v], random.Random(1)
    v = sorted(sum(map(sum, s)) / sum(map(len, s)) for s in ([r.choice(g) for _ in g] for _ in range(n)))
    return [100 * x for x in (sum(map(sum, g)) / sum(map(len, g)), v[int(n * .025)], v[int(n * .975)])]


def newest(j, limit):
    """The newest whole conversations that fit: notes, bytes."""
    line = {int(l[1:].split(" ")[0]): len(l.encode()) + 1 for l in j["whole"].splitlines() if re.match(r"#\d+ ", l)}
    keep, used = set(), 350
    for conv in reversed(j["order"]):
        n = sum(line.get(i, 0) for i in conv) + 35
        if used + n > limit * BYTES:
            break
        keep |= set(conv)
        used += n
    return keep, used


def report():
    v, out, fit, kept = defaultdict(lambda: defaultdict(list)), {}, 0, []
    for j in load(W, "out.json"):
        size = sum(len(l.encode()) + 1 for l in j["whole"].splitlines()) / BYTES
        if any("notes that hold for this project" in t["start"] for t in j["tasks"]):
            fit += 1
            continue
        keep, used = newest(j, LIMIT)
        kept.append((len(keep), j["notes"], round(size)))
        for t in j["tasks"]:
            m, old = ids(t["said"]), any(not set(p) & keep for p in t["parts"])
            today, new = has(t["parts"], ids(t["start"]) | m), has(t["parts"], keep | m)
            for g in ("all", str(j["want"]), "left out" if old else "in view"):
                for w, x in (("today", today), ("newest", new), ("more", new - today), ("today, all parts", float(today == 1)), ("newest, all parts", float(new == 1))):
                    v[g, w][j["project"]].append(x)
    print(f"{len(kept)} stores over the limit, {fit} under it and left out; notes {min(k[1] for k in kept)} to {max(k[1] for k in kept)}, tokens {min(k[2] for k in kept)} to {max(k[2] for k in kept)}; the newest: {sum(k[0] for k in kept) / sum(k[1] for k in kept):.0%} of the notes")
    for (g, w), d in v.items():
        out[f"{g}: {w}"] = [round(x, 1) for x in spread(d)] + [sum(map(len, d.values()))]
        print(f"{g:9} {w:18} {'%.1f (%.1f to %.1f), %d' % tuple(out[f'{g}: {w}'])}")
    m = lambda g: out[f"{g}: more"]  # noqa: E731
    bars = {"1": m("all")[0] >= 5 and m("all")[1] > 0, "2": m("left out")[0] >= -5, "3": all(m(str(s))[0] >= 0 for s in SIZES if f"{s}: more" in out)}
    print({k: "held" if x else "missed" for k, x in bars.items()})
    json.dump({"stores": len(kept), "under": fit, "kept": kept, "figures": out, "bars": bars}, open(HERE + "/edge.json", "w"), indent=1)


if __name__ == "__main__":
    {"build": build, "run": run, "report": report}[sys.argv[1]]()
