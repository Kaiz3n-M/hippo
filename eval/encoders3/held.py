"""Real servers against the replay of the ranking study: which memories each reply shows, and whether the expected one is among them.

    python3 eval/encoders3/held.py run DATA.json OUT.json --hippo BIN --home DIR      (as eval/recall3/ours.py; waits for all vectors)
    WORK=... python3 eval/encoders3/held.py compare RANKING OUT_DIR [mpnet] [stored] [NAMES]

compare needs numpy and snowballstemmer, RANKING = eval/ranking of the branch `ranking`, whose vec.py has written gte.q8, leafmt.q8 and
mpnet.q8 to WORK/vec, and OUT_DIR/A0.json ... E1.json. With `mpnet` the replay is of gte-small and all-mpnet-base-v2 alone;
with `stored` the memories' vectors in the replay are rounded to a byte per number, as hippo stores them (the study kept floats).
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if sys.argv[1] == "run":
    sys.path.insert(0, HERE + "/../ask2")
    import importlib.util

    import ours

    spec = importlib.util.spec_from_file_location("wide", HERE + "/../recall3/ours.py")
    wide = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(wide)
    wide.LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")
    del sys.argv[1]
    ours.main()
    sys.exit()

ranking, outs, *names = sys.argv[2:]
sys.path.insert(0, ranking)
from lab import ALL, A, SETS, K, Vecs, by, feature, mix, np, reply, show  # noqa: E402

P = ["gte.q8", "leafmt.q8", "mpnet.q8"]
if "mpnet" in names:
    P.remove("leafmt.q8")
    names.remove("mpnet")
for e in P:
    feature(e, Vecs(e))
scores = mix(**{e: 1 for e in P})
if "stored" in names:
    names.remove("stored")
    SPREAD = {"gte.q8": 0.0218, "leafmt.q8": 0.0567, "mpnet.q8": 0.0722}
    V, M_ = {e: Vecs(e) for e in P}, {}

    def store(x):  # gte's in `enc`, the others' as one in `enc2`
        k = id(x.mem)
        if k not in M_:
            r = lambda v: np.round(v / np.abs(v).max(1, keepdims=True) * 127)
            unit = lambda v: v / np.linalg.norm(v, axis=1, keepdims=True)
            more = np.concatenate([V[e].store(x, "k") * SPREAD[e] ** -0.5 for e in P[1:]], 1)
            M_[k] = unit(r(V["gte.q8"].store(x, "k"))), unit(r(more)) * (sum(1 / SPREAD[e] for e in P[1:])) ** 0.5
        return M_[k]

    def score(x):
        own, more = store(x)
        q = np.concatenate([V[e].v["q"][x.q] * SPREAD[e] ** -0.5 for e in P[1:]])
        return (own @ V["gte.q8"].v["q"][x.q] + 0.0218 * (more @ q)) / len(P)

    scores = [score(x) for x in ALL]
show("the replay", scores)
tot = {}


def numbers(text):
    """The memories of a reply by their numbers. By their text, as the study counted, one whose text begins another's counts as shown too."""
    return {int(i) - 1 for i in re.findall(r"^#(\d+) ", text or "", re.M)}


for name in names or [s + k for k in "01" for s in SETS]:
    r = json.load(open(f"{outs}/{name}.json"))["replies"]
    by_text = n = same = held = rep = was = start = facts = 0
    tok = [0, 0, 0]
    for x, s in zip(ALL, scores):
        if x.name != name:
            continue
        got = r[x.n]
        shown = {i for i in range(len(x.mem)) if x.mem[i]["text"] in got}
        ids, t = reply(x, by(s), s)
        n += 1
        by_text += shown == ids
        was_shown, x.shown = x.shown, numbers(x.facts)
        same += numbers(got) == reply(x, by(s), s)[0]
        x.shown = was_shown
        held += bool(shown & x.want)
        rep += bool(ids & x.want)
        was += bool({i for i in range(len(x.mem)) if x.mem[i]["text"] in x.reply} & x.want)
        if x.facts not in (None, "no memory"):
            facts += 1
            start += got.startswith(x.facts)
        tok = [a + b for a, b in zip(tok, (len(x.reply) / 4, t, len(got) / 4))]
    row = [held, rep, was, same, n, start, facts, by_text]
    k = "alone" if name[1] == "0" else "with 1,000"
    tot[k] = [a + b for a, b in zip(tot.get(k, [0] * 8), row)]
    print(f"{name}: held {held}, replayed {rep} ({held - rep:+}), today {was}; the replay's memories in {same} of {n} (by text {by_text}); begins with today's "
          f"matches {start} of {facts}; tokens today {tok[0] / n:.1f}, replayed {tok[1] / n:.1f}, server {tok[2] / n:.1f}")
for k, v in tot.items():
    print(f"{k}: held {v[0]}, replayed {v[1]}, today {v[2]}; the replay's memories in {v[3]} of {v[4]} (by text {v[7]}); begins with today's matches {v[5]} of {v[6]}")
