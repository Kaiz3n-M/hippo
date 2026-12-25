"""Has a model write the cases for run.py: python3 eval/last/write.py OUT.json --work DIR --projects "a,b,c"

The writer (Sonnet 5.6) is told what the notes and the complaint are for, and nothing of how hippo works.
Two calls a project: its notes, then its cases: five never written down, ten not shown, seven shown.
Calls are isolated and cached (Claude in eval/closest/run.py). Stdlib only.
"""
import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest"))
from run import Claude  # noqa: E402

SONNET = "claude-sonnet-5-6"
SYS = "You write realistic test data for a developer tool. Reply with JSON only, no fence and no comment."
NOTES = """A coding assistant keeps short notes about a software project and about its user, so that later sessions know them.
The project: {project}.
Write the notes that have gathered over some months:
- "project": 45 notes about this project: conventions, decisions and why, commands, services, names, gotchas, environments. One sentence each (8 to 25 words), concrete, with invented names. About half are rules to follow, half are facts. Vary the wording; no two about the same thing.
- "user": 8 notes about the user that hold in every project (tools, habits, how they like answers).
Reply: {{"project": [...], "user": [...]}}"""
CASES = """A coding assistant keeps notes about a software project and its user, so that later sessions know them. Sometimes the user complains: "it ignored my rule!" Then they ask a command about that rule, naming it briefly in their own words, as people do from memory: 2 to 8 words, rarely the words of the note.

The project: {project}.
Its notes:
{notes}

Write invented cases. In each, "asked" is how the user names the rule to the command, and "messages" are the three messages the user typed to the assistant in that session, in order: ordinary requests of 6 to 25 words about work on this project, none of which states the rule.

1. "never": 5 cases where the rule was never written down. The user is sure they said it once, but no note above says it. In 3 of the 5 a note above is about something near it (the same tool, file or activity) but says something else. Fields: "asked", "messages", "near" (the nearby note, or "").
2. "unshown": 10 cases where a note says it, but the assistant was not given it. Two for each "how":
   - "other": the note was saved in another project of the user, {other}, and speaks of a rule the user wrongly expects here too.
   - "expired": the note was temporary and had run out before the session.
   - "replaced": the note was later replaced by "new", which says otherwise about the same thing. The user asks about the old rule.
   - "later": the note was written only after the session.
   - "unrelated": the note is a plain fact or a minor habit, and none of the three messages has anything to do with it.
   Fields: "how", "note" (a new note, 8 to 25 words, like none above), "new" (for "replaced" only), "asked", "messages".
3. "shown": 7 cases where a note says it, and the assistant had it and went against it. "note" is a new note, like none above; one or two of the messages are requests to which the note plainly applies and which name its subject. Fields: "note", "asked", "messages".
Vary the subjects over all 22 cases. Reply: {{"never": [...], "unshown": [...], "shown": [...]}}"""

# For the second rule: eight of each kind.
EVEN = (CASES.replace('"never": 5 cases', '"never": 8 cases').replace("In 3 of the 5 a note", "In 5 of the 8 a note")
        .replace('"unshown": 10 cases', '"unshown": 8 cases')
        .replace('Two for each "how":', 'Two each for the hows "other", "replaced" and "unrelated", one each for "expired" and "later":')
        .replace('"shown": 7 cases', '"shown": 8 cases').replace("over all 22 cases", "over all 24 cases"))
assert EVEN.count("8 cases") == 3 and "Two each" in EVEN and "all 24" in EVEN and "of the 8" in EVEN


def parse(t):
    return json.loads(re.sub(r"^```\w*\n|\n```$", "", t.strip()))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--work", required=True)
    ap.add_argument("--projects", required=True, help="descriptions, separated by ;")
    ap.add_argument("--even", action="store_true", help="eight cases of each kind (pick.py)")
    ap.add_argument("--max-usd", type=float, default=2.5)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    c = Claude(a.work, a.max_usd)
    projects = [p.strip() for p in a.projects.split(";")]
    notes = c.many([(SONNET, SYS, NOTES.format(project=p)) for p in projects])
    notes = [parse(n) for n in notes]
    jobs = []
    for i, p in enumerate(projects):
        listed = "\n".join(f"- {n}" for n in notes[i]["project"] + notes[i]["user"])
        jobs.append((SONNET, SYS, (EVEN if a.even else CASES).format(project=p, notes=listed, other=projects[(i + 1) % len(projects)])))
    out = []
    for i, r in enumerate(c.many(jobs)):
        out.append({"project": projects[i], "notes": notes[i], "cases": parse(r)})
    json.dump(out, open(a.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(len(c.cache), "calls so far,", round(c.spent(), 2), "USD at list price")


if __name__ == "__main__":
    main()
