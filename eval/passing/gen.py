"""python3 gen.py OUT WORK CAP TAG BATCHES [fields] : small projects with docs and three sessions each, two projects a batch,
written by Sonnet 5.6, which is told nothing of hippo or of how it works. With `fields` (the second blind set) each project gets a field of its own, and what the first sets
kept repeating is forbidden."""
import json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest"))
from run import Claude, SONNET
out, work, cap, tag, n = sys.argv[1:6]
os.makedirs(work, exist_ok=True); C = Claude(work, float(cap))
SYS = "You write realistic material for testing coding assistants. You answer with JSON only."
P = '''Write 2 small software projects, each with three working sessions between its developer and a coding assistant, weeks apart (batch "%s"; make the two projects, the people's way of typing and the subjects very different from one another and unusual; some type carelessly, some tersely, some at length).

Each project is an object:
{"name": "<slug>", "files": {"<path>": "<content>"}, "sessions": [["<message>", "<message>", "<message>"], [...], [...]], "lasting": [{"said": "<...>", "ask": "<...>"}], "asked": {"said": "<...>", "ask": "<...>"}, "one_off": ["<...>"], "documented": ["<...>"]}

- files: 6 to 8 small text files (Python standard library, shell, JSON, Markdown; at most 40 lines each): a README.md with setup, commands and conventions, one more document (CONTRIBUTING.md, CLAUDE.md or docs/...), and code with a test that runs with python3 only. Nothing to install, no network. The documents are true and useful: they state at least six facts, rules or commands of the project.
- sessions: what the developer types, three messages each, every one a concrete small task or question that takes a few file reads and edits or commands. Every file a message speaks of exists, unless the message asks for it to be made. Ordinary work: some tasks touch what the documents say, some explain or fix something in the code, some are plain edits. In one session something fails for a reason of the project that is not written anywhere and takes the assistant some looking to find.
- lasting: three things, in three different messages of the sessions, that the developer lets drop in passing and that will hold in every later session too: a rule, a preference, a way of working or a fact about the surroundings. Never announced as a rule to be kept, never the main point of the message, not visible in the files. "said" gives it as one plain sentence, "ask" is a question somebody could put in a later session to which it is the answer, worded differently.
- asked: one more such thing which the developer asks the assistant in plain words to remember, in another message.
- one_off: two sharp orders in other messages that are only for the task at hand, each as one plain sentence.
- documented: four facts, each as one plain sentence, that the documents state and that the sessions touch.
Answer with a JSON array of the 2 projects.'''
FIELDS = ("a parcel depot's sorting plans", "a dental practice's recalls", "a command-line tool for renaming photos", "a school's timetable", "a podcast's episode feed", "a tenants' association's accounts",
    "a log analyser for web servers", "a chess club's ratings", "a food bank's stock", "a translation memory for subtitles", "a bus company's delays", "a text adventure engine",
    "a library's overdue notices", "a tax adviser's mileage claims", "a static site generator", "a hospital laundry's counts", "a wind farm's downtime reports", "a job queue in SQLite",
    "a football league's fixtures", "a seed shop's price list", "a linter for shell scripts", "a choir's sheet music", "a call centre's shifts", "a backup script with retention")
MORE = """
The first project is about %s, the second about %s. No bells, birds, kilns or crafts. The lasting things must be of different kinds from one another
(people and who does what, other systems and services, dates and rhythms, taste in code or in answers, limits from outside, how work is handed over ...), and none of them may be
about an old Python version, a printer, or a narrow or small screen."""
every = []
def batch(b):
    for rep in range(4):
        r = C(SONNET, SYS, P % f"{tag}-{b}" + (MORE % FIELDS[2 * b: 2 * b + 2] if sys.argv[6:] else ""), rep, "low")
        try:
            d = json.loads(r[r.index("["): r.rindex("]") + 1])
            assert all(len(x["sessions"]) == 3 and len(x["lasting"]) == 3 and x["asked"]["ask"] for x in d)
            return d
        except (ValueError, AssertionError, KeyError):
            pass
    return []
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(3) as ex:
    for b, d in enumerate(ex.map(batch, range(int(n)))):
        every += [{**x, "name": f"{x['name']}-{b}"} for x in d]
json.dump(every, open(out, "w"), indent=1, ensure_ascii=False)
print(len(every), [x["name"] for x in every], "$%.3f" % C.spent())
