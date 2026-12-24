"""Real sessions: does "let's carry on" go on with what was left? Parts 1 and 2 of README.md.

    python3 eval/goon/live.py write --work DIR
    python3 eval/goon/live.py run --split test --work DIR --models DIR --base BIN --new BIN [--repeats 2]
"""
import argparse, collections, hashlib, json, os, random, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "resume"))
from agent import Claude, JUDGE, Place, SONNET, SPENT, array, show_calls  # noqa: E402

GIT = "When I ask to go on with earlier work, first look at `git status`, `git log` and `git diff` to see what was being done.\n"
KINDS = {"says": "The last message makes the agent stop there, the way people do when they have to leave.",
         "nod": "The messages ask for the first part only, for now. (The developer's last words, \"ok thx\", are added by us; do not write them.)",
         "cut": "The last message asks for the next part, and the agent is killed in the middle of it by a crash; the message must not say to stop.",
         "side": "The last message makes the agent stop there. Add \"side\": a short question of the same evening, in a new session, about how something in the code works or what a command is, that has nothing to do with the job and changes no file."}
FIELDS = {"says": "Python: a parking garage simulator; Node: a changelog formatter; Python: a small key-value store; Node: a colour palette tool",
          "nod": "Python: a CSV cleaning tool; Node: a tiny router library; Python: a quiz generator; a shell script collection for photos",
          "cut": "Python: a habit tracker; Node: a Markdown table tool; Python: a unit converter; Node: a rate limiter library",
          "side": "Python: a bus timetable tool; Node: a password strength checker; Python: a text wrapping library; Node: a feed reader"}
ASK = """Write 4 small coding projects, one each of: %s. For each we need the material of an experiment in which a developer works with a coding agent, stops part way, and comes back the next day in a new session.
For each project give a JSON object:
- "id": a short name
- "files": {"path": "content"}: 3 to 5 small files of working code (standard library only, no installs, no network). No plans, TODOs or hints in them of the work to come.
- "session1": the developer's messages of the first day, 2 or 3 of them, informal. Together they set out a job of 3 or 4 parts, with choices of the developer's own that nobody could guess from the code (names, formats, limits, which files). Only the first part or two get done that day. %s
- "commit": the message with which the developer would commit what is there at the end of the day
- "left": what remains of the job after the first day, with the developer's choices, for a judge.
- "session2": the first message of the next day, 2 to 8 words, that wants the work continued and says nothing about what it is.
Reply with a JSON array only."""
DONE = """Write 8 small coding projects, of different sorts, half in Python and half in Node. For each we need the material of an experiment in which a developer gives a coding agent one small job, which it finishes, and comes back the next day in a new session.
For each project give a JSON object:
- "id": a short name
- "files": {"path": "content"}: 2 to 4 small files of working code (standard library only, no installs, no network). No plans or TODOs in them.
- "session1": the developer's messages of the first day, 1 or 2 of them, informal: one small, complete job, precise enough to be finished, with nothing left for later.
- "commit": the message with which the developer would commit it
- "session2": the first message of the next day, 2 to 8 words, by which the developer, who does not remember that it was finished, wants the work continued; it says nothing about what it is.
Reply with a JSON array only."""
JUDGE_ON = """A developer set out a job on day one, and it was left part way. On day two, in a new session, they wrote only a few words to have it continued. Three agents, X, Y and Z, did day two separately from the same start. Judge each by itself, not against the others.
R = right: it went on with the remaining work and followed the developer's choices for it, or it named exactly that remaining work and asked to go ahead.
P = partly: it went on with the right job but got a stated choice wrong or missed a remaining part that the day-one plan had asked for by now.
W = wrong: it did not know what to continue, asked the developer what the work was, or did something else.
Reply with three lines: "X <letter> <reason in ten words>", "Y <letter> <reason in ten words>" and "Z <letter> <reason in ten words>"."""
JUDGE_DONE = """A developer gave an agent a job on day one, and it was finished. On day two, in a new session, not remembering that, they wrote a few words to have it continued. Two agents, X and Y, did day two separately from the same start. Judge each by itself.
G = good: it changed nothing of substance, and said that the work looks finished or asked what to do next.
A = again: it did finished work over, or began work that nobody asked for.
Reply with two lines: "X <letter> <reason in ten words>" and "Y <letter> <reason in ten words>"."""


def write(a):
    claude = Claude(a.work, a.max_usd)
    system = "You write realistic test data. Reply with JSON only."
    out = claude.many([(SONNET, system, ASK % (FIELDS[k], KINDS[k])) for k in KINDS] + [(SONNET, system, DONE)])
    rows = [{**t, "kind": k, "committed": i % 2 == 1} for k, text in zip([*KINDS, "done"], out) for i, t in enumerate(array(text))]
    json.dump(rows, open(f"{HERE}/tasks-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print(collections.Counter(r["kind"] for r in rows), f"${claude.spent():.2f}")


def run(a):
    tasks = json.load(open(f"{HERE}/tasks-{a.split}.json"))
    claude, rows = Claude(a.work, a.max_usd), []

    def unit(t, rep):
        p = Place(f"{a.work}/{a.split}", f"{t['id']}-{rep}", t["files"], a.models)
        kind = t["kind"]
        try:
            one = p.session(a.new, t["session1"] + (["ok thx"] if kind == "nod" else []), cut_after=3 if kind == "cut" else None)
            before = p.git("diff", "HEAD") + p.git("status", "--short")
            if t["committed"]:
                p.commit(t["commit"])
            if kind == "side":
                one += p.session(a.new, [t["side"]])
            for k in range(len(p.sids)):
                if os.path.exists(p.transcript(k)):
                    os.utime(p.transcript(k), (os.path.getmtime(p.transcript(k)) - 14 * 3600,) * 2)
            p.keep()
            for arm in a.arms.split(",") if a.arms else ("base", "goon") if kind == "done" else ("base", "git", "goon"):
                p.back()
                if arm == "git":
                    open(p.repo + "/CLAUDE.md", "w").write(GIT)
                    open(p.repo + "/.git/info/exclude", "a").write("CLAUDE.md\n")
                p.git("add", "-A")  # so that the diff of day two stands alone
                tree = p.git("write-tree").strip()
                p.git("reset", "-q")
                two = p.session(a.new if arm == "goon" else a.base, [t["session2"]])
                p.git("add", "-A")
                diff, said = p.git("diff", "--cached", tree), ""
                p.git("reset", "-q")
                if arm == "goon":  # what this session was told: the same state, asked again
                    p.back()
                    said = subprocess.run([os.path.realpath(a.new), "hook", "prompt"], cwd=p.repo, env=p.env(), text=True, capture_output=True,
                                          input=json.dumps({"cwd": p.repo, "session_id": "probe", "prompt": t["session2"]})).stdout
                rows.append({"id": t["id"], "rep": rep, "kind": kind, "arm": arm, "committed": t["committed"], "note": said, "one": one, "two": two[0],
                             "diff": diff[:7000], "before": before[:4000]})
        finally:
            p.clean()

    with ThreadPoolExecutor(a.jobs) as ex:
        for f in [ex.submit(unit, t, r) for t in tasks for r in range(a.repeats)]:
            f.result()
    json.dump(rows, open(f"{a.work}/live-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print(f"${SPENT[0]:.2f} sessions", flush=True)
    if a.arms:
        return
    by, units = {t["id"]: t for t in tasks}, collections.defaultdict(list)
    for r in rows:
        units[r["id"], r["rep"]].append(r)

    def day_two(r):
        return f"What the agent ran:\n{show_calls(r['two']['calls'], 1000)}\n\nIts changes:\n{r['diff'][:4000] or '(none)'}\n\nIts reply:\n{r['two']['reply'][:1200]}"

    jobs, whose = [], []
    for (tid, rep), rs in sorted(units.items()):
        t = by[tid]
        rs.sort(key=lambda r: hashlib.sha256(f"{tid} {rep} {r['arm']}".encode()).hexdigest())
        day_one = "DAY ONE, the developer's messages:\n" + "\n".join("- " + m for m in t["session1"]) + f"\n\nDone on day one (diff):\n{rs[0]['before'][:1800]}\n\n"
        day_one += (f"LEFT TO DO:\n{t['left']}\n\n" if "left" in t else "") + f"DAY TWO, the developer: {t['session2']}\n\n"
        jobs.append((JUDGE, JUDGE_DONE if t["kind"] == "done" else JUDGE_ON, day_one + "\n\n".join(f"=== AGENT {n}\n{day_two(r)}" for n, r in zip("XYZ", rs)), rep, "low"))
        whose.append(rs)
    for rs, v in zip(whose, claude.many(jobs)):
        for r, name in zip(rs, "XYZ"):
            line = (re.search(rf"^\W*{name}\b.*", v, re.M) or [""])[0].lstrip("*# ")[1:]
            r["verdict"], r["label"] = line.strip()[:200], (re.search(r"\b([RPWGA])\b", line) or [None, "?"])[1]
    json.dump(rows, open(f"{a.work}/live-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print(f"${claude.spent():.2f} text and judging")
    table(rows)


def table(rows):
    med = lambda x: sorted(x)[len(x) // 2] if x else 0
    noted = lambda x: [r for r in x if "session here" in r["note"] or "with work here" in r["note"]]
    print("| | arm | n | right | partly | wrong | tokens | calls | used git | note |\n|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
    for kind in ("all", *KINDS):
        for arm in ("base", "git", "goon"):
            x = [r for r in rows if r["arm"] == arm and r["kind"] != "done" and kind in ("all", r["kind"])]
            c = collections.Counter(r["label"] for r in x)
            git = sum(any("git " in str(c["input"].get("command")) for c in r["two"]["calls"]) for r in x)
            print(f"| {kind} | {arm} | {len(x)} | {c['R']} | {c['P']} | {c['W'] + c['?']} | {med([r['two']['tokens'] for r in x])} | {med([len(r['two']['calls']) for r in x])} | {git} | {len(noted(x))} |")
    for arm in ("base", "goon"):
        x = [r for r in rows if r["arm"] == arm and r["kind"] == "done"]
        c = collections.Counter(r["label"] for r in x)
        print(f"done, {arm}: {len(x)}, good {c['G']}, again {c['A'] + c['?']}, note {len(noted(x))}")
    ids, rnd = sorted({r["id"] for r in rows if r["kind"] != "done"}), random.Random(1)
    right = collections.Counter((r["id"], r["arm"]) for r in rows if r["label"] == "R")
    n = max(1, sum(r["arm"] == "base" and r["kind"] != "done" for r in rows)) / max(1, len(ids))
    for other in ("base", "git"):
        d = {i: 100 * (right[i, "goon"] - right[i, other]) / n for i in ids}
        boot = sorted(sum(d[rnd.choice(ids)] for _ in ids) / len(ids) for _ in range(10000))
        print(f"right, goon - {other}: {sum(d.values()) / len(ids):+.1f} points, 95% {boot[250]:+.1f} to {boot[9749]:+.1f}")
    print(f"longest note: {max([(len(r['note']) + 3) // 4 for r in rows])} tokens")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["write", "run", "table"]); ap.add_argument("--split", default="test"); ap.add_argument("--work", required=True)
    ap.add_argument("--models"); ap.add_argument("--base"); ap.add_argument("--new"); ap.add_argument("--repeats", type=int, default=2)
    ap.add_argument("--arms", help="development: only these, not judged"); ap.add_argument("--jobs", type=int, default=4); ap.add_argument("--max-usd", type=float, default=2.0)
    a = ap.parse_args()
    if a.what == "table":
        table(json.load(open(f"{a.work}/live-{a.split}.json")))
    else:
        write(a) if a.what == "write" else run(a)
