"""Writes lists.json, development material for the lists of `hippo rules` (README.md, "Round 6"): notes of two writers that made none of the
other material, with conventions worded like facts, facts that look like conventions, and pairs of rules that contradict or only resemble each other.

    python3 eval/rules/lists_gen.py --work DIR --cwd A_FOLDER_WITHOUT_A_NAME_IN_ITS_PATH      8 runs"""
import argparse, json, os, re, tempfile
from concurrent.futures import ThreadPoolExecutor
import blind_gen as G

WRITERS = {"opus": "claude-opus-5-6", "haiku": "claude-haiku-5-5"}
PROJECTS = [("a Swift app for an allotment society, with a small sync server", "short notes, often without a subject, as somebody in a hurry types them"),
            ("a Terraform and Ansible repository for a chain of launderettes", "full sentences that name the user or the developer now and then"),
            ("a data pipeline in Python and SQL for a wholesaler of spare parts", "plain statements in the present tense, with paths, names and values in them"),
            ("a TypeScript web shop front end with a design system of its own", "a mixture: some orders, some statements, some with their reason, some in two sentences")]
ASK = """A coding agent keeps notes of what it learns while it works with one developer, so that later sessions know it. The project: %s. Make up the rest: a name, people, machines, history. The notes come from half a year of work.

Style of this agent's notes: %s. They are in the agent's words, not quotes. No two notes are built alike.

Give a JSON object with four fields.

"rules": 36 notes on how the developer wants work done here from now on. Each applies again whenever something of the kind is made, changed, run, written or reported. They cover code, names, files, tests, commands, texts people read, commits, branches, reports to the developer and what is off limits. \
At least 24 of them state the convention as a plain description, which a hasty reader could take for a mere fact, and use none of the words always, never, must, should, please, want, prefer, don't, do not, avoid, ask.

"facts": 110 notes that ask nothing of the agent: decisions of the past, bugs and their causes, people, customers, machines, versions, plans, what the program does, where things are. At least 45 of them are in the present tense about how the code, a tool, a machine, another team or a customer works, and so look like conventions, but only describe a state of affairs.

"changed": 10 objects {"old": .., "new": ..}: two rules noted weeks apart on the same thing, where the developer changed their mind and both cannot hold at once. The new one does not mention that there was an older one. Some share most words, some few.

"alike": 14 objects {"a": .., "b": ..}: two rules on nearly the same thing, sharing many words, that both hold at once and do not disturb each other (another case, another part, another kind of file).

The developer has no name: write "the user" or "the developer". Reply with the JSON alone."""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--cwd", required=True)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    names = {x.lower() for x in re.split(r"[^A-Za-z]+", os.path.expanduser("~")) if len(x) > 3} - {"users", "home"}

    def use(d):
        assert not [n for n in names if n in json.dumps(d).lower()], "a name of this computer's user is in it"
        assert len(d["rules"]) >= 32 and len(d["facts"]) >= 95 and len(d["changed"]) >= 9 and len(d["alike"]) >= 12, {k: len(v) for k, v in d.items()}
        assert all(isinstance(t, str) for t in d["rules"] + d["facts"]) and all(p["old"] and p["new"] for p in d["changed"]) and all(p["a"] and p["b"] for p in d["alike"])
        return d

    def one(x):
        who, (about, style) = x
        w = writers[who]
        return dict(writer=who, about=about, style=style, **w.ask(f"{who} {about[:20]}", ASK % (about, style), use))
    writers = {}
    for who, model in WRITERS.items():
        w = writers[who] = type(who, (G.Writer,), {})(a.work)
        w.cwd, w.model = tempfile.mkdtemp(dir=a.cwd), model
    out = []
    for who in WRITERS:  # the model is a global of blind_gen, so one writer after the other
        G.SONNET = WRITERS[who]
        out += ThreadPoolExecutor(2).map(one, [(who, p) for p in PROJECTS])
    json.dump(out, open(os.path.join(G.HERE, "lists.json"), "w"), indent=0, ensure_ascii=False)
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print([(p["writer"], len(p["rules"]), len(p["facts"]), len(p["changed"]), len(p["alike"])) for p in out], len(calls), "runs", round(sum(c["usd"] for c in calls), 2))


if __name__ == "__main__":
    main()
