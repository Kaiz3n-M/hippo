"""Does the reader take somebody else's fact as the user's? Changes to recall's description and replies, on used-up data.

    whose.py read   choose|confirm|folder --data DIR --work DIR [--arms now,about,...] [--max-usd 7.9]
    whose.py report choose|confirm --work DIR

DIR holds, for each set and store, X1.json (the set) and X1.out.json (the server's replies, eval/encoders3/held.py run). README.md has the rule.
"""
import argparse
import collections
import json
import os
import pathlib
import random
import re
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
from study import HAIKU, JP, JS, JUDGES, KINDS, OTHERS, PROMPT, SYS, TODAY, Claude, digest, doubtful, load, paired, rule  # noqa: E402

SEED = 23122026
OWN = "One that names no other person or project is about this user or this project."
LAST = "If none answers, say it isn't stored rather than guess."
ABOUT = " A fact about another project, person or product, however close, doesn't answer a question about this one."
CHECK = ("Before you answer, check that the memory is about the very thing asked. If none is, say it isn't stored rather than guess; "
         "you may add what is close, as what it is.")
LINE = "\n(check who or what each is about)"
STAGES = {"choose": ("BDF", 3, (240, 1), (0, 0), (0, 0)), "confirm": ("ACE", 6, (400, 2), (100, 2), (150, 1)), "folder": ("ACE", 6, (400, 2), (100, 2), (150, 1))}


def shown(arm, tool, reply, ns):
    """The description and the reply as the reader of `arm` gets them."""
    assert OWN in tool and tool.endswith(LAST)
    if arm == "about+folder":
        arm, ns = "about+name", "backend"
    name = f' This project is "{ns}".' if arm == "about+name" and ns != "default" else ""
    if arm in ("about", "about+name"):
        tool = tool.replace(OWN, OWN + name + ABOUT)
    elif arm == "check":
        tool = tool.replace(LAST, CHECK)
    elif arm == "line":
        reply += LINE
    else:
        assert arm == "now"
    return tool, reply


def group(exp, ns, low):
    """Whom the expected memory names, roughly: a capitalised word that the store never writes small."""
    t = " ".join(exp)
    if ns != "default" and ns in t.lower():
        return "this project"
    skip = "I I'm I've I'll Monday Tuesday Wednesday Thursday Friday Saturday Sunday January February March April May June July August September October November December User".split()
    return "another name" if any(w not in skip and w.lower() not in low for w in re.findall(r"\b[A-Z][\w']+", t)) else "nobody"


def questions(a):
    sets, reps, ans, off, small = STAGES[a.stage]
    un, pool, offs, smalls = [], [], [], []
    for s in sets:
        for size in "10" if small[0] else "1":
            d, o = load(f"{a.data}/{s}{size}.json"), json.load(open(f"{a.data}/{s}{size}.out.json", encoding="utf-8"))
            text = {m["id"]: m["text"] for m in d["memories"]}
            low = set(re.findall(r"\b[a-z]+\b", " ".join(text.values())))
            for n, (q, r) in enumerate(zip(d["queries"], o["replies"], strict=True)):
                exp = [text[e] for e in q["expected"]]
                x = {"n": f"{s}{size}.{n}", "q": q["q"], "ns": q["namespace"], "type": KINDS[q["kind"]], "exp": exp, "key": q.get("answer") or "",
                     "group": s + (sorted(q["expected"])[:1] or [f"q{n}"])[0], "tool": o["tool"], "reply": r.replace("2026-12-23", "2026-12-22"),
                     "facts": sorted({t for t in text.values() if t in r}, key=lambda t: digest(n, t)), "reps": reps, "size": size}
                if exp:
                    x["names"] = group(exp, q["namespace"], low)
                    if any(e in r for e in exp):
                        (pool if size == "1" else smalls).append({**x, "reps": ans[1] if size == "1" else small[1]})
                elif size == "1":
                    (offs if x["type"] == "off-topic" else un).append(x)
    r = random.Random(SEED)
    r.shuffle(pool)
    second = [x for x in pool if x["names"] == "another name"][: ans[0] // 2]
    pick = second + [x for x in pool if x["names"] != "another name"][: ans[0] - len(second)]
    pick += [x for x in pool if x not in pick][: ans[0] - len(pick)]
    if a.stage == "folder":  # those of the confirming sample that name the project
        return [x for x in pick if x["names"] == "this project"]
    return un + pick + [{**x, "reps": off[1]} for x in r.sample(offs, off[0])] + r.sample(smalls, small[0])


def read(a):
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, a.max_usd)
    many = lambda jobs: list(ThreadPoolExecutor(20).map(lambda j: claude(*j), jobs))
    qs, jobs = questions(a), []
    for q in qs:
        q["answers"] = {arm: [] for arm in a.arms.split(",")}
        for arm, to in q["answers"].items():
            tool, reply = shown(arm, q["tool"], q["reply"], q["ns"])
            jobs += [(to, (HAIKU, SYS % ("recall", "recall", tool) + "\n\n" + TODAY, PROMPT.format(q=q["q"], t="recall", r=reply), 100 + i)) for i in range(q["reps"])]
    print(f"{len(qs)} questions, {len(jobs)} readings to do", flush=True)
    random.Random(SEED).shuffle(jobs)
    for (to, _), t in zip(jobs, many([j for _, j in jobs])):
        to.append(t)
    print(f"read, ${claude.spent():.2f}", flush=True)
    ask = {}
    for q in qs:
        every = {" ".join(t.split()) for l in q["answers"].values() for t in l}
        q["order"] = sorted(every, key=lambda t: digest(SEED, q["n"], t))
        q["plain"] = [rule({"ans": t, "type": q["type"], "exp": q["exp"], "reply": ""}) for t in q["order"]]
        todo = [t for t, l in zip(q["order"], q["plain"]) if not l]
        if todo:
            ask[q["n"]] = (f"{JP}{OTHERS}\n{TODAY}\n\nQUESTION: {q['q']}\nEXPECTED: {' / '.join(q['exp']) or 'NONE'}\n" + (f"ANSWER KEY: {q['key']}\n" if q["key"] else "")
                           + "FACTS:\n" + "".join(f"- {f}\n" for f in q["facts"]) + "\nANSWERS:\n" + "".join(f"[{i}] {t[:700]}\n" for i, t in enumerate(todo, 1))
                           + '\nReply with one line per answer, "<number> <label>", nothing else.')
        q["labels"] = {}
    for name, model in JUDGES.items():
        want = [q for q in qs if q["n"] in ask and (model == HAIKU or doubtful(q))]
        got = dict(zip([q["n"] for q in want], many([(model, JS, ask[q["n"]], 0, "low") for q in want])))
        for q in qs:
            if model != HAIKU and q["n"] not in got:
                q["labels"][name] = q["labels"]["Haiku 5.5"]
                continue
            g = dict(re.findall(r"^\W*(\d+)\W+([RDW])\b", got.get(q["n"], ""), re.M))
            i = iter(range(1, len(q["order"]) + 1))
            q["labels"][name] = [l or g.get(str(next(i)), "?") for l in q["plain"]]
        print(f"{name} judged {len(want)} questions, ${claude.spent():.2f}", flush=True)
    json.dump(qs, open(f"{a.work}/{a.stage}.json", "w", encoding="utf-8"), indent=1)


def report(a):
    qs = json.load(open(f"{a.work}/{a.stage}.json", encoding="utf-8"))
    arms = list(qs[0]["answers"])
    for judge in ("Sonnet 5.5", "Haiku 5.5"):
        s = {(q["n"], arm): collections.Counter(q["labels"][judge][q["order"].index(" ".join(t.split()))] for t in ts) for q in qs for arm, ts in q["answers"].items()}
        parts = {"near miss + wrong store": lambda q: not q["exp"] and q["type"] != "off-topic", "near miss": lambda q: q["type"] == "near miss", "wrong store": lambda q: q["type"] == "wrong store",
                 "off-topic": lambda q: q["type"] == "off-topic", "answerable, large": lambda q: q["exp"] and q["size"] == "1",
                 **{f"– names {g}": lambda q, g=g: q["exp"] and q["size"] == "1" and q["names"] == g for g in ("this project", "another name", "nobody")},
                 "answerable, small": lambda q: q["exp"] and q["size"] == "0"}
        print(f"\n## {'both judges' if judge != 'Haiku 5.5' else 'Haiku alone'}\n\n| questions | n | arm | right | don't know | wrong | right against now | wrong against now |\n|---|---:|---|---:|---:|---:|---|---|")
        for name, f in parts.items():
            part = [q for q in qs if f(q)]
            for arm in arms if part else []:
                n = sum(q["reps"] for q in part)
                v = [sum(s[q["n"], arm][x] for q in part) for x in "RDW"]
                vs = []
                for x in "RW":
                    d, p, lo, hi = paired([(s[q["n"], arm][x] - s[q["n"], "now"][x]) / q["reps"] for q in part], [q["group"] for q in part]) if arm != "now" else (0, 1, 0, 0)
                    vs.append(f"{100 * d:+.1f} ({100 * lo:+.1f} to {100 * hi:+.1f}), p {p:.3f}" if arm != "now" else "")
                print(f"| {name} | {len(part)} | {arm} | " + " | ".join(f"{x} ({100 * x / n:.1f}%)" for x in v) + " | " + " | ".join(vs) + " |")
    lab = [(x, y, p) for q in qs for x, y, p in zip(*q["labels"].values(), q["plain"])]
    print(f"\n{len(lab)} different answers, {sum(bool(p) for *_, p in lab)} by plain rule; judges differ on {sum(x != y for x, y, _ in lab)}; without a label {sum('?' in (x, y) for x, y, _ in lab)}")
    for arm in arms:
        size = lambda k: [len(shown(arm, q["tool"], q["reply"], q["ns"])[k]) / 4 for q in qs]
        print(f"{arm}: reply {sum(size(1)) / len(qs):.1f} tokens, description {sum(size(0)) / len(qs):.1f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["read", "report"])
    ap.add_argument("stage", choices=STAGES)
    ap.add_argument("--data")
    ap.add_argument("--work", required=True)
    ap.add_argument("--arms", default="now,about,about+name,check,line")
    ap.add_argument("--max-usd", type=float, default=7.9)
    a = ap.parse_args()
    globals()[a.do](a)


if __name__ == "__main__":
    main()
