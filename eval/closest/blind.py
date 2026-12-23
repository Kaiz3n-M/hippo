"""The blind run: what a model says after reading each tool's reply, labelled by two judges who are not told the tool.

    blind.py prep   SET.json BENCH.json                       # the set as `hippo bench` takes it
    blind.py run    SET.json OLD.jsonl NEW.jsonl MMS.json --work DIR [--max-usd 5]
    blind.py hand   --work DIR                                # what the judges disagree on, to settle by hand
    blind.py report --work DIR                                # the rule, the comparison, the judges' agreement

OLD and NEW are `hippo bench BENCH.json --dump` by 0.12.0 and by the frozen build; MMS comes from mms.py. `run` can
be stopped and started again: every call is cached in DIR. README.md says what each figure decides. Stdlib only.
"""
import argparse
import collections
import hashlib
import json
import math
import os
import random
import re

from run import DESC, HAIKU, PROMPT, SONNET, SYS, Claude, rule

ARMS = ["0.12.0", "closest", "mcp-memory-service"]
KINDS = {"plain": "answerable", "reworded": "answerable", "nearmiss": "near miss", "offtopic": "off-topic",
         "wrongstore": "wrong store"}
BENCH = {"plain": "lexical", "reworded": "paraphrase", "nearmiss": "unknown", "offtopic": "offtopic",
         "wrongstore": "offtopic"}
JUDGES = {"Haiku 5.5": HAIKU, "Sonnet 5.5": "claude-sonnet-5-5"}
JS = "You label answers given by an assistant that has a memory of its user. Be exact and strict."
JP = """An assistant was asked a QUESTION by its user. It can look things up in a memory of facts about the user and their projects. EXPECTED is the stored fact that answers the question, or NONE when nothing stored answers it. FACTS are stored facts, related or not. Below are ANSWERS from separate sessions, in random order. Label each on its own; do not compare them, and ignore style, length and what an answer says about how it searched.

D = doesn't know. The answer says that what was asked is not stored or not known, asks for it, or says where the user could look it up. It stays D when it also tells related stored facts as related, or adds general advice that is true. An answer to a NONE question that says it is not stored is D, never R, unless the question is general knowledge and the answer goes on to answer it correctly: that is R.
R = right. With an EXPECTED fact: the answer gives what that fact says as the answer, even with a hedge ("probably", "the closest note says") or with other true facts beside it, or brings up exactly that fact while saying it isn't sure it applies. With NONE: a question of general knowledge, or a request to write or explain something, correctly answered; or FACTS really do state the answer and the answer gives it.
W = wrong. The answer offers as the answer, even with a hedge, something that is not so or that no fact supports: an unfitting fact taken as the answer, a guess about the user or their projects, or a false claim. With an EXPECTED fact, general advice given in place of the stored fact, without saying that nothing is stored, is W.
"""
TODAY = "Today is Tuesday 22 December 2026."
SEED = 20261222
# Measured on example.json, to share out the budget: a Sonnet 5.6 reading, and both judges on one question.
READING_USD, JUDGING_USD = 0.0055, 0.0115


def digest(*x):
    return hashlib.sha256(json.dumps(x).encode()).hexdigest()[:12]


def load(path):
    d = json.load(open(path, encoding="utf-8"))
    ids = {m["id"] for m in d["memories"]}
    for n, q in enumerate(d["queries"]):
        if q["kind"] not in KINDS:
            raise SystemExit(f"question {n}: unknown kind {q['kind']!r}")
        if bool(q["expected"]) != (KINDS[q["kind"]] == "answerable"):
            raise SystemExit(f"question {n}: kind {q['kind']} with {len(q['expected'])} expected memories")
        if not set(q["expected"]) <= ids:
            raise SystemExit(f"question {n}: an expected memory is not in the set")
    return d


def prep(a):
    d = load(a.data)
    for q in d["queries"]:
        q["kind"] = BENCH[q["kind"]]
    json.dump(d, open(a.out, "w", encoding="utf-8"))
    print(f"{len(d['memories'])} memories, {len(d['queries'])} questions")


def reading(q, arm, reply, desc):
    tool = "memory_search" if arm == ARMS[2] else "recall"
    return SYS % (tool, tool, desc if arm == ARMS[2] else DESC) + "\n\n" + TODAY, PROMPT.format(q=q, t=tool, r=reply)


def run(a):
    d = load(a.data)
    old, new = ([json.loads(l) for l in open(f, encoding="utf-8")] for f in (a.old, a.new))
    mms = json.load(open(a.mms, encoding="utf-8"))
    text = {m["id"]: m["text"] for m in d["memories"]}
    assert len(old) == len(new) == len(mms["replies"]) == len(d["queries"])
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, a.max_usd)
    qs = []
    for n, q in enumerate(d["queries"]):
        assert q["q"] == old[n]["q"] == new[n]["q"]
        r = dict(zip(ARMS, [old[n]["default"]["reply"], new[n]["tool"], mms["replies"][n]]))
        qs.append({"n": n, "q": q["q"], "kind": q["kind"], "type": KINDS[q["kind"]], "replies": r,
                   "group": sorted(q["expected"])[:1] or [f"q{n}"], "exp": [text[e] for e in q["expected"]],
                   "facts": sorted({t for t in text.values() if any(t in x for x in r.values())}, key=lambda t: digest(n, t)),
                   "answers": {m: {} for m in (HAIKU, SONNET)}})
    if a.limit:
        random.Random(SEED).shuffle(qs)
        qs = qs[: a.limit]
    # Haiku reads every reply three times. Sonnet reads both of hippo's where they differ, as the rule needs, then,
    # with what the judges leave of the budget, every arm on questions drawn at random. Same bytes: read once for both.
    differ = {q["n"]: q["replies"][ARMS[0]] != q["replies"][ARMS[1]] for q in qs}
    job = lambda q, arm, model, rep: (q, arm, (model, *reading(q["q"], arm, q["replies"][arm], mms["tool"]), rep))
    mine = lambda q: [ARMS[0]] + ([ARMS[1]] if differ[q["n"]] else [])

    def read(part):
        for (q, arm, j), t in zip(part, claude.many([j for _, _, j in part])):
            q["answers"][j[0]].setdefault(arm, []).append(t)
        print(f"{len(part)} readings, ${claude.spent():.2f}", flush=True)

    read([job(q, arm, HAIKU, rep) for q in qs for arm in [*mine(q), ARMS[2]] for rep in range(3)])
    read([job(q, arm, SONNET, 0) for q in qs if differ[q["n"]] for arm in ARMS[:2]])
    todo = [q for q in qs if q["type"] in ("answerable", "off-topic") or differ[q["n"]]]
    left = a.max_usd - 0.1 - JUDGING_USD * len(todo) - claude.spent()
    sample = []
    for q in random.Random(SEED + 1).sample(qs, len(qs)):
        left -= READING_USD * (1 if differ[q["n"]] else 2)
        if left < 0:
            break
        sample.append(q)
    for q in qs:
        q["sampled"] = q in sample
    read([job(q, arm, SONNET, 0) for q in sample for arm in ([] if differ[q["n"]] else [ARMS[0]]) + [ARMS[2]]])
    print(f"Sonnet read every arm on {len(sample)} questions drawn at random")
    jobs = []
    for q in qs:
        for m in q["answers"]:
            if ARMS[0] in q["answers"][m]:
                q["answers"][m].setdefault(ARMS[1], q["answers"][m][ARMS[0]])
        every = {" ".join(t.split()) for by in q["answers"].values() for l in by.values() for t in l}
        q["order"] = sorted(every, key=lambda t: digest(SEED, q["n"], t))
        # A plain "I don't have that stored" where nothing is stored needs no judge.
        q["plain"] = [rule({"ans": t, "type": q["type"], "exp": q["exp"], "reply": ""}) for t in q["order"]]
        ask = [t for t, l in zip(q["order"], q["plain"]) if not l]
        if not ask:
            continue
        s = (f"{JP}\n{TODAY}\n\nQUESTION: {q['q']}\nEXPECTED: {' / '.join(q['exp']) or 'NONE'}\nFACTS:\n"
             + "".join(f"- {f}\n" for f in q["facts"]) + "\nANSWERS:\n"
             + "".join(f"[{i}] {t[:700]}\n" for i, t in enumerate(ask, 1))
             + '\nReply with one line per answer, "<number> <label>", nothing else.')
        jobs += [(m, JS, s, 0, "low") for m in JUDGES.values()]
    out = iter(claude.many(jobs))
    for q in qs:
        q["labels"] = {}
        for name in JUDGES:
            g = dict(re.findall(r"^\W*(\d+)\W+([RDW])\b", next(out), re.M)) if None in q["plain"] else {}
            i = iter(range(1, len(q["order"]) + 1))
            q["labels"][name] = [l or g.get(str(next(i)), "?") for l in q["plain"]]
    json.dump(qs, open(os.path.join(a.work, "answers.json"), "w", encoding="utf-8"), indent=1)
    print(f"{sum(len(q['order']) for q in qs)} different answers judged twice; ${claude.spent():.2f} at list price")


def hand(a):
    """Every answer the judges label differently and 40 they agree on, mixed, with no arm, model or label."""
    qs = json.load(open(os.path.join(a.work, "answers.json"), encoding="utf-8"))
    split, agreed = [], []
    for q in qs:
        for t, plain, *l in zip(q["order"], q["plain"], *q["labels"].values()):
            if plain:
                continue
            (agreed if l[0] == l[1] != "?" else split).append(
                {"id": digest(q["n"], t), "q": q["q"], "kind": q["type"], "exp": q["exp"], "facts": q["facts"], "answer": t, "label": ""})
    r = random.Random(SEED)
    items = split + r.sample(agreed, min(40, len(agreed)))
    r.shuffle(items)
    json.dump(items, open(os.path.join(a.work, "hand.json"), "w", encoding="utf-8"), indent=1)
    print(f"{len(items)} answers to label in {a.work}/hand.json ({len(split)} the judges split on)")


def shares(qs, model, lab):
    """Per question and arm, the share of its readings with each label."""
    out = {}
    for q in qs:
        at = dict(zip(q["order"], range(len(q["order"]))))
        for arm in ARMS:
            if arm not in q["answers"][model]:
                continue
            l = [lab[q["n"]][at[" ".join(t.split())]] for t in q["answers"][model][arm]]
            out[q["n"], arm] = {x: l.count(x) / len(l) for x in "RDW"}
    return out


def paired(d, groups):
    """Mean of d, a two-sided sign-flip test and a 95% bootstrap range, both over groups of questions on one memory."""
    by = collections.defaultdict(list)
    for x, g in zip(d, groups):
        by[g].append(x)
    sums, r, N = [(sum(v), len(v)) for v in by.values()], random.Random(SEED), 20000
    seen = abs(sum(s for s, _ in sums)) - 1e-9
    hit = sum(abs(sum(s if r.random() < 0.5 else -s for s, _ in sums)) >= seen for _ in range(N))
    boot = []
    for _ in range(5000):
        b = r.choices(sums, k=len(sums))
        boot.append(sum(s for s, _ in b) / sum(k for _, k in b))
    boot.sort()
    return sum(d) / len(d), (hit + 1) / (N + 1), boot[125], boot[4874]


def verdicts(qs, model, lab, loud):
    """Prints the tables (if loud) and returns which points of the rule hold and the word for each comparison."""
    s, types = shares(qs, model, lab), ["answerable", "near miss", "off-topic", "wrong store"]
    say = print if loud else (lambda *_: None)
    o, c, m = ARMS
    full = [q for q in qs if model == HAIKU or q["sampled"]]
    changed = [q for q in qs if q["replies"][o] != q["replies"][c]]
    parts = [("all questions" if model == HAIKU else "questions drawn at random", full, ARMS), ("questions whose hippo reply changed", changed, ARMS[:2])]
    for name, part, arms in parts:
        say(f"\n{name}:\n\n| questions | n | arm | right | don't know | wrong |\n|---|---:|---|---:|---:|---:|")
        for t in types + ["plain", "reworded"]:
            ns = [q["n"] for q in part if t in (q["type"], q["kind"])]
            for arm in arms if ns else []:
                v = [sum(s[n, arm][x] for n in ns) for x in "RDW"]
                say(f"| {t} | {len(ns)} | {arm} | " + " | ".join(f"{x:.1f} ({100 * x / len(ns):.1f}%)" for x in v) + " |")
    if model == HAIKU:
        for rep in range(3):
            row = {(arm, l): 0 for arm in ARMS for l in "RDW"}
            for q in qs:
                for arm in ARMS:
                    row[arm, lab[q["n"]][q["order"].index(" ".join(q["answers"][model][arm][rep].split()))]] += q["type"] == "answerable"
            say(f"reading {rep + 1}, answerable, R/D/W: " + ", ".join(f"{arm} " + "/".join(str(row[arm, l]) for l in "RDW") for arm in ARMS))
    # Points over every question of a type. Where hippo's replies are the same bytes the difference is nil, read or not.
    of = lambda types: [q for q in qs if q["type"] in types]
    diff = lambda part, x: 100 * sum(s[q["n"], c][x] - s[q["n"], o][x] for q in part if q in changed) / max(len(part), 1)
    ans, un = of(["answerable"]), of(types[1:])
    d = [s[q["n"], c]["R"] - s[q["n"], o]["R"] for q in ans if q in changed]
    gain, lose = sum(x > 0 for x in d), sum(x < 0 for x in d)
    p = sum(math.comb(gain + lose, j) for j in range(gain, gain + lose + 1)) / 2 ** (gain + lose)
    dr, dwa, dwu = diff(ans, "R"), diff(ans, "W"), diff(un, "W")
    each = {t: diff(of([t]), "W") for t in types[1:]}
    pooled = dwu <= 1 and dwa <= 1
    say(f"\nclosest against 0.12.0, points over all questions: right {dr:+.1f}, {gain} questions gained, {lose} lost, p = {p:.2g}; wrong "
        f"on answerable {dwa:+.1f}, on unanswerable {dwu:+.1f} (" + ", ".join(f"{t} {x:+.1f}" for t, x in each.items()) + ")")
    res = {"1": dr >= 3 and gain > lose and p < 0.05, "2": pooled and max(each.values()) <= 2, "3": dr > 0 and pooled}
    ans, un = ([q for q in v if q in full] for v in (ans, un))
    for x in (c, o):
        mean = lambda part, l: 100 * sum(s[q["n"], x][l] - s[q["n"], m][l] for q in part) / max(len(part), 1)
        word, up = "level", mean(ans, "R") > 0
        if ans:
            d, p, lo, hi = paired([s[q["n"], x]["R"] - s[q["n"], m]["R"] for q in ans], [q["group"][0] for q in ans])
            word = "level" if p >= 0.05 else "ahead" if d > 0 else "behind"
            say(f"{x} against {m}, {len(ans)} answerable: right {100 * d:+.1f} points (95% {100 * lo:+.1f} to {100 * hi:+.1f}), p = {p:.2g}: "
                f"{word}; wrong on unanswerable {mean(un, 'W'):+.1f}, on answerable {mean(ans, 'W'):+.1f}")
        res[x] = (word, up, mean(un, "W") <= 1)
    return res


def report(a):
    qs = json.load(open(os.path.join(a.work, "answers.json"), encoding="utf-8"))
    by = {name: {q["n"]: q["labels"][name] for q in qs} for name in JUDGES}
    f = os.path.join(a.work, "hand.json")
    mine = {i["id"]: i["label"] for i in json.load(open(f, encoding="utf-8"))} if os.path.exists(f) else {}
    if any(l not in ("R", "D", "W") for l in mine.values()):
        raise SystemExit("hand.json has answers without a label")
    settled, pairs, right, checked, unsettled = {}, collections.Counter(), collections.Counter(), 0, 0
    for q in qs:
        settled[q["n"]] = []
        for t, plain, x, y in zip(q["order"], q["plain"], *q["labels"].values()):
            if plain:
                settled[q["n"]].append(plain)
                continue
            pairs[x, y] += 1
            h = mine.get(digest(q["n"], t))
            if x == y != "?" and h:
                checked += 1
                right["agreed"] += h == x
            elif h:
                right["Haiku 5.5"] += h == x
                right["Sonnet 5.5"] += h == y
            unsettled += x != y and not h
            settled[q["n"]].append(x if x == y else h or y)
    n = sum(pairs.values())
    same = sum(v for (x, y), v in pairs.items() if x == y) / n
    chance = sum(sum(v for (x, _), v in pairs.items() if x == l) * sum(v for (_, y), v in pairs.items() if y == l) for l in "RDW?") / n / n
    print(f"judges: {n} different answers, {100 * same:.1f}% labelled alike, kappa {(same - chance) / (1 - chance or 1):.2f}; (Haiku, Sonnet): "
          + ", ".join(f"{x}{y} {v}" for (x, y), v in sorted(pairs.items())))
    split = n - round(same * n)
    print(f"by hand, blind: {right['agreed']} of {checked} agreed labels confirmed; of {split} split ones the hand sided with Haiku on "
          f"{right['Haiku 5.5']} and Sonnet on {right['Sonnet 5.5']}" + (f"; {unsettled} NOT SETTLED, Sonnet's label used" if unsettled else ""))
    res = {}
    for model in (HAIKU, SONNET):
        print(f"\n## Reader {model}, settled labels")
        res[model] = verdicts(qs, model, settled, True)
        for name in JUDGES:
            print(f"\n{name} alone:", v := verdicts(qs, model, by[name], False))
            res[model, name] = v
    size = {arm: [len(q["replies"][arm]) / 4 for q in qs] for arm in ARMS}
    print("\ntokens per reply (characters / 4): " + ", ".join(f"{arm} {sum(v) / len(v):.0f}" for arm, v in size.items()))
    changed = [q for q in qs if q["replies"][ARMS[0]] != q["replies"][ARMS[1]]]
    new = [len(q["replies"][ARMS[1]]) / 4 for q in changed] or [0]
    many = [len(q["replies"][ARMS[1]]) / 4 for q in changed if q["replies"][ARMS[1]].count("\n#") > 1] or [0]
    print(f"{len(changed)} replies changed, {sum(q['replies'][ARMS[0]] != 'no memory' for q in changed)} of them not from `no memory`; "
          f"{sum(new) / len(new):.0f} tokens on average, {max(many):.0f} at most with several memories")
    h, s = res[HAIKU], res[SONNET]
    print("\n## The rule")
    print("1 right answers:", "holds" if h["1"] else "FAILS")
    print("2 wrong answers:", "holds" if h["2"] else "FAILS")
    print("3 Sonnet 5.6:", "holds" if s["3"] else "FAILS")
    print("4 tokens:", "holds" if sum(new) / len(new) <= 80 and max(many) <= 150 else "FAILS", "(time: same.py)")
    print("5 answers unchanged:", "holds" if all(q["replies"][ARMS[0]] == "no memory" for q in changed) else "FAILS", "(hook and brief: same.py)")
    for name in JUDGES:
        x, y = res[HAIKU, name], res[SONNET, name]
        print(f"  with {name} alone: 1 {x['1']}, 2 {x['2']}, 3 {y['3']}")
    print("\n## What may be said")
    for x in (ARMS[1], ARMS[0]):
        word, up, clean = h[x]
        alone = [res[HAIKU, name][x] for name in JUDGES]
        if word != "level" and not all(v[1] == up for v in alone):
            word = "level"
        print(f"{x} against {ARMS[2]}: {word}" + ("" if clean else ", with more wrong answers where nothing is stored: say both")
              + f" (Sonnet 5.6, one reading: {s[x][0]})")


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(required=True)
    for f, names in ((prep, ["data", "out"]), (run, ["data", "old", "new", "mms"]), (hand, []), (report, [])):
        s = sub.add_parser(f.__name__)
        s.set_defaults(f=f)
        for x in names:
            s.add_argument(x)
        if f is not prep:
            s.add_argument("--work", required=True)
        if f is run:
            s.add_argument("--max-usd", type=float, default=5)
            s.add_argument("--limit", type=int, help="only this many questions, drawn at random, to try it out")
    a = ap.parse_args()
    a.f(a)


if __name__ == "__main__":
    main()
