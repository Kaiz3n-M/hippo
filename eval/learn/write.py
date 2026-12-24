"""Worlds for eval/learn: a person, their notes, and what they ask over eight weeks. Written by Sonnet 5.6, which is told
nothing of hippo, of learning or of what is measured; a script sets the days.

    write.py OUT.json --work DIR --seed N --job "…" [--max-usd N]
"""
import argparse
import json
import os
import pathlib
import random
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from run import SONNET, Claude  # noqa: E402

SYS = "You write realistic, varied material for a study of how people look things up. Reply with JSON only."
NOTES = """Invent a person whose work is: {job}. An assistant keeps short notes for them (one or two sentences each, the way an assistant
would write them down: concrete, with names, numbers, places, tools, reasons). Write 70 notes: 44 about one work project (its hosts,
tools, people, conventions, decisions and why, deadlines, quirks) and 26 about the person (home, family, health, habits, belongings,
preferences, plans). No two notes answer the same question. Use proper names and exact terms as such notes do.
For the notes numbered 1 to 4 also give "later": the same fact after it changed some weeks on, as a full new note.
Reply: {{"project": "<one lower-case word>", "notes": [{{"n": 1, "about": "project" or "person", "text": "...", "later": "..."}}, ...]}}"""
ASKS = """A person ({job}) has an assistant that keeps these notes for them:

{notes}

Write what this person types to the assistant over two months when they need one of these facts. They do not have the notes in front of
them and do not remember how they were worded; they write as people do: short, sometimes sloppy, sometimes roundabout, in their own words.{habit}
Each question must be answerable from its one note alone and make sense by itself, on a day of its own.
- For each of the notes {many}: six questions, asked on six different days.
- For each of the notes {once}: one question.
Then 36 questions they might ask that none of the notes answers, though they sound as if one could: 24 about things near what the notes speak
of, 12 about other parts of their work or life.
Reply: {{"asks": {{"<note number>": ["...", ...], ...}}, "nothing": ["...", ...]}}"""


OWN = """
This person has names of their own for things, people and places that they never told the assistant and that the notes do not hold ("the box
with the emails" for a mail server, "the grumpy one" for a colleague), and mostly uses those or a description instead of the proper name;
the same thing may be called two or three different ways over the weeks."""


def ask(claude, prompt):
    for rep in range(3):
        try:
            return json.loads(re.search(r"\{.*\}", claude(SONNET, SYS, prompt, rep), re.S).group(0))
        except (AttributeError, ValueError):
            pass
    sys.exit("no JSON in three tries")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--work", required=True)
    ap.add_argument("--seed", type=int, required=True)
    ap.add_argument("--job", required=True)
    ap.add_argument("--own-names", action="store_true", help="a person who rarely uses the proper names")
    ap.add_argument("--max-usd", type=float, default=1)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    claude, rnd = Claude(a.work, a.max_usd), random.Random(a.seed)
    w = ask(claude, NOTES.format(job=a.job))
    notes = {int(n["n"]): n for n in w["notes"]}
    # 1 to 4 change, six more are only written down after they were first asked for, 20 more come back too; 16 are asked for once.
    rest = [n for n in sorted(notes) if n > 4]
    rnd.shuffle(rest)
    late, back, once = rest[:6], rest[6:26], rest[26:42]
    many = sorted([1, 2, 3, 4] + late + back)
    shown = "\n".join(f"{n}. {notes[n]['text']}" for n in sorted(notes))
    q = ask(claude, ASKS.format(job=a.job, habit=OWN if a.own_names else "", notes=shown, many=", ".join(map(str, many)), once=", ".join(map(str, sorted(once)))))
    out, days = [], 56
    for n in many:
        asks = q["asks"][str(n)][:6]
        when = sorted(rnd.sample(range(days), len(asks)))
        out += [{"day": d, "q": t, "note": n, "nth": i} for i, (d, t) in enumerate(zip(when, asks))]
    for n in once:
        out.append({"day": rnd.randrange(days), "q": q["asks"][str(n)][0], "note": n, "nth": 0, "once": True})
    out += [{"day": rnd.randrange(days), "q": t, "note": None, "nth": 0} for t in q["nothing"]]
    rnd.shuffle(out)
    out.sort(key=lambda x: x["day"])
    for n in late:  # written down on the day after the first question, before the second
        first = [x["day"] for x in out if x["note"] == n]
        notes[n]["from"] = first[0] + 1
    for n in (1, 2, 3, 4):
        notes[n]["changes"] = 28
    json.dump({"project": w["project"], "notes": [notes[n] for n in sorted(notes)], "asks": out}, open(a.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(f"{a.out}: {len(notes)} notes, {len(out)} questions; ${claude.spent():.2f}")


if __name__ == "__main__":
    main()
