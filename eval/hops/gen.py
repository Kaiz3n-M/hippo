"""Writes the material: invented projects, each with some 300 notes and questions about them.   gen.py WORK dev|blind [--max-usd N]

The models that write are told of no tool. Two writers with different briefs make the linked questions. A question is kept only if two readers
that have ALL the notes of the project before them both give the expected answer (or, where nothing is stored, both say so).
Everything resumes: calls are kept in WORK/calls.jsonl. OUT is WORK/dev.json or WORK/blind.json; it prints counts only.
"""
import argparse
import collections
import datetime
import json
import pathlib
import random
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "closest"))
from run import HAIKU, SONNET, Claude  # noqa: E402


class Few(Claude):
    """No more than two model calls at once, whatever the threads."""
    turn = threading.Semaphore(2)

    def __call__(self, *a, **k):
        with self.turn:
            return super().__call__(*a, **k)


SYS = "You write realistic working material about invented projects. Everything is invented; no real company or person. Reply with JSON only."
WORLDS = {
    "dev": {
        "saltmarsh": "software of a 14-person company for harbours: berth bookings, a crane schedule, tide data, invoices to ship owners. Colleagues: Marit, Joost, Dana, Kofi, Elif, Tomas, Bridget, Anselm. Customers: Port Ellery, Vlietdam, the Skerry Ferries",
        "copperleaf": "software of a 9-person company for bakeries: recipes, ovens that report their temperature, orders from cafes, a shift planner. Colleagues: Yara, Dieter, Paloma, Ned, Ines, Radek. Customers: Brot & Bloem, Halloran's, the Quay Street bakery",
        "thornbury": "a library's own software team of 7: catalogue, lending, a reading app for children, self-service desks, a digitisation line. Colleagues: Gwen, Samir, Lotte, Piers, Odile, Hamish. Partners: the Alder branch, Moorgate school, the county archive",
        "quillon": "an open-source build tool with a paid hosted cache, kept by six maintainers in several countries: a scheduler, plugins, a docs site, a sponsor programme. Maintainers: Tove, Rafi, Mei, Callum, Zeynep, Ivo. Sponsors: Larkin Labs, Ostrava Metrics",
        "fennimore": "software of an 18-person company for physiotherapists: appointments, exercise videos, insurance claims, a phone app for patients. Colleagues: Birgit, Oren, Pilar, Matthias, Sunniva, Desmond, Farah, Leif. Customers: Kestrel Clinic, Dr. Amsel's practice, the Riverside group",
        "ombra": "a small studio of 6 that makes a puzzle game and its level editor: builds for three platforms, a leaderboard service, translations, a shop page. Colleagues: Luca, Hedda, Jamal, Britt, Enzo, Priya. Outside: Norrsken Audio, the translator Vesna"},
    "blind": {
        "windrow": "software of a 12-person company for beekeepers and honey packers: hive scales, a phone app, batch tracing, labels. Colleagues: Astrid, Benoit, Kwame, Judit, Silas, Rosa, Emre. Customers: Heather Moor Honey, the Dunloe cooperative, Abeille & Fils",
        "gantry": "software of a 15-person company for theatres' stage machinery: hoists, cue lists, safety logs, a tablet for the stage manager. Colleagues: Imke, Florian, Shona, Teodor, Naledi, Viggo, Corin. Customers: the Lyric at Holm, Teatro Sereno, Kronborg Stage",
        "marlowe": "the software team of 8 inside a museum: ticketing, an audio guide, climate loggers, a picture archive, loans to other museums. Colleagues: Beatrix, Idris, Solveig, Paulo, Henk, Nadia. Partners: the Varga collection, Eastgate Museum, a shipping firm Trident Art",
        "pebble": "an open-source home-automation hub with a small company around it, 7 people: firmware, a mobile app, a plugin store, a test lab with real devices. People: Ragnhild, Otis, Chandra, Milo, Aurelie, Stellan. Partners: Volt & Vane, Lumenhaus",
        "tamarack": "software of an 11-person company for ski schools and lifts: lessons, passes, weather, instructors' pay. Colleagues: Gunnar, Celeste, Amadou, Freya, Lorenz, Katya, Ruairi. Customers: Hochtal, Glen Orrin, the Pic Blanc school",
        "estuary": "a data team of 9 in a water company: pump telemetry, leak alarms, a map, monthly reports for the regulator. Colleagues: Wilhelmina, Tariq, Nuala, Bastian, Oluwaseun, Greta, Marek. Outside: the Hollis pumping station, the regulator's office, Brightwater Labs"}}
THEMES = ["hosts, ports, databases and where things run", "releases, reviews, tests and how the team works", "libraries and design decisions with their reasons",
          "customers, their wishes, limits, contracts and contacts", "the developer's own habits, tools and working hours", "bugs that cost hours, causes and fixes",
          "devices, printers, readers and other hardware, and where they are kept", "budgets, suppliers, licences and renewal", "data formats, exports, retention and backups",
          "people: who knows what, who is away when, who decides", "monitoring, alarms and incidents", "accounts, access and domains (never a secret itself)"]
STYLE = ("Each note is what a developer or their assistant jots down to remember: one to three sentences, 12 to 50 words, natural, in varied styles. `day` is a day from 1 to 180. Never write a day number or \"today\" into a text.")
NAMES = ("Every question must make sense by itself to a member of the project and must not name the project. A name (person, customer, machine, product) in a question or an answer must stand in that case's own notes. "
         "Answers: short, with exactly what the notes give.")
LINKED = {
    "linked-a": "two notes on different days about two different things that share a person, machine, customer or component, and a question that only the two together answer. "
                "The question names only one end of the chain, never the shared link",
    "linked-b": "a question that nobody can answer from one note, and the two notes (in one case of four: three) that give the answer together. The first note leads from what the question names to something else: a machine, a place, a person, "
                "a supplier, a file or folder, a version, a kind of thing. The second note says something about that other thing and was written on another day for another reason, without a hint of the first. In half of the cases the question describes "
                "the unnamed thing (\"who do I call when the service that Dana looks after fails?\"); in the other half the person asking does not suspect that something else matters (\"can I ship this on Tuesday?\"). "
                "The thing in between is often written in small letters or described rather than named, and the two notes do not always use exactly the same words for it"}
SINGLE = ("one note with one specific fact, and a question about it in OTHER words than the note: a different angle, synonyms, the way someone asks who no longer remembers the wording. "
          "The question must not repeat the note's distinctive words, except names without which it could not be understood")
NEAR = ("three notes on different days that resemble each other closely and differ in whom or what they are about and in the value (three customers' limits, three environments' ports, two people's days). "
        "The question asks for exactly one of them, in slightly other words, naming what it is about")
COUNT = {"linked-a": 24, "linked-b": 24, "single": 24, "near": 8}
RULE = ("Label each ANSWER against the REFERENCE answer.\nR = it gives the reference answer to what is asked; other words, more detail from the NOTES, or a rougher date that is not false are fine.\n"
        "W = it gives something else as the answer, or only a part that leaves the question open while sounding complete.\nN = it says that it does not know, that nothing is stored or that a needed part is not stored, and does not give the answer.\n"
        "Where the reference is NOTHING STORED: R if the answer says so, also if it adds something near as what it is; W if it states an answer to the question, even with a caution.\n"
        "Reply with a JSON object from item number to label, nothing else.")


def js(t):
    m = re.search(r"[\[{].*[\]}]", t, re.S)
    return json.loads(m.group(0))


def asked(c, model, prompt, check, effort="low", system=SYS):
    """The model's JSON; asked anew, up to four times, when it cannot be read or `check` refuses it."""
    for rep in range(4):
        try:
            d = js(c(model, system, prompt, rep, effort))
            if isinstance(d, dict) and len(d) == 1 and isinstance(next(iter(d.values())), list):
                d = next(iter(d.values()))  # the list asked for, in an object
            if check(d):
                return d
        except (ValueError, AttributeError, KeyError, TypeError):
            pass
    raise RuntimeError("no readable answer: " + prompt[:200])


def grade(c, items, model=SONNET):
    """[(question, reference or None, notes, answer)] -> labels, eight a call."""
    out = {}
    uniq = sorted({(q, r or "", "\n".join(n), a.strip()) for q, r, n, a in items})
    random.Random(5).shuffle(uniq)
    parts = [uniq[i:i + 8] for i in range(0, len(uniq), 8)]

    def one(part):
        p = RULE + "\n\n" + "\n\n".join(f"[{i}]\nQUESTION: {q}\nREFERENCE: {r or 'NOTHING STORED'}\n" + (f"NOTES: {n}\n" if n else "") + f"ANSWER: {a}" for i, (q, r, n, a) in enumerate(part, 1))
        d = asked(c, model, p, lambda d: all(d[str(i)] in "RWN" for i in range(1, len(part) + 1)), system="You mark answers against a reference. You are exact, and you do not care about wording.")
        return [(x, d[str(i)]) for i, x in enumerate(part, 1)]
    with ThreadPoolExecutor(4) as ex:
        for rows in ex.map(one, parts):
            out.update(rows)
    return [out[(q, r or "", "\n".join(n), a.strip())] for q, r, n, a in items]


def day(n):
    return (datetime.date(2026, 3, 2) + datetime.timedelta(days=max(1, min(180, int(n))) - 1)).isoformat()


def world(c, name, what):
    good = lambda k, least: lambda d: len(d) >= k and all(isinstance(x["day"], int) and x["text"] for y in d for x in y["notes"]) and all(len(y["notes"]) >= least and y["question"] and y["answer"] for y in d)  # noqa: E731
    cases = []
    for kind, n in COUNT.items():
        brief = LINKED.get(kind) or {"single": SINGLE, "near": NEAR}[kind]
        got = []
        while len(got) < n:
            k = min(6, n - len(got))
            themes = [THEMES[(len(got) + i * 5 + list(COUNT).index(kind) * 3) % 12] for i in range(k)]
            got += asked(c, SONNET, f"The project: {what}.\n\nWrite {k} cases. A case is {brief}.\n\n{STYLE}\n{NAMES}\nSubjects, one per case: " + "; ".join(themes) +
                         ".\n\nDo not reuse or contradict the subjects of these earlier questions:\n" + "\n".join("- " + x["question"] for x in cases + got) +
                         '\n\nReply with a JSON list of objects {"notes": [{"day": 12, "text": "..."}], "question": "...", "answer": "..."}.', good(k, 2 if kind in LINKED else 1))[:k]
        cases += [{"kind": kind, **x} for x in got]
    fill = []
    while len(fill) < 96:
        fill += asked(c, SONNET, f"The project: {what}.\n\nWrite 12 separate notes, specific (names, values, reasons); most name a colleague, a customer or a machine. {STYLE} Subject: {THEMES[len(fill) // 12 + 4 & 7]}.\n"
                      "They must not answer, touch or contradict any of these questions and notes:\n" + "\n".join("- " + x for x in [x["question"] for x in cases] + [f["text"] for f in fill[-48:]]) +
                      '\n\nReply with a JSON list of objects {"day": 12, "text": "..."}.', lambda d: len(d) >= 12 and all(isinstance(x["day"], int) and x["text"] for x in d))[:12]
    texts = [n["text"] for x in cases for n in x["notes"]]
    none = []
    for i in range(4):
        part = random.Random(i).sample(texts, 14)
        none += asked(c, SONNET, f"The project: {what}.\n\nWrite 6 questions whose answer is NOT in the notes below although the notes come close: the same thing, person or customer, but another property of it, or the same property of another one"
                      + (", and which would need two facts put together" if i % 2 else "") + ". Someone who reads carelessly would answer with a value from the notes. Each must be answerable in principle by a note, but by none of these. "
                      "Do not name the project.\n\nNotes:\n" + "\n".join("- " + t for t in part) + "\n\nNot these again:\n" + "\n".join("- " + q for q in none) + '\n\nReply with a JSON list of 6 strings.',
                      lambda d: len(d) >= 6 and all(isinstance(x, str) for x in d))[:6]
    notes = [{"day": n["day"], "text": n["text"], "id": f"{name}-{i}-{j}"} for i, x in enumerate(cases) for j, n in enumerate(x["notes"])]
    notes += [{"day": n["day"], "text": n["text"], "id": f"{name}-f{i}"} for i, n in enumerate(fill)]
    random.Random(1).shuffle(notes)
    notes.sort(key=lambda n: max(1, min(180, n["day"])))
    dated = lambda t: re.sub(r"\b[Dd]ay (\d{1,3})\b", lambda m: day(m[1]), t)  # noqa: E731
    qs = [{"id": f"{name}-{i}", "world": name, "kind": x["kind"], "q": x["question"], "answer": dated(x["answer"]), "expected": [f"{name}-{i}-{j}" for j in range(len(x["notes"]))]} for i, x in enumerate(cases)]
    qs += [{"id": f"{name}-n{i}", "world": name, "kind": "none", "q": q, "answer": None, "expected": []} for i, q in enumerate(none)]
    mem = [{"id": n["id"], "world": name, "date": day(n["day"]), "text": n["text"]} for n in notes]
    # Two readers with everything before them.
    everything = "\n".join(f"({m['date']}) {m['text']}" for m in mem)
    given = collections.defaultdict(list)
    for rep in (1, 2):
        for i in range(0, len(qs), 12):
            part = qs[i:i + 12]
            d = asked(c, SONNET, f"Reading {rep}. Everything the team has written down, oldest first:\n{everything}\n\nToday is 2026-09-07. Answer each question briefly, only from this. If nothing above answers it, say \"It is not stored.\" "
                      "Of two notes that disagree, the later holds.\n" + "\n".join(f"[{q['id']}] {q['q']}" for q in part) + "\n\nReply with a JSON object from the id to your answer.",
                      lambda d: all(isinstance(d[q["id"]], str) for q in part), system="You answer questions from a team's notes, exactly and only from them. Reply with JSON only.")
            for q in part:
                given[q["id"]].append(d[q["id"]])
    text = {m["id"]: m["text"] for m in mem}
    items = [(q["q"], q["answer"], [text[e] for e in q["expected"]], a) for q in qs for a in given[q["id"]]]
    lab = grade(c, items)
    kept = [q for i, q in enumerate(qs) if lab[2 * i] == lab[2 * i + 1] == "R"]
    count = {k: f"{sum(q['kind'] == k for q in kept)} of {sum(q['kind'] == k for q in qs)}" for k in dict.fromkeys(q["kind"] for q in qs)}
    print(name, len(mem), "notes; kept:", count, f"${c.spent():.2f}, {len(c.cache)} calls", flush=True)
    return mem, kept


def filler(c, n):
    """Unrelated notes of other projects, by Haiku."""
    out = []
    kinds = ["a payroll service", "a recipe app", "a robotics lab", "an online school", "a travel agency's website", "a hospital's scheduling tool", "a bank's fraud team", "a game studio", "a farm-machinery dealer", "a newspaper's app",
             "a city's parking system", "a laboratory instrument maker", "a chat product", "a film archive", "a logistics firm", "a solar installer", "a housing association", "a language-learning app", "a fashion shop", "a railway simulator"]

    def one(i):
        return asked(c, HAIKU, f"The project: software of {kinds[i % 20]} (team {i}). Write 25 separate notes a developer or their assistant jots down to remember, 12 to 40 words each, specific (invented names of people and machines, values, reasons), "
                     f"varied. Subjects: {THEMES[i % 12]}; {THEMES[(i * 5 + 3) % 12]}.\nReply with a JSON list of 25 strings.", lambda d: len(d) >= 20 and all(isinstance(x, str) for x in d))
    with ThreadPoolExecutor(4) as ex:
        for i, d in enumerate(ex.map(one, range(n // 20 + 1))):
            out += d
    return list(dict.fromkeys(out))[:n]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("part", choices=list(WORLDS))
    ap.add_argument("--max-usd", type=float, default=40)
    a = ap.parse_args()
    c = Few(a.work, a.max_usd)
    with ThreadPoolExecutor(4) as ex:
        got = list(ex.map(lambda x: world(c, *x), WORLDS[a.part].items()))
    fill = [{"id": f"fill-{i}", "world": "fill", "date": day(i % 180 + 1), "text": t} for i, t in enumerate(filler(c, 1000))]
    d = {"memories": [m for g in got for m in g[0]] + fill, "queries": [q for g in got for q in g[1]]}
    json.dump(d, open(f"{a.work}/{a.part}.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(len(d["memories"]), "notes", collections.Counter(q["kind"] for q in d["queries"]), f"${c.spent():.2f}, {len(c.cache)} calls")


if __name__ == "__main__":
    main()
