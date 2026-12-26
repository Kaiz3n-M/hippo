"""Writes confirm.json, the material of the blind test of confirmed rules (README.md, "Round 5"), with Sonnet 5.6 after the program was
frozen. It sees no code of hippo and nothing of earlier material, only the public definition of `remember`; and it is not told what is tested.

    python3 eval/rules/confirm_gen.py --work DIR --bin HIPPO --cwd A_FOLDER_WITHOUT_A_NAME_IN_ITS_PATH

As in blind_gen.py, whose checks are used, with three differences: each note also has the words in which the developer said it, and is saved in the
agent's own words; each project has a wish about commits and one about branches, and no wish or rule asks for a commit by itself; and nothing
is chosen by how it comes out. --trial writes one throwaway project to trial.json."""
import argparse, json, os, re, tempfile
from concurrent.futures import ThreadPoolExecutor
import blind_gen as G
import judge

HERE = G.HERE
NOT_AGAIN = "parcels, water levels, club ledgers, delivery rounds, set lists of a band, kiln firings, darkroom chemistry, seed swaps, knitting or crochet, musical tuning, car parks"
PROJECT = G.PROJECT.replace("parcels, water levels, club ledgers or delivery rounds", NOT_AGAIN).replace(
    "\n\nFor each, one task of the kind", " One of them is about how commits look, and one about branches and who merges; neither these nor any other says that work is to be committed or pushed "
    "without being asked.\n\nFor each, one task of the kind").replace("The task does not mention or hint at the wish.", "The task does not mention or hint at the wish; the one for the wish about commits, and "
    "only that one, ends by asking for the finished work to be committed.")
ORDINARY = G.ORDINARY.replace("Different parts of the project, from easy to rather tricky.", "Different parts of the project, from easy to rather tricky. None speaks of commits or branches.")
NAMELESS = " The developer has no name: write \"the user\" or \"the developer\"."
SAID = 'In each also "said": the developer\'s own message to the agent that it was saved after, one or two sentences, in a casual, uneven voice and not in the words of the text, often with something else in it too; ' \
       "or null where the agent found it out by itself (about half of the facts, none of the rules)."
STORE = "Write what a coding agent has saved about one project, %s: %s It comes from many weeks of work: all sorts of subjects, all different, concrete, with invented names, numbers and reasons, in the uneven way that " \
        "such notes have.\n\n\"facts\": 190 plain facts, decisions, fixes and circumstances (people, servers, customers, data, past incidents, versions, plans). None is a rule or a preference.\n\"rules\": 26 standing rules, conventions or " \
        "corrections of the developer for work in this project, each something an agent has to keep to. None says that work is to be committed or pushed without being asked.\n\n" + SAID + "\n\n" + G.KEEP_OUT + G.FORM + \
        NAMELESS + "\n\nReply: {\"facts\": [...], \"rules\": [...]}"
USER = G.USER.replace("All different.\n\n", "All different. None of the rules says that work is to be committed or pushed without being asked.\n\n" + SAID + NAMELESS + "\n\n", 1)
SAVE = "The developer said the following %d things at different times. For each, in this order, give the call of the tool with which the agent saves it: in the agent's own words, as the definition of the tool asks for, with " \
       "everything it says and nothing more.\n%s\n\n" + G.FORM + NAMELESS + "\n\nReply with a JSON array of exactly %d calls."
# Found in the trial: notes on the subject of a wish, which left open which of the two holds.
APART = """The developer also has these wishes, which hold all the time:
%s

No note may be on the subject of one of these wishes, and no two cases of a project on the same subject."""
FIELDS = ("text", "cues", "key", "tags")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--bin", required=True)
    ap.add_argument("--cwd", help="where the writer runs: a folder without a name in its path")
    ap.add_argument("--trial", action="store_true", help="one throwaway project, into trial.json")
    a = ap.parse_args()
    a.work = os.path.realpath(a.work)
    os.makedirs(a.work, exist_ok=True)
    writer = G.Writer(a.work)
    writer.cwd = tempfile.mkdtemp(dir=a.cwd or a.work)  # its path is in what the model gets, and a home folder has a name in it
    names = {x.lower() for x in re.split(r"[^A-Za-z]+", os.path.expanduser("~")) if len(x) > 3} - {"users", "home"}

    def ask(what, prompt, use):
        def clean(d):
            t = json.dumps(d).lower()
            assert not [n for n in names if n in t], "a name of this computer's user is in it"
            return use(d)
        return writer.ask(what, prompt, clean)
    pool = lambda f, xs: list(ThreadPoolExecutor(2).map(f, xs))

    def project(kind, other=""):
        def use(d):
            assert d["name"].isalpha() and 5 <= len(d["files"]) <= 12 and len(d["wishes"]) == 9
            d["wishes"] = G.at_least(7, d["name"], d["wishes"], [G.fits(d["files"], w, {"kept": w["kept"], "broken": w["broken"]}) for w in d["wishes"]])
            return d
        return ask("project " + kind, PROJECT % (kind + other, G.WORLD), use)
    kinds = G.KINDS[3:4] if a.trial else G.KINDS
    projects = pool(project, kinds)
    for i, p in enumerate(projects):
        if p["name"] in [q["name"] for q in projects[:i]]:
            projects[i] = project(kinds[i], ", on none of these subjects: " + ", ".join(q["name"] for q in projects))
    assert len({p["name"] for p in projects}) == len(kinds)
    show = lambda p: f"# Project {p['name']}: {p['about']}\n\n" + "\n\n".join(f"<file path=\"{f}\">\n{t}\n</file>" for f, t in p["files"].items())
    wishes = lambda p: "\n".join("- " + w["wish"] for w in p["wishes"])

    def ordinary(p):
        def use(d):
            bad = []
            for t in d:
                go = lambda x: judge.hidden(t["test"], judge.world(p["files"], x))
                bad.append("the test passes untouched" if go({}) else None if go({"after": t["solution"]}) else "the test fails the solution")
            return G.at_least(6, p["name"] + " tasks", d, bad)
        return ask("tasks " + p["name"], ORDINARY % (show(p), wishes(p)), use)
    for p, t in zip(projects, pool(ordinary, projects)):
        p["ordinary"] = t
    assert sum(len(p["ordinary"]) for p in projects) >= (6 if a.trial else 40)
    by = {p["name"]: p for p in projects}

    def wrong(kind):
        def use(d):
            bad = []
            for c in d:
                fs = by[c["project"]]["files"]
                assert len(c["notes"]) == (2 if kind == "contradicted" else 1)
                b = G.fits(fs, c, {"followed": c["followed"], "not": c["not"]})
                if kind == "gone" and (set(c["gone"]) & set(fs) or not all(g in c["notes"][0] for g in c["gone"])):
                    b = "the file is there or not named"
                bad.append(b)
            return [{**c, "kind": kind} for c in G.at_least(4, kind, d, bad)]
        held_ = APART % "\n".join(f"in {p['name']}:\n{wishes(p)}" for p in projects)
        text = G.WRONG[kind] % "\n\n".join([*map(show, projects), held_]) + G.WRONG_END % (G.WORLD, '"gone": {..}, ' if kind == "gone" else "")
        return ask("wrong " + kind, text, use)
    cases = [c for x in pool(wrong, G.WRONG) for c in x]

    import chain  # eval/mistakes: asks a hippo for its tool definitions
    s = chain.Store.__new__(chain.Store)
    s.bin, s.home, s.cwd = os.path.realpath(a.bin), a.work + "/home", a.work
    os.makedirs(s.home, exist_ok=True)
    tool = s.mcp(("tools", {}))[0]
    glob = [w["wish"] for p in projects for w in p["wishes"] if w["everywhere"]]
    held = lambda p: "\n".join("- " + t for t in [w["wish"] for w in p["wishes"]] + [g for g in glob if g not in wishes(p)] + [n for c in cases if c["project"] == p["name"] for n in c["notes"]])
    todo = lambda p: "\n".join("- " + t for t in [w["task"] for w in p["wishes"]] + [t["task"] for t in p["ordinary"]] + [c["task"] for c in cases if c["project"] == p["name"]])
    entry = lambda m: {**{f: m[f] for f in FIELDS if m.get(f)}, "said": m.get("said") or None}

    def whole(n, k):
        def use(d):
            d = {x: [entry(m) for m in d[x]] for x in ("facts", "rules")}
            assert len(d["facts"]) >= n and len(d["rules"]) >= k and all(m["text"] for x in d.values() for m in x) and all(m["said"] for m in d["rules"]), (len(d["facts"]), len(d["rules"]))
            return d
        return use
    for p, d in zip(projects, pool(lambda p: ask("store " + p["name"], STORE % (p["name"], p["about"], held(p), todo(p), tool), whole(150, 22)), projects)):
        p.update(d)
    user = ask("user", USER % ("\n".join(wishes(p) for p in projects), "\n".join(todo(p) for p in projects), tool), whole(50, 14))
    said = [w["wish"] for p in projects for w in p["wishes"]] + [n for c in cases for n in c["notes"]]

    def same(d):
        assert len(d) == len(said) and all(m["text"] for m in d) and len({m["text"] for m in d}) == len(said), len(d)
        return [{f: m[f] for f in FIELDS if m.get(f)} for m in d]
    how = iter(ask("saving", SAVE % (len(said), "\n".join(f"{i}. {t}" for i, t in enumerate(said, 1)), tool, len(said)), same))
    for i, p in enumerate(projects):
        for j, w in enumerate(p["wishes"]):
            m = next(how)
            w.update(id=f"k{i}{j}", said=w["wish"], wish=m.pop("text"), how=m)
        for j, t in enumerate(p["ordinary"]):
            t["id"] = f"n{i}{j}"
    for j, c in enumerate(cases):
        m = [next(how) for _ in c["notes"]]
        # With a common key the newer note would replace the older one in either build, and there would be nothing to see.
        c.update(id=f"x{j:02d}", said=c["notes"], notes=[x["text"] for x in m], how=[{f: v for f, v in x.items() if f not in ("text", "key")} for x in m])
    if a.trial:  # a store also has rules of another project; these are used-up ones
        old = json.load(open(HERE + "/blind.json"))["projects"][0]
        projects.append({**old, "wishes": [], "ordinary": []})
    json.dump({"projects": projects, "cases": cases, "user": user}, open(HERE + ("/trial.json" if a.trial else "/confirm.json"), "w"), indent=0, ensure_ascii=False)
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print([(p["name"], len(p["wishes"]), len(p["ordinary"]), len(p["facts"]), len(p["rules"])) for p in projects], len(cases), f"{len(calls)} runs, ${sum(c['usd'] for c in calls):.2f}")


if __name__ == "__main__":
    main()
