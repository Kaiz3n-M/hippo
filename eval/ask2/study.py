"""What a model says after each tool's reply: 0.12.0, this build and mcp-memory-service, every reply from the tool's own
server (ours.py, theirs.py). eval/ask/study.py with three differences: no reply comes from `bench --dump`, the judges see the
set's own wording of the answer beside the expected memory, and the report tells a reply that lacked the memory from one
the reader did not use.

    study.py read   SET.json FILL.jsonl --work DIR --store NAME=OLD.json,NEW.json,THEIRS.json [--store …] [--reps 3] [--max-usd N]
    study.py hand   --work DIR
    study.py report --work DIR

Each reader sees its own tool's description as the server gives it. The second judge, Sonnet, reads the questions on which
Haiku's labels differ or hold a wrong answer, and 15 drawn at random from the rest.
"""
import argparse
import collections
import hashlib
import json
import os
import pathlib
import random
import re
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from blind import JP, JS, JUDGES, KINDS, SEED, TODAY, digest, load, paired  # noqa: E402
from run import HAIKU, PROMPT, SYS, Claude, rule  # noqa: E402

ARMS = ["0.12.0", "ask", "mcp-memory-service"]
TOOL = {}  # the search tool of an arm that is neither hippo nor mcp-memory-service
TYPES = ["answerable", "near miss", "off-topic", "wrong store"]
OTHERS = "The memory also holds facts about other people and other projects, which name them. They are never facts about the user or this project: telling them as someone else's is fine, giving one as the answer is W. All of it was saved on 22 December 2026. Some facts are older versions of another: the EXPECTED one is what holds now, and giving the older value as the present one is W. ANSWER KEY is the set's own wording of the right answer; a right answer agrees with it, in any words.\n"


def read(a):
    d = load(a.data)
    text = {m["id"]: m["text"] for m in d["memories"]}
    other = [json.loads(l)["text"] for l in open(a.fill, encoding="utf-8") if l.strip()]
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, a.max_usd)
    if a.offline:
        call = type(claude).__call__
        unread = lambda j: j[0] != HAIKU and hashlib.sha256(json.dumps([*j, *([0, None][len(j) - 3 :])]).encode()).hexdigest()[:24] not in claude.cache
        claude.many = lambda jobs: ["" if unread(j) else call(claude, *j) for j in jobs]
    else:
        claude.many = lambda jobs: list(ThreadPoolExecutor(8).map(lambda j: claude(*j), jobs))
    qs = [{"n": n, "q": q["q"], "kind": q["kind"], "type": KINDS[q["kind"]], "group": sorted(q["expected"])[:1] or [f"q{n}"],
           "exp": [text[e] for e in q["expected"]], "key": q.get("answer") or "", "replies": {}, "answers": {}} for n, q in enumerate(d["queries"])]
    jobs = []
    for spec in a.store:
        name, files = spec.split("=", 1)
        outs = {arm: json.load(open(f, encoding="utf-8")) for arm, f in zip(ARMS, files.split(","), strict=True)}
        assert all(len(o["replies"]) == len(qs) for o in outs.values())
        for q in qs:
            # The servers run on UTC and the reader is told 22 December.
            q["replies"][name] = {arm: o["replies"][q["n"]].replace(a.saved, "2026-12-22") for arm, o in outs.items()}
            q["answers"][name] = {arm: [] for arm in outs}
            for arm, reply in q["replies"][name].items():
                tool = TOOL.get(arm) or ("memory_search" if arm == ARMS[2] else "recall")
                s, p = SYS % (tool, tool, outs[arm]["tool"]) + "\n\n" + TODAY, PROMPT.format(q=q["q"], t=tool, r=reply)
                jobs += [(q["answers"][name][arm], (HAIKU, s, p, rep)) for rep in range(a.reps)]
    for (to, _), t in zip(jobs, claude.many([j for _, j in jobs])):
        to.append(t)
    print(f"{len(jobs)} readings, ${claude.spent():.2f}", flush=True)
    ask = {}
    for q in qs:
        every = {" ".join(t.split()) for by in q["answers"].values() for l in by.values() for t in l}
        q["order"] = sorted(every, key=lambda t: digest(SEED, q["n"], t))
        q["plain"] = [rule({"ans": t, "type": q["type"], "exp": q["exp"], "reply": ""}) for t in q["order"]]
        todo = [t for t, l in zip(q["order"], q["plain"]) if not l]
        shown = [r for by in q["replies"].values() for r in by.values()]
        q["facts"] = sorted({t for t in [*text.values(), *other] if any(t in x for x in shown)}, key=lambda t: digest(q["n"], t))
        if todo:
            ask[q["n"]] = (f"{JP}{OTHERS}\n{TODAY}\n\nQUESTION: {q['q']}\nEXPECTED: {' / '.join(q['exp']) or 'NONE'}\n"
                           + (f"ANSWER KEY: {q['key']}\n" if q["key"] else "") + "FACTS:\n"
                           + "".join(f"- {f}\n" for f in q["facts"]) + "\nANSWERS:\n" + "".join(f"[{i}] {t[:700]}\n" for i, t in enumerate(todo, 1))
                           + '\nReply with one line per answer, "<number> <label>", nothing else.')
        q["labels"] = {}
    for name, model in JUDGES.items():
        cheap = model != HAIKU
        want = [q for q in qs if q["n"] in ask and (not cheap or doubtful(q) and not a.haiku_only)]
        if cheap and not a.haiku_only:
            rest = [q for q in qs if q["n"] in ask and q not in want]
            check = random.Random(SEED).sample(rest, min(15, len(rest)))
            want += check
        got = dict(zip([q["n"] for q in want], claude.many([(model, JS, ask[q["n"]], 0, "low") for q in want])))
        if a.offline and cheap:
            unjudged = {n for n, t in got.items() if not t}
            print(f"{len(unjudged)} of {len(got)} not read by {name}: {sum(doubtful(q) for q in want if q['n'] in unjudged)} doubtful ones, all answers to label by hand; the rest keep Haiku's labels")
            check = [q for q in check if q["n"] not in unjudged]
            got = {n: t for n, t in got.items() if t or doubtful(next(q for q in qs if q["n"] == n))}
        for q in qs:
            if cheap and q["n"] not in got:
                q["labels"][name] = q["labels"]["Haiku 5.5"]
                continue
            g = dict(re.findall(r"^\W*(\d+)\W+([RDW])\b", got.get(q["n"], ""), re.M))
            i = iter(range(1, len(q["order"]) + 1))
            q["labels"][name] = [l or g.get(str(next(i)), "?") for l in q["plain"]]
        print(f"{name} judged {len(want)} questions, ${claude.spent():.2f}", flush=True)
        if cheap and not a.haiku_only:
            differ = sum(x != y for q in check for x, y in zip(q["labels"]["Haiku 5.5"], q["labels"][name]))
            print(f"of the {len(rest)} questions left to Haiku, {len(check)} checked: {differ} of {sum(len(q['order']) for q in check)} labels differ")
    json.dump(qs, open(os.path.join(a.work, "answers.json"), "w", encoding="utf-8"), indent=1)


def doubtful(q):
    l = q["labels"]["Haiku 5.5"]
    return "W" in l or "?" in l or len(set(l)) > 1 or (not q["exp"] and q["type"] != "off-topic" and "R" in l)


def hand(a):
    """Every answer the judges label differently and 40 they agree on, mixed, with no arm, store or label."""
    qs = json.load(open(os.path.join(a.work, "answers.json"), encoding="utf-8"))
    split, agreed = [], []
    for q in qs:
        for t, plain, *l in zip(q["order"], q["plain"], *q["labels"].values()):
            if not plain:
                (agreed if l[0] == l[1] != "?" else split).append({"id": digest(q["n"], t), "q": q["q"], "kind": q["type"], "exp": q["exp"], "key": q["key"],
                                                                 "facts": q["facts"], "answer": t, "label": ""})
    r = random.Random(SEED)
    items = split + r.sample(agreed, min(a.sample, len(agreed)))
    r.shuffle(items)
    json.dump(items, open(os.path.join(a.work, "hand.json"), "w", encoding="utf-8"), indent=1)
    print(f"{len(items)} answers to label in {a.work}/hand.json ({len(split)} the judges split on)")


def shares(qs, lab):
    out = {}
    for q in qs:
        at = {t: i for i, t in enumerate(q["order"])}
        for store, by in q["answers"].items():
            for arm, ts in by.items():
                l = [lab[q["n"]][at[" ".join(t.split())]] for t in ts]
                out[q["n"], store, arm] = {x: l.count(x) / len(l) for x in "RDW"}
    return out


def against(qs, s, store, x, y, margin):
    """`x` against `y` in one store: the word for it, whether it holds within `margin`, and the figures."""
    ans = [q for q in qs if q["type"] == "answerable"]
    un = [q for q in qs if q["type"] != "answerable"]
    out = {}
    if ans:
        d, p, lo, hi = paired([s[q["n"], store, x]["R"] - s[q["n"], store, y]["R"] for q in ans], [q["group"][0] for q in ans])
        out = {"right": 100 * d, "p": p, "lo": 100 * lo, "hi": 100 * hi, "word": "level" if p >= 0.05 else "ahead" if d > 0 else "behind",
               "within": 100 * lo > -margin}
    w = lambda part: 100 * sum(s[q["n"], store, x]["W"] - s[q["n"], store, y]["W"] for q in part) / max(len(part), 1)
    out["wrong"] = {"unanswerable, pooled": w(un), **{t: w([q for q in qs if q["type"] == t]) for t in TYPES}}
    return out


def show(o):
    r = f"right {o['right']:+.1f} points (95% {o['lo']:+.1f} to {o['hi']:+.1f}), p = {o['p']:.2g}: {o['word']}; " if "p" in o else ""
    return r + "wrong " + ", ".join(f"{t} {x:+.1f}" for t, x in o["wrong"].items())


def report(a):
    qs = json.load(open(os.path.join(a.work, "answers.json"), encoding="utf-8"))
    f = os.path.join(a.work, "hand.json")
    mine = {i["id"]: i["label"] for i in json.load(open(f, encoding="utf-8"))} if os.path.exists(f) else {}
    if any(l not in ("R", "D", "W") for l in mine.values()):
        raise SystemExit("hand.json has answers without a label")
    lab, pairs, c = {}, collections.Counter(), collections.Counter()
    for q in qs:
        lab[q["n"]] = []
        for t, plain, x, y in zip(q["order"], q["plain"], *q["labels"].values()):
            h = mine.get(digest(q["n"], t))
            lab[q["n"]].append(plain or (x if x == y else h or y))
            if not plain:
                pairs[x, y] += 1
                c["agreed, checked"] += bool(x == y and h)
                c["agreed, confirmed"] += bool(x == y and h == x)
                c["split"] += x != y
                c["not settled"] += x != y and not h
                c["with Haiku"] += bool(x != y and h == x)
                c["with Sonnet"] += bool(x != y and h == y)
    n = sum(pairs.values())
    same = sum(v for (x, y), v in pairs.items() if x == y) / n
    chance = sum(sum(v for (x, _), v in pairs.items() if x == l) * sum(v for (_, y), v in pairs.items() if y == l) for l in "RDW?") / n / n
    print(f"judges: {n} different answers, {100 * same:.1f}% alike, kappa {(same - chance) / (1 - chance or 1):.2f}; {dict(c)}")
    s = shares(qs, lab)
    stores = list(qs[0]["answers"])
    for store in stores:
        arms = list(qs[0]["answers"][store])
        reps = len(qs[0]["answers"][store][arms[0]])
        print(f"\n## Store: {store} ({reps} readings)\n\n| questions | n | arm | right | don't know | wrong | tokens |\n|---|---:|---|---:|---:|---:|---:|")
        for t in TYPES + ["plain", "reworded"]:
            part = [q for q in qs if t in (q["type"], q["kind"])]
            for arm in arms if part else []:
                v = [sum(s[q["n"], store, arm][x] for q in part) for x in "RDW"]
                tk = sum(len(q["replies"][store][arm]) / 4 for q in part) / len(part)
                print(f"| {t} | {len(part)} | {arm} | " + " | ".join(f"{x:.1f} ({100 * x / len(part):.1f}%)" for x in v) + f" | {tk:.0f} |")
        ans = [q for q in qs if q["exp"]]
        for arm in arms:
            has = [q for q in ans if any(e in q["replies"][store][arm] for e in q["exp"])]
            r = lambda part, x: sum(s[q["n"], store, arm][x] for q in part)
            print(f"{arm}: the memory is in {len(has)} of {len(ans)} replies; with it right {r(has, 'R'):.1f}, don't know {r(has, 'D'):.1f}, wrong {r(has, 'W'):.1f}; "
                  f"without it right {r(ans, 'R') - r(has, 'R'):.1f}, wrong {r(ans, 'W') - r(has, 'W'):.1f}")
        for rep in range(reps):
            row = collections.Counter()
            for q in qs:
                for arm in arms:
                    row[arm, "a" if q["exp"] else "u", lab[q["n"]][q["order"].index(" ".join(q["answers"][store][arm][rep].split()))]] += 1
            print(f"reading {rep + 1}, R/D/W answerable, unanswerable: " + "; ".join(f"{arm} " + ", ".join("/".join(str(row[arm, k, l]) for l in "RDW") for k in "au") for arm in arms))
        print("tokens per reply: " + ", ".join(f"{arm} {sum(len(q['replies'][store][arm]) / 4 for q in qs) / len(qs):.0f} (most {max(len(q['replies'][store][arm]) / 4 for q in qs):.0f})" for arm in arms))
        for y in arms:
            if y != "ask":
                print(f"ask against {y}: {show(against(qs, s, store, 'ask', y, a.margin))}")
        if ARMS[2] in arms:
            print(f"0.12.0 against {ARMS[2]}: {show(against(qs, s, store, ARMS[0], ARMS[2], a.margin))}")
        for name in JUDGES:
            one = shares(qs, {q["n"]: q["labels"][name] for q in qs})
            for y in arms:
                if y != "ask":
                    print(f"  {name} alone, ask against {y}: {show(against(qs, one, store, 'ask', y, a.margin))}")


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(required=True)
    for f in (read, hand, report):
        s = sub.add_parser(f.__name__)
        s.set_defaults(f=f)
        s.add_argument("--work", required=True)
        if f is read:
            s.add_argument("data")
            s.add_argument("fill")
            s.add_argument("--saved", default="2026-12-23", help="the (UTC) day the stores were filled, shown as TODAY in every reply")
            s.add_argument("--reps", type=int, default=3)
            s.add_argument("--offline", action="store_true", help="no more calls: the doubtful questions the second judge has not read go to `hand`, every answer")
            s.add_argument("--haiku-only", action="store_true", help="no second judge")
            s.add_argument("--store", action="append", required=True)
            s.add_argument("--max-usd", type=float, default=5)
        s.add_argument("--sample", type=int, default=40)
        s.add_argument("--margin", type=float, default=5)
    a = ap.parse_args()
    a.f(a)


if __name__ == "__main__":
    main()
