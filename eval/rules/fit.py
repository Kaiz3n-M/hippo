"""Fits src/rules.tsv: how much a memory reads as a rule, from its words and its stored vector. Logistic regression on
train.json, the used-up blind.json and eval/obey's stores; what is printed is for projects kept out of the fit.   python3 eval/rules/fit.py --bin HIPPO --models DIR --work DIR [--write]"""
import argparse, collections, json, os, re, sqlite3, subprocess, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "obey"))
import full_scenarios as F  # noqa: E402
WORDS, L2, SCALE_W, SCALE_E = 900, 1e-3, 3.0, 4.0


def tokens(t):
    """As `rules::tokens`: words, pairs of words, and the first word."""
    w = re.findall(r"[a-z']+", t.lower().replace("\u2019", "'"))
    return set(w) | {a + "_" + b for a, b in zip(w, w[1:])} | ({"^" + w[0]} if w else set())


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


def fit(x, y, steps=2500):
    """Logistic regression with an L2 penalty, by accelerated gradient."""
    n, d = x.shape
    w, v, c, vc, big = np.zeros(d), np.zeros(d), 0.0, 0.0, (x ** 2).sum(1).max() / 4 + 0.25
    for k in range(steps):
        p = 1 / (1 + np.exp(-(x @ v + vc)))
        nw, nc = v - (x.T @ (p - y) / n + L2 * v) / big, vc - (p - y).mean() / big
        m = k / (k + 3)
        v, vc, w, c = nw + m * (nw - w), nc + m * (nc - c), nw, nc
    return w, c


def bag(sets, vocab):
    x = np.zeros((len(sets), len(vocab)))
    for i, s in enumerate(sets):
        for t in s:
            if t in vocab:
                x[i, vocab[t]] = 1
    return x / np.sqrt(np.maximum([[len(s)] for s in sets], 1))


def train(sets, e, y, idx):
    """(words, weights with the vector, vector's weights, constant, weights without it, constant)."""
    c = collections.Counter(t for i in idx for t in sets[i])
    vocab = {t: i for i, t in enumerate(sorted(t for t in c if c[t] >= 4))}
    x = bag([sets[i] for i in idx], vocab) * SCALE_W
    w, _ = fit(np.hstack([x, e[idx] * SCALE_E]), y[idx], 600)
    u, _ = fit(x, y[idx], 600)
    keep = np.argsort(-(np.abs(w[: len(vocab)]) + np.abs(u)))[:WORDS]
    words = sorted(np.array(sorted(vocab))[keep])
    vocab = {t: i for i, t in enumerate(words)}
    x = bag([sets[i] for i in idx], vocab) * SCALE_W
    w, c1 = fit(np.hstack([x, e[idx] * SCALE_E]), y[idx])
    u, c2 = fit(x, y[idx])
    return words, w[: len(words)] * SCALE_W, w[len(words):] * SCALE_E, c1, u * SCALE_W, c2


def score(m, sets, e):
    words, w, v, c1, u, c2 = m
    x = bag(sets, {t: i for i, t in enumerate(words)})
    return x @ w + e @ v + c1, x @ u + c2


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True); ap.add_argument("--models", required=True); ap.add_argument("--work", required=True)
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args()
    data, full, blind = (json.load(open(HERE + p)) for p in ("/train.json", "/../obey/full_store.json", "/blind.json"))
    rows = [("train/" + p, t, k == "rules", "") for p, d in data.items() for k in d for t in d[k]]
    rows += [("obey/" + p, m["text"], k == "rules", "") for p in F.ABOUT for k in ("rules", "facts") for m in full[p][k]]
    rows += [(f"obey/{i % 4}", s["rule"], True, "target") for i, s in enumerate(F.S)]
    for p in blind["projects"]:
        rows += [("blind/" + p["name"], w["wish"], True, "target") for w in p["wishes"]]
        rows += [("blind/" + p["name"], m["text"], k == "rules", "") for k in ("rules", "facts") for m in p[k]]
    rows += [(f"blind/user{i % 2}", m["text"], k == "rules", "") for k in ("rules", "facts") for i, m in enumerate(blind["user"][k])]
    seen = set()
    rows = [r for r in rows if not (r[1] in seen or seen.add(r[1]))]
    group, y, kind = np.array([r[0] for r in rows]), np.array([float(r[2]) for r in rows]), np.array([r[3] for r in rows])
    who = np.array([g.split("/")[0] for g in group])
    sets, e, tr = [tokens(r[1]) for r in rows], vectors(a, [r[1] for r in rows]), np.arange(len(rows))
    ps, cv, new = sorted(set(group)), np.zeros((2, len(rows))), np.zeros((2, len(rows)))
    for k in range(8):
        out = np.isin(group, ps[k::8])
        s = score(train(sets, e, y, np.where(~out)[0]), sets, e)
        cv[0][out], cv[1][out] = s[0][out], s[1][out]
    for w in sorted(set(who)):  # as for a writer the table has never seen
        s = score(train(sets, e, y, np.where(who != w)[0]), sets, e)
        new[0][who == w], new[1][who == w] = s[0][who == w], s[1][who == w]
    m = train(sets, e, y, tr)
    s = score(m, sets, e)
    share = lambda v, sel, t: f"{(v[sel] > t).mean():.1%}"
    for title, v in (("projects left out, with the vector", cv[0]), ("projects left out, words alone", cv[1]), ("the writer left out, with the vector", new[0])):
        print(title)
        for t in (-0.5, 0, 0.5, 0.75, 1, 1.5):
            print(f"  over {t}: " + "; ".join(f"{w}: rules {share(v, (who == w) & (y == 1), t)}, facts {share(v, (who == w) & (y == 0), t)}"
                  + ("" if w == "train" else f", its tasks' rules {share(v, (who == w) & (kind == 'target'), t)}") for w in ("train", "obey", "blind")))
    if a.write:
        words, w, v, c1, u, c2 = m
        with open(HERE + "/../../src/rules.tsv", "w") as f:
            f.write(f"# Written by eval/rules/fit.py: word, weight beside the vector, weight without it.\n\t{c1:.3f}\t{c2:.3f}\n")
            f.writelines(f"{t}\t{x:.2f}\t{z:.2f}\n" for t, x, z in zip(words, w, u))
            f.write("=" + " ".join(f"{x:.2f}" for x in v) + "\n")
        json.dump([[r[1], round(float(s[0][i]), 2), round(float(s[1][i]), 2)] for i, r in enumerate(rows) if kind[i] == "target"], open(a.work + "/check.json", "w"))


main()
