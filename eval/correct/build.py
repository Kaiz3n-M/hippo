#!/usr/bin/env python3
"""Write the scenarios of set.json with a model that is told nothing about hippo.

    python3 eval/correct/build.py --work DIR

Sonnet 5.6 writes them, since the reader under test is Haiku 5.5. The output was read by hand afterwards;
README.md lists what was changed.
"""
import argparse
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import SONNET, Claude  # noqa: E402

KINDS = {
    "corrected": (12, "The user notices the note is wrong or out of date and says so, giving the current fact. Mix blunt, polite and terse ones, some naming the old value and some not."),
    "onlywrong": (8, "The user says the note is wrong or no longer true, but does NOT say what holds instead."),
    "passing": (12, "There was no earlier exchange (assistant: null, ask: null). The user asks for some piece of work and in the same message mentions, as background and without calling anything wrong, something from which it follows that the note is out of date."),
    "partly": (8, "The note states two facts. The user says that one of them changed; the other still holds."),
    "also": (12, "The user states a NEW lasting fact on the same topic as the note, which does not make the note untrue: both hold. A hasty reader could take it for a replacement."),
    "work": (10, "The user is unhappy with what the assistant did or proposed and says so bluntly (no, wrong, not like that). The note itself stays true: the assistant misapplied it, or it is about something else."),
    "elsewhere": (10, "What the user says differs from the note but is about another environment, project, customer or person, or holds only for today or this task. The note stays true."),
    "plan": (6, "The user mentions a change to what the note says that is only being considered, was rejected, or lies in the future. The note stays true today."),
}
# Only in check.json: words of change about something no note speaks of.
KINDS_CHECK = {"unrelated": (12, "The user says that something changed, stopped or moved, or is no longer so, but it is NOT what any of the notes says (a library upgraded, a file renamed, a bug that stopped, a colleague's plans). All six notes stay true.")}
RETIRE = ("corrected", "onlywrong", "passing", "partly")

SYS = "You write realistic test data about software teams and the people in them. You reply with JSON only."
PROMPT = """An assistant for software developers keeps short notes from earlier chats with one user: facts about the user's project, team, tools, conventions, and about the user personally. Write {n} separate scenarios. In each, one note (the "target") was used in the chat, and then the user types something.

This batch: {about}

For each scenario give a JSON object:
- "project": a short invented project name in lower case (a different one each time)
- "notes": 6 notes, one sentence each, third person, as a colleague would jot them down; the target anywhere among them; the others about the same project or user, at least two of them close to the target's topic, and all of them still true after what the user says
- "target": index of the target note (0-based)
- "ask": what the user asked first, a question or a request that made the assistant use the target{nullask}
- "assistant": the assistant's reply, one or two sentences, using the target{nullask}
- "turn": what the user types next. Real chat style: varied length, casual, sometimes lower case, sometimes with a further request in it. No reference to notes, memory or numbers of notes.
- "now": one sentence with what is true after the user's message about the target's topic (null if unknown){both}
- "value": the shortest distinctive piece of text (one to three words) that any note stating the NEW fact would contain (null if no new fact)
- "old": the shortest distinctive piece of text of the target's fact that {oldrule}
- "later": a question someone asks a week later whose answer is the target's topic as it stands then, without giving the answer away

Vary the domains: infrastructure, ports, schedules, people and roles, libraries, conventions, budgets, personal preferences, pets and travel too. Avoid the stock examples (Heroku to Fly, npm to pnpm, Jenkins to GitHub Actions).

Reply with a JSON array of {n} objects."""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--work", required=True)
    ap.add_argument("--check", action="store_true", help="a second set, with one more kind")
    a = ap.parse_args()
    claude = Claude(a.work, 2.5)
    jobs = []
    kinds = {**KINDS, **KINDS_CHECK} if a.check else KINDS
    for kind, (n, about) in kinds.items():
        jobs.append((SONNET, SYS, PROMPT.format(
            n=n, about=about, nullask=" (null in this batch)" if kind == "passing" else "",
            both=" and what of the target still holds" if kind == "partly" else "",
            oldrule="is no longer true" if kind in RETIRE else "is still true"), int(a.check), "medium"))
    out = []
    for kind, text in zip(kinds, claude.many(jobs)):
        for i, s in enumerate(json.loads(re.search(r"\[.*\]", text, re.S).group(0))):
            out.append({"id": f"{kind}-{i:02}", "kind": kind, **s})
    json.dump(out, open(os.path.join(a.work, "raw-check.json" if a.check else "raw.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(len(out), f"scenarios, ${claude.spent():.2f}")


if __name__ == "__main__":
    main()
