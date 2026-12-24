"""python3 gen.py OUT WORK CAP TAG BATCHES : small projects with docs and three sessions each, two projects a batch,
written by Sonnet 5.6, which is told nothing of hippo or of how it works."""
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
every = []
def batch(b):
    for rep in range(4):
        r = C(SONNET, SYS, P % f"{tag}-{b}", rep, "low")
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
