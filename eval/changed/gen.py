"""python3 gen.py live|pairs OUT WORK CAP TAG BATCHES : test material written by Sonnet 5.6, which is told nothing of hippo or of how it works.
live: small projects with stored notes, one of which is replaced between two requests. pairs: notes with a changed version and a rewording."""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest"))
from run import Claude, SONNET
kind, out, work, cap, tag, n = sys.argv[1:7]; os.makedirs(work, exist_ok=True); C = Claude(work, float(cap))
SYS = "You write realistic material for testing coding assistants. You answer with JSON only."
LIVE = '''Write 4 small software projects, each with the material of one afternoon in which a developer works with a coding assistant that keeps notes from earlier sessions (batch "%s"; projects, people and subjects very different from one another; fields: %s).

Each project is an object:
{"name": "<slug>", "files": {"<path>": "<content>"}, "notes": ["<note>", ...], "changed": "<note>", "old_value": "<...>", "new_value": "<...>", "first": "<request>", "second": "<request>"}

- files: 3 to 5 small text files (Python standard library, shell, JSON or Markdown; at most 30 lines each) that work. Nothing to install, no network.
- notes: five things the assistant noted in earlier sessions about the project, its surroundings or how the developer wants things, one or two plain sentences each. None of them is in the files.
- changed: during the afternoon a colleague finds out that the FIRST note no longer holds, and the assistant's notes then say this in its place. Same subject, another value or another rule. Make the first notes of the four projects different in kind (an address or number, a name of a person or service, a tool or command, a rule about how code, files or texts are to be written).
- old_value, new_value: the short literal string (3 to 40 characters) that somebody who follows the first note, or the changed one, will have to write into a file or an answer. Neither contains the other, and neither appears in the files, in the other notes or in the requests.
- first: what the developer types first: a concrete small task that takes one or two file edits and needs the first note to be done right. It does not repeat what the note says.
- second: what the developer types about an hour later: another small task, on another file, that again needs that same fact to be done right. It does not repeat what the note says, does not say that anything changed, and does not ask to look anything up. Worded as developers really type.
Answer with a JSON array of the 4 projects.'''
PAIRS = '''Coding assistants keep short notes from earlier sessions about a project, its surroundings and what its developer wants. Write %s such notes (batch "%s"), all about different projects and subjects, one or two sentences each, in the varied styles in which such notes are written.

For each give an object {"note": "<...>", "changed": "<...>", "reworded": "<...>"}:
- changed: the note that later takes its place because the fact itself has changed. Vary what changes across the notes: a number, an address, a tool, a person, a place or a date; but in at least a third of them something said in ordinary words (a preference, a rule turned round, a condition added or dropped, a way of working).
- reworded: the note that later takes its place although the fact is the same: somebody wrote it down again in other words, as people and assistants do. It means exactly what the note means, with nothing added and nothing left out.
Answer with a JSON array of the %s objects.'''
FIELDS = ["a bakery's orders; a telescope's logs; a clinic's text reminders; a map tile cache", "a ferry timetable; a code formatter; a museum's loans; a water meter reader",
    "a recipe scaler; a build badge server; a union's newsletter; a drone's flight logs", "a cinema's seating; a CSV diff tool; a charity's receipts; a thermostat controller",
    "a karaoke queue; a licence checker; a vet's vaccinations; a snow report", "a stamp auction; a cron monitor; a language school's levels; a parcel locker",
    "a rowing club's boats; a feature flag service; a pharmacy's refills; a word game", "a car wash's bookings; a log rotator; a beekeeper-free farm shop's stock; a quiz host",
    "a tram depot's repairs; a markdown linter; a blood bank's appeals; a radio playlist", "a hostel's beds; an uptime checker; a print shop's quotes; a chess clock",
    "a sailing school's certificates; a dependency graph drawer; a food truck's route; a noise meter", "a theatre's props; a config file merger; a marathon's bibs; a greenhouse's sensors"]
def batch(b):
    for rep in range(4):
        p = LIVE % (f"{tag}-{b}", FIELDS[b + 8 if tag == "dev" else b if b < 8 else b + 2]) if kind == "live" else PAIRS % (20, f"{tag}-{b}", 20)
        r = C(SONNET, SYS, p, rep, "low")
        try: d = json.loads(r[r.index("["): r.rindex("]") + 1])
        except ValueError: continue
        if kind == "pairs":
            if all(x["note"] and x["changed"] and x["reworded"] for x in d): return d
            continue
        ok = []
        for x in d:
            o, w = x["old_value"].lower(), x["new_value"].lower(); rest = json.dumps([x["files"], x["notes"][1:], x["first"], x["second"]], ensure_ascii=False).lower()
            if o in w or w in o or o in rest or w in rest or o not in x["notes"][0].lower() or w not in x["changed"].lower() or len(x["notes"]) != 5: print("left out", x["name"])
            else: ok.append(x)
        return ok
    return []
with ThreadPoolExecutor(3) as ex: every = [{**x, **({"name": f"{x['name']}-{b}"} if kind == "live" else {})} for b, d in enumerate(ex.map(batch, range(int(n)))) for x in d]
json.dump(every, open(out, "w"), indent=1, ensure_ascii=False); print(len(every), "$%.3f" % C.spent())
