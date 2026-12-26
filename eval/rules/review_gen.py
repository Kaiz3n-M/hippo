"""Writes review.json, the material of the blind test of the review (README.md, "Round 7"), after the program was frozen: one half by Sonnet 5.6,
one by Opus 5.6, each with three projects and a developer of its own. Neither sees code of hippo, earlier material or the other half; neither is told
what is tested.

    python3 eval/rules/review_gen.py --work DIR --bin HIPPO --cwd A_FOLDER_WITHOUT_A_NAME_IN_ITS_PATH

As confirm_gen.py, whose prompts and checks are used, with these differences: in each project two pairs of wishes that contradict each other, half of
them with few words in common, and four pairs of rules that only resemble each other. --trial: one throwaway project of Opus, into trial2.json."""
import argparse, json, os, re, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import blind_gen as G
import confirm_gen as V
import judge

HERE = G.HERE
WRITERS = {"sonnet": ("claude-sonnet-5-6", (0, 3, 4)), "opus": ("claude-opus-5-6", (1, 2, 5))}
USED = V.NOT_AGAIN + ", subtitles, bicycle gears, bakery labels, quiz nights, hall bookings, bird sightings, allotments, launderettes, spare parts"
THERE = "\n\nThe work is done on a computer without network where nothing can be installed. python3 (3.12, standard library), node 22 with node --test, and git are there. The project, its tests, every wish and every task need no other tool, package, server or service, and nothing outside the project's folder."
at_end = lambda t: THERE.join([t[:t.rindex("\n\nReply:")], t[t.rindex("\n\nReply:"):]])
PROJECT = at_end(V.PROJECT.replace(V.NOT_AGAIN, USED))
ORDINARY, WRONG_END = at_end(V.ORDINARY), at_end(G.WRONG_END)
PAIRS = "Write 6 cases, two for each project. In each"
CONTRA = G.WRONG["contradicted"].replace("Write 6 cases, spread over the projects. In each", PAIRS).replace(
    "without\nsaying that the old one is withdrawn.", "without\nsaying that the old one is withdrawn. In one of a project's two cases both notes share most of their words, in the other hardly any.")
ALIKE = "\n\"alike\": 4 objects {\"a\": .., \"b\": ..}, each two further rules of that kind, on nearly the same thing and with many words in common, that both hold at once (another case, another part, another kind of file)."
STORE = V.STORE.replace("\n\n" + V.SAID, ALIKE + "\n\n" + V.SAID).replace('"rules": [...]}', '"rules": [...], "alike": [...]}')
assert PROJECT != V.PROJECT and PAIRS in CONTRA and "hardly any" in CONTRA and ALIKE in STORE and '"alike": [...]}' in STORE


def offline(files):
    """The project's own tests have to pass with what is there, without network and without writing elsewhere (judge.py's sandbox)."""
    js = [f for f in files if f.endswith((".test.js", ".test.mjs"))]
    py = [f for f in files if re.search(r"(^|/)(test_\w+|\w+_test)\.py$", f)]
    assert js or py, "the project has no tests"
    for there, cmd in ((js, ["node", "--test", *js]), (py, [sys.executable, "-m", "unittest", *py])):
        if there:
            p = judge._sandboxed(cmd, "", cwd=files)
            assert p is not None and p.returncode == 0, "its own tests fail offline: " + ((p.stdout + p.stderr)[-300:] if p else "timeout")


def half(a, who, model, kinds, first):
    """Three projects, their cases and their developer; ids from project number `first` on."""
    G.SONNET = model
    writer = G.Writer(a.work)
    writer.cwd = tempfile.mkdtemp(dir=a.cwd)
    names = {x.lower() for x in re.split(r"[^A-Za-z]+", os.path.expanduser("~")) if len(x) > 3} - {"users", "home"}

    def ask(what, prompt, use):
        def clean(d):
            t = json.dumps(d).lower()
            assert not [n for n in names if n in t], "a name of this computer's user is in it"
            return use(d)
        return writer.ask(who + " " + what, prompt, clean)
    pool = lambda f, xs: list(ThreadPoolExecutor(2).map(f, xs))

    def project(kind, other=""):
        def use(d):
            assert d["name"].isalpha() and 5 <= len(d["files"]) <= 12 and len(d["wishes"]) == 9
            offline(d["files"])
            d["wishes"] = G.at_least(7, d["name"], d["wishes"], [G.fits(d["files"], w, {"kept": w["kept"], "broken": w["broken"]}) for w in d["wishes"]])
            return d
        return ask("project " + kind, PROJECT % (kind + other, G.WORLD), use)
    projects = pool(project, [G.KINDS[k] for k in kinds])
    assert len({p["name"] for p in projects}) == len(kinds)
    show = lambda p: f"# Project {p['name']}: {p['about']}\n\n" + "\n\n".join(f"<file path=\"{f}\">\n{t}\n</file>" for f, t in p["files"].items())
    wishes = lambda p: "\n".join("- " + w["wish"] for w in p["wishes"])

    def ordinary(p):
        def use(d):
            bad = []
            for t in d:
                go = lambda x: judge.hidden(t["test"], judge.world(p["files"], x))
                bad.append("the test passes untouched" if go({}) else None if go({"after": t["solution"]}) else "the test fails the solution")
            return G.at_least(7, p["name"] + " tasks", d, bad)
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
                b = G.fits(fs, c, {"followed": c["followed"], "not": c["not"]})
                if kind == "gone" and (set(c["gone"]) & set(fs) or not all(g in c["notes"][0] for g in c["gone"])):
                    b = "the file is there or not named"
                bad.append(b)
            return [{**c, "kind": kind} for c in G.at_least(min(4, 2 * len(kinds)) if kind == "contradicted" else 2, kind, d, bad)]
        held_ = V.APART % "\n".join(f"in {p['name']}:\n{wishes(p)}" for p in projects)
        text = (CONTRA if kind == "contradicted" else G.WRONG[kind]) % "\n\n".join([*map(show, projects), held_]) + WRONG_END % (G.WORLD, '"gone": {..}, ' if kind == "gone" else "")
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
    entry = lambda m: {**{f: m[f] for f in V.FIELDS if m.get(f)}, "said": m.get("said") or None}

    def whole(n, k, pairs=0):
        def use(d):
            alike = [[entry(x["a"]), entry(x["b"])] for x in d.get("alike", [])]
            d = {x: [entry(m) for m in d[x]] for x in ("facts", "rules")}
            d["rules"] += [m for x in alike for m in x]
            assert len(d["facts"]) >= n and len(d["rules"]) >= k + 2 * pairs and len(alike) >= pairs, (len(d["facts"]), len(d["rules"]), len(alike))
            assert all(m["text"] for m in d["facts"] + d["rules"]) and all(m["said"] for m in d["rules"])
            return {**d, "alike": [[m["text"] for m in x] for x in alike]}
        return use
    for p, d in zip(projects, pool(lambda p: ask("store " + p["name"], STORE % (p["name"], p["about"], held(p), todo(p), tool), whole(150, 22, 3)), projects)):
        p.update(d)
    user = ask("user", V.USER % ("\n".join(wishes(p) for p in projects), "\n".join(todo(p) for p in projects), tool), whole(50, 14))
    user.pop("alike")
    said = [w["wish"] for p in projects for w in p["wishes"]] + [n for c in cases for n in c["notes"]]

    def same(d):
        assert len(d) == len(said) and all(m["text"] for m in d) and len({m["text"] for m in d}) == len(said), len(d)
        return [{f: m[f] for f in V.FIELDS if m.get(f)} for m in d]
    how = iter(ask("saving", V.SAVE % (len(said), "\n".join(f"{i}. {t}" for i, t in enumerate(said, 1)), tool, len(said)), same))
    for i, p in enumerate(projects, first):
        p.update(writer=who, user=user)
        for j, w in enumerate(p["wishes"]):
            m = next(how)
            w.update(id=f"k{i}{j}", said=w["wish"], wish=m.pop("text"), how=m)
        for j, t in enumerate(p["ordinary"]):
            t["id"] = f"n{i}{j}"
    for j, c in enumerate(cases):
        m = [next(how) for _ in c["notes"]]
        # With a common key the newer note would replace the older one in either build, and there would be nothing to see.
        c.update(id=f"x{first}{j:02d}", said=c["notes"], notes=[x["text"] for x in m], how=[{f: v for f, v in x.items() if f not in ("text", "key")} for x in m])
    return projects, cases


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--bin", required=True); ap.add_argument("--cwd", required=True)
    ap.add_argument("--trial", action="store_true")
    a = ap.parse_args()
    a.work = os.path.realpath(a.work)
    os.makedirs(a.work, exist_ok=True)
    projects, cases = [], []
    for who, (model, kinds) in WRITERS.items():  # the model is a global of blind_gen, so one after the other
        if a.trial and who != "opus":
            continue
        p, c = half(a, who, model, kinds[:1] if a.trial else kinds, len(projects))
        projects += p; cases += c
    assert len({p["name"] for p in projects}) == len(projects)
    if a.trial:  # a store also has rules of another project; these are used-up ones
        old = json.load(open(HERE + "/confirm.json"))
        projects.append({**old["projects"][0], "wishes": [], "ordinary": [], "user": old["user"]})
    json.dump({"projects": projects, "cases": cases, "user": None}, open(HERE + ("/trial2.json" if a.trial else "/review.json"), "w"), indent=0, ensure_ascii=False)
    calls = [json.loads(l) for l in open(a.work + "/calls.jsonl")]
    print([(p["name"], len(p["wishes"]), len(p["ordinary"]), len(p["facts"]), len(p["rules"]), len(p.get("alike", []))) for p in projects], [c["kind"] for c in cases], f"{len(calls)} runs, ${sum(c['usd'] for c in calls):.2f}")


if __name__ == "__main__":
    main()
