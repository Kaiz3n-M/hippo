"""The bars of PLAN.md on the build itself: every recorded `recall` asked again of eval/scale's stores, with the switch off and on.

  built.py run [SIZE ...]       REACH_* as in replay.py; REACH_OLD: the released program; writes KEEP/built.jsonl (goes on where it stopped)
  built.py report [json OUT]
  built.py same OTHER           replies of REACH_OUT against those of another file: old, off and on
  built.py hooks [SIZE]         what the start and prompt hooks print for the first message of every task, 0.34.0, off and on
  built.py time [SIZE]          three servers, REACH_OLD, off and on, the recorded wide calls by turns; the threads a user has
One server at a time. Every recorded session begins with the session start hook, so the server knows from its receipts what was seen."""
import json
import os
import random
import re
import sqlite3
import statistics
import sys
import time
from collections import Counter, defaultdict

E, ARGS = os.environ, sys.argv[1:]
KINDS = ("near", "none", "hard")
ARMS = {"old": None, "off": {}, "on": {"HIPPO_WIDE_RECALL": "on"}, "wordings": {"HIPPO_WIDE_RECALL": "wordings"}, "conversation": {"HIPPO_WIDE_RECALL": "conversation"}}
OUT = E.get("REACH_OUT", E["REACH_KEEP"] + "/built.jsonl")
load = lambda: [json.loads(l) for l in open(OUT, encoding="utf-8")] if os.path.exists(OUT) else []  # noqa: E731


def run(sizes):
    sys.argv[1:] = ["none"]
    import importlib.util

    import replay as P
    sys.path.insert(0, E["REACH_SCALE"])
    spec = importlib.util.spec_from_file_location("scale", E["REACH_SCALE"] + "/scale.py")
    S = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(S)
    R, K, base = P.R, P.K, P.R.env
    rows = []
    for f in ("scale", "models3", "models", "pilot", "heading"):
        rows += [(f, x) for x in map(json.loads, open(f"{K}/{f}.jsonl", encoding="utf-8")) if any(a.get("query") for a, _ in x.get("recalled") or []) and not x["broken"]]
    done = {(r["size"], r["arm"]) for r in load() if r.get("last")}
    for size in sizes:
        keep = {x[2] for x in S.notes(size)}
        for arm, more in ARMS.items():
            if arm not in E.get("REACH_ARMS", ",".join(ARMS)).split(","):
                continue
            if (size, arm) in done:
                continue
            exe = E["REACH_OLD"] if arm == "old" else E["REACH_BIN"]
            R.env = lambda h, _m=more or {}, **kw: base(h, **kw, **_m)
            R.E["BLIND_BIN"] = exe
            h = R.home(f"built-{size}-{arm}")
            R.copy(K + "/master.db", h + "/hippo/memory.db")
            c = sqlite3.connect(h + "/hippo/memory.db")
            c.executemany("DELETE FROM memories WHERE id = ?", [(i,) for i, t in c.execute("SELECT id, text FROM memories").fetchall() if t not in keep])
            c.execute("UPDATE memories SET namespace = ?", (R.NS,))
            c.commit()
            of = {t: i for i, t in c.execute("SELECT id, text FROM memories")}
            c.close()
            R.hook(exe, h, "session-start", "s")
            s, t0 = R.Server(h).ready(), time.time()
            with open(OUT, "a", encoding="utf-8") as o:
                for k, (f, x) in enumerate(rows):
                    R.hook(exe, h, "session-start", "s")
                    n, i, calls = x["project"], x["task"], []
                    text = {j: t for j, _, t in P.STORED[n]["all"]}
                    parts = P.MARKS.get(f"{n}/{i}", {"parts": []})["parts"] if i not in KINDS else []
                    for a, was in x["recalled"]:
                        if not a.get("query"):
                            calls.append({"had": P.ids(was.replace("\\n", "\n")) if f == "scale" else []})
                            continue
                        t = time.perf_counter()
                        r = s.call("tools/call", {"name": "recall", "arguments": a})
                        calls.append({"ids": P.ids(r), "ms": round(1e3 * (time.perf_counter() - t), 1), "reply": r, "k": a.get("k"), "also": len(a.get("also") or [])})
                    seen = [int(z) for z in re.findall(r"#(\d+) ", x["start"] + " ".join(x["prompts"]) + x["look"])] if f == "scale" else []
                    o.write(json.dumps({"size": size, "arm": arm, "k": k, "from": f, "project": n, "task": i, "seen": seen, "calls": calls, "parts": [[of[text[p]] for p in ps] for ps in parts if ps], "last": k == len(rows) - 1}, ensure_ascii=False) + "\n")
            s.close()
            print(size, arm, f"{time.time() - t0:.0f} s", flush=True)


def same(other):
    at = lambda f: {(r["size"], r["arm"], r["k"]): r["calls"] for r in map(json.loads, open(f, encoding="utf-8"))}  # noqa: E731
    new, was = at(OUT), at(other)
    for arm, by, name in (("off", new, "old"), ("on", was, "on"), ("off", was, "off")):
        pairs = [(k, c, d) for k, cs in new.items() if k[1] == arm for c, d in zip(cs, by[k[0], name, k[2]]) if "reply" in c]
        diff = [(k, c["reply"], d["reply"]) for k, c, d in pairs if c["reply"] != d["reply"]]
        print(f"{arm} against {name} of {'this file' if by is new else 'the other'}: {len(pairs) - len(diff)} of {len(pairs)} replies the same")
        for k, a, b in diff:
            print(k, "\n--- new\n" + a + "\n--- was\n" + b)


def hooks(size):
    sys.argv[1:] = ["none"]
    import replay as P
    R, base, out = P.R, P.R.env, defaultdict(list)
    small = os.path.dirname(os.path.abspath(__file__)) + "/../small/test/material/"
    said = [t["messages"][0] for n in sorted(P.STORED) for t in json.load(open(f"{small}{n}/tasks.json", encoding="utf-8"))]
    for arm in ("old", "off", "on"):
        R.env = lambda h, _m=ARMS[arm] or {}, **kw: base(h, **kw, **_m)
        h = f"{E['REACH_WORK']}/h/built-{size}-{arm}"
        exe = E["REACH_OLD"] if arm == "old" else E["REACH_BIN"]
        for i, m in enumerate(said):
            out[arm] += [re.sub(re.escape(h), "", R.hook(exe, h, "session-start", f"h{i}")), R.hook(exe, h, "prompt", f"h{i}", m)]
    print(f"{len(said)} messages, {size} notes, printed something: {sum(map(bool, out['old']))} of {len(out['old'])}; the same bytes as 0.34.0: off {sum(a == b for a, b in zip(out['old'], out['off']))}, on {sum(a == b for a, b in zip(out['old'], out['on']))}")


class Used:
    """CPU ms and millions of instructions a process has used so far (macOS, proc_pid_rusage)."""

    def __init__(self):
        import ctypes
        self.c, self.lib = ctypes, ctypes.CDLL("/usr/lib/libproc.dylib")
        t = (ctypes.c_uint32 * 2)()
        ctypes.CDLL(None).mach_timebase_info(t)
        self.unit = t[0] / t[1] / 1e6

    def __call__(self, pid):
        # rusage_info_v4: a uuid of 16 bytes, then 64-bit numbers; the user and system time first, the instructions 29 further.
        b = (self.c.c_uint64 * 64)()
        assert self.lib.proc_pid_rusage(pid, 4, self.c.byref(b)) == 0
        return (b[2] + b[3]) * self.unit, b[31] / 1e6


def times(size):
    sys.argv[1:] = ["none"]
    import replay as P
    R, base = P.R, P.R.env
    ss, calls, arms = {}, [], ("old", "off", "on")
    for arm in arms:
        def env(h, _a=arm, **kw):
            e = base(h, **kw, **(ARMS[_a] or {}))
            e.pop("RAYON_NUM_THREADS", None)
            return e
        R.env = env
        R.E["BLIND_BIN"] = exe = E["REACH_OLD"] if arm == "old" else E["REACH_BIN"]
        h = R.home(f"time-{arm}")
        R.copy(P.K + "/master.db", h + "/hippo/memory.db")
        c = sqlite3.connect(h + "/hippo/memory.db")
        c.execute("UPDATE memories SET namespace = ?", (R.NS,))
        c.commit()
        held = c.execute("SELECT count(*) FROM memories").fetchone()[0]
        c.close()
        assert held == size, held
        R.hook(exe, h, "session-start", "s")
        ss[arm] = R.Server(h).ready()
    for x in map(json.loads, open(P.K + "/scale.jsonl", encoding="utf-8")):
        calls += [a for a, _ in x.get("recalled") or [] if a.get("query") and (a.get("k") or 0) > 10]
    first, got, used, use = defaultdict(list), defaultdict(list), Used(), {"CPU ms": defaultdict(list), "million instructions": defaultdict(list)}
    for round_ in range(4):
        for j, a in enumerate(calls):
            turn = (j + round_) % 3
            for arm in arms[turn:] + arms[:turn]:
                before, t = used(ss[arm].p.pid), time.perf_counter()
                ss[arm].call("tools/call", {"name": "recall", "arguments": a})
                ms = 1e3 * (time.perf_counter() - t)
                # The first round warms up; it is told apart below.
                (got if round_ else first)[arm].append(ms)
                if round_:
                    for name, x, y in zip(use, before, used(ss[arm].p.pid)):
                        use[name][arm].append(y - x)
    print(f"{len(got['on'])} calls each, load after {os.getloadavg()[0]:.1f}")
    for name, v in {"wall ms": got, "wall ms, the first round": first, **use}.items():
        out = f"  {name}: " + ", ".join(f"{a} {statistics.median(v[a]):.1f} ({min(v[a]):.0f} to {max(v[a]):.0f})" for a in arms)
        for a, b in (("on", "off"), ("on", "old"), ("off", "old")):
            d = [x - y for x, y in zip(v[a], v[b])]
            q = statistics.quantiles(d)
            out += f"; {a} less {b} {statistics.median(d):+.1f} ({q[0]:+.1f} to {q[2]:+.1f})"
        print(out, flush=True)
    for s in ss.values():
        s.close()


def view(r):
    had = set(r["seen"])
    for c in r["calls"]:
        had |= set(c.get("ids") or c.get("had") or [])
    return [bool(set(p) & had) for p in r["parts"]]


def report():
    from ways import half
    at = defaultdict(dict)
    for r in load():
        at[r["size"], r["arm"]][r["k"]] = r
    sizes, out = sorted({s for s, _ in at}), []
    wide = lambda c: (c.get("k") or 0) > 10  # noqa: E731
    table = {}
    for size in sizes:
        old = at.get((size, "old"), {})
        for arm in ARMS:
            a, base = at.get((size, arm)), at.get((size, "off"))
            if not a or not base:
                continue
            t = Counter()
            for h in (None, 0, 1):
                t.clear()
                for k, r in a.items():
                    if h is not None and half(r["project"]) != h or not any(wide(c) for c in r["calls"]):
                        continue
                    v, w = view(r), view(base[k])
                    stored = "" if r["parts"] else "no "
                    for c, d in zip(r["calls"], base[k]["calls"]):
                        if wide(c):
                            t[stored + "chars"] += len(c["reply"])
                            t[stored + "before"] += len(d["reply"])
                            t["notes"] += len(c["ids"])
                            t["notes before"] += len(d["ids"])
                    if r["parts"]:
                        t["sessions"] += 1
                        t["parts"] += len(v)
                        t["view"] += sum(v)
                        t["all"] += all(v)
                        t["lost"] += sum(y and not x for x, y in zip(v, w))
                        t["won"] += sum(x and not y for x, y in zip(v, w))
                table[size, arm, h] = dict(t)
                print(f"{size:6} {arm:13} {'all' if h is None else f'half {h}'}: sessions with every part {t['all']:3d}/{t['sessions']}  parts {t['view']}/{t['parts']} -{t['lost']} +{t['won']}  notes {t['notes'] / max(1, t['notes before']) - 1:+.1%}  characters {t['chars'] / max(1, t['before']) - 1:+.1%}, nothing stored {t['no chars'] / max(1, t['no before']) - 1:+.1%}")
            short = [(c["reply"] == d["reply"]) for k, r in a.items() for c, d in zip(r["calls"], old.get(k, base[k])["calls"]) if "reply" in c and not wide(c)]
            same = [(c["reply"] == d["reply"]) for k, r in a.items() for c, d in zip(r["calls"], old.get(k, base[k])["calls"]) if "reply" in c and wide(c)]
            ms = [c["ms"] - d["ms"] for k, r in a.items() for c, d in zip(r["calls"], base[k]["calls"]) if wide(c)]
            print(f"       {'':13} the same bytes as 0.34.0: short {sum(short)}/{len(short)}, wide {sum(same)}/{len(same)}; median ms {statistics.median(c['ms'] for r in a.values() for c in r['calls'] if wide(c)):.0f}, {statistics.median(ms):+.1f} against off")
    # Bar 1: half 1, all sizes, the tasks drawn again.
    for arm in ("on", "wordings", "conversation"):
        if not all((s, arm) in at for s in sizes):
            continue
        by = defaultdict(list)
        for s in sizes:
            for k, r in at[s, arm].items():
                if half(r["project"]) == 1 and r["parts"] and any(wide(c) for c in r["calls"]):
                    by[r["project"], r["task"]].append((s, all(view(r)), all(view(at[s, "off"][k]))))
        def gain(ts):
            per = defaultdict(list)
            for t in ts:
                for s, x, y in by[t]:
                    per[s].append(x - y)
            return 100 * sum(sum(v) / len(v) for v in per.values()) / len(per)
        ts, rnd = sorted(by), random.Random(1)
        d = sorted(gain(rnd.choices(ts, k=len(ts))) for _ in range(5000))
        print(f"half 1, {arm}: {gain(ts):+.1f} points over the sizes, 95% {d[125]:+.1f} to {d[-126]:+.1f}, {len(ts)} tasks")
    if ARGS[1:2] == ["json"]:
        json.dump([{"size": s, "arm": a, "half": h, **t} for (s, a, h), t in table.items()], open(ARGS[2], "w"), indent=0)


if __name__ == "__main__":
    if ARGS[0] == "run":
        run([int(x) for x in ARGS[1:]] or [700, 2000, 5000, 10000])
    elif ARGS[0] == "same":
        same(ARGS[1])
    elif ARGS[0] == "hooks":
        hooks(int(ARGS[1]) if ARGS[1:] else 5000)
    elif ARGS[0] == "time":
        times(int(ARGS[1]) if ARGS[1:] else 10000)
    else:
        sys.argv[1:] = [E["REACH_KEEP"]]
        report()
