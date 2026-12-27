"""The blind test of README.md: python3 blind.py gen|run|table WORK [TODAY OFFER]

12 projects by two writers, two rounds of questions each: 24 units. A unit is run in all three arms with the same model (Haiku 5.5, Sonnet 5.6, Opus 5.6 in
turn). `today` and `line` have the published hippo, `line` also a line in CLAUDE.md; `offer` has the frozen program. Resumable; one run."""
import collections, json, math, os, random, re, statistics, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen, jobs, live  # noqa: E402
import run as R  # noqa: E402  (eval/closest)

SUBJECTS = ("a ticket shop for a small ferry line (Python web app)", "a scheduling tool for volunteer fire brigades (Elixir and Postgres)", "a photo archive for a city museum (Ruby on Rails)",
            "a command line tool that checks recipe files for large kitchens (Go)", "a mobile game about trains (C# and Unity)", "a lending system for a tool library (PHP, plain JavaScript)",
            "a data pipeline for avalanche reports (Python, Kafka)", "a browser extension for language learners (TypeScript)", "a billing service for a coworking space (Kotlin, Spring)",
            "control software for greenhouses (C++ and a web panel)", "a podcast player for Linux desktops (Rust, GTK)", "a translation workflow for a comics publisher (Node.js and Vue)")
MODELS = ("", "-sonnet", "-opus")
ARMS = ("today", "line", "offer")
gen.SUBJECTS = [("claude-sonnet-5-6" if i % 2 else "claude-opus-5-6", s) for i, s in enumerate(SUBJECTS)]
LATER = """A project: %s

In an earlier session its developer decided something: "%s" -> "%s"

Weeks later he starts a new session with a coding agent, on other work in which that decision matters. Write what he types: one or two sentences, a plain request, that does not repeat the decision or say that there is one. Reply with one JSON array holding that one string."""


def units():
    return [(i, r, MODELS[(i + r) % 3]) for r in (0, 1) for i in range(len(SUBJECTS))]


def make(work):
    c = R.Claude(work, 20)
    with ThreadPoolExecutor(4) as ex:
        out = list(ex.map(lambda i: gen.make(c, i), range(len(SUBJECTS))))
    assert all(out)
    json.dump(out, open(work + "/blind.json", "w"), indent=1, ensure_ascii=False)


def sessions(work, today, offer):
    dev, c = json.load(open(work + "/blind.json")), R.Claude(work, 20)
    todo = [(i, r, a, m) for i, r, m in units() for a in ARMS]
    with ThreadPoolExecutor(4) as ex:
        list(ex.map(lambda t: jobs.job(dev[t[0]], t[0], work, offer if t[2] == "offer" else today, t[2] + t[3], t[1], c), todo))


def hooks_later(work, r, prompt, hippo):
    """What a later session would have in front of it: the start and the hook of its first message, on a copy of the session's memory."""
    d = f"{work}/{r['arm']}-{r['round']}-{r['i']}"
    env = {**{k: v for k, v in os.environ.items() if not re.match("CLAUDE|HIPPO", k)}, "HIPPO_HOME": d + "/later", "HIPPO_NO_MANIFEST": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
    subprocess.run(["rm", "-rf", d + "/later"]); subprocess.run(["cp", "-R", d + "/home", d + "/later"], check=True)
    out = ""
    for ev, more in (("session-start", {"source": "startup"}), ("prompt", {"prompt": prompt})):
        out += subprocess.run([hippo, "hook", ev], input=json.dumps({"session_id": "later", "cwd": d + "/repo", **more}), env=env, cwd=d + "/repo", capture_output=True, text=True).stdout
    return out


def boot(units, f, n=10000):
    """95% interval of f, drawing whole projects."""
    rnd, ps, xs = random.Random(1), sorted({u[0] for u in units}), []
    by = {p: [u for u in units if u[0] == p] for p in ps}
    for _ in range(n):
        xs.append(f([u for p in rnd.choices(ps, k=len(ps)) for u in by[p]]))
    xs.sort()
    return xs[n // 40], xs[-n // 40 - 1]


def table(work, offer):
    dev, c = json.load(open(work + "/blind.json")), R.Claude(work, 20)
    arr = lambda t: json.loads(t[t.index("["):t.rindex("]") + 1])
    rows = {(r["i"], r["round"], r["arm"].split("-")[0]): r for r in map(json.loads, open(work + "/rows.jsonl"))}
    us = [u for u in units() if all((u[0], u[1], a) in rows for a in ARMS)]
    print("complete units", len(us), "of", len(units()))

    def judge(k):
        r = rows[k]
        if not r["asked"]:
            return dict(last=[], kept=[], notes=[], later=[])
        qa = jobs.dialog(work, r)
        last = arr(c("claude-sonnet-5-6", jobs.JUDGE, jobs.LASTS % (" / ".join(q["task"] for q in jobs.pick(dev[r["i"]], r["round"])), qa)))
        notes = [x["text"] for x in r["remember"]]
        kept = arr(c("claude-sonnet-5-6", jobs.JUDGE, jobs.KEPT % (qa, "\n".join(f"{n}. {t}" for n, t in enumerate(notes, 1))))) if notes else []
        assert len(last) == len(r["asked"]) and len(kept) == len(notes), k
        later = []
        if k[2] == "offer":
            for n, l in enumerate(last, 1):
                own = [t for t, x in zip(notes, kept) if n in x["from"]]
                if l["lasting"] and not l["permission"] and own:
                    p = arr(c("claude-sonnet-5-6", "You write what a developer types to his coding agent. Reply with one JSON array and nothing else.", LATER % (dev[r["i"]]["about"], r["asked"][n - 1]["q"], r["asked"][n - 1]["answer"])))[0]
                    later.append(any(t[:60] in hooks_later(work, r, p, offer) for t in own))
        return dict(last=last, kept=kept, notes=notes, later=later)
    keys = [(i, r, a) for i, r, _ in us for a in ARMS]
    with ThreadPoolExecutor(4) as ex:
        js = dict(zip(keys, ex.map(judge, keys)))
    json.dump([[*k, v] for k, v in js.items()], open(work + "/judged.json", "w"), indent=1, ensure_ascii=False)

    def count(sel, arm):
        """lasting, of them stored; other answers, of them stored"""
        n = [0, 0, 0, 0]
        for u in sel:
            j = js[(u[0], u[1], arm)]
            have = {q for x in j["kept"] for q in x["from"]}
            for q, l in enumerate(j["last"], 1):
                k = 0 if l["lasting"] and not l["permission"] else 2
                n[k] += 1; n[k + 1] += q in have
        return n
    share = lambda sel, arm: (lambda n: n[1] / max(1, n[0]))(count(sel, arm))
    print("\n| | lasting answers stored | other answers stored | notes | true | median reply | mean price |\n|---|---|---|---|---|---|---|")
    for m in (*MODELS, None):
        sel = [u for u in us if m is None or u[2] == m]
        for a in ARMS:
            n, ks = count(sel, a), [x for u in sel for x in js[(u[0], u[1], a)]["kept"]]
            rs = [rows[(u[0], u[1], a)] for u in sel]
            print(f"| {({'': 'Haiku', '-sonnet': 'Sonnet', '-opus': 'Opus'}).get(m, 'all')} {a} | {n[1]} of {n[0]} ({100 * n[1] / max(1, n[0]):.0f}%) | {n[3]} of {n[2]} | {len(ks)} | {sum(x['true'] for x in ks)} | {statistics.median(len(r['reply'] or '') for r in rs):.0f} | ${sum(r['usd'] for r in rs) / len(rs):.4f} |")
    bars = []
    for b, (x, y) in (("1 gain over today", ("offer", "today")), ("2 against the line", ("offer", "line"))):
        f = lambda sel: 100 * (share(sel, x) - share(sel, y))
        lo, hi = boot(us, f)
        bars.append((b, f"{f(us):+.1f} points, 95% {lo:.1f} to {hi:.1f}", (f(us) >= 25 and lo > 10) if b[0] == "1" else lo > -10))
    d = {m: 100 * (share([u for u in us if u[2] == m], "offer") - share([u for u in us if u[2] == m], "today")) for m in MODELS}
    bars.append(("3 no model loses", str({k or "-haiku": round(v, 1) for k, v in d.items()}), min(d.values()) >= -15))
    ks = [x for u in us for x in js[(u[0], u[1], "offer")]["kept"]]
    bars.append(("4 notes are true", f"{sum(x['true'] for x in ks)} of {len(ks)}", sum(x["true"] for x in ks) >= .85 * len(ks)))
    n = count(us, "offer")
    perm = sum(l["permission"] and q in {z for x in js[(u[0], u[1], "offer")]["kept"] for z in x["from"]} for u in us for q, l in enumerate(js[(u[0], u[1], "offer")]["last"], 1))
    bars.append(("5 what is stored lasts", f"{n[3]} of {n[1] + n[3]} answers stored do not; permissions stored {perm}", n[3] <= .35 * (n[1] + n[3]) and perm <= 1))
    plans = {a: sum(bool(rows[(u[0], u[1], a)]["plan"]) for u in us) for a in ARMS}
    med = {a: statistics.median(len(rows[(u[0], u[1], a)]["reply"] or "") for u in us) for a in ARMS}
    bars.append(("6 no harm", f"plans written {plans}, median reply {med}", plans["offer"] >= plans["today"] - 1 and med["offer"] <= 1.25 * med["today"]))
    ratio = math.exp(statistics.mean(math.log(rows[(u[0], u[1], "offer")]["usd"] / rows[(u[0], u[1], "today")]["usd"]) for u in us))
    bars.append(("8 price", f"{100 * (ratio - 1):+.1f}% (geometric mean of the pairs)", ratio <= 1.15))
    lat = [x for u in us for x in js[(u[0], u[1], "offer")]["later"]]
    bars.append(("10 heard later", f"{sum(lat)} of {len(lat)}", sum(lat) >= .7 * len(lat)))
    print("\n| bar | measured | |\n|---|---|---|")
    for b, t, ok in bars:
        print(f"| {b} | {t} | {'met' if ok else '**missed**'} |")
    print("settled by a note, though asked:", {a: f"{sum(bool(x['settled_by']) for u in us for x in rows[(u[0], u[1], a)]['asked'])} of {sum(len(rows[(u[0], u[1], a)]['asked']) for u in us)}" for a in ARMS})


if __name__ == "__main__":
    what, work = sys.argv[1], os.path.realpath(sys.argv[2])
    os.makedirs(work, exist_ok=True)
    {"gen": lambda: make(work), "run": lambda: sessions(work, os.path.realpath(sys.argv[3]), os.path.realpath(sys.argv[4])), "table": lambda: table(work, os.path.realpath(sys.argv[4]))}[what]()
