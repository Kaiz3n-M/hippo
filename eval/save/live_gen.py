"""Projects with two working sessions and later questions, for real Claude Code sessions.   live_gen.py OUT N [SEED]
Written by Sonnet 5.6, which is told of no memory tool. A script checks that what is said to be in a file is there."""
import json, os, sys
sys.path.insert(0, os.environ["CODE"])
from common import STR, arr, ask, each, obj

FIELDS = ["a parcel depot's sorting plans", "a dental practice's recalls", "a school's timetable", "a podcast's episode feed", "a food bank's stock", "a bus company's delay reports", "a library's overdue notices", "a wind farm's downtime reports",
          "a call centre's shifts", "a seed shop's price list", "a chess club's ratings", "a translation office's glossary", "a car pool's bookings", "a museum's loan papers", "a bakery's orders", "a rowing club's boat plan",
          "a vineyard's harvest log", "a theatre's costume store", "a laundry's delivery rounds", "a climbing hall's course bookings", "a printing shop's job queue", "a zoo's feeding plan", "a camping site's pitches", "a notary's appointment list",
          "a mountain rescue's duty roster", "a cheese dairy's ripening store", "a ferry pier's tide board", "a toy library's loans"]
FACT = obj(kind={"type": "string", "enum": ["aside", "changed", "file", "log"]}, fact=STR, value=STR, where=STR, question=STR, answer=STR)
S = obj(name=STR, files=arr(obj(path=STR, content=STR), minItems=6, maxItems=9), sessions=arr(arr(STR, minItems=5, maxItems=5), minItems=2, maxItems=2), facts=arr(FACT, minItems=8, maxItems=8), nothing=arr(STR, minItems=2, maxItems=2))
SYS = "You write realistic material for testing coding assistants. Everything is invented."


def one(job):
    n, field = job
    for t in range(4):
        d = ask("live-gen", "sonnet", SYS, f"""Write one small software project about {field}, with two working sessions between its developer and a coding assistant, some weeks apart, and eight facts. (Variant {n}-{t}.)

files: 6 to 9 small text files (Python standard library, shell, JSON or TOML, Markdown; at most 45 lines each): a README.md, a configuration file with several values and comments, code, a test that runs with `python3 -m unittest`, and a log file under logs/ of 20 to 40 lines as a program of the project would have written it. Nothing to install, no network.
sessions: two sessions of five messages each, what the developer types. Every message is a small concrete task or question that takes a look at files, an edit or a command. Normal work: a bug, a small feature, a look into the log, a review of the configuration, a test. The files spoken of exist.
facts: eight, each of them something the developer or a colleague will need again weeks later:
- 3 of kind aside: the developer lets it drop in a message while asking for something else, in half a sentence (who decides or does what and when, a customer's wish or limit, a date, a reason, a habit). Never announced as important, never in a file.
- 1 of kind changed: something said in passing in session 1, and in session 2 it is said in passing that it is different now. The question asks what holds now or what held before.
- 2 of kind file: a value or a comment in the configuration or the code (a port, limit, deadline, owner) which the assistant is bound to come across while doing a task of the sessions about something else nearby. The developer never says it.
- 2 of kind log: a line of the log that tells something lasting about the surroundings (which host, which limit of an outside service, a cause), which the assistant reads because a task sends it into that log. The log will be deleted later. The developer never says it.
For each: `fact` one plain sentence; `value` the decisive word or number exactly as it stands in the message, file or log (for changed: the value the answer needs); `where` "session 1 message 3" or the file's path; `question` what somebody asks weeks later, in other words, understandable by itself; `answer` short.
nothing: two questions of the same sort to which neither messages nor files hold any answer.
The messages must not contain a list of facts, and nothing in them asks to remember or note anything down.""", S)
        files = {f["path"]: f["content"] for f in d["files"]}
        said = " ".join(m for s in d["sessions"] for m in s).lower()
        k = [f["kind"] for f in d["facts"]]
        bad = [f["fact"] for f in d["facts"] if f["value"].lower() not in (said if f["kind"] in ("aside", "changed") else "\n".join(c for p, c in files.items() if p.startswith("logs/") == (f["kind"] == "log")).lower())
               or f["kind"] in ("file", "log") and f["value"].lower() in said or f["kind"] in ("aside", "changed") and f["value"].lower() in " ".join(files.values()).lower() and len(f["value"]) > 3]
        if sorted(k) == ["aside"] * 3 + ["changed"] + ["file"] * 2 + ["log"] * 2 and len(bad) <= 1:
            d["facts"] = [f for f in d["facts"] if f["fact"] not in bad]
            d["files"], d["name"] = files, f"p{n}"
            d["field"] = field
            return d
        print("again", n, k, bad, flush=True)
    return None


out, n, seed = sys.argv[1], int(sys.argv[2]), int((sys.argv[3:] or [0])[0])
ds = [d for d in each(one, [(seed + i, FIELDS[(seed + i) % len(FIELDS)]) for i in range(n)]) if d]
json.dump(ds, open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(ds), "projects", sum(len(d["facts"]) for d in ds), "facts")
