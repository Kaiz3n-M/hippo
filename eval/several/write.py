"""Writes the development set: for each of four people's stores a model writes the memories, then the questions that need two or more
of them. The brief says nothing of any memory tool. write.py --work DIR [--max-usd N].
dev.json is its output after it was read and nine of the questions were corrected by hand (see README.md)."""
import argparse
import json
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from run import SONNET, Claude  # noqa: E402

WORLDS = {
    "tidepool": "a web shop for refurbished cameras, run by a team of seven: several small services, a warehouse, suppliers",
    "ferrous": "an open-source command-line tool with a paid hosted version, kept by four maintainers in different countries",
    "larkspur": "a scheduling and billing app for veterinary clinics, a team of nine: backend, mobile app, customers, compliance",
    "default": "the private life of one person: family, friends, home, health, money, travel, hobbies, car, pets, classes",
}
SYS = "You write test material: realistic notes and questions about invented people and projects. Reply with JSON only."
MEMS = """Write the notes that a coding assistant would have saved over about a year of talking with somebody about: {what}.

Write 50 notes. Each is one short self-contained statement of 10 to 40 words, as the assistant would jot it down after a conversation, mostly
in plain sentences. Today is 23 December 2026. Rules:
- The notes connect: people own, look after, review, replace, live with, recommend things; those things depend on, run on, were moved to,
  cost, belong to other things that have notes of their own. No single note tells both links of such a connection.
- Several notes record changes over time of the same thing (a price, a tool, a schedule, a limit, a person in a role), each written when it
  happened, with its date in the text, in different words, and not as "changed from X to Y" in one note.
- Several topics have three to five notes spread over the year, in different words, not all naming the topic.
- Many notes are merely similar to those: the same kind of fact about another person, service or thing.
- Dates are written out where they matter ("since 3 October 2026"). Invented names, varied, none famous.
- About a third have a "key", a short path like "billing/provider"; every key is used once only.
Reply with a JSON list of objects {{"id": "m1", "text": "...", "key": "..." or null}}."""
QS = """Below are notes saved about: {what}.

{notes}

Write 30 questions that the person might later type to the assistant and that need TWO OR MORE of these notes together:
- 12 of kind "chain": the question names one thing, and only a first note tells which other thing the second (and perhaps third) note must be
  about. The question must not name that middle thing. Example of the shape: "who should review the change to the service that Petra owns?"
- 9 of kind "collection": every note of a group is needed, two to five of them ("what did we change about deploys this autumn?").
- 9 of kind "comparison": two or more notes about the same thing at different times, or about two things to compare
  ("is the new price lower than the one before the summer?").
Rules: worded as a person types, 6 to 25 words, not copying the notes' rarer words where a person would say it otherwise. No single note answers
it. "needed" lists every note without which the full answer cannot be given, and none that is only related. The answer is short and follows
from the needed notes alone. Today is 23 December 2026. Use many different notes over the 30 questions.
Reply with a JSON list of objects {{"q": "...", "kind": "...", "needed": ["m3", "m17"], "answer": "..."}}."""


def parse(t):
    return json.loads(re.search(r"\[.*\]", t, re.S).group(0))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True)
    ap.add_argument("--max-usd", type=float, default=1.2)
    a = ap.parse_args()
    c, out = Claude(a.work, a.max_usd), {"name": "development set: several memories", "memories": [], "queries": []}
    for n, (ns, what) in enumerate(WORLDS.items()):
        mems = parse(c(SONNET, SYS, MEMS.format(what=what), 0, "low"))
        notes = "\n".join(f"{m['id']}: {m['text']}" for m in mems)
        qs = parse(c(SONNET, SYS, QS.format(what=what, notes=notes), 0, "low"))
        name = lambda i: f"{ns[0]}{i}"
        for m in mems:
            out["memories"].append({"id": name(m["id"]), "text": m["text"], "namespace": "global" if ns == "default" else ns,
                                    **({"key": m["key"]} if m.get("key") else {})})
        for q in qs:
            out["queries"].append({"q": q["q"], "namespace": ns, "kind": q["kind"], "expected": [name(i) for i in q["needed"]], "answer": q["answer"]})
        print(ns, len(mems), len(qs), f"${c.spent():.2f}", flush=True)
    json.dump(out, open(f"{a.work}/raw.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)


if __name__ == "__main__":
    main()
