"""CPU mode against model mode: the agent asks `recall`, may ask again up to three times, and answers; as eval/next16/run.py, one arm a run.

    run.py ask    SET.json FILL.jsonl --work DIR --arm NAME --bin BIN --home DIR [--stores large,small] [--reps 1] [--env N=V ...] [--llm] [--llm-usd N] [--only show]
    run.py judge  --work DIR --arms a,b [--stores large] [--judges 1]
    run.py table  --work DIR --arms a,b [--stores large]
    run.py rule   --work LARGE --small SMALL
    run.py same   --work DIR --arms cpu,a,b [--stores large]

--llm runs hippo in model mode, its calls through claude.py beside this file (cap --llm-usd). --only show stops at the first reply. A question of the
set may carry its call ("call"). Never more than three model calls at once: one project a thread. Everything asked is kept in DIR. Stdlib only.
"""
import argparse
import collections
import json
import os
import pathlib
import random
import re
import shutil
import statistics
import sys
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "several"), str(E / "also"), str(E / "ask2"), str(E / "closest"), str(E / "next16")]
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location("next16", E / "next16" / "run.py")
n16 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(n16)
n16.ThreadPoolExecutor = lambda n: ThreadPoolExecutor(min(n, 3))  # at most three model calls at once, the judges too
import calls  # noqa: E402
import several  # noqa: E402  (patient wait for the vectors)
from run import HAIKU, Claude  # noqa: E402

ours, JUDGES = several.ours, dict(n16.JUDGES)


def llm_env(a):
    """hippo's model calls, sent through claude.py."""
    w = os.path.abspath(f"{a.work}/llm.{a.arm}")
    os.makedirs(w, exist_ok=True)
    keep = {"PMODEL_WORK": w, "PMODEL_USD": str(a.llm_usd), "PMODEL_HOME": os.environ["HOME"], "PMODEL_CONFIG": os.environ["CLAUDE_CONFIG_DIR"], "PATH": os.environ["PATH"], "USER": os.environ["USER"],
            **({"PMODEL_FAIL": a.fail} if a.fail else {}), **({"PMODEL_EFFORT": a.effort} if a.effort else {}), **({"PMODEL_REPLAY": "1"} if a.replay else {})}
    json.dump(keep, open(f"{w}/env.json", "w"))
    with open(f"{w}/claude", "w") as f:
        f.write(f'#!/bin/sh\nPMODEL_ENV="{w}/env.json" exec {sys.executable} "{E}/model/claude.py" "$@"\n')
    os.chmod(f"{w}/claude", 0o755)
    return ["HIPPO_MODE=model", f"HIPPO_LLM_COMMAND={w}/claude", "HIPPO_LLM_MAX_CALLS=100000"] + ([] if any(e.startswith("HIPPO_LLM_MODEL") for e in a.env) else [f"HIPPO_LLM_MODEL={HAIKU}"])


class Paced(Claude):
    """Kept answers take the time they took when they were asked."""
    def __call__(self, *x):
        t, before = time.time(), len(self.cache)
        text = super().__call__(*x)
        if len(self.cache) == before:
            time.sleep(max(0, next(r.get("secs", 0) for r in self.cache.values() if r["text"] == text) - (time.time() - t)))
        return text


def ask(a):
    os.makedirs(a.work, exist_ok=True)
    d = json.load(open(a.data, encoding="utf-8"))
    if a.projects:
        names = sorted({q["namespace"] for q in d["queries"]})[: a.projects]
        d["queries"] = [q for q in d["queries"] if q["namespace"] in names]
    if a.only_project:
        d["queries"] = [q for q in d["queries"] if q["namespace"] == a.only_project]
    if a.first:
        d["queries"] = random.Random(3).sample(d["queries"], a.first)
    qs = d["queries"]
    more = [json.loads(x)["text"] for x in open(a.fill_file, encoding="utf-8") if x.strip()]
    random.Random(11).shuffle(more)
    more = [{"id": f"fill{i}", "text": t} for i, t in enumerate(more[:1000])]
    n16.dump({**d, "fill": [m["text"] for m in more]}, a.work, "set.json")
    text = {m["id"]: m["text"] for m in d["memories"]}
    claude, env = (Paced if a.replay else Claude)(a.work, a.max_usd), [*a.env, *(llm_env(a) if a.llm else [])]
    for store in a.stores.split(","):
        rows, ms, info = [None] * len(qs), {}, {}

        def one(ns):
            db = os.path.abspath(f"{a.db or a.work}/stores/{store}/{ns}.db")
            if not os.path.exists(db + ".done"):
                os.makedirs(os.path.dirname(db), exist_ok=True)
                for x in ("", "-wal", "-shm", "-index"):
                    pathlib.Path(db + x).unlink(missing_ok=True)
                ours.fill_store(argparse.Namespace(hippo=a.bin, home=a.home, fill="own"), {"memories": (more if store == "large" else []) + d["memories"]}, ns, db)
                s = ours.Server(a.bin, a.home, db, ns)
                s.call("recall", query="warm up")
                s.close()
                open(db + ".done", "w").close()
            s = ours.Server(a.bin, a.home, db, ns, env)
            tool = {k: s.tools["recall"][k] for k in ("name", "description", "inputSchema")}
            info.update(server=s.info, tool=tool)

            def reply(c, q):
                c = {**c, "k": a.k} if a.k else c
                t = time.perf_counter()
                r = calls.raw(s, "recall", c)
                if r is None:
                    c = {"query": c.get("query") or q["q"]}
                    r = calls.raw(s, "recall", c) or "error"
                ms.setdefault(ns, []).append(1e3 * (time.perf_counter() - t))
                return c, re.sub(r"2026-12-(2[3-9]|3\d)", lambda m: "2026-12-22" if m.group(0) in a.saved else m.group(0), r)
            shown = lambda c, r: f"<tool_call>{json.dumps(c)}</tool_call>\n<tool_result>\n{r}\n</tool_result>\n\n"
            reply({"query": "tea or coffee"} if not a.llm else {"query": "@1"}, {"q": ""})  # the models are loaded now
            if a.settle:  # until all three encoders are read in: before, the first reply may come from fewer
                time.sleep(a.settle)
                reply({"query": "tea or coffee"} if not a.llm else {"query": "@1"}, {"q": ""})
            ms[ns].clear()
            for n, q in enumerate(qs):
                if q["namespace"] != ns:
                    continue
                c, r = reply(q.get("call") or calls.write(claude, HAIKU, tool, q)[0], q)
                rows[n] = []
                for rep in range(0 if a.only == "show" else a.reps):
                    w = {"calls": [c], "seen": [r], "ans": None}
                    body = f"User: {q['q']}\n\n" + shown(c, r)
                    for turn in range(n16.AGAIN + 1):
                        last = turn == n16.AGAIN
                        t = claude(HAIKU, n16.READ % (json.dumps(tool), n16.ONCE if last else n16.MORE), body, rep)
                        m, c2 = re.match(r"^\W*(?:json)?\s*\{.*\}\W*$", t, re.S), None
                        if m and not last:
                            try:
                                c2 = json.loads(re.search(r"\{.*\}", t, re.S).group(0))
                                c2 = c2.get("arguments", c2)
                            except ValueError:
                                c2 = None
                        if not isinstance(c2, dict) or not isinstance(c2.get("query"), str):
                            w["ans"] = t
                            break
                        c2, r2 = reply(c2, q)
                        w["calls"].append(c2)
                        w["seen"].append(r2)
                        body += shown(c2, r2)
                    rows[n].append(w)
                if a.only == "show":
                    rows[n] = [{"calls": [c], "seen": [r], "ans": ""}]
            s.close()
            print(f"{store} {a.arm} {ns}: ${claude.spent():.2f}", flush=True)
        with ThreadPoolExecutor(3) as ex:
            list(ex.map(one, sorted({q["namespace"] for q in qs})))
        every = [x for v in ms.values() for x in v]
        n16.dump({**info, "rows": rows, "ms": every}, a.work, f"{store}.{a.arm}.json")
        k = collections.defaultdict(list)
        for q, r in zip(qs, rows):
            if q["expected"]:
                k[q["kind"]].append(all(text[e] in r[0]["seen"][0] for e in q["expected"]))
        tok = [len(r[0]["seen"][0]) / 4 for r in rows]
        print(f"{store} {a.arm}: all memories in the first reply", {x: f"{sum(v)}/{len(v)}" for x, v in k.items()}, f"tokens {statistics.mean(tok):.0f} (answerable "
              f"{statistics.mean(t for t, q in zip(tok, qs) if q['expected']):.0f}); recall median {statistics.median(every):.0f} ms, 95th {sorted(every)[int(.95 * len(every))]:.0f}")
    if a.llm and not a.fail:
        c = [r for r in map(json.loads, open(f"{a.work}/llm.{a.arm}/calls.jsonl", encoding="utf-8")) if "secs" in r]
        u = lambda r, *ks: sum(r["usage"].get(k, 0) or 0 for k in ks)
        into = [u(r, "input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens") for r in c]
        print(f"model: {len(c)} calls, ${sum(r['usd'] for r in c):.2f}, a call: {statistics.mean(into):.0f} tokens in, {statistics.mean(u(r, 'output_tokens') for r in c):.0f} out, "
              f"median {statistics.median(r['secs'] for r in c):.1f} s, 95th {sorted(r['secs'] for r in c)[int(.95 * len(c))]:.1f} s")


def judge(a):
    n16.ARMS, n16.STORES = a.arms.split(","), a.stores.split(",")
    if a.judges == 1:  # development: Haiku's labels alone
        class Once(Claude):
            def __call__(self, model, *x):
                return super().__call__(HAIKU, *x)
        n16.Claude = Once
    n16.judge(a)


def labels(qs, haiku=False):
    """Where the two judges differ, Sonnet's label (the second)."""
    return {q["n"]: [p or (x if haiku or y == "?" else y) for p, x, y in zip(q["plain"], *q["labels"].values())] for q in qs}


def table(a):
    qs = n16.load(a.work, "answers.json")
    lab = labels(qs)
    arms, kinds = a.arms.split(","), {k: [q for q in qs if q["kind"] == k] for k in ("several", "plain", "reworded", "personal", "nearmiss", "wrongstore", "offtopic")}
    kinds = {"answerable": [q for q in qs if q["exp"]], "unanswerable": [q for q in qs if not q["exp"]], **kinds}

    def share(q, s, arm, x):
        r = q["rows"][f"{s}|{arm}"]
        return sum(lab[q["n"]][q["order"].index(" ".join(w["ans"].split()))] == x for w in r) / len(r)
    for s in a.stores.split(","):
        print(f"\n{s}\n| questions | n | arm | right | part | don't know | wrong | all seen | calls | first reply | all replies | right against {arms[0]} |\n|---|---:|---|" + "---:|" * 9)
        for k, part in kinds.items():
            for arm in arms if part else []:
                w = [w for q in part for w in q["rows"][f"{s}|{arm}"]]
                v = [100 * sum(share(q, s, arm, x) for q in part) / len(part) for x in "RPDW"]
                full = 100 * statistics.mean(x["has"] == len(q["exp"]) for q in part for x in q["rows"][f"{s}|{arm}"])
                r = n16.paired([share(q, s, arm, "R") - share(q, s, arms[0], "R") for q in part], [q["group"] for q in part]) if arm != arms[0] else None
                print(f"| {k} | {len(part)} | {arm} | " + " | ".join(f"{x:.1f}" for x in v) + f" | {full:.0f} | {statistics.mean(x['calls'] for x in w):.2f} | {statistics.mean(x['first'] for x in w) / 4:.0f} "
                      f"| {statistics.mean(x['all'] for x in w) / 4:.0f} | " + (f"{100 * r[0]:+.1f} ({100 * r[2]:+.1f} to {100 * r[3]:+.1f}), p = {r[1]:.2g}" if r else "") + " |")


def rule(a):
    """Points 1 to 10 of README.md. --work is the large run, --small the small one; both arms are "cpu" and "model"."""
    ok = []

    def say(n, t, held):
        ok.append(held)
        print(f"{n}. {t}: {'holds' if held else 'FAILS'}")

    unasked = {int(n) for n in (a.unasked or "").split(",") if n}

    def diff(qs, lab, s, x, part):
        def share(q, arm):
            if s == "large" and arm == "model" and q["n"] in unasked:  # never put to model mode
                return float(x == a.count_as)
            r = q["rows"][f"{s}|{arm}"]
            return sum(lab[q["n"]][q["order"].index(" ".join(w["ans"].split()))] == x for w in r) / len(r)
        d, p, lo, hi = n16.paired([share(q, "model") - share(q, "cpu") for q in part], [q["group"] for q in part])
        return 100 * d, p, 100 * lo, 100 * hi
    rng = lambda r: f"{r[0]:+.1f} ({r[2]:+.1f} to {r[3]:+.1f}), p = {r[1]:.2g}"  # noqa: E731
    big, small = n16.load(a.work, "answers.json"), n16.load(a.small, "answers.json")
    B, S, yes, no = labels(big), labels(small), lambda qs: [q for q in qs if q["exp"]], lambda qs: [q for q in qs if not q["exp"]]
    r = diff(big, B, "large", "R", yes(big))
    say(1, f"large, answerable, right {rng(r)}", r[0] >= 4 and r[1] < 0.05)
    r = diff(big, B, "large", "R", [q for q in big if q["kind"] == "several"])
    say(2, f"large, several, right {rng(r)}", r[0] >= 8 and r[1] < 0.05)
    r = diff(big, B, "large", "R", [q for q in yes(big) if q["kind"] != "several"])
    say(3, f"large, one memory, right {rng(r)}", r[0] >= -1 and r[2] > -4)
    r = diff(small, S, "small", "R", yes(small))
    say(4, f"small, answerable, right {rng(r)}", r[0] >= -1 and r[2] > -5)
    for qs, lab, s in ((big, B, "large"), (small, S, "small")):
        r = diff(qs, lab, s, "W", yes(qs))
        say(5, f"{s}, answerable, wrong {rng(r)}", r[0] <= 1)
        r = diff(qs, lab, s, "W", no(qs))
        say(6, f"{s}, unanswerable, wrong {rng(r)}", r[0] <= 1 and (s == "small" or r[3] <= 3))
    r = diff(big, labels(big, True), "large", "R", yes(big))
    say(7, f"Haiku's labels alone, large, answerable, right {rng(r)}", r[0] >= 2)
    for qs, s in ((big, "large"), (small, "small")):
        x, y = (statistics.mean(w["all"] / 4 for q in qs for w in q["rows"][f"{s}|{arm}"]) for arm in ("cpu", "model"))
        say(8, f"{s}, tokens of all replies {x:.0f} and {y:.0f}", y <= x)
    ms = sorted(n16.load(a.work, "large.model.json")["ms"])
    x, y = statistics.median(ms) / 1e3, ms[int(.95 * len(ms))] / 1e3
    say(9, f"large, a recall takes {x:.1f} s at the median, {y:.1f} s at the 95th percentile", x <= 6 and y <= 12)
    c = [json.loads(x) for x in open(f"{a.work}/llm.model/calls.jsonl", encoding="utf-8")]
    t = sum(sum(r["usage"].get(k, 0) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")) for r in c)
    n, usd = len(ms), sum(r["usd"] for r in c)
    say(10, f"a recall takes {len(c) / n:.2f} calls, {t / n:.0f} tokens, ${usd / n:.4f}", len(c) <= 2 * n and t <= 8000 * n and usd <= .002 * n)
    print("POINTS 1 TO 10 HOLD" if all(ok) else "FAILS")


def same(a):
    """Points 11 and 12: whether the first replies of the arms in --arms are those of the first one, byte for byte, and how long they took."""
    first, *rest = a.arms.split(",")
    for s in a.stores.split(","):
        x = n16.load(a.work, f"{s}.{first}.json")["rows"]
        for arm in rest:
            o = n16.load(a.work, f"{s}.{arm}.json")
            both = [(p[0]["seen"][0], q[0]["seen"][0]) for p, q in zip(x, o["rows"])]
            print(f"{s} {arm}: {sum(p == q for p, q in both)} of {len(both)} replies the same as {first}'s; longest {sorted(round(m / 1e3, 1) for m in o['ms'])[-7:]} s, median {statistics.median(o['ms']):.0f} ms")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["ask", "judge", "table", "rule", "same"])
    ap.add_argument("data", nargs="?")
    ap.add_argument("fill_file", nargs="?")
    ap.add_argument("--work", required=True)
    ap.add_argument("--arm")
    ap.add_argument("--arms")
    ap.add_argument("--stores", default="large")
    ap.add_argument("--bin")
    ap.add_argument("--small")
    ap.add_argument("--unasked", help="rule: numbers of questions of the large store that model mode was never asked")
    ap.add_argument("--count-as", choices=["W", "D"], default="W", help="what those count as")
    ap.add_argument("--projects", type=int, help="only the questions of the first so many projects by name")
    ap.add_argument("--only-project")
    ap.add_argument("--first", type=int, help="only so many questions")
    ap.add_argument("--db", help="stores of another run")
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--reps", type=int, default=1)
    ap.add_argument("--judges", type=int, default=2)
    ap.add_argument("--env", action="append", default=[])
    ap.add_argument("--llm", action="store_true")
    ap.add_argument("--fail", choices=["error", "slow", "garbage", "dump"])
    ap.add_argument("--settle", type=float, default=0, help="seconds to wait before a server's first question")
    ap.add_argument("--replay", action="store_true", help="what was asked before takes as long again")
    ap.add_argument("--effort", help="of hippo's model calls")
    ap.add_argument("--llm-usd", type=float, default=1)
    ap.add_argument("--only", choices=["show"])
    ap.add_argument("--k", type=int, help="put this k in every call")
    ap.add_argument("--saved", default=",".join(time.strftime("%Y-%m-%d", time.gmtime(time.time() + 86400 * i)) for i in range(-1, 3)))
    ap.add_argument("--max-usd", type=float, default=5)
    a = ap.parse_args()
    {"ask": ask, "judge": judge, "table": table, "rule": rule, "same": same}[a.do](a)


if __name__ == "__main__":
    main()
