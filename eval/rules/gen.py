"""Writes train.json: memories that are rules and memories that are facts, of projects that are in no test. From these
come the weights in src/rules.rs (fit.py). Haiku 5.5.   python3 eval/rules/gen.py --work DIR"""
import argparse, json, os, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import Claude, HAIKU  # noqa: E402

PROJECTS = ["a Kotlin Android app for bird watchers", "a Terraform repository for a regional hospital", "a React shop front for a tea merchant",
            "a Go service that books meeting rooms", "a C++ firmware for a greenhouse controller", "a Django site for a municipal swimming pool",
            "a dbt and Airflow pipeline for a bus company", "a Swift app for learning sheet music", "a PHP plugin for event tickets",
            "a Rust command line tool for renaming scans", "a Jupyter based study of traffic noise", "a Vue dashboard and Node API for a bakery chain"]
MORE = ["a Scala service that matches blood donations", "an Elixir chat server for a chess club", "a TypeScript browser extension that saves recipes",
        "an Ansible setup for a small radio station", "a Flutter app for a parcel locker network", "a C# tool that reads dental scans",
        "a Laravel site for a chain of campsites", "a Perl script collection at a printing works", "a Python bot that sorts support mail for a bank",
        "an embedded Rust driver for e-paper price tags", "a Next.js site for a film festival", "a Julia model of river sediment"]
SYS = "You write realistic test data. Reply with one JSON object only."
ASK = """A coding agent keeps short notes over months of work with a developer. Write 70 of them for one project: %s.

"rules": 30 notes that say how the work is to be done here, which an agent has to keep to in every later task they touch: conventions, corrections,
prohibitions, required steps, where things go, what a change must come with, how things are written or named. Word them as unevenly as real notes: at
least half must not use always, never, must, should, do not, only, avoid, every, prefer or rule, and just state how it is ("Migrations are written by hand",
"Log lines go through logger.ts", "Dates in reports are ISO", "Two reviewers sign a schema change").
"facts": 40 notes of any other kind that such an agent keeps: what something is or where it runs, who does what, causes of bugs that were fixed, decisions
about the product, versions, numbers, incidents, plans, customers. Some of them do use words like always, never, must, only, every or should ("The export
always failed on Mondays because of the backup", "The vendor only answers mails before noon").

One or two sentences each, concrete, with invented names and reasons, all different. Reply: {"rules": [...], "facts": [...]}"""
LONG = """
The notes here are longer than usual: one to three sentences, most of them with the reason, the incident or the numbers behind them, in both kinds, so that
length and reasons do not tell the two apart. Among the facts, a good many are technical: how the program works today, what was built and why, which
values a format has, what a library does. Among the rules, some look technical too, but each binds whoever changes the code next."""
USER = """A coding agent keeps short notes about the developer it works with, true in every project. Write 70, %s

"rules": 30 notes on how the developer wants the agent to work or answer (style, language, commits, tests, questions, tools), worded unevenly, half of them
without want, prefer, like, always or never. "facts": 40 notes that are plain facts about the person: work, family, places, health, hobbies, machines,
habits, some with words like always, never, likes or prefers that say nothing about how the agent is to work. Third person, one sentence each, all
different. Reply: {"rules": [...], "facts": [...]}"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, 1.5)
    people = ["a data engineer who commutes by train and has two children", "a retired teacher who maintains an open source library",
              "a contractor who works for four clients at once", "a hospital physicist who writes analysis scripts"]
    names = PROJECTS + ["user 1", "user 2"] + MORE + people
    jobs = [(HAIKU, SYS, ASK % p) for p in PROJECTS] + [(HAIKU, SYS, USER % w) for w in ("a backend developer in her fifties.", "a student who builds games.")]
    jobs += [(HAIKU, SYS, ASK % p + LONG) for p in MORE] + [(HAIKU, SYS, USER % (p + ". Each note begins with \"User\".")) for p in people]
    with ThreadPoolExecutor(3) as ex:
        texts = list(ex.map(lambda j: claude(*j), jobs))
    out = {}
    for n, t in zip(names, texts):
        d = json.loads(t[t.index("{"): t.rindex("}") + 1], strict=False)
        out[n] = {k: [x if isinstance(x, str) else x["text"] for x in d[k]] for k in ("rules", "facts")}
    # One reply had everything under "rules", in the order asked for.
    for d in out.values():
        if not d["facts"]:
            d["rules"], d["facts"] = d["rules"][:30], d["rules"][30:]
    json.dump(out, open(HERE + "/train.json", "w"), indent=0, ensure_ascii=False)
    print({n: (len(d["rules"]), len(d["facts"])) for n, d in out.items()}, f"{len(jobs)} runs, ${claude.spent():.2f}")


main()
