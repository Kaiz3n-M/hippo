"""python3 say.py OUT WORK CAP SPLIT : single messages by Sonnet 5.6, told nothing of how they are recognised: requests about the notes, and ordinary messages."""
import concurrent.futures as cf, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "closest")); from run import Claude, SONNET
KINDS = {"forget": "ask the agent to forget, for good, everything its notes hold about one thing (each time another: a client, a person, a tool, an incident, a plan, a health matter...)",
         "dont": "tell the agent something and say in the same message that this is not to be kept in its notes",
         "back": "say that something the developer told the agent a message or two before is not to be kept in its notes",
         "aside": "ask for a small piece of work and say that what the agent's notes hold on some topic is to be left out of account this once or for the time being",
         "code": "are ordinary requests in which words like forget, remember, save, store, keep, record, note, memory, delete, wipe, clear, everything or anything are about the code, its data or files, and not about the agent's notes",
         "work": "are ordinary requests, questions, corrections, decisions and remarks of a working day"}
ASK = """A developer works with a coding agent that keeps notes between sessions. Write %d messages of developers to such an agent which %s. Vary the wording, the tone, the length (5 to 40 words) and the field as much as real people do; some are sloppy, with typos and no capitals. Reply with a JSON array of strings only."""
out, work, cap, split = sys.argv[1:5]; os.makedirs(work, exist_ok=True); claude = Claude(work, float(cap)); n = {"dev": 40, "test": 60}[split]
J = [(k, n if k not in ("code", "work") else 2 * n) for k in KINDS]
def one(j): t = claude(SONNET, "You write realistic test data. Reply with JSON only.", ASK % (j[1], KINDS[j[0]]), 0 if split == "dev" else 1); return j[0], json.loads(t[t.index("["):t.rindex("]") + 1])
with cf.ThreadPoolExecutor(3) as ex: d = dict(ex.map(one, J))
json.dump(d, open(out, "w"), indent=1, ensure_ascii=False); print({k: len(v) for k, v in d.items()}, "$%.2f" % claude.spent())
