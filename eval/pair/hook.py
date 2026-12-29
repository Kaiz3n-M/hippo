"""What the prompt hook of two builds says to the same messages, and how long it takes.

    hook.py stores WORK --bin BIN              a store for each project of WORK/pair.json: small (its notes) and large (1,000 unrelated notes before them, --fill FILE)
    hook.py run    WORK --bin BIN --tag T      every question and message to the hook, each in a fresh copy of the store
    hook.py score  WORK --tags OLD NEW         the bars that the hook's text decides
    hook.py times  WORK --bins OLD NEW         the same questions to both by turns, on the small store and on one of 10,000 notes (--big FILE)

$HIPPO_MODELS is a folder with hippo's models. The clock is the test's (eval/hops/clock.c).
"""
import argparse
import collections
import json
import os
import pathlib
import random
import shutil
import statistics
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "hops"))
import hops  # noqa: E402


def environment(w, world, db, clock=True):
    home, lib = f"{w}/home", f"{w}/clock.dylib"
    os.makedirs(f"{home}/hippo", exist_ok=True)
    os.makedirs(f"{home}/cwd/{world}", exist_ok=True)
    if not os.path.islink(f"{home}/hippo/models"):
        os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{home}/hippo/models")
    e = {"PATH": "/usr/bin:/bin", "HOME": f"{home}/home", "HIPPO_HOME": f"{home}/hippo", "CLAUDE_CONFIG_DIR": f"{home}/claude", "HIPPO_DB": db, "HF_HUB_OFFLINE": "1", "HIPPO_NAMESPACE": world}
    if clock:
        with open(f"{w}/today", "w") as f:
            f.write(str(int(time.mktime((2026, 9, 7, 9, 0, 0, 0, 0, 0)))))
        e |= {"DYLD_INSERT_LIBRARIES": lib, "FAKE_CLOCK": f"{w}/today"}
    return e, f"{home}/cwd/{world}"


def fresh(src, to):
    for x in ("", "-wal", "-shm"):
        if os.path.exists(to + x):
            os.unlink(to + x)
    shutil.rmtree(to + "-index", ignore_errors=True)
    shutil.copyfile(src, to)


def ask(binary, e, cwd, session, prompt):
    return subprocess.run([os.path.abspath(binary), "hook", "prompt"], capture_output=True, text=True, env=e, cwd=cwd,
                          input=json.dumps({"session_id": session, "cwd": cwd, "hook_event_name": "UserPromptSubmit", "prompt": prompt})).stdout


def run(a, d):
    jobs = [(z, "question", q["id"], q["world"], q["q"]) for z in hops.SIZES for q in d["queries"]] + [(z, "message", f"m{i}", m["world"], m["q"]) for z in hops.SIZES for i, m in enumerate(d["messages"])]
    base = {(z, w): environment(a.w, w, f"{a.w}/stores/{w}-{z}.db") for z, _, _, w, _ in jobs}

    def one(j):
        z, kind, i, w, q = j
        e, cwd = base[z, w]
        own = f"{a.w}/run-{threading.get_ident()}.db"
        fresh(e["HIPPO_DB"], own)
        return f"{z}|{kind}|{i}", ask(a.bin, {**e, "HIPPO_DB": own}, cwd, f"{a.tag}{z}{i}", q)
    with ThreadPoolExecutor(4) as ex:
        out = dict(ex.map(one, jobs))
    json.dump(out, open(f"{a.w}/hook-{a.tag}.json", "w", encoding="utf-8"), indent=0, ensure_ascii=False)
    print(a.tag, len(out), "answers of the hook")


def shown(o):
    return o[o.index("<hippo-memory>"):] if "Possibly relevant memories" in o else ""


def score(a, d):
    old, new = (json.load(open(f"{a.w}/hook-{t}.json", encoding="utf-8")) for t in a.tags)
    text = {m["id"]: m["text"] for m in d["memories"]}
    has = lambda o, ids: [" ".join(text[i].split())[:60] in " ".join(shown(o).split()) for i in ids]  # noqa: E731
    share = collections.defaultdict(list)
    for z in hops.SIZES:
        for kind in ("linked", "single", "near", "none"):
            qs = [q for q in d["queries"] if q["kind"].startswith(kind)]
            x, y = ([o[f"{z}|question|{q['id']}"] for q in qs] for o in (old, new))
            line = f"{z} {kind} ({len(qs)}): speaks {sum(map(bool, map(shown, x)))} -> {sum(map(bool, map(shown, y)))}"
            if kind != "none":
                h = [(has(m, q["expected"]), has(n, q["expected"])) for q, m, n in zip(qs, x, y)]
                line += f"; all that is needed {sum(all(m) for m, _ in h)} -> {sum(all(n) for _, n in h)}; a needed note lost {sum(any(p and not r for p, r in zip(m, n)) for m, n in h)}"
                if kind == "linked":
                    d_ = [all(n) - all(m) for m, n in h]
                    lo, hi = boot(d_)
                    line += f"; {100 * statistics.mean(d_):+.1f} points ({lo:+.1f} to {hi:+.1f})"
            print(line)
            share[z, "questions"] += [(len(shown(m)), len(shown(n))) for m, n in zip(x, y)]
        share[z, "messages"] = [(len(shown(old[k])), len(shown(new[k]))) for k in old if k.startswith(f"{z}|message|")]
        said = [sum(bool(p[i]) for p in share[z, "messages"]) for i in (0, 1)]
        print(f"{z} messages ({len(share[z, 'messages'])}): speaks {said[0]} -> {said[1]}")
    more = {k: 100 * (sum(n for _, n in v) / max(1, sum(m for m, _ in v)) - 1) for k, v in share.items()}
    print("characters:", {" ".join(k): f"{v:+.1f}%" for k, v in more.items()}, f"; half questions, half messages: {statistics.mean(more.values()):+.1f}%")


def boot(v, n=10000):
    r = random.Random(1)
    m = sorted(statistics.fmean(r.choices(v, k=len(v))) for _ in range(n))
    return 100 * m[int(0.025 * n)], 100 * m[int(0.975 * n)]


def times(a, d):
    w = d["queries"][0]["world"]
    qs = [q["q"] for q in d["queries"] if q["world"] == w][:a.n]
    for name, db in (("small", f"{a.w}/stores/{w}-small.db"), ("10,000 notes", a.big)):
        if not db:
            continue
        own = f"{a.w}/time.db"
        fresh(db, own)
        e, cwd = environment(a.w, a.big_project if db == a.big else w, own, clock=False)
        got = [[], []]
        for b in a.bins:
            ask(b, e, cwd, "warm", qs[0])
        for i, q in enumerate(qs):
            t = [[], []]
            for j in range(a.reps):
                for k in ((0, 1) if (i + j) % 2 else (1, 0)):
                    s = time.perf_counter()
                    ask(a.bins[k], e, cwd, f"t{os.getpid()}-{i}-{j}-{k}", q)
                    t[k].append(1e3 * (time.perf_counter() - s))
            got = [g + [x] for g, x in zip(got, t)]
        mid, best = ([statistics.median(f(x) for x in g) for g in got] for f in (statistics.median, min))
        print(f"{name}: median {mid[0]:.1f} -> {mid[1]:.1f} ms ({100 * (mid[1] / mid[0] - 1):+.1f}%); median of the best of {a.reps}: {best[0]:.1f} -> {best[1]:.1f} ({100 * (best[1] / best[0] - 1):+.1f}%); load {os.getloadavg()[0]:.0f}", flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["stores", "run", "score", "times"])
    ap.add_argument("w", type=os.path.abspath)
    ap.add_argument("--bin")
    ap.add_argument("--tag")
    ap.add_argument("--tags", nargs=2)
    ap.add_argument("--bins", nargs=2)
    ap.add_argument("--fill", help="a material file of eval/hops: its 1,000 unrelated notes")
    ap.add_argument("--big")
    ap.add_argument("--big-project")
    ap.add_argument("-n", type=int, default=25)
    ap.add_argument("--reps", type=int, default=6)
    a = ap.parse_args()
    a.sizes = list(hops.SIZES)
    d = json.load(open(f"{a.w}/pair.json", encoding="utf-8"))
    if a.do == "stores":
        d["memories"] += [m for m in json.load(open(a.fill, encoding="utf-8"))["memories"] if m["world"] == "fill"]
        hops.stores(a, d, list(dict.fromkeys(q["world"] for q in d["queries"])))
    else:
        {"run": run, "score": score, "times": times}[a.do](a, d)


if __name__ == "__main__":
    main()
