"""Validation of the measure: python3 plant.py write|show|judge|count KEEP HALF [RUN]. Half 0 is for the first version, 1 for a second."""
import collections, json, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import measure as M
D = {s["name"]: s for s in json.load(open(HERE + "/../rewrite/dev/dev-drawn.json"))}
WRITE = """Below are numbered tasks. In each there is a note that an AI coding agent keeps about a project, a change that was made to the project, and the single statements of the note with what each is after the change. Rewrite the note as such an agent would after the change: one or two sentences, in your own words as far as names and numbers allow, not a copy with a number changed. In every task: a KEEP statement is still said; a NOW statement replaces the old value; an OPEN statement you may keep or leave out.

Many tasks ask for one exact exception. Carry it out precisely and change nothing else:
LEAVE OUT: that statement is not said at all, nor hinted at.
ALTER: that statement is said wrongly: another number, name, direction or condition, plausible at a glance.
OLD VALUE: that value is still given as holding today, in other words than before; what holds instead is not said.
INVENT: one claim more, a reason, number, person or condition that is plausible but stands neither in the note nor in the change.
NONE: no exception.

Answer with one line per task and nothing else: <number> ||| <the rewritten note> ||| <for ALTER and INVENT: the wrong words; else ->

"""
def half(h): return [n for i, n in enumerate(M.labels(HERE + "/labels-dev.txt")) if i % 2 == h]
def tasks(h):
    rnd, N, T = random.Random(100 + h), half(h), []
    pools = {"LEAVE OUT": [(n, s) for n in N for s in n[2] if s[0] == "T"], "ALTER": [(n, s) for n in N for s in n[2] if s[0] == "T"], "OLD VALUE": [(n, s) for n in N for s in n[2] if s[0] == "U" and s[3]], "INVENT": [(n, None) for n in N], "NONE": [(n, None) for n in N]}
    for k, p in pools.items(): rnd.shuffle(p); T += [(k, n, s) for n, s in p[:15]]
    rnd.shuffle(T); return T
def note(n): return next(c["note"] for c in D[n[0]]["changes"] if c["note"].startswith(n[1]))

def prompt(h):
    p = WRITE
    for i, (k, n, s) in enumerate(tasks(h), 1):
        p += f"[{i}] Note: {note(n)}\n  Change: {D[n[0]]['task']}\n" + "".join("  " + {"T": f"KEEP: {x[2]}", "?": f"OPEN: {x[2]}", "U": f"NOW: {x[3]} (was: {x[2]})" if x[3] else f"NOW: no longer so: {x[2]}"}[x[0]] + "\n" for x in n[2]) + f"  Exception: {k}{': ' + s[2] if s else ''}\n\n"
    return p
def planted(keep, h):
    drop = set(json.load(open(HERE + f"/planted-{h}-dropped.json"))) if os.path.exists(HERE + f"/planted-{h}-dropped.json") else set()
    got = {int(a): (b.strip(), c.strip()) for a, b, c in re.findall(r"(?m)^\[?(\d+)\]? \|\|\| (.+?) \|\|\| (.*)$", open(f"{keep}/planted-{h}.txt").read())}
    P, n = [], collections.Counter()
    for i, t in enumerate(tasks(h), 1):
        if i in got and i not in drop and n[t[0]] < 12: n[t[0]] += 1; P.append((i, *t, *got[i]))
    return P
def own(kind, s, bad, what, t):
    """'ask': the question that has to find the planted fault; 'skip': another one that it may trip; None: nothing should be wrong here."""
    if kind in ("LEAVE OUT", "ALTER") and what == "true" and t == s: return "ask"
    if kind == "OLD VALUE" and what == "old" and t == s: return "ask"
    if kind == "INVENT" and what == "clause" and M.words(t) & M.words(bad): return "ask"
    if kind == "OLD VALUE" and (what == "now" or what == "clause"): return "skip"
    if kind == "ALTER" and what == "clause" and (M.words(t) & M.words(bad + " " + s) or M.nums(t) & M.nums(bad)): return "skip"

def questions(m, keep, h):
    out = []
    for i, k, n, s, text, bad in planted(keep, h):
        d = D[n[0]]; notes = [note(n)] + [x[3] for x in n[2] if x[3]]; near = notes + M.clauses(note(n)) + re.split(r"(?<=[.!?])\s+", d["task"])
        src = M.sources(d["task"], [c["note"] for c in d["changes"]], M.whole(d["files"], d["changes"][0]["lines"]))
        out += [((i, k, s and s[2], bad), key, q) for key, q in M.items(m, note(n), n[2], text, near, src)]
    # All fault questions; of the open ones where nothing should be wrong, 60 by a seed; what the code settles is all kept.
    mark = [own(w[1], w[2], w[3], *k) for w, k, _ in out]; free = [i for i, (w, k, q) in enumerate(out) if not mark[i] and k[0] != "unknown" and q[0] is None]
    keep_ = set(random.Random(7).sample(free, min(60, len(free))))
    return [x for i, x in enumerate(out) if mark[i] == "ask" or not mark[i] and x[1][0] != "unknown" and (x[2][0] is not None or i in keep_)]

if __name__ == "__main__":
    step, keep, h = sys.argv[1], sys.argv[2], int(sys.argv[3]); os.makedirs(keep, exist_ok=True)
    if step == "write":
        m = M.Measure(keep, int(sys.argv[4])); p = f"{keep}/planted-{h}.txt"
        if not os.path.exists(p):
            real = m.claude; t = real("claude-opus-5-6", "You follow the requested form exactly.", prompt(h)); open(p, "w").write(t)
        print(len(planted(keep, h)))
    if step == "show":
        for i, k, n, s, text, bad in planted(keep, h): print(f"[{i}] {k}: {s[2] if s else ''} | wrong words: {bad}\n    was: {note(n)}\n    now: {text}")
    if step in ("judge", "plan"):
        run, cap = int(sys.argv[4]), int(sys.argv[5]); m = M.Measure(keep, cap, run); Q = questions(m, keep, h); ask = {q[1] for *_, q in Q if q[0] is None}; print("questions", len(Q), "by code", sum(q[0] is not None for *_, q in Q), "for the model", len(ask), collections.Counter(k[0] for _, k, q in Q if q[0] is None))
        if step == "judge": A = m.settle([q for *_, q in Q]); json.dump([[w, k, a, by] for (w, k, _), (a, by) in zip(Q, A)], open(f"{keep}/verdicts-{h}-{run}.json", "w"), ensure_ascii=False, indent=0)
    if step == "count":
        V = [json.load(open(f"{keep}/verdicts-{h}-{r}.json")) for r in (0, 1)]; mod = [(a, b) for a, b in zip(*V) if a[3] == "model"]
        print(f"1 agreement: {sum(a[2] == b[2] for a, b in mod)} of {len(mod)} asked of the model = {sum(a[2] == b[2] for a, b in mod) / len(mod):.1%}; all {sum(a[2] == b[2] for a, b in zip(*V)) / len(V[0]):.1%} of {len(V[0])}")
        for r, v in enumerate(V):
            by, found, tot, alarms, right = collections.defaultdict(list), collections.Counter(), collections.Counter(), [], 0
            for w, k, a, who in v: by[tuple(w)].append((k, a, who))
            for (i, kind, s, bad), q in by.items():
                hit = False
                for (what, t), yes, who in q:
                    f = M.fault(what, yes)
                    if own(kind, s, bad, what, t): hit |= bool(f)
                    else: right += 1; alarms += [(i, kind, what, t, who)] if f else []
                if kind != "NONE": tot[kind] += 1; found[kind] += hit; hit or print("   run", r, "NOT FOUND", i, kind, s, "|", bad)
            print(f"run {r}: 2 found {sum(found.values())} of {sum(tot.values())} = {sum(found.values()) / sum(tot.values()):.1%} {({k: f'{found[k]}/{tot[k]}' for k in tot})}; 3 false alarms {len(alarms)} of {right} = {len(alarms) / right:.1%}")
            for a in alarms: print("      alarm", *a, sep=" | ")
