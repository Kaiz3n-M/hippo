"""Writes the material: invented code bases, their long commit messages, conversations and notes, and what somebody asks later.   gen.py WORK dev|blind [--max-usd N] [--worlds N]

The models that write are told of no tool. One writes the sources with the names of the code; another, that never sees a source, only what somebody
without it notices, writes the questions: a bug report, a pasted log, a long and a short question. Everything resumes from WORK/calls.jsonl. Prints counts only.
"""
import argparse
import datetime
import json
import pathlib
import random
import re
import statistics
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "closest")]
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location("hops_gen", E / "hops" / "gen.py")
hops_gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hops_gen)
Few, asked, SONNET = hops_gen.Few, hops_gen.asked, hops_gen.SONNET

SYS = "You write realistic working material about invented software projects. Everything is invented; no real company or person. Reply with JSON only."
WORLDS = {
    "dev": {
        "cinderpath": "a Python library and command line for planning railway timetables: parsers for several feeds, a conflict solver, exports to PDF and CSV",
        "halyard": "a TypeScript web shop platform: cart, discounts, tax, stock reservations, webhooks to carriers, an admin interface in React",
        "mosswork": "a Go service that collects readings of greenhouse sensors: ingestion, downsampling, alert rules, a query API, retention",
        "parlance": "a Rust text editor with plugins: a rope buffer, undo, syntax colours, a language server client, sessions on disk",
        "ferrule": "a Java backend of a clinic's appointment system: booking, reminders by SMS, insurance claims, audit log, a nightly batch",
        "tidepool": "a Python data pipeline of a fish market: scrapers, currency conversion, deduplication, a forecast model, reports by mail"},
    "blind": {
        "oxbow": "a Kotlin app and server for bicycle couriers: routes, offline sync, signatures, pay per shift, push messages",
        "lanternfish": "a C++ engine for 2D games with a Lua scripting layer: sprites, physics, audio mixing, saved games, an asset packer",
        "greywether": "a Ruby on Rails system for an archaeological archive: finds, photographs, loans, a search page, imports from old spreadsheets",
        "sablewood": "a Python library for reading, checking and writing bank statement formats: parsers, rounding, matching of payments, a command line",
        "quernstone": "a Go build and release tool for monorepos: a dependency graph, a remote cache, changelogs, version numbers, signing",
        "marrowfat": "a PHP and Vue booking site for allotments and village halls: calendars, waiting lists, invoices, reminders, exports",
        "isinglass": "a Rust proxy for HTTP and gRPC: routing rules, retries, rate limits, TLS certificates, metrics, hot reload",
        "corncrake": "a TypeScript note-taking app with end-to-end encryption: sync, conflict handling, attachments, search, import from other apps",
        "bellwether": "a Python service that schedules lessons for a school district: rooms, teachers' limits, substitutes, a solver, calendar feeds",
        "drumlin": "a C# desktop program for surveyors: point clouds, coordinate systems, measurements, drawing export, licence checks"},
    # For SIZES.md, written after its rule.
    "sizes": {
        "copperline": "a Python library for reading and writing geographic data: projections, tiles, a spatial index, several file formats, a command line",
        "hartswell": "a Java system of a public library: loans, reservations, fines, inter-library requests, a nightly import of catalogue records",
        "wickerwork": "a TypeScript component library and its build: tables, forms, focus handling, themes, a documentation site",
        "stormglass": "a Rust time series database: write-ahead log, compaction, a query language, replication, backups",
        "millrace": "a Go job queue and workflow runner: scheduling, leases, dead letters, a web console, client libraries",
        "thistledown": "a Swift app for keeping bees: hive inspections, photographs, reminders, sync between devices, printed reports",
        "gannet": "a Ruby gem and server for sending mail: templates, bounces, unsubscribing, attachments, several delivery services",
        "ploughshare": "an Elixir platform for farm machinery hire: bookings, deposits, damage reports, live positions, invoices",
        "candlewick": "a C library for audio codecs and its Python bindings: framing, resampling, metadata tags, a fuzzer, benchmarks",
        "oriel": "a PHP content management system of a museum: exhibitions, opening hours, tickets, translations, an image pipeline"},
    # For QUIET.md, written after its rule.
    "quiet": {
        "sluicegate": "a Python service for tide tables and boat moorings: harmonic predictions, bookings, alerts, imports from gauges, printed almanacs",
        "knotwell": "a Rust library and command line for knitting and weaving patterns: a pattern language, charts, size grading, yarn estimates, exports",
        "fennelby": "a Java platform for community kitchens: recipes, allergens, stock with best-before dates, volunteer shifts, purchase orders",
        "kestrelgate": "a Go gateway for door locks and badges: access rules, visitor passes, offline controllers, event logs, firmware updates",
        "quillfern": "a C++ library for image filters with a Node.js binding: colour spaces, tiling, a worker pool, a cache on disk, file formats",
        "fenwhistle": "a TypeScript application for choirs: scores, rehearsals, attendance, voice parts, audio practice tracks, a calendar feed",
        "mossgarth": "a Kotlin backend for a second-hand book market: listings, offers, postage, disputes, seller payouts, a recommendation job",
        "gritstone": "a Python toolkit for climbing gyms: route setting, grades, wall inspections, memberships, a ticket gate, monthly statistics",
        "harkenfield": "a C# service for lost luggage at small airports: claims, tracing messages, matching, compensation rules, courier labels",
        "withy": "a Ruby application for a basket makers' school: courses, materials, deposits, waiting lists, certificates, a newsletter"}}
AREAS = ["parsing and validation of input", "rounding, units, sums and money", "dates, time zones and schedules", "caching and invalidation", "retries, timeouts and errors", "ordering, sorting and duplicates",
         "configuration and defaults", "output formats and exports", "concurrency and locking", "permissions, limits and quotas", "storage, migrations and clean-up", "names, paths and encodings"]
FORMS = ("commit", "talk", "note")
SOURCE = """The code base "{w}": {what}.
Invent three places in its code around: {area}. At each place somebody once made a decision that nobody could guess from the code: a surprising rule about how it has to behave, with a reason (a customer, a law, an old client, an incident, a measurement). Not what a good developer would do by default.

Reply with a JSON list of three objects:
- "module": a file path that fits the language; "function": the function or class it is about
- "form": the first "commit", the second "talk", the third "note"
- "source": where the decision was made.
  commit: one string, a commit message with subject and body, {a} characters, as a careful developer writes it: what was seen, what was tried, why, side remarks on tests and other files. The rule stands somewhere in the body, not at the very start.
  talk: a list of 6 to 10 messages, each {{"who": "User" or "Assistant", "text": ...}}, 60 to 1,500 characters each, a chat with a coding assistant. The assistant proposes the obvious thing first and the user turns it down. Small talk, code names and detours happen. The rule is stated in full near the end, inside a longer message.
  note: one string, a long note, {b} characters, by a developer or an assistant after a day of work: several findings about the same area, the rule being one of them, not the first.
- "rule": the sentence or two consecutive sentences of the source which state the rule, copied exactly, character by character
- "symptom": two or three sentences: what somebody sees going wrong who works on this place and does not know that there is a rule. Do not state the rule, nor that there is one, and use other words than the source where you can
- "near": three other messages from the same history, 200 to 1,400 characters each, of the same kinds (commit, message of a chat, note), about the same module or function and full of the same words, but about something else: another bug, a refactoring, a performance question. None states or contradicts the rule
- "later": for the second object only, otherwise null: a message of 200 to 900 characters written a month later, by the user, that changes the rule in one respect; and "later_rule": the exact sentence in it that states the changed rule"""
ASK = """The code base "{w}": {what}.
Below are three places in its code and what a developer notices there. That developer knows nothing else. For each write what they would paste or type to their coding assistant, in natural and different voices:
- "report": a bug report, {r} characters: what was done, what was expected, what happened, versions or environment, perhaps the start of an idea
- "log": a pasted log or stack trace of 800 to 2,600 characters with realistic noise (timestamps, other components, frames of libraries), in which this failure can be seen, and one or two sentences of request before or after it
- "long": a question or task of 350 to 900 characters with background, that leads to work at this place
- "short": an ordinary short question of 8 to 18 words by somebody who works there and wonders how this is meant to behave
Do not say that there may be a rule or an earlier decision. Do not solve it.

{cases}

Reply with a JSON list of three objects with these four fields, in this order."""
KINDS = ("report", "log", "long", "short")
flat = lambda s: re.sub(r"\s+", " ", s).strip()  # noqa: E731


def texts(c):
    return [f"{m['who']}: {m['text']}" for m in c["source"]] if c["form"] == "talk" else [c["source"]]


def plain(n):
    return f"{n['who']}: {n['text']}" if isinstance(n, dict) else n


def good(d):
    """The rule stands word for word in one message of its source."""
    for c in d:
        c["near"] = [plain(n) for n in c["near"]]
    return len(d) == 3 and all(c["form"] == f and c["module"] and c["function"] and c["symptom"] and len(c["near"]) == 3 and all(isinstance(n, str) and len(n) > 100 for n in c["near"])
                               and sum(flat(c["rule"]) in flat(t) for t in texts(c)) == 1 for c, f in zip(d, FORMS)) and flat(d[1]["later_rule"]) in flat(d[1]["later"])


def long(d, least):
    """As long as they were ordered: without this check the sources came out at half the length."""
    return (len(d[0]["source"]) >= least[0] and len(d[2]["source"]) >= least[1] and max(len(t) for t in texts(d[1])) >= 600 and sum(len(t) for t in texts(d[1])) >= 2000
            and statistics.mean(len(n) for c in d for n in c["near"]) >= 450)


def group(c, w, what, i, first=0):
    r = random.Random(f"{w} {i}")
    size = lambda *x: "{:,} to {:,}".format(*r.choice(x))  # noqa: E731
    p = SOURCE.format(w=w, what=what, area=AREAS[i % len(AREAS)], a=size((400, 800), (800, 1400), (1300, 2200)), b=size((700, 1200), (1200, 2000), (1800, 3000)))
    if i >= len(AREAS):
        p += f"\nThis is the {i // len(AREAS) + 1}. set about this area: take less obvious places."
    least = [int(x.replace(",", "")) for x in re.findall(r"a commit message with subject and body, ([\d,]+)|a long note, ([\d,]+)", p) for x in x if x]
    if i >= first:
        p += f"\n\nThe lengths matter: this is for texts that are too long to be read at a glance. The commit message has at least {least[0]} characters, the long note at least {least[1]}; in the chat at least two messages have 600 to 1,500, one of them the one with the rule; the \"near\" messages have 700 on average."
    d = asked(c, SONNET, p, lambda d: good(d) and (i < first or long(d, [0.85 * x for x in least])), system=SYS)
    cases = "\n\n".join(f"{n}. {x['module']}, {x['function']}: {x['symptom']}" for n, x in enumerate(d, 1))
    q = asked(c, SONNET, ASK.format(w=w, what=what, r=size((400, 900), (800, 1500), (1200, 2200)), cases=cases),
              lambda q: len(q) == 3 and all(isinstance(x[k], str) and len(x[k]) > 20 for x in q for k in KINDS), system=SYS)
    return [{**x, "asks": {k: y[k] for k in KINDS}} for x, y in zip(d, q)]


def day(n):
    return (datetime.date(2026, 3, 2) + datetime.timedelta(days=n)).isoformat()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("part", choices=list(WORLDS))
    ap.add_argument("--max-usd", type=float, default=60)
    ap.add_argument("--groups", type=int, default=8)
    ap.add_argument("--short-before", type=int, default=0, help="groups before this were written without the check of their length (the first development ones)")
    a = ap.parse_args()
    pathlib.Path(a.work).mkdir(parents=True, exist_ok=True)
    c = Few(a.work, a.max_usd)
    jobs = [(w, what, i) for i in range(a.groups) for w, what in WORLDS[a.part].items()]

    def one(j):
        try:
            return group(c, *j, a.short_before)
        except RuntimeError as e:
            return str(e)
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(one, jobs))
    notes, asks, lost = [], [], sum(isinstance(g, str) for g in got)
    for (w, _, i), g in zip(jobs, got):
        for n, x in enumerate(g if isinstance(g, list) else []):
            # In each world one place in six has nothing stored: its questions have no answer.
            k, bare = f"{w}-{i}-{n}", (i + n) % 6 == 5
            r = random.Random("day " + k)
            d = r.randint(20, 120)
            for j, t in enumerate(texts(x)):
                notes.append({"id": f"{k}-s{j}", "case": k, "world": w, "date": day(d), "text": t, "stored": not bare, "rule": flat(x["rule"]) in flat(t)})
            for j, t in enumerate(x["near"]):
                notes.append({"id": f"{k}-n{j}", "case": k, "world": w, "date": day(r.randint(1, 170)), "text": t, "stored": not bare, "rule": False})
            later = x.get("later") if n == 1 and i % 2 else None
            if later:
                notes.append({"id": f"{k}-l", "case": k, "world": w, "date": day(d + 30), "text": "User: " + later, "stored": not bare, "rule": False, "later": True})
            for kind, q in x["asks"].items():
                asks.append({"id": f"{k}-{kind}", "case": k, "world": w, "kind": kind, "form": x["form"], "q": q, "rule": x["rule"], "later": x["later_rule"] if later else None, "stored": not bare})
    out = pathlib.Path(a.work) / f"{a.part}.json"
    out.write_text(json.dumps({"notes": sorted(notes, key=lambda x: x["date"]), "asks": asks}, ensure_ascii=False, indent=0))
    print(len(notes), "notes,", len(asks), "questions,", sum(q["stored"] for q in asks), "with an answer;", lost, "groups lost; calls", len(c.cache), "usd", round(c.spent(), 2))


if __name__ == "__main__":
    main()
