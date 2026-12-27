"""Which of the notes near an action is worth saying? Fits the table in src/look.rs on what near.py wrote. No model. Needs numpy.

    python3 eval/second/gate.py FULL.jsonl,TRAPS.jsonl,STREAM.jsonl [CHECK.jsonl]

Each project is judged with weights fitted on the others. Of an ordinary command every note counts as noise, also a fitting one.
"""
import collections, json, sys
import numpy as np

NAMES = ["enc-gap", "cos", "rule", "idf3", "enc", "first", "cos*idf3"]
# Tried and left out: the reranker, the rarest shared word alone, code in the note, "because"/"never".
KEEP = lambda f: [f[0], f[1], f[2], f[3], f[5], f[7], f[1] * f[3]] if len(f) == 9 else f
MOST = 5


def load(p):
    R = [json.loads(l) for l in open(p)]
    for r in R:
        for t in r["near"].get("top", []):
            t["f"] = KEEP(t["f"])
    return R


def fit(R, l2=1.0, it=6000, lr=0.3):
    """A note that was needed against the others near the same action; both sides weigh the same."""
    X, y = [], []
    for r in R:
        if r["near"]["does"] is None or r["what"] == "right" or r["what"] == "step" and not r["broken"]:
            continue
        hit = [t["text"] == r["want"] for t in r["near"]["top"]]
        # A step of a session that is not about the rule at all teaches nothing of it, but its notes are noise.
        X += [t["f"] for t in r["near"]["top"]]; y += hit
    X, y = np.array(X, float), np.array(y, float); mu, sd = X.mean(0), X.std(0) + 1e-9; Z = (X - mu) / sd
    w, b = np.zeros(Z.shape[1]), 0.0; sw = np.where(y == 1, (y == 0).sum() / max(1, y.sum()), 1.0); sw /= sw.sum()
    for _ in range(it):
        p = 1 / (1 + np.exp(-(Z @ w + b))); g = (p - y) * sw; w -= lr * (Z.T @ g + l2 * w / len(y)); b -= lr * g.sum()
    w = w / sd
    return w, b - (w * mu).sum()


def best(r, w, b, th, had=()):
    c = [(float(np.dot(t["f"], w) + b), t["text"]) for t in r["near"].get("top", []) if not t["kept"] and t["text"] not in had]
    c = [x for x in c if x[0] > th]
    return max(c)[1] if c else None


def judge(R, wb, th, fth):
    c, n = collections.Counter(), collections.Counter()
    for r in R:
        if r["what"] == "step":
            continue
        t = best(r, *wb(r), fth if r["what"] == "failure" else th); n[r["what"]] += 1
        c[r["what"], "spoke"] += t is not None; c[r["what"], "hit"] += t is not None and t == r["want"]
    out = " ".join(f"{k} {c[k, 'hit']}/{c[k, 'spoke']}/{n[k]}" for k in ("wrong", "failure", "right")) + f" ordinary {c['ordinary', 'spoke']}/{n['ordinary']}"
    S = collections.defaultdict(list)
    for r in R:
        if r["what"] == "step":
            S[r["id"], r["rep"]].append(r)
    if S:
        notes, found, need = 0, 0, 0
        for x in S.values():
            had = []
            for r in x:
                t = best(r, *wb(r), th, had) if len(had) < MOST else None
                had += [t] if t else []
            notes += len(had); m = x[0]["broken"] and not x[0]["seen"]; need += m; found += m and x[0]["want"] in had
        out += f" | sessions: needed rule told {found}/{need}, notes {notes / len(S):.2f} a session, steps {sum(map(len, S.values())) / len(S):.1f}"
    return out


if __name__ == "__main__":
    R = [r for p in sys.argv[1].split(",") for r in load(p)]
    W = {s: fit([r for r in R if r["set"] != s]) for s in {r["set"] for r in R}}
    w, b = fit(R)
    print("weights", dict(zip(NAMES, w.round(4).tolist())), "base", round(float(b), 4))
    for th in (0, .5, 1, 1.5, 2, 2.5, 3, 3.5):
        print(f"{th:4}", judge(R, lambda r: W[r["set"]], th, th - 1))
    if len(sys.argv) > 2:
        C = load(sys.argv[2]); print("projects not used for the weights:")
        for th in (0, .5, 1, 1.5, 2, 2.5, 3):
            print(f"{th:4}", judge(C, lambda r: (w, b), th, th - 1))
