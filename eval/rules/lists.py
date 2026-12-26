"""What `hippo rules` shows in the stores of blind.json, confirm.json (Sonnet) and lists.json (Opus, Haiku): how many rules and facts stand in
its two lists, and which pairs it shows as differing. No model runs.

    python3 eval/rules/lists.py --bin HIPPO --models DIR --work DIR [--writers confirm,blind]
    (a fair number needs a build whose rules.tsv leaves these writers out: fit.py --leave)"""
import argparse, collections, json, os, random, re, shutil, sqlite3, subprocess, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))


def stores():
    """(writer, project, {text: is it a rule}, [(old, new)], [(a, b) that only resemble each other])"""
    load = lambda f: json.load(open(f"{HERE}/{f}.json"))
    for f in ("blind", "confirm"):
        x = load(f)
        for p in x["projects"]:
            m = {w["wish"]: True for w in p["wishes"]}
            m |= {n["text"]: k == "rules" for s in (p, x["user"]) for k in ("rules", "facts") for n in s[k]}
            yield f, p["name"], m, [tuple(c["notes"]) for c in x["cases"] if c.get("kind") == "contradicted" and c["project"] == p["name"]] if f == "confirm" else [], []
    for i, p in enumerate(load("lists")):
        yield p["writer"], str(i), {t: k == "rules" for k in ("rules", "facts") for t in p[k]}, [(c["old"], c["new"]) for c in p["changed"]], [(c["a"], c["b"]) for c in p["alike"]]


def look(a, m, pairs, alike, seed):
    home = tempfile.mkdtemp(dir=a.work)
    os.symlink(os.path.realpath(a.models), home + "/models")
    texts = list(m) + [t for p in alike for t in p if t not in m]
    r = random.Random(seed)
    r.shuffle(texts)
    for p in pairs:
        for t in (t for t in p if t in texts):
            texts.remove(t)
        i, j = sorted(r.sample(range(len(texts) + 1), 2))
        texts.insert(j, p[1]); texts.insert(i, p[0])
    with open(home + "/in.jsonl", "w") as f:
        f.writelines(json.dumps({"namespace": "shop", "text": t}) + "\n" for t in texts)
    env = {"HOME": home, "HIPPO_HOME": home, "HIPPO_NAMESPACE": "shop", "PATH": "/usr/bin:/bin"}
    run = lambda *x: subprocess.run([os.path.realpath(a.bin), *x], env=env, cwd=home, check=True, capture_output=True, text=True).stdout
    run("import", home + "/in.jsonl")
    t0 = time.time()
    said = run("rules")
    took = time.time() - t0
    db = sqlite3.connect(home + "/memory.db")
    text = dict(db.execute("select id, text from memories"))
    db.close()
    shutil.rmtree(home)
    first, _, second = said.partition("Doubtful")
    ids = lambda s: [text[int(i)] for i in re.findall(r"(?m)^  #(\d+) ", s)]
    older = {frozenset((text[int(i)], text[int(j)])) for i, j in re.findall(r"(?m)^  #(\d+) .*maybe outdated: #(\d+) is newer", said)}
    gone = {text[int(i)] for i in re.findall(r"(?m)^  #(\d+) .*maybe outdated", first)}
    return ids(first), ids(second), older, gone, took


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True); ap.add_argument("--models", required=True); ap.add_argument("--work", required=True); ap.add_argument("--writers", default="blind,confirm,opus,haiku")
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    tot, other = collections.defaultdict(collections.Counter), []
    for w, name, m, pairs, alike in stores():
        if w not in a.writers.split(","):
            continue
        first, second, older, gone, took = look(a, m, pairs, alike, name)
        known = {frozenset(p) for p in pairs}
        near = {frozenset(p) for p in alike}
        c = tot[w]
        c["stores"] += 1; c["rules"] += sum(m.values()); c["first"] += sum(m.get(t, False) for t in first); c["both"] += sum(m.get(t, False) for t in first + second)
        # Notes of the pairs are rules too, but only counted as lines.
        c["facts1"] += sum(not m.get(t, True) for t in first); c["lines1"] += len(first); c["lines"] += len(first + second)
        c["changed"] += len(pairs); c["shown"] += len(known & older); c["listed"] += sum(all(t in first + second for t in p) for p in known)
        c["alike"] += len(near); c["alike shown"] += len(near & older); c["others"] += len(older - known - near)
        # A true rule that "all" passes over, though nothing newer took its place.
        c["passed over"] += sum(m.get(t, True) and not any(t == p[0] for p in pairs) for t in gone)
        c["ms"] += int(took * 1000)
        other += [(w, name, *sorted(p)) for p in older - known - near]
    for w, c in tot.items():
        n = c["stores"]
        print(f"{w}: first list {c['first'] / c['rules']:.0%} of the rules, {c['facts1'] / max(1, c['lines1']):.0%} facts in it; both lists {c['both'] / c['rules']:.1%}, {c['lines'] / n:.0f} lines; {c['ms'] / n:.0f} ms")
        print(f"   differing pairs {c['shown']} of {c['changed']} shown ({c['listed']} have both in the lists); alike {c['alike shown']} of {c['alike']}; other pairs {c['others'] / n:.1f} a store; \"all\" passes over {c['passed over'] / n:.1f} rules that hold")
    json.dump(other, open(a.work + "/other.json", "w"), indent=0, ensure_ascii=False)


if __name__ == "__main__":
    main()
