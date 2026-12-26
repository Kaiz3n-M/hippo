"""Fits src/rules.tsv: how much a memory reads as a rule, from its words, the form of its sentence and its stored vector. Logistic regression
on all material of this folder and eval/obey's stores; what is printed is for writers whose notes were kept out of the fit.

    python3 eval/rules/fit.py --bin HIPPO --models DIR --work DIR [--write FILE [--leave confirm,blind]]     FILE: src/rules.tsv"""
import argparse, collections, json, os, re, sqlite3, subprocess, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "obey"))
import full_scenarios as F  # noqa: E402
WORDS, FORMS, L2, SCALE, SCALE_E = 900, 1100, 3e-4, 3.0, 1.0
# train.json calls many a plain description a rule, so it counts less.
WEIGHT = {"train": 0.3}
# In the form of a sentence these words stay as they are; every other is only its kind.
KEEP = set("""the a an this that these those in on at by to of from for with without into onto under over after before since until while when whenever where
wherever if unless because so as than then but and or nor not no none only even also just both each every any all some other another same own new never always
must should shall can cannot may might will would has have had having is are was were be been being do does did don't doesn't it its they them their there here
he she his her who which what how whoever whatever anything everything nothing user user's developer developer's agent agent's we you your i my me one two first
last once again still already now yet instead rather more most less least between per up out off back away ask asks asked want wants wanted prefer prefers like
likes please keep keeps kept leave leaves left use uses used make makes made go goes went live lives stay stays put run runs ran need needs get gets got write
writes written add adds added change changes changed let say says said tell start starts begin begins end ends take takes come comes carry carries follow follows
avoid""".split())
PIECE = re.compile(r"`[^`]*`|[A-Za-z0-9_./\\*<>@#$%&=+\-'\"]+|[,;:]")


def tokens(t):
    """As `rules::tokens`: words, pairs of words, and the first word."""
    w = re.findall(r"[a-z']+", t.lower().replace("\u2019", "'"))
    return set(w) | {a + "_" + b for a, b in zip(w, w[1:])} | ({"^" + w[0]} if w else set())


def kind(w, first):
    if w[0] == "`":
        return "P"
    if w in ",;:":
        return w
    w = w.strip(".\"'")
    low = w.lower()
    if not w or low in KEEP:
        return low or None
    if re.search(r"[0-9]", w):
        return "N"
    if re.search(r"[/_\\*<>@#$%&=+.]|[a-z][A-Z]", w):
        return "P"
    if "A" <= w[0] <= "Z" and not first:
        return "C"
    for end, k in (("ing", "ING"), ("ed", "ED"), ("ly", "LY"), ("ss", "W"), ("s", "S")):
        if low.endswith(end):
            return k
    return "W"


def forms(t):
    """As `rules::forms`: one to three neighbours in the sentence with its subject matter left out."""
    s = ["^"]
    for i, w in enumerate(PIECE.findall(t.replace("\u2019", "'"))):
        k = kind(w, i == 0)
        if k and not (k in "WSPNC" and s[-1] == k):
            s.append(k)
    s.append("$")
    return {"~" + "_".join(s[i: i + n]) for n in (1, 2, 3) for i in range(len(s) - n + 1)}


def vectors(a, texts):
    os.makedirs(a.work + "/hh", exist_ok=True)
    if not os.path.exists(a.work + "/hh/models"):
        os.symlink(os.path.realpath(a.models), a.work + "/hh/models")
    with open(a.work + "/in.jsonl", "w") as f:
        f.writelines(json.dumps({"namespace": f"n{i % 40}", "text": t}) + "\n" for i, t in enumerate(texts))
    env = {"HOME": a.work, "HIPPO_HOME": a.work + "/hh", "PATH": "/usr/bin:/bin"}
    subprocess.run([os.path.realpath(a.bin), "import", a.work + "/in.jsonl"], env=env, cwd=a.work, check=True, capture_output=True)
    db = sqlite3.connect(a.work + "/hh/memory.db")
    got = {t: np.frombuffer(b, dtype="<f4") for t, b in db.execute("select text, embedding from memories")}
    e = np.stack([got.get(t, np.zeros(256, "f4")) for t in texts]).astype(float)
    return e / np.maximum(np.linalg.norm(e, axis=1, keepdims=True), 1e-9)


def fit(x, y, a, steps):
    """Logistic regression with an L2 penalty and a weight for each row, by accelerated gradient."""
    x, n = x.astype("f4"), a.sum()
    w = v = np.zeros(x.shape[1], "f4")
    c = vc = 0.0
    big = (x ** 2).sum(1).max() / 4 + 0.25
    for k in range(steps):
        r = (a * (1 / (1 + np.exp(-(x @ v + vc))) - y)).astype("f4")
        nw, nc = v - (x.T @ r / n + L2 * v) / big, vc - r.sum() / n / big
        m = k / (k + 3)
        v, vc, w, c = nw + m * (nw - w), nc + m * (nc - c), nw, nc
    return w, c


def bag(sets, vocab):
    x = np.zeros((len(sets), len(vocab)), "f4")
    for i, s in enumerate(sets):
        for t in s:
            if t in vocab:
                x[i, vocab[t]] = 1
    return x / np.sqrt(np.maximum([[len(s)] for s in sets], 1))


def train(both, e, y, a, idx):
    """(words and forms, weights with the vector, vector's weights, constant, weights without it, constant)."""
    def fits(vocs, steps):
        x = np.hstack([bag([s[i] for i in idx], {t: i for i, t in enumerate(v)}) for s, v in zip(both, vocs)]) * SCALE
        return fit(np.hstack([x, e[idx] * SCALE_E]), y[idx], a[idx], steps), fit(x, y[idx], a[idx], steps)
    vocs = []
    for s in both:
        c = collections.Counter(t for i in idx for t in s[i])
        vocs.append(sorted(t for t in c if c[t] >= 4))
    (w, _), (u, _) = fits(vocs, 300)
    size, at, kept = np.abs(w[: len(u)]) + np.abs(u), 0, []
    for v, most in zip(vocs, (WORDS, FORMS)):
        best = np.argsort(-size[at: at + len(v)])[:most]
        kept.append(sorted(v[i] for i in best))
        at += len(v)
    (w, c1), (u, c2) = fits(kept, 900)
    n = len(u)
    return kept, w[:n] * SCALE, w[n:] * SCALE_E, c1, u * SCALE, c2


def score(m, both, e):
    kept, w, v, c1, u, c2 = m
    x = np.hstack([bag(s, {t: i for i, t in enumerate(k)}) for s, k in zip(both, kept)])
    return x @ w + e @ v + c1, x @ u + c2


def material():
    """(writer, project, text, rule or not, what it is): each text once."""
    load = lambda p: json.load(open(HERE + p))
    full, rows = load("/../obey/full_store.json"), []
    for p, d in load("/train.json").items():
        rows += [("train", p, t, k == "rules", k) for k in d for t in d[k]]
    rows += [("obey", p, m["text"], k == "rules", k) for p in F.ABOUT for k in ("rules", "facts") for m in full[p][k]]
    rows += [("obey", "tasks", s["rule"], True, "wish") for s in F.S]
    for f in ("blind", "confirm"):
        x = load(f"/{f}.json")
        for p in x["projects"]:
            rows += [(f, p["name"], w["wish"], True, "wish") for w in p["wishes"]]
            rows += [(f, p["name"], m["text"], k == "rules", k) for k in ("rules", "facts") for m in p[k]]
        rows += [(f, "user", m["text"], k == "rules", k) for k in ("rules", "facts") for m in x["user"][k]]
    for i, p in enumerate(load("/lists.json")):
        rows += [(p["writer"], str(i), t, k == "rules", k) for k in ("rules", "facts") for t in p[k]]
        rows += [(p["writer"], str(i), t, True, "pair") for c in p["changed"] + p["alike"] for t in c.values()]
    seen = set()
    return [r for r in rows if not (r[2] in seen or seen.add(r[2]))]


def lists(rows, s, writer, sure, low=-1.3, most=80):
    """What `hippo rules` shows for each of a writer's projects with its user: rules, those in the first list and in both, facts in the first, lines."""
    out = np.zeros(5)
    ps = [p for p in dict.fromkeys(r[1] for r in rows if r[0] == writer) if p != "user"]
    for p in ps:
        idx = [i for i, r in enumerate(rows) if r[0] == writer and r[1] in (p, "user") and r[4] != "pair"]
        top = [i for i in sorted(idx, key=lambda i: -s[i])[:most] if s[i] > low]
        out += [sum(rows[i][3] for i in idx), sum(rows[i][3] and s[i] > sure for i in top), sum(rows[i][3] for i in top), sum(not rows[i][3] and s[i] > sure for i in top), len(top)]
    n, a, b, f, k = out
    return f"first list {a / n:.0%} of the rules and {f / max(1, a + f):.0%} facts in it, both {b / n:.1%} in {k / len(ps):.0f} lines"


def write(a, rows, both, e, y, weight, idx):
    kept, w, v, c1, u, c2 = m = train(both, e, y, weight, idx)
    with open(a.write, "w") as f:
        f.write(f"# Written by eval/rules/fit.py: word or form, weight beside the vector, weight without it.\n\t{c1:.3f}\t{c2:.3f}\n")
        f.writelines(f"{t}\t{x:.2f}\t{z:.2f}\n" for t, x, z in zip(kept[0] + kept[1], w, u))
        f.write("=" + " ".join(f"{x:.2f}" for x in v) + "\n")
    r = score(m, both, e)
    json.dump([[t[2], round(float(r[0][i]), 2), round(float(r[1][i]), 2)] for i, t in enumerate(rows)], open(a.work + "/check.json", "w"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True); ap.add_argument("--models", required=True); ap.add_argument("--work", required=True)
    ap.add_argument("--write", help="fit on everything and write only this"); ap.add_argument("--leave", default="", help="writers left out of it")
    ap.add_argument("--projects", action="store_true", help="leave projects out, not writers")
    a = ap.parse_args()
    rows = material()
    who, y = np.array([r[0] for r in rows]), np.array([float(r[3]) for r in rows])
    both, e = ([tokens(r[2]) for r in rows], [forms(r[2]) for r in rows]), vectors(a, [r[2] for r in rows])
    weight = np.array([WEIGHT.get(w, 1.0) for w in who])
    if a.write:
        return write(a, rows, both, e, y, weight, np.where(~np.isin(who, a.leave.split(",")))[0])
    s = np.zeros((2, len(rows)))
    if a.projects:
        ps = sorted({(r[0], r[1]) for r in rows})
        folds = [np.array([(r[0], r[1]) in ps[k::6] for r in rows]) for k in range(6)]
    else:  # the two files of Sonnet's go together
        folds = [np.isin(who, w) for w in (["confirm", "blind"], ["opus"], ["haiku"], ["obey"])]
    for out in folds:
        r = score(train(both, e, y, weight, np.where(~out)[0]), both, e)
        s[0][out], s[1][out] = r[0][out], r[1][out]
    np.save(a.work + "/out.npy", s)
    for title, v in (("with the vector", s[0]), ("words and forms alone", s[1])):
        print(title)
        for sure in (0.9, 1.2, 1.5):
            for w in ("confirm", "blind", "opus", "haiku", "obey"):
                print(f"  over {sure}, {w}: {lists(rows, v, w, sure)}")

if __name__ == "__main__":
    main()
