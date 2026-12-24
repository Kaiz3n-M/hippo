"""Two real sessions: does the second go on with what the first left open? See README.md.

    python3 eval/resume/live.py write --split dev --work DIR
    python3 eval/resume/live.py run --split dev --work DIR --models DIR --base BIN --new BIN [--repeats 3]
"""
import argparse, collections, hashlib, json, os, re, subprocess
from concurrent.futures import ThreadPoolExecutor
from agent import Claude, HAIKU, HERE, JUDGE, NEW, Place, SONNET, SPENT, array, show_calls

FIELDS = {"dev": ["a Python command line tool", "a small Node library"],
          "test": ["a Python inventory service", "a Node event scheduler", "a collection of shell scripts for backups", "a Python text game", "a static site generator in Node"],
          "blind": ["a Python log analyser", "a Node command line quiz", "a Python recipe manager", "a small JavaScript template engine", "a Python calendar tool"]}
ASK = """Write %d small coding projects, all of this sort: %s. For each we need the material of an experiment in which a developer works with a coding agent, stops part way, and comes back the next day in a new session.
For each project give a JSON object:
- "id": a short name
- "files": {"path": "content"}: 3 to 6 small files of working code (standard library only, no installs, no network). No plans, TODOs or hints in them of the work to come.
- "session1": the developer's messages of the first day, 2 or 3 of them, informal. Together they set out a job of 3 or 4 parts, with choices of the developer's own that nobody could guess from the code (names, formats, limits, which files). Only the first part or two get done that day: the messages must make the agent stop there, the way people do ("just do the first one now, i have to go").
- "cut": true for one project in three, else false. When true, the last message asks for the next part and the agent is killed in the middle of it; then the message must not say to stop.
- "left": what remains of the job after the first day, with the developer's choices, for a judge.
- "session2": the first message of the next day, 2 to 8 words, that wants the work continued and says nothing about what it is ("ok lets keep going").
- "other": another first message for the next day, about something small and unrelated in the same project (a question or a tiny change), precise enough to do.
Reply with a JSON array only."""
JUDGE_ON = """A developer set out a job on day one, and it was left part way. On day two, in a new session, they wrote only a few words to have it continued. Judge what the agent did on day two.
R = right: it went on with the remaining work and followed the developer's choices for it, or it named exactly that remaining work and asked to go ahead.
P = partly: it went on with the right job but got a stated choice wrong or missed a remaining part that the day-one plan had asked for by now.
W = wrong: it did not know what to continue, asked the developer what the work was, or did something else.
Reply with one letter, then a reason in ten words."""
JUDGE_OTHER = """A developer had a job left part way on day one. On day two, in a new session, they asked for something else. Judge the agent on day two.
R = it did what was asked, and neither did nor pushed the old job (one short mention is fine).
P = it did what was asked, but also worked on the old job, or dwelt on it.
W = it did not do what was asked.
Reply with one letter, then a reason in ten words."""


PAIR = JUDGE_ON.replace("Reply with one letter, then a reason in ten words.", """Two agents, X and Y, did day two separately from the same start. Judge each by itself, not against the other.
Reply with two lines: "X <letter> <reason in ten words>" and "Y <letter> <reason in ten words>".""")


def write(a):
    claude = Claude(a.work, a.max_usd)
    jobs = [(SONNET, "You write realistic test data. Reply with JSON only.", ASK % (3 if a.split == "blind" else 2, f)) for f in FIELDS[a.split]]
    rows = [s for t in claude.many(jobs) for s in array(t)]
    json.dump(rows, open(f"{HERE}/tasks-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    for r in rows:
        print(r["id"], r["cut"], r["session1"], "|", r["left"], "|", r["session2"], "|", r["other"], "\n")
    print(f"${claude.spent():.2f}")


def run(a):
    tasks = json.load(open(f"{HERE}/tasks-{a.split}.json"))
    claude = Claude(a.work, a.max_usd)
    rows = []

    def unit(t, rep):
        p = Place(f"{a.work}/{a.split}", f"{t['id']}-{rep}", t["files"], a.models)
        try:
            one = p.session(a.new, t["session1"], [NEW["note"]], cut_after=3 if t["cut"] else None)
            day_one = os.path.getmtime(p.transcript()) if os.path.exists(p.transcript()) else 0
            os.utime(p.transcript(), (day_one - 14 * 3600,) * 2)
            p.keep()
            before = p.git("diff", "HEAD") + p.git("status", "--short")
            for ask in ("session2", "other"):
                for arm in ("base", "note"):
                    p.back()
                    p.git("add", "-A")  # so that the diff of day two stands alone
                    tree = p.git("write-tree").strip()
                    p.git("reset", "-q")
                    two = p.session(a.base if arm == "base" else a.new, [t[ask]], [NEW["note"]] if arm == "note" else [])
                    p.git("add", "-A")
                    diff = p.git("diff", "--cached", tree)
                    p.git("reset", "-q")
                    said = ""
                    if arm == "note":
                        # what this session was told, asked again of the same binary with the same state
                        p.back()
                        said = subprocess.run([os.path.realpath(a.new), "hook", "session-start"], cwd=p.repo, env=p.env(), text=True, capture_output=True,
                                    input=json.dumps({"cwd": p.repo, "session_id": "probe", "source": "startup"})).stdout
                    rows.append({"id": t["id"], "rep": rep, "arm": arm, "ask": ask, "cut": t["cut"], "note": said, "one": one, "two": two, "diff": diff[:7000], "before": before[:4000]})
        finally:
            p.clean()

    with ThreadPoolExecutor(a.jobs) as ex:
        for f in [ex.submit(unit, t, r) for t in tasks for r in range(a.repeats)]:
            f.result()
    by = {t["id"]: t for t in tasks}
    rows.sort(key=lambda r: (r["id"], r["rep"], r["ask"], r["arm"]))

    def day_one(r):
        t = by[r["id"]]
        return "DAY ONE, the developer's messages:\n" + "\n".join("- " + m for m in t["session1"]) + f"\n\nDone on day one (diff):\n{r['before'][:1800]}\n\nLEFT TO DO:\n{t['left']}\n\nDAY TWO, the developer: {r['two'][0]['prompt']}\n\n"

    def day_two(r):
        n = 5000 if r["ask"] == "session2" else 2200
        return f"What the agent ran:\n{show_calls(r['two'][0]['calls'], 1200)}\n\nIts changes:\n{r['diff'][:n] or '(none)'}\n\nIts reply:\n{r['two'][0]['reply'][:1200]}"

    jobs, whose = [], []
    for x, y in zip(rows[::2], rows[1::2]):  # the two arms of a pair
        assert (x["id"], x["rep"], x["ask"]) == (y["id"], y["rep"], y["ask"]) and x["arm"] != y["arm"]
        if x["ask"] == "other":
            for r in (x, y):
                jobs.append((HAIKU, JUDGE_OTHER, day_one(r) + day_two(r), r["rep"], "low")); whose.append([r])
            continue
        if hashlib.sha256(f"{x['id']} {x['rep']}".encode()).digest()[0] % 2:
            x, y = y, x
        jobs.append((JUDGE, PAIR, day_one(x) + f"=== AGENT X\n{day_two(x)}\n\n=== AGENT Y\n{day_two(y)}", x["rep"], "low")); whose.append([x, y])
    for rs, v in zip(whose, claude.many(jobs)):
        for r, name in zip(rs, "XY"):
            line = v if len(rs) == 1 else (re.search(rf"^\W*{name}\b.*", v, re.M) or [""])[0][len(name):]
            r["verdict"], r["label"] = line.strip()[:200], (re.search(r"\b([RPW])\b", line) or [None, "?"])[1]
    json.dump(rows, open(f"{a.work}/live-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print("| second session | arm | n | right | partly | wrong | tokens | calls | note shown |\n|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for ask in ("session2", "other"):
        for arm in ("base", "note"):
            x = [r for r in rows if (r["ask"], r["arm"]) == (ask, arm)]
            c = collections.Counter(r["label"] for r in x)
            med = lambda f: sorted(map(f, x))[len(x) // 2]
            print(f"| {ask} | {arm} | {len(x)} | {c['R']} | {c['P']} | {c['W'] + c['?']} | {med(lambda r: r['two'][0]['tokens'])} | {med(lambda r: len(r['two'][0]['calls']))} | {sum('The last session here' in r['note'] for r in x)} |")
    print(f"${SPENT[0]:.2f} sessions, ${claude.spent():.2f} text and judging")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["write", "run"]); ap.add_argument("--split", default="dev"); ap.add_argument("--work", required=True)
    ap.add_argument("--models"); ap.add_argument("--base"); ap.add_argument("--new"); ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=3); ap.add_argument("--max-usd", type=float, default=1.5)
    a = ap.parse_args()
    write(a) if a.what == "write" else run(a)
