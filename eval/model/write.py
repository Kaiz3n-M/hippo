"""Writes the blind set of README.md: worlds and questions by Sonnet 5.6, unrelated notes by Haiku 5.5, both told nothing of a memory tool, of hippo or of what is tested.

    write.py --work DIR [--max-usd 2]       DIR/set.blind.json and DIR/fill.jsonl, in the form of eval/next16's set

Prints counts only. Everything asked is kept in DIR. Stdlib only.
"""
import argparse
import collections
import hashlib
import json
import pathlib
import re
import sys
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "closest"), str(E / "reach"), str(E / "also"), str(E / "ask2"), str(E / "several")]
from run import HAIKU, SONNET, Claude  # noqa: E402

SYS = "You write test material: realistic notes and questions about invented people and projects. Reply with JSON only."
PROJECTS = {
    "kilnhaven": "a pottery school with studios and a kiln-sharing scheme: classes, firing schedules, a booking site and a firing log app; seven people",
    "ferrypoint": "a small ferry company's timetable, ticketing and crew-rostering software; five developers and the harbour office",
    "nettlewick": "an open-source plant identification app: a model, a photo pipeline, volunteers, a small foundation that pays the bills",
    "gannetrock": "a lighthouse turned guest house and bird observatory: guests, ringing season, repairs, boats, a self-made website",
    "millrace": "payments and invoicing software for craftsmen: a backend, bank connections, support, audits; eleven people",
    "tamarack": "a school district's bus, kitchen and timetable systems: an IT team of four, suppliers, parents, inspections",
    "wrenfield": "a small theatre company: a repertoire, touring vans, light and sound plans, funding, a ticket shop",
    "user": "the private life of one person who works on software: family, friends, home, health, money, travel, hobbies, habits, work preferences",
}
NOTES = """Write the notes that somebody's assistant jotted down over two years about: {what}.

Write {n} notes, each a self-contained statement of 8 to 60 words on a matter of its own: decisions and their reasons, limits, incidents, people and their
roles, places, dates, prices, habits, settings. Vary length and style. Several are alike in kind (two limits, two suppliers) but differ in the thing. As in real
life, some notes hang together without repeating each other. Invented names, none famous. About a third have a "key", a short path like "door/timeout", used once only.
Reply with a JSON list of objects {{"text": "...", "key": "..." or null}}."""
QS = """Below are numbered notes about: {what}.

{notes}

Write questions that the person might later type to an assistant. Reply with a JSON list of objects {{"q": "...", "kind": "...", "needed": [numbers], "answer": "..."}}:
{ask}
Each names enough of its subject to be understood in this project. 4 to 25 words, typed casually. Use as many different notes as you can."""
ONE = """- {a} of kind "plain": one note answers it, asked in ordinary words that may be the note's own.
- {b} of kind "reworded": one note answers it, asked as somebody who has forgotten how it was put: by its purpose, a symptom, a wider or an everyday word, with hardly a word of the note.
- {c} of kind "nearmiss": it sounds as if a note answered it, but none does: a neighbouring thing, another attribute, person or date. "needed" is [] and "answer" is ""."""
MANY = """- {a} of kind "several": it cannot be fully answered without two to four of the notes together; "needed" lists all of them and no other. Of all sorts: some collect
  (all of a kind, a sum), some compare, some follow from one note to another, some weigh a plan against a date or a rule. "answer" says the whole answer in a sentence."""
FILL = """Write {n} unrelated short notes that assistants of {n} different people and projects jotted down: software teams, shops, clubs, farms, offices, private lives.
Theme of this batch: {theme}. Each a self-contained statement of 8 to 50 words with invented names, varied in length and style: decisions, limits, incidents, roles, prices, habits, settings.
Reply with a JSON list of strings."""
THEMES = ["web services", "small shops", "sports clubs", "farming and gardens", "private life and family", "hospitals and care", "games and music", "transport and travel", "building and repair",
          "schools and research", "food and kitchens", "events and theatres", "mobile apps", "factories", "money and contracts", "animals", "libraries and museums", "machines and sensors",
          "writing and printing", "weather and sea"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True)
    ap.add_argument("--max-usd", type=float, default=2)
    a = ap.parse_args()
    pathlib.Path(a.work).mkdir(parents=True, exist_ok=True)
    c = Claude(a.work, a.max_usd)
    need = lambda t: json.loads(re.search(r"\[.*\]", t, re.S).group(0))  # noqa: E731
    names = [p for p in PROJECTS if p != "user"]

    def world(ns):
        what, user = PROJECTS[ns], ns == "user"
        mem = need(c(SONNET, SYS, NOTES.format(what=what, n=45), 0, "low"))
        notes = "\n".join(f"{i}. {m['text']}" for i, m in enumerate(mem, 1))
        asks = [ONE.format(a=10, b=30 if user else 24, c=10 if user else 26)] + ([] if user else [MANY.format(a=25)])
        qs = [q for x in asks for q in need(c(SONNET, SYS, QS.format(what=what, notes=notes, ask=x), 0, "low"))]
        return [{"id": f"{ns}{i}", "text": m["text"], "namespace": "global" if user else ns, **({"key": m["key"]} if m.get("key") else {})} for i, m in enumerate(mem, 1)], \
               [{"q": q["q"], "kind": "personal" if user and q["needed"] else q["kind"], "namespace": names[i % 7] if user else ns,
                 "expected": [f"{ns}{n}" for n in q["needed"]], "answer": q["answer"]} for i, q in enumerate(qs)]
    with ThreadPoolExecutor(3) as ex:
        got = list(ex.map(world, PROJECTS))
        out = {"name": "blind", "memories": [m for g in got for m in g[0]], "queries": [q for g in got for q in g[1]]}
        fill = list(dict.fromkeys(t for g in ex.map(lambda i: need(c(HAIKU, SYS, FILL.format(n=40, theme=THEMES[i % 20]), i)), range(27)) for t in g if isinstance(t, str)))[:1000]
    for i, p in enumerate(names):  # another project's questions: nothing stored here answers them
        out["queries"] += [{**q, "kind": "wrongstore", "namespace": names[(i + 1) % 7], "expected": [], "answer": ""} for q in out["queries"] if q["namespace"] == p and q["kind"] == "plain"][:10]
    # What the writer got wrong in form: a kind without its memories, or with memories it must not have.
    out["queries"] = [q for q in out["queries"] if (len(q["expected"]) > 1) == (q["kind"] == "several") and bool(q["expected"]) == (q["kind"] not in ("nearmiss", "wrongstore"))]
    f, g = pathlib.Path(a.work, "set.blind.json"), pathlib.Path(a.work, "fill.jsonl")
    f.write_text(json.dumps(out, indent=0, ensure_ascii=False), encoding="utf-8")
    g.write_text("".join(json.dumps({"text": t}, ensure_ascii=False) + "\n" for t in fill), encoding="utf-8")
    print(len(out["memories"]), "memories,", len(fill), "unrelated,", dict(collections.Counter(q["kind"] for q in out["queries"])), f"${c.spent():.2f}")
    for x in (f, g):
        print(x.name, hashlib.sha256(x.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
