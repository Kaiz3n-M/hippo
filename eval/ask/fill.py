"""Over 5,000 unrelated memories to enlarge a store with: facts about other people and other projects, up to 20 for each of 330
invented names, written by Claude Haiku 5.5.

    python3 eval/ask/fill.py WORK_DIR eval/ask/fill.jsonl

Every fact has its owner's name in it, so none is about the user or the project a question is asked in. They are
near neighbours on purpose: what other people drive, eat and forget, what other projects deploy with. Stdlib only.
"""
import json
import pathlib
import random
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from run import HAIKU, Claude  # noqa: E402

A = "Bram Cato Dov Eluned Fenna Goran Hesper Idris Jorun Kestrel Lazar Mireille Nadir Oriel Pascoe Quilla Rurik Sunniva Tibor Ulla Vesna Wendel Xanthe Yorick Zelda".split()
B = "Abernall Brzoska Corvane Dallimore Estevao Farquind Gallowhay Hartnoll Ivarsen Jankovar Kettleby Lindqvar Mossgrave Nørholt Oduyemi".split()
C = "Amber Basalt Cinder Drift Ember Flint Garnet Hollow Iron Juniper Kelp Lichen Marble Nimbus Onyx Pewter Quartz Rust Slate Thistle Umber Velvet Willow Yarrow Zinc".split()
D = "anvil beacon crate dock engine forge gauge harbor index jib".split()
THEMES = {
    "person": ["a colleague of the user", "a relative of the user", "a neighbour of the user", "a client of the user", "a friend of the user"],
    "project": ["a web shop", "a mobile app", "a data pipeline", "a command-line tool", "an internal billing or HR system", "a game", "an embedded device", "a machine-learning service", "an open-source library", "a booking platform"],
}
SYS = "You write realistic test data. Reply with the lines only."


def names():
    r = random.Random(5)
    people = [f"{a} {b}" for a in A for b in B]
    projects = [f"{a}{b}" for a in C for b in D]
    first = [("person", n) for n in r.sample(people, 125)] + [("project", n) for n in r.sample(projects, 125)]
    left = [("person", n) for n in people if ("person", n) not in first and not n.startswith("Bram")]
    left += [("project", n) for n in projects if ("project", n) not in first]
    return first + r.sample(left, 80)


def main():
    claude = Claude(sys.argv[1], 1.0)
    r, jobs, all_names = random.Random(6), [], names()
    for kind, n in all_names:
        what = r.choice(THEMES[kind])
        topics = ("home, family, health, food, travel, money, pets, hobbies, work, schedule, belongings, preferences" if kind == "person" else
                  "stack, database, deploys, ports and URLs, conventions, tests, CI, team and contacts, incidents, decisions and why, limits, releases, licences, costs")
        jobs.append((HAIKU, SYS, f"{n} is {what}. Write 20 separate facts that a coding assistant might have saved about {n} over a year, one per line, no numbering. "
                     f"Cover different topics out of: {topics}. Each is one self-contained sentence of 8 to 25 words with concrete details (names, numbers, dates, tools), "
                     f"varied in form, and each contains the name \"{n}\". Never mention the user."))
    seen, out = set(), []
    for (_, n), t in zip(all_names, claude.many(jobs)):
        for l in t.splitlines():
            l = re.sub(r"^[-*\d.)\s]+", "", l).strip()
            if n in l and 30 <= len(l) <= 260 and l not in seen and not re.search(r"\b(the|your) user\b", l, re.I):
                seen.add(l)
                out.append({"owner": n, "text": l})
    random.Random(7).shuffle(out)
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        f.writelines(json.dumps(o, ensure_ascii=False) + "\n" for o in out)
    print(f"{len(out)} memories, {sum(len(o['text']) for o in out) / len(out):.0f} characters on average, ${claude.spent():.2f}")


if __name__ == "__main__":
    main()
