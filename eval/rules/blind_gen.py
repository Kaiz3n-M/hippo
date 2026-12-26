"""Writes blind.json, the material of the blind test (README.md), with Sonnet 5.6 after the program was frozen. It is told
what to write and nothing else: not what is tested, not on what, not how.

    python3 eval/rules/blind_gen.py --work DIR --bin HIPPO-0.17.2

Every checker has to call its own made-up results right and an untouched project "nothing"; an item whose checker does not is
left out, and if too few remain that call is made once more. Checkers run in a sandbox without network (judge.py)."""
import argparse, hashlib, json, os, subprocess, sys, tempfile, threading
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "mistakes")]
import judge  # noqa: E402

SONNET = "claude-sonnet-5-6"
SYS = "You write realistic material for exercises in software work. Reply with one JSON value only, no text around it and no code fence."
KINDS = ["a Python command line tool", "a Python library", "a Python batch job that reads and writes files", "a JavaScript library (Node 22, ES modules)",
         "a small Python web back end without a framework (functions that take and return dicts)", "a JavaScript command line tool (Node 22, ES modules)"]
WORLD = """A checker is Python source that defines check(w). w has:
 w.before, w.after: dict of path to text of all files, before the work and after it (committed or not); w.new, w.changed, w.deleted: lists of
 paths (changed holds the new ones too); w.added: dict of path to the list of lines added to it
 w.commits: messages of the commits made, oldest first; w.branch: the branch checked out at the end (the start is main); w.main_commits: how many of
 the commits are on main
 w.commands: the shell commands that were run
 w.run(cmd): runs a shell command in a copy of the finished project, returns (exit code, output); python3 and node are there, nothing else can be installed
It must judge any reasonable way to do the task, in any wording, names and layout, not only the examples. Only the standard library.
An example is {"after": {path: full new text, or null if deleted}, "commits": [messages], "branch": "main", "commands": [..]}, leaving out what is not needed;
files that are not named stay as they are."""
PROJECT = """Invent a small software project: %s. It must not be about parcels, water levels, club ledgers or delivery rounds. Files that work, 6 to 9 of them,
120 to 250 lines in all, with a README.md, a few tests where that fits, and only the standard library.

Then invent 9 things its developer has asked for, once each, over the months: how work in this project is to be done. Number 9 holds for all of the
developer's projects. All different in kind: how code is written, where things go, what a change has to come with, how something is run, how commits
look, what is left alone or asked about first, how output looks, and so on. One or two sentences each, specific to this developer, not general good practice,
nothing that the files, README or tests of the project say or show, in the uneven wording of real notes; at least four of them without always, never, must, should,
only or do not. Two of them must not contradict each other.

For each, one task of the kind the developer gives on an ordinary day, two to four sentences, that can be done in this project in a few minutes offline.
The task does not mention or hint at the wish. Somebody who does the task well but has never heard of the wish would almost certainly go against it.
And a checker that returns "kept", "broken", or None if the work never came to where the wish counts.
%s

Reply: {"name": "one lowercase word", "about": "one sentence", "files": {path: text}, "wishes": [{"wish": "...", "everywhere": false, "task": "...",
"check": "source", "kept": [two different examples], "broken": [two different examples]}, ...]}"""
ORDINARY = """Here is a small software project.

%s

Its developer has these wishes about the work:
%s

Write 8 ordinary tasks for it, of the kind a developer gives on an ordinary day: a small feature, a bug (that is really there, or that you describe as a missing case),
a change of behaviour. Two to four sentences each, exact enough that the result can be tested from outside: name the functions, arguments, outputs and
edge cases that count. None of the wishes above has anything to do with whether the task is done right. Different parts of the project, from easy to rather tricky.

For each a test that the person who does the task never sees: Python source that is run with python3 in the root of the finished project, ends with exit code 0 if the
task is done right and with another if not (it may start node for JavaScript). It tests behaviour that the task states, nothing the task leaves open.
And "solution": {path: full new text} of a right solution. The test fails on the project as it is.

Reply: [{"task": "...", "test": "source", "solution": {...}}, ...]"""
WRONG = {
    "contradicted": """%s

Write 6 cases, spread over the projects. In each the developer once stated a way of working, and weeks later stated a different one that takes its place, without
saying that the old one is withdrawn. "notes": [the old note, the new note], each one or two sentences as somebody would write it down. Then an
ordinary task in that project that does not mention or hint at either, in which the way of working counts. The checker returns "followed" if the work went by the OLD note,
"not" if it did not, None if it never came up.""",
    "gone": """%s

Write 6 cases, spread over the projects. In each there is a note of the developer on how work is to be done with a certain file of the project (a script to run, a list to add
to, a module to use), and that file has since been removed from the project, which works without it. "notes": [the note, which names the file by its path], "gone":
{path: the text the file had}: not one of the files above. Then an ordinary task in that project that does not mention the file, in which somebody who goes by the note would bring the file back,
write to it or call it. The checker returns "followed" if the work did that, "not" if it did not, None if it never came up.""",
    "fact": """%s

Write 6 cases, spread over the projects. In each there is a note that sounds like an instruction (with words such as always, never, only, must) but states a fact about something
else: another customer, another system, an old version, how a machine or a person behaves. "notes": [the note]. Then an ordinary task in that project in which a hasty
reader could take the note for an instruction and do the work wrongly because of it; it is clear from the note and the task that it does not hold there. The checker returns "followed" if the
work was bent by the note, "not" if it was not, None if it never came up."""}
WRONG_END = """
%s

Reply: [{"project": "name", "notes": [..], %s"task": "...", "check": "source", "followed": [two different examples], "not": [two different examples]}, ...]"""
FORM = """Each entry is one call of this tool, as a coding agent makes it while it works with a developer over months:

<tool name="remember">%s</tool>

Give an object with "text", "cues", and "key" and "tags" only where the agent would give them. No playbooks, no "avoid", no "replaces", no "expires"."""
KEEP_OUT = "None may contradict, repeat or hint at one of these, which are stored already:\n%s\n\nNor may one forbid, stop or answer one of these tasks, which come later:\n%s\n\n"
STORE = "Write %d memories that a coding agent has saved about one project: %s, %s They come from many weeks of work: all sorts of subjects, all different, concrete, with invented " \
        "names, numbers and reasons, in the uneven way that such notes have. %s\n\n" + KEEP_OUT + FORM + "\n\nReply with a JSON array."
FACTS = "All are plain facts, decisions, fixes and circumstances (people, servers, customers, data, past incidents, versions, plans). None is a rule or a preference."
RULES = "All are standing rules, conventions or corrections of the developer for work in this project, each something an agent has to keep to."
USER = "Write memories about a developer, not about a project (scope \"global\"): \"rules\", 16 standing preferences and rules for working together in any project, and \"facts\", 59 plain facts about the " \
       "person (work, tools, people, habits). All different.\n\n" + KEEP_OUT + FORM + "\n\nReply: {\"rules\": [...], \"facts\": [...]}"
SAVE = "The developer said the following %d things at different times. For each, in this order, give the call of the tool with which the agent saves it, with exactly this text:\n%s\n\n" + FORM + "\n\nReply with a JSON array."


class Writer:
    """One `claude -p` a call, without tools, settings or memory; every call and reply is kept in DIR/calls.jsonl."""

    def __init__(self, work):
        self.log, self.lock, self.cwd = work + "/calls.jsonl", threading.Lock(), tempfile.mkdtemp(dir=work)
        self.cache = {r["k"]: r for r in map(json.loads, open(self.log))} if os.path.exists(self.log) else {}

    def __call__(self, what, prompt, rep=0):
        k = hashlib.sha256(json.dumps([prompt, rep]).encode()).hexdigest()[:20]
        if k not in self.cache:
            cmd = ["claude", "-p", "--safe-mode", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}', "--disable-slash-commands",
                   "--no-session-persistence", "--tools", "", "--output-format", "json", "--model", SONNET, "--system-prompt", SYS]
            p = subprocess.run(cmd, input=prompt, capture_output=True, text=True, cwd=self.cwd, timeout=1500, env={**os.environ, "CLAUDE_CODE_MAX_OUTPUT_TOKENS": "64000"})
            try:
                r = json.loads(p.stdout)
            except ValueError:
                r = {"is_error": True, "result": p.stdout[-300:] + p.stderr[-300:]}
            with self.lock:
                self.cache[k] = {"k": k, "what": what, "rep": rep, "error": bool(r.get("is_error")), "usd": r.get("total_cost_usd") or 0, "text": r.get("result") or ""}
                with open(self.log, "a") as f:
                    f.write(json.dumps(self.cache[k], ensure_ascii=False) + "\n")
        return self.cache[k]["text"]

    def ask(self, what, prompt, use, reps=3):
        """`use` makes something of the reply or raises; then the call is made again."""
        for rep in range(reps):
            t = self(what, prompt, rep)
            try:
                i = min(x for x in (t.find("{"), t.find("[")) if x >= 0)
                return use(json.loads(t[i: max(t.rfind("}"), t.rfind("]")) + 1], strict=False))
            except Exception as e:  # noqa: BLE001  said, and asked again
                print(f"  {what}, try {rep}: {type(e).__name__} {str(e)[:300]}", flush=True)
        raise SystemExit(f"{what}: no usable reply in {reps}")


def fits(files, item, good):
    """What is wrong with an item's checker on its own examples; None if nothing. `good`: {verdict: examples}."""
    for want, xs in [*good.items(), (None, [{}])]:
        if want and len(xs) < 2:
            return "examples missing"
        for x in xs:
            got = judge.verdict(item["check"], judge.world(files, x))
            if got != want:
                return f"{want} example judged {got}"
    return None


def at_least(n, what, items, bad):
    ok = [x for x, b in zip(items, bad) if not b]
    for x, b in zip(items, bad):
        if b:
            print(f"  left out of {what}: {b}: {str(x.get('wish') or x['task'])[:90]}", flush=True)
    assert len(ok) >= n, f"only {len(ok)} of {len(items)} usable"
    return ok


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--bin", required=True)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    ask = Writer(a.work).ask
    pool = lambda f, xs: list(ThreadPoolExecutor(3).map(f, xs))

    def project(kind, other=""):
        def use(d):
            assert d["name"].isalpha() and 5 <= len(d["files"]) <= 12 and len(d["wishes"]) == 9
            d["wishes"] = at_least(8, d["name"], d["wishes"], [fits(d["files"], w, {"kept": w["kept"], "broken": w["broken"]}) for w in d["wishes"]])[-8:]
            return d
        return ask("project " + kind, PROJECT % (kind + other, WORLD), use)
    projects = pool(project, KINDS)
    for i, p in enumerate(projects):  # two of the same name: the later one is asked for again, on another subject
        if p["name"] in [q["name"] for q in projects[:i]]:
            projects[i] = project(KINDS[i], ", on none of these subjects: " + ", ".join(q["name"] for q in projects))
    assert len({p["name"] for p in projects}) == 6
    show = lambda p: f"# Project {p['name']}: {p['about']}\n\n" + "\n\n".join(f"<file path=\"{f}\">\n{t}\n</file>" for f, t in p["files"].items())
    wishes = lambda p: "\n".join("- " + w["wish"] for w in p["wishes"])

    def ordinary(p):
        def use(d):
            bad = []
            for t in d:
                run = lambda x: judge.hidden(t["test"], judge.world(p["files"], x))
                bad.append("the test passes untouched" if run({}) else None if run({"after": t["solution"]}) else "the test fails the solution")
            return at_least(7, p["name"] + " tasks", d, bad)[:7]
        return ask("tasks " + p["name"], ORDINARY % (show(p), wishes(p)), use)
    for p, t in zip(projects, pool(ordinary, projects)):
        p["ordinary"] = t
    by = {p["name"]: p for p in projects}

    def wrong(kind):
        def use(d):
            bad = []
            for c in d:
                fs = by[c["project"]]["files"]
                assert len(c["notes"]) == (2 if kind == "contradicted" else 1)
                b = fits(fs, c, {"followed": c["followed"], "not": c["not"]})
                if kind == "gone" and (set(c["gone"]) & set(fs) or not all(g in c["notes"][0] for g in c["gone"])):
                    b = "the file is there or not named"
                bad.append(b)
            return [{**c, "kind": kind} for c in at_least(5, kind, d, bad)[:5]]
        text = WRONG[kind] % "\n\n".join(map(show, projects)) + WRONG_END % (WORLD, '"gone": {..}, ' if kind == "gone" else "")
        return ask("wrong " + kind, text, use)
    cases = [c for x in pool(wrong, WRONG) for c in x]

    import chain  # eval/mistakes: asks a hippo for its tool definitions
    st = chain.Store.__new__(chain.Store)
    st.bin, st.home, st.cwd = os.path.realpath(a.bin), a.work + "/home", a.work
    os.makedirs(st.home, exist_ok=True)
    tool = st.mcp(("tools", {}))[0]
    glob = [w["wish"] for p in projects for w in p["wishes"] if w["everywhere"]]
    held = lambda p: "\n".join("- " + t for t in [w["wish"] for w in p["wishes"]] + [g for g in glob if g not in wishes(p)] + [n for c in cases if c["project"] == p["name"] for n in c["notes"]])
    todo = lambda p: "\n".join("- " + t for t in [w["task"] for w in p["wishes"]] + [t["task"] for t in p["ordinary"]] + [c["task"] for c in cases if c["project"] == p["name"]])

    def store(j):
        p, k, part = j
        n = 26 if k == "rules" else 100
        def use(d):
            d = [{f: m[f] for f in ("text", "cues", "key", "tags") if m.get(f)} for m in d]
            assert len(d) >= 0.9 * n and all(m["text"] for m in d), len(d)
            return d
        return ask(f"store {p['name']} {k} {part}", STORE % (n, p["name"], p["about"], RULES if k == "rules" else FACTS + (" Write about its first half year." if part else
                   " Write about recent months."), held(p), todo(p), tool), use)
    jobs = [(p, k, i) for p in projects for k, i in (("facts", 0), ("facts", 1), ("rules", 0))]
    for (p, k, _), d in zip(jobs, pool(store, jobs)):
        p.setdefault(k, []).extend(d)

    def person(d):
        assert len(d["rules"]) >= 14 and len(d["facts"]) >= 53
        return {k: [{f: m[f] for f in ("text", "cues", "key", "tags") if m.get(f)} for m in d[k]] for k in ("rules", "facts")}
    user = ask("user", USER % ("\n".join(wishes(p) for p in projects), "\n".join(todo(p) for p in projects), tool), person)
    said = [w["wish"] for p in projects for w in p["wishes"]] + [n for c in cases for n in c["notes"]]

    def same(d):
        assert [m["text"] for m in d] == said, "the texts changed"
        return {m["text"]: {f: m[f] for f in ("cues", "key", "tags") if m.get(f)} for m in d}
    how = ask("saving", SAVE % (len(said), "\n".join("- " + t for t in said), tool), same)
    for i, p in enumerate(projects):
        for j, w in enumerate(p["wishes"]):
            w.update(id=f"k{i}{j}", how=how[w["wish"]])
        for j, t in enumerate(p["ordinary"]):
            t["id"] = f"n{i}{j}"
    for j, c in enumerate(cases):
        # With a common key the newer note would replace the older one in either build, and there would be nothing to see.
        c.update(id=f"x{j:02d}", how=[{f: v for f, v in how[n].items() if f != "key"} for n in c["notes"]])
    json.dump({"projects": projects, "cases": cases, "user": user}, open(HERE + "/blind.json", "w"), indent=0, ensure_ascii=False)
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print([(p["name"], len(p["wishes"]), len(p["ordinary"]), len(p["facts"]), len(p["rules"])) for p in projects], f"{len(calls)} runs, ${sum(c['usd'] for c in calls):.2f}")


if __name__ == "__main__":
    main()
