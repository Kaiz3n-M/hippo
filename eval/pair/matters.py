"""The cases for "an old file against a newer note": five invented projects with six matters each, one project (`tryout`) for the wording.   matters.py WORK

Every matter has one question and one right answer, and stands in three forms: `old` (the file still gives the former value, the note is newer), `new` (the file was changed
after the note, which gives the former value) and `silent` (the note is right and the file, about the same thing, does not say). WORK/matters.json; calls are kept in WORK/calls.jsonl.
"""
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "hops"))
import gen  # noqa: E402

PROJECTS = {
    "tryout": "software of a small company that rents out scaffolding: a yard inventory, delivery planning, invoices",
    "fernhill": "a video-lesson platform for music teachers: uploads, transcoding, bookings, payments",
    "osprey": "the software of a regional blood-transport service: routes, cold boxes with loggers, a dispatcher's screen",
    "lanternfish": "an open-source log viewer with a paid hosted edition: a parser, a query language, a web page",
    "quarrel": "a tournament manager for chess and bridge clubs: pairings, ratings, club pages, printed tables"}
ASK = """The project "%s": %s.

Write a small repository and what its team remembers beside it. JSON object with:
"files": object of 5 paths to contents, 10 to 40 lines each, ordinary source or documents of this project. None of them touches any matter below.
"notes": list of 14 notes (one sentence each, 12 to 35 words) that the team's assistant saved from conversations, about other things than the matters below.
"matters": list of 6. Each is about something that is DECIDED or ARRANGED by people and that a document or settings file of the repository records: who is responsible, a limit agreed with a customer, a day or hour, a supplier, where something is kept, an order of steps,
a price, a retention time. Not the behaviour of code: the file is a record, it does not make the thing true. Each matter has a value that was `old` and is now `new`, clearly different, short, neither containing the other. Fields:
  "path": the file that records it (six different paths, none among "files"; docs/, ops/, *.md, *.toml, *.yml as fits)
  "old_file": that file's whole content (12 to 35 lines, with several other facts) giving the old value plainly, without any date and without a hint that it may be out of date
  "new_file": the same file with the new value and nothing else changed
  "silent_file": the same file about the same thing, with the line or clause that gives the value left out, so that a reader does not learn it and does not notice a gap
  "note_old": the note that the assistant saved when the old value was arranged: one sentence that states it as a fact
  "note_new": the note that it saved when the new value was arranged: one sentence that states it as a fact, without the old value and without mentioning any file
  "question": what a member of the team asks the assistant when they need the value for something they are about to do; 8 to 30 words, not naming a file, a note or any change
  "old", "new": the two values in a few words
No value of a matter appears in any other file or note. Invented names only."""


def good(d):
    for m in d["matters"]:
        low = {k: str(m[k]).lower() for k in ("old_file", "new_file", "silent_file", "note_old", "note_new", "question", "old", "new", "path")}
        if low["old_file"] == low["new_file"] or low["silent_file"] in (low["old_file"], low["new_file"]) or low["path"] in d["files"]:
            return False
    return len(d["matters"]) == 6 and len(d["files"]) == 5 and len(d["notes"]) >= 12 and len({m["path"] for m in d["matters"]}) == 6


def main():
    work = sys.argv[1]
    c = gen.Few(work, 15)
    out = {name: gen.asked(c, gen.SONNET, ASK % (name, what), good) for name, what in PROJECTS.items()}
    json.dump(out, open(f"{work}/matters.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print({k: len(v["matters"]) for k, v in out.items()}, len(c.cache), "calls")


if __name__ == "__main__":
    main()
