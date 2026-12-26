"""The review of a store's notes by the user's own agent (`hippo rules --review`): which rules, and which outdated ones, it names. Haiku 5.5.

    python3 eval/rules/review.py --bin HIPPO --models DIR --work DIR --cwd DIR      10 runs: the 6 projects of confirm.json, 4 of lists.json"""
import argparse, json, os, random, re, shlex, sqlite3, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
import blind_gen as G, lists


def numbers(s):
    out = set()
    for a, b in re.findall(r"#?(\d+)(?:-#?(\d+))?", s):
        out |= set(range(int(a), int(b or a) + 1))
    return out


def apply(run, home, reply, m, pairs):
    """What the user is offered once the agent's command has run."""
    c = shlex.split(re.search(r"hippo (rules --suggest[^\n`]*)", reply)[1])
    run(*c)
    said = run("rules")
    first, _, second = said.partition("Doubtful")
    flat = {" ".join(t.split()): v for t, v in m.items()}
    db = sqlite3.connect(home + "/memory.db")
    text = {i: " ".join(t.split()) for i, t in db.execute("select id, text from memories")}
    db.close()
    ids = lambda s: [text[int(i)] for i in re.findall(r"(?m)^  #(\d+) ", s)]
    one, two = ids(first), ids(second)
    older = {(text[int(i)], text[int(j)]) for i, j in re.findall(r"(?m)^  #(\d+) .*maybe outdated: #(\d+) is newer", said)}
    want = {tuple(" ".join(t.split()) for t in p) for p in pairs}
    return dict(name="", rules=sum(m.values()), first=sum(flat[t] for t in one), both=sum(flat[t] for t in one + two), facts1=sum(not flat[t] for t in one), lines=len(one + two), pairs=len(want), shown=len(want & older), others=len(older - want))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True); ap.add_argument("--models", required=True)
    ap.add_argument("--work", required=True); ap.add_argument("--cwd", required=True); ap.add_argument("--apply", help="no model: the lists after the replies in this out.json"); ap.add_argument("--writers", default="confirm,opus,haiku")
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    if a.apply:
        a.apply = {o["name"]: o["text"] for o in json.load(open(a.apply))}
    G.SONNET, G.SYS = "claude-haiku-5-5", "You are a coding agent in a terminal. Reply with the one command you run, as plain text."
    w = G.Writer(a.work)
    w.cwd = tempfile.mkdtemp(dir=a.cwd)

    def one(x):
        writer, name, m, pairs, alike = x
        home, r = tempfile.mkdtemp(dir=a.cwd), random.Random("review" + name)
        # Notes of the pairs are rules too.
        m = {**m, **{t: True for p in pairs + alike for t in p}}
        texts = list(m)
        r.shuffle(texts)
        for old, new in pairs:  # the older one first
            i, j = sorted((texts.index(old), texts.index(new)))
            texts[i], texts[j] = old, new
        with open(home + "/in.jsonl", "w") as f:
            f.writelines(json.dumps({"namespace": "shop", "text": t}) + "\n" for t in texts)
        env = {"HOME": home, "HIPPO_HOME": home, "HIPPO_NAMESPACE": "shop", "PATH": "/usr/bin:/bin"}
        os.symlink(os.path.realpath(a.models), home + "/models")
        run = lambda *c: subprocess.run([os.path.realpath(a.bin), *c], env=env, cwd=home, check=True, capture_output=True, text=True).stdout
        run("import", home + "/in.jsonl")
        if a.apply:
            return apply(run, home, a.apply[writer + name], m, pairs)
        text, page = "", 1
        while not (t := run("rules", "--review", str(page))).startswith("no more"):
            text += t if page == 1 else t.split("\n\n", 2)[-1]  # the instruction once
            page += 1
        shown = {int(i): t for i, t in re.findall(r"(?m)^#(\d+) (.*)$", text)}
        flat = {" ".join(t.split()): v for t, v in m.items()}
        assert len(shown) == len(m) and all(t in flat for t in shown.values()), (len(shown), len(m))
        reply = w("review " + writer + name, text)
        c = re.search(r"--suggest([^\n`]*)", reply)
        s, _, o = (c[1] if c else "").partition("--outdated")
        s, o = numbers(s), {tuple(map(int, p)) for p in re.findall(r"#?(\d+):#?(\d+)", o)}
        s |= {i for p in o for i in p}
        s &= set(shown)
        yes, no = {i for i in shown if flat[shown[i]]}, {" ".join(t.split()): i for i, t in shown.items()}
        at = lambda t: no[" ".join(t.split())]
        want, near = {(at(x), at(y)) for x, y in pairs}, {tuple(sorted((at(x), at(y)))) for x, y in alike}
        return dict(name=writer + name, rules=len(yes), found=len(s & yes), facts=len(shown) - len(yes), wrong=len(s - yes), pairs=len(want), old=len(want & o), alike=sum(tuple(sorted(p)) in near for p in o), other=len({p for p in o if tuple(sorted(p)) not in near} - want),
                    missed=[shown[i] for i in sorted(yes - s)], extra=[shown[i] for i in sorted(s - yes)], more=[[shown.get(i) for i in p] for p in sorted(o - want)], text=reply)
    st = [x for i, x in enumerate(x for x in lists.stores() if x[0] not in ("blind", "confirm")) if i % 4 in ((0, 1) if x[0] == "opus" else (2, 3))] + [x for x in lists.stores() if x[0] == "confirm"]
    st = [x for x in st if x[0] in a.writers.split(",")]
    out = list(ThreadPoolExecutor(2).map(one, st))
    if a.apply:
        return print({k: sum(o[k] for o in out) for k in out[0] if k != "name"}, "in", len(out), "stores")
    json.dump(out, open(a.work + "/out.json", "w"), indent=0, ensure_ascii=False)
    for o in out:
        print({k: v for k, v in o.items() if isinstance(v, int) or k == "name"})


if __name__ == "__main__":
    main()
