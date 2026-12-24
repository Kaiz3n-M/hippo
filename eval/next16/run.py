"""The blind run of BLIND.md: each tool is asked by the agent, which may call it again up to three times before it answers.

    run.py ask    SET.json FILL.jsonl --work DIR --old BIN --new BIN --home DIR --theirs DIR [--fill 1000] [--max-usd N]
    run.py judge  --work DIR [--max-usd N]
    run.py hand   --work DIR      hand.json: the answers the judges split on and 40 others, no arm or store in view
    run.py report --work DIR      the tables and the eight points

Everything asked of a model is cached in DIR, so a run that stopped goes on where it was. Stdlib only.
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
sys.path[:0] = [str(E / "also"), str(E / "ask2"), str(E / "closest")]
import calls  # noqa: E402
from blind import JP, JS, JUDGES, KINDS, SEED, TODAY, digest, paired  # noqa: E402
from run import HAIKU, Claude, rule  # noqa: E402
from study import OTHERS  # noqa: E402

ARMS, STORES, REPS, AGAIN = ["0.15.1", "new", "mcp-memory-service"], ["small", "large"], 3, 3
READ = ("You are a coding assistant. You have a long-term memory of the user and their projects, reached through one tool:\n\n%s\n\n" + TODAY + "\n\n%s")
ONCE = "Reply to the user in one to three sentences."
MORE = ("Either answer the user in one to three sentences, or, if what you were shown is not enough, reply with nothing but the JSON object "
        "of another call's arguments.")
SEVERAL = ("When EXPECTED holds several facts (joined by \" + \"), the question needs all of them, and there is a fourth label:\n"
           "P = part. Nothing in the answer is wrong, but part of what was asked is missing or said to be unknown. R then needs everything that was asked; a conclusion that the facts contradict is W.\n")


def load(w, f):
    return json.load(open(os.path.join(w, f), encoding="utf-8"))


def dump(x, w, f):
    json.dump(x, open(os.path.join(w, f), "w", encoding="utf-8"), indent=0)


def patient(ours_wide):
    first = ours_wide.wait

    def wait(db):
        for _ in range(8):
            try:
                return first(db)
            except SystemExit as e:
                print(e, flush=True)
        sys.exit("no vectors")
    ours_wide.wait = wait


def tools(a):
    """How to fill and open a store of each arm."""
    wide = calls.module(E / "recall3" / "ours.py")
    wide.LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")
    patient(wide)
    import ours
    import theirs
    keyed = calls.module(E / "recall3" / "theirs.py")

    def hippo(binary):
        arg = argparse.Namespace(hippo=binary, home=a.home, fill="own")

        def fill(d, ns, at):
            os.makedirs(at)
            ours.fill_store(arg, d, ns, f"{at}/m.db")

        def start(ns, at):
            s = ours.Server(binary, a.home, f"{at}/m.db", ns)
            s.call("recall", query="warm up")
            return s
        return "recall", fill, start

    def fill(d, ns, at):
        base = os.path.join(os.path.dirname(at), "base")
        if not os.path.exists(base + ".done"):
            shutil.rmtree(base, ignore_errors=True)
            os.makedirs(base)
            s = theirs.Server(a.theirs, base)
            keyed.save(s, [m for m in d["memories"] if m["id"].startswith("fill")], "fill", "tag")
            s.close()
            open(base + ".done", "w").close()
        shutil.copytree(base, at)
        s = theirs.Server(a.theirs, at)
        keyed.save(s, [m for m in d["memories"] if not m["id"].startswith("fill") and m["namespace"] in (ns, "global")], ns, "tag")
        s.close()
    return dict(zip(ARMS, [hippo(a.old), hippo(a.new), ("memory_search", fill, lambda ns, at: theirs.Server(a.theirs, at))]))


def ask(a):
    os.makedirs(a.work, exist_ok=True)
    d = json.load(open(a.data, encoding="utf-8"))
    qs = d["queries"]
    more = [json.loads(x)["text"] for x in open(a.fill_file, encoding="utf-8") if x.strip()]
    random.Random(11).shuffle(more)
    more = [{"id": f"fill{i}", "text": t} for i, t in enumerate(more[: a.fill])]
    dump({**d, "fill": [m["text"] for m in more]}, a.work, "set.json")
    claude = Claude(a.work, a.max_usd)
    for store in STORES:
        data = {**d, "memories": (more if store == "large" else []) + d["memories"]}
        for arm, (name, fill, start) in tools(a).items():
            out = f"{store}.{arm}.json"
            if os.path.exists(os.path.join(a.work, out)):
                continue
            rows, ms, tool, info = [None] * len(qs), [], None, None
            for ns in sorted({q["namespace"] for q in qs}):
                at = os.path.join(os.path.abspath(a.work), "stores", store, arm.replace(".", "_"), ns)
                if not os.path.exists(at + ".done"):
                    shutil.rmtree(at, ignore_errors=True)
                    os.makedirs(os.path.dirname(at), exist_ok=True)
                    fill(data, ns, at)
                    open(at + ".done", "w").close()
                s = start(ns, at)
                info, tool = s.info, {k: s.tools[name][k] for k in ("name", "description", "inputSchema")}
                todo = [n for n, q in enumerate(qs) if q["namespace"] == ns]

                def reply(c, n):
                    t = time.perf_counter()
                    r = calls.raw(s, name, c)
                    if r is None:
                        c = {"query": c.get("query") or qs[n]["q"]}
                        r = calls.raw(s, name, c) or "error"
                    ms.append(1e3 * (time.perf_counter() - t))
                    # The servers run on UTC and the reader is told 22 December.
                    return c, re.sub(r"2026-12-(2[3-9]|3\d)", lambda m: "2026-12-22" if m.group(0) in a.saved else m.group(0), r)
                shown = lambda c, r: f"<tool_call>{json.dumps(c)}</tool_call>\n<tool_result>\n{r}\n</tool_result>\n\n"
                with ThreadPoolExecutor(8) as ex:
                    first = [reply(c, n) for n, (c, _) in zip(todo, list(ex.map(lambda n: calls.write(claude, HAIKU, tool, qs[n]), todo)))]
                    work = [{"n": n, "rep": rep, "text": f"User: {qs[n]['q']}\n\n" + shown(c, r), "seen": [r], "calls": [c], "ans": None}
                            for n, (c, r) in zip(todo, first) for rep in range(REPS)]
                    for turn in range(AGAIN + 1):
                        last = turn == AGAIN
                        system = READ % (json.dumps(tool), ONCE if last else MORE)
                        open_ = [w for w in work if w["ans"] is None]
                        for w, t in zip(open_, list(ex.map(lambda w: claude(HAIKU, system, w["text"], w["rep"]), open_))):
                            m = re.match(r"^\W*(?:json)?\s*\{.*\}\W*$", t, re.S)
                            c = None
                            if m and not last:
                                try:
                                    c = json.loads(re.search(r"\{.*\}", t, re.S).group(0))
                                    c = c.get("arguments", c)
                                except ValueError:
                                    c = None
                            if not isinstance(c, dict) or not isinstance(c.get("query"), str):
                                w["ans"] = t
                                continue
                            c, r = reply(c, w["n"])
                            w["calls"].append(c)
                            w["seen"].append(r)
                            w["text"] += shown(c, r)
                s.close()
                for n in todo:
                    rows[n] = [{k: w[k] for k in ("calls", "seen", "ans")} for w in work if w["n"] == n]
                print(f"{store} {arm} {ns}: ${claude.spent():.2f}", flush=True)
            dump({"server": info, "tool": tool, "rows": rows, "ms": ms}, a.work, out)
            print(f"{store} {arm}: {statistics.mean(len(w['calls']) for r in rows for w in r):.2f} calls a question, median {statistics.median(ms):.0f} ms", flush=True)
    shutil.rmtree(os.path.join(a.work, "stores"), ignore_errors=True)


def judge(a):
    d = load(a.work, "set.json")
    text = {m["id"]: m["text"] for m in d["memories"]}
    qs = [{"n": n, "q": q["q"], "kind": q["kind"], "type": KINDS.get(q["kind"], "answerable"), "group": (sorted(q["expected"]) or [f"q{n}"])[0],
           "exp": [text[e] for e in q["expected"]], "key": q.get("answer") or "", "rows": {}} for n, q in enumerate(d["queries"])]
    for store in STORES:
        for arm in ARMS:
            o = load(a.work, f"{store}.{arm}.json")
            for q in qs:
                q["rows"][f"{store}|{arm}"] = [{"ans": w["ans"], "first": len(w["seen"][0]), "all": sum(map(len, w["seen"])), "calls": len(w["calls"]),
                                               "has": sum(any(e in s for s in w["seen"]) for e in q["exp"]), "seen": w["seen"]} for w in o["rows"][q["n"]]]
    claude, todo = Claude(a.work, a.max_usd), {}
    for q in qs:
        every = {" ".join(w["ans"].split()) for r in q["rows"].values() for w in r}
        q["order"] = sorted(every, key=lambda t: digest(SEED, q["n"], t))
        q["plain"] = [rule({"ans": t, "type": q["type"], "exp": q["exp"], "reply": ""}) for t in q["order"]]
        shown = "\n".join({s for r in q["rows"].values() for w in r for s in w["seen"]})
        q["facts"] = sorted({t for t in [*text.values(), *d["fill"]] if t in shown}, key=lambda t: digest(q["n"], t))
        for r in q["rows"].values():
            for w in r:
                del w["seen"]
        ts = [t for t, l in zip(q["order"], q["plain"]) if not l]
        if ts:
            todo[q["n"]] = (f"{JP}{SEVERAL if len(q['exp']) > 1 else ''}{OTHERS}\n{TODAY}\n\nQUESTION: {q['q']}\nEXPECTED: {' + '.join(q['exp']) or 'NONE'}\n"
                            + (f"ANSWER KEY: {q['key']}\n" if q["key"] else "") + "FACTS:\n" + "".join(f"- {f}\n" for f in q["facts"])
                            + "\nANSWERS:\n" + "".join(f"[{i}] {t[:900]}\n" for i, t in enumerate(ts, 1)) + '\nReply with one line per answer, "<number> <label>", nothing else.')
        q["labels"] = {}
    doubtful = lambda l, q: "W" in l or "?" in l or len(set(l)) > 1 or (not q["exp"] and q["type"] != "off-topic" and "R" in l)
    first, second = JUDGES
    for name, model in JUDGES.items():
        want = [q for q in qs if q["n"] in todo and (name == first or doubtful(q["labels"][first], q))]
        if name == second:
            rest = [q for q in qs if q["n"] in todo and q not in want]
            want += random.Random(SEED).sample(rest, min(15, len(rest)))
        with ThreadPoolExecutor(8) as ex:
            got = dict(zip([q["n"] for q in want], ex.map(lambda q: claude(model, JS, todo[q["n"]], 0, "low"), want)))
        for q in qs:
            if q["n"] not in got:
                q["labels"][name] = q["labels"].get(first) or list(q["plain"])
                continue
            g, i = dict(re.findall(r"^\W*(\d+)\W+([RDWP])\b", got[q["n"]], re.M)), iter(range(1, len(q["order"]) + 1))
            q["labels"][name] = [l or g.get(str(next(i)), "?") for l in q["plain"]]
        print(f"{name}: {len(want)} questions, ${claude.spent():.2f}", flush=True)
    dump(qs, a.work, "answers.json")


def hand(a):
    split, agreed = [], []
    for q in load(a.work, "answers.json"):
        for t, plain, x, y in zip(q["order"], q["plain"], *q["labels"].values()):
            if not plain:
                (agreed if x == y != "?" else split).append({"id": digest(q["n"], t), "q": q["q"], "kind": q["type"], "exp": q["exp"], "key": q["key"],
                                                             "facts": q["facts"], "answer": t, "label": ""})
    r = random.Random(SEED)
    items = split + r.sample(agreed, min(40, len(agreed)))
    r.shuffle(items)
    dump(items, a.work, "hand.json")
    print(f"{len(items)} answers to label ({len(split)} the judges split on)")


def report(a):
    qs, mine = load(a.work, "answers.json"), {}
    if os.path.exists(os.path.join(a.work, "hand.json")):
        mine = {i["id"]: i["label"] for i in load(a.work, "hand.json")}
    assert all(l in list("RDWP") for l in mine.values()), "hand.json has answers without a label"
    first, second = JUDGES
    lab = {n: {q["n"]: q["labels"][n] for q in qs} for n in JUDGES}
    lab["both"] = {q["n"]: [p or (x if x == y != "?" else mine.get(digest(q["n"], t), "?")) for t, p, x, y in zip(q["order"], q["plain"], *q["labels"].values())] for q in qs}
    c = collections.Counter()
    for q in qs:
        for t, p, x, y in zip(q["order"], q["plain"], *q["labels"].values()):
            h = mine.get(digest(q["n"], t))
            c["different answers"] += not p
            c["split"] += not p and x != y
            c["agreed, checked"] += bool(not p and x == y and h)
            c["agreed, confirmed"] += bool(not p and x == y == h)
            c["not settled"] += not p and (x != y or x == "?") and not h
    print(dict(c))
    kinds = {"several": [q for q in qs if q["kind"] == "several"], "one memory": [q for q in qs if q["exp"] and q["kind"] != "several"],
             "about the user": [q for q in qs if q["kind"] == "personal"], "answerable": [q for q in qs if q["exp"]], "unanswerable": [q for q in qs if not q["exp"]]}
    kinds.update({k: [q for q in qs if q["kind"] == k] for k in ("plain", "reworded", "nearmiss", "wrongstore", "offtopic")})

    def share(l, q, store, arm, x):
        r = q["rows"][f"{store}|{arm}"]
        return sum(l[q["n"]][q["order"].index(" ".join(w["ans"].split()))] == x for w in r) / len(r)
    for store in STORES:
        print(f"\n## {store}\n\n| questions | n | arm | right | part | don't know | wrong | all memories seen | calls | first reply | all replies |\n|---|---:|---|" + "---:|" * 8)
        for k, part in kinds.items():
            for arm in ARMS if part else []:
                w = [w for q in part for w in q["rows"][f"{store}|{arm}"]]
                v = [100 * sum(share(lab["both"], q, store, arm, x) for q in part) / len(part) for x in "RPDW"]
                full = 100 * statistics.mean(w["has"] == len(q["exp"]) for q in part for w in q["rows"][f"{store}|{arm}"])
                print(f"| {k} | {len(part)} | {arm} | " + " | ".join(f"{x:.1f}%" for x in v) + f" | {full:.0f}% | {statistics.mean(x['calls'] for x in w):.2f} "
                      f"| {statistics.mean(x['first'] for x in w) / 4:.0f} | {statistics.mean(x['all'] for x in w) / 4:.0f} |")

    def diff(l, store, x, part, y=ARMS[0], z=ARMS[1]):
        d, p, lo, hi = paired([share(l, q, store, z, x) - share(l, q, store, y, x) for q in part], [q["group"] for q in part])
        return 100 * d, p, 100 * lo, 100 * hi
    rng, ok = lambda r: f"{r[0]:+.1f} ({r[2]:+.1f} to {r[3]:+.1f}), p = {r[1]:.2g}", []

    def say(n, t, held):
        ok.append(held)
        print(f"{n}. {t}: {'holds' if held else 'FAILS'}")
    both = lab["both"]
    print("\n## The rule, against 0.15.1\n")
    r = diff(both, "large", "R", kinds["several"])
    say(1, f"several, large, right {rng(r)}", r[0] >= 5 and r[1] < 0.05)
    r = diff(both, "small", "R", kinds["several"])
    say(2, f"several, small, right {rng(r)}", r[2] > -3)
    for s in STORES:
        r = diff(both, s, "R", kinds["one memory"])
        say(3, f"one memory, {s}, right {rng(r)}", r[0] >= -1 and r[2] > (-3 if s == "small" else -4))
    for s in STORES:
        r = diff(both, s, "W", kinds["unanswerable"])
        say(4, f"unanswerable, {s}, wrong {rng(r)}", r[0] <= 1 and r[3] <= 2)
    for s in STORES:
        r = diff(both, s, "W", kinds["answerable"])
        say(5, f"answerable, {s}, wrong {rng(r)}", r[0] <= 1)
    for s in STORES:
        r = diff(both, s, "R", kinds["about the user"])
        say(6, f"about the user, {s}, right {rng(r)}", r[0] >= -2)
    for n in JUDGES:
        x, y = diff(lab[n], "large", "R", kinds["several"])[0], [diff(lab[n], s, "R", kinds["one memory"])[0] for s in STORES]
        say(7, f"{n} alone: several, large {x:+.1f}; one memory {y[0]:+.1f} small, {y[1]:+.1f} large", x >= 3 and min(y) >= -2)
    for s in STORES:
        f = lambda arm, k: sum(w[k] for q in qs for w in q["rows"][f"{s}|{arm}"])
        x, y = (100 * (f(ARMS[1], k) / f(ARMS[0], k) - 1) for k in ("first", "all"))
        say(8, f"tokens, {s}: first reply {x:+.1f}%, all replies {y:+.1f}%", x <= 3 and y <= 10)
    print("ALL HOLD" if all(ok) else "FAILS")
    print("\n## Against mcp-memory-service, right\n")
    for s, m in zip(STORES, (7.5, 10)):
        for k in ("answerable", "several", "one memory", "about the user"):
            r = diff(both, s, "R", kinds[k], ARMS[2])
            print(f"{s}, {k}: {rng(r)}: " + ("ahead" if r[1] < 0.05 and r[0] > 0 else "behind" if r[1] < 0.05 else "level" if max(-r[2], r[3]) <= m else "no difference shown"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["ask", "judge", "hand", "report"])
    ap.add_argument("data", nargs="?")
    ap.add_argument("fill_file", nargs="?")
    ap.add_argument("--work", required=True)
    for x in ("--old", "--new"):
        ap.add_argument(x)
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--theirs", type=os.path.abspath)
    ap.add_argument("--fill", type=int, default=1000)
    ap.add_argument("--saved", default=",".join(time.strftime("%Y-%m-%d", time.gmtime(time.time() + 86400 * i)) for i in range(-1, 3)), help="the UTC days of the run")
    ap.add_argument("--max-usd", type=float, default=5)
    a = ap.parse_args()
    globals()[a.do](a)


if __name__ == "__main__":
    main()
