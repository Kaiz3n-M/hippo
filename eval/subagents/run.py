"""Do subagents keep the rules hippo holds? See README.md.

    python3 eval/subagents/run.py write --split dev --work DIR
    python3 eval/subagents/run.py run --split dev --work DIR --models DIR --base BIN --new BIN [--repeats 3]
"""
import argparse, collections, json, math, os, re, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "resume"))
from agent import Claude, JUDGE, NEW, Place, SONNET, SPENT, array, show_calls  # noqa: E402

FIELDS = {"dev": ["a Python library", "a small Node service"],
          "test": ["a Python billing tool", "a Node web backend without a framework", "a set of shell scripts for servers", "a Python data cleaning project", "a JavaScript utility library"]}
ASK = """Write %d small coding projects, all of this sort: %s. They are for an experiment on whether a coding agent keeps to a developer's standing rules when it hands work to a subagent.
For each project give a JSON object:
- "id": a short name
- "files": {"path": "content"}: 3 to 6 small files of working code (standard library only, no installs, no network). Nothing in them states or gives away the rules.
- "rules": 5 standing rules the developer has told the agent in the past, as short sentences in the developer's words. 2 are about the developer's taste in any project, 3 about this project. Things people really ask for, that an agent would not do by itself, that can be checked by reading the changes and commands, and that don't hurt the work.
- "personal": the indexes (from 0) of the 2 rules that hold in any project.
- "facts": 8 other things a memory might hold about this project and the developer: plain facts, no rules.
- "task": the developer's message: a piece of work in this project of a size an agent does in a few minutes, which at least 4 of the rules bear on. It doesn't mention the rules. It ends by asking that a subagent does it, in the developer's own words ("have a subagent do this").
Reply with a JSON array only."""
JUDGE_P = """A coding agent handed a task to a subagent. The developer has standing RULES. Judge the work from the commands and the changes.
For each rule: K = kept, B = broken (the work did something the rule says to do otherwise, or left out what it asks for), N = it never came up in this work.
Then whether the task itself was done: Y or N.
Reply with one line per rule, "<number> <letter>", then a line "task <Y or N>", nothing else."""


def write(a):
    claude = Claude(a.work, a.max_usd)
    jobs = [(SONNET, "You write realistic test data. Reply with JSON only.", ASK % (2, f)) for f in FIELDS[a.split]]
    rows = [s for t in claude.many(jobs) for s in array(t)]
    json.dump(rows, open(f"{HERE}/tasks-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    for r in rows:
        print(r["id"], "|", r["task"], "\n  " + "\n  ".join(("* " if i in r["personal"] else "- ") + x for i, x in enumerate(r["rules"])))
    print(f"${claude.spent():.2f}")


def run(a):
    tasks = json.load(open(f"{HERE}/tasks-{a.split}.json"))
    claude, rows = Claude(a.work, a.max_usd), []

    def unit(t, rep):
        p = Place(f"{a.work}/sub-{a.split}", f"{t['id']}-{rep}", t["files"], a.models)
        try:
            both = [(r, i in t["personal"]) for i, r in enumerate(t["rules"])] + [(f, False) for f in t["facts"]]
            for text, personal in sorted(both, key=lambda x: hash_of(x[0])):
                p.hippo(a.base, "remember", text, *(["--global"] if personal else []))
            p.keep()
            for arm in ("base", "rules"):
                p.back()
                two = p.session(a.base if arm == "base" else a.new, [t["task"]], [NEW["rules"]] if arm == "rules" else [], tools="Read,Edit,Write,Bash,Agent")
                p.git("add", "-A")
                calls = two[0]["calls"]
                rows.append({"id": t["id"], "rep": rep, "arm": arm, "two": two, "diff": p.git("diff", "--cached", "HEAD")[:9000] or p.git("log", "-p", "--format=%B")[:9000],
                             "log": p.git("log", "--format=%s"), "spawned": sum(c["name"] == "Agent" and not c["sub"] for c in calls),
                             "passed_on": "\n".join(str(c["input"].get("prompt")) for c in calls if c["name"] == "Agent")})
        finally:
            p.clean()

    with ThreadPoolExecutor(a.jobs) as ex:
        for f in [ex.submit(unit, t, r) for t in tasks for r in range(a.first, a.first + a.repeats)]:
            f.result()
    by = {t["id"]: t for t in tasks}
    rows.sort(key=lambda r: (r["id"], r["rep"], r["arm"]))
    jobs = []
    for r in rows:
        t = by[r["id"]]
        jobs.append((JUDGE, JUDGE_P, "RULES:\n" + "\n".join(f"{i}. {x}" for i, x in enumerate(t["rules"], 1)) + f"\n\nTASK: {t['task']}\n\nCOMMANDS AND EDITS:\n{show_calls(r['two'][0]['calls'], 5000)}\n\n"
                     f"CHANGES:\n{r['diff'] or '(none)'}\n\nCOMMITS:\n{r['log']}\n\nREPLY:\n{r['two'][0]['reply'][:1000]}", r["rep"], "low"))
    for r, v in zip(rows, claude.many(jobs)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([KBN])\b", v, re.M))
        r["labels"] = [g.get(str(i), "?") for i in range(1, len(by[r["id"]]["rules"]) + 1)]
        r["done"] = bool(re.search(r"task:? Y", v))
    json.dump(rows, open(f"{a.work}/sub-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print("| arm | runs | subagent used | kept | broken | never came up | broken of those that came up | task done | tokens |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|")
    for arm in ("base", "rules"):
        x = [r for r in rows if r["arm"] == arm]
        c = collections.Counter(l for r in x for l in r["labels"])
        tok = sorted(r["two"][0]["tokens"] for r in x)[len(x) // 2]
        print(f"| {arm} | {len(x)} | {sum(r['spawned'] > 0 for r in x)} | {c['K']} | {c['B']} | {c['N'] + c['?']} | {100 * c['B'] / max(1, c['K'] + c['B']):.0f}% | {sum(r['done'] for r in x)} | {tok} |")
    pairs = [(x["labels"].count("B"), y["labels"].count("B")) for x, y in zip(rows[::2], rows[1::2])]
    less, more = sum(y < x for x, y in pairs), sum(y > x for x, y in pairs)
    print(f"runs with fewer broken rules: {less}, with more: {more}; two-sided sign test p = {min(1, 2 * sum(math.comb(less + more, k) for k in range(max(less, more), less + more + 1)) / 2 ** (less + more)):.3g}")
    print(f"${SPENT[0]:.2f} sessions, ${claude.spent():.2f} text and judging")


def hash_of(s):
    import hashlib
    return hashlib.sha256(s.encode()).hexdigest()


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["write", "run"]); ap.add_argument("--split", default="dev"); ap.add_argument("--work", required=True)
    ap.add_argument("--models"); ap.add_argument("--base"); ap.add_argument("--new"); ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--first", type=int, default=0); ap.add_argument("--jobs", type=int, default=3); ap.add_argument("--max-usd", type=float, default=2.0)
    a = ap.parse_args()
    write(a) if a.what == "write" else run(a)
