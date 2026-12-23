"""Replay `recall` (no k) from HIPPO_BENCH_CANDS dumps with another model's
scores, and tune scale-free settings (lambda, threshold) on development sets."""
import json, math
import numpy as np

SETS = ["dataset_even", "dev_dataset", "fresh_dev"]
CROSS = ["cross_dataset", "cross_dev_dataset", "cross_fresh_dev"]  # wrong-store silence (cross.py)
SCALES = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.35, 1.5, 1.75, 2, 2.5]
LAM, TAU, WIDE, SKIP, BUDGET, K, POOL = 3.0, -5.6, -10.5, 0.72, 1500, 10, 20


def load(dumps, names=SETS):
    rows = []
    for n in names:
        for l in open(f"{dumps}/{n}.jsonl"):
            r = json.loads(l)
            r["set"] = n
            r["cands"].sort(key=lambda c: -c["fs"])
            r["events"] = set(r.get("events") or [])
            rows.append(r)
    return rows


def pairs(rows, top=60):
    return [(r["q"], c["text"]) for r in rows for c in r["cands"][:top]]


def attach(rows, scores, top=60):
    i = 0
    for r in rows:
        for j, c in enumerate(r["cands"]):
            c["rr"] = float(scores[i]) if j < top else None
            i += j < top


def decide(r, a=1.0, b=0.0, wide=WIDE):
    """Ids the reply shows; [] is silence. Scores are a * rr + b."""
    cs = r["cands"]
    if not cs or max(c["fs"] for c in cs) < SKIP:
        return []
    sc = [[a * c["rr"] + b + LAM * c["fs"] if c["rr"] is not None else -math.inf, c] for c in cs]
    top = max(s for s, _ in sc)
    if top < TAU:
        return []
    for j, x in enumerate(x for x in sc if x[1]["eid"] in r["events"]):
        x[0] = max(x[0], top - 0.01 * (j + 1))
    w = r.get("window")
    if w:
        for x in sc:
            if w[0] <= x[1]["at"] < w[1]:
                x[0] += 2.0
    sc.sort(key=lambda x: (-x[0], -x[1]["fs"]))
    first = sc[0][1]
    if first.get("asked") is False or first.get("clash"):
        return []
    pool = [x for i, x in enumerate(sc) if i == 0 or x[1]["eid"] in r["events"]
            or (x[1]["rr"] is not None and a * x[1]["rr"] + b >= wide)][:POOL]
    out, used = [], 0
    for place, (_, c) in enumerate(pool):
        cost = c["len"] + 1
        if len(out) == K:
            break
        if place >= 3 and cost > 400:
            continue
        if place == 0 or used + cost <= BUDGET:
            used += cost
            out.append(c["id"])
    return out


def outcomes(rows, a=1.0, b=0.0, wide=WIDE):
    """One of: 1 good (delivered, or silent when it should be), 0 not."""
    out = []
    for r in rows:
        h = decide(r, a, b, wide)
        out.append(int(any(e in h for e in r["expected"])) if r["expected"] else int(not h))
    return np.array(out)


def reply_size(rows, a=1.0, b=0.0, wide=WIDE):
    """Memories shown per answered development question."""
    n = [len(decide(r, a, b, wide)) for r in rows if r["set"] not in CROSS]
    return sum(n) / max(1, sum(x > 0 for x in n))


def any_at(rows, a=1.0, b=0.0, ks=(1, 3, 10)):
    """Answerable questions with an answer among the k best, no threshold."""
    n = [0] * len(ks)
    for r in rows:
        if r["expected"]:
            c = sorted((c for c in r["cands"] if c["rr"] is not None), key=lambda c: -(a * c["rr"] + LAM * c["fs"]))
            for i, k in enumerate(ks): n[i] += any(x["id"] in r["expected"] for x in c[:k])
    return tuple(n)


def kinds(rows):
    return np.array(["ans" if r["expected"] else "cross" if r["set"] in CROSS else r["kind"] for r in rows])


def totals(rows, o):
    """Delivered, off-topic silent, near-miss silent, wrong-store silent."""
    k = kinds(rows)
    return tuple(int(o[k == x].sum()) for x in ("ans", "offtopic", "unknown", "cross"))


def opens_at(r, a):
    """The offset b from which a question is answered; inf when never."""
    lo, hi = -80.0, 80.0
    if not decide(r, a, hi):
        return math.inf
    return TAU - max(a * c["rr"] + LAM * c["fs"] for c in r["cands"] if c["rr"] is not None)


def tune(rows, scales=None, off=44, near=50, cross=681, size=5.6):
    """For each scale a, the largest offset b that keeps silence at least
    (off, near, cross) and replies no longer than `size` memories; the most
    delivered over a. Returns (totals, a, b)."""
    best, k = None, kinds(rows)
    quiet, ans = [r for r, x in zip(rows, k) if x != "ans"], [r for r, x in zip(rows, k) if x == "ans"]
    kq = k[k != "ans"]
    for a in scales if scales is not None else SCALES:
        at = np.array([opens_at(r, a) for r in quiet])
        b = 40.0
        for name, need in (("offtopic", off), ("unknown", near), ("cross", cross)):
            v = np.sort(at[kq == name])[::-1]
            if len(v): b = min(b, v[need - 1] - 1e-4)
        if reply_size(rows, a, b) > size: continue
        t = totals(rows, outcomes(rows, a, b))
        if best is None or (t[0], t[2]) > (best[0][0], best[0][2]):
            best = (t, a, round(float(b), 4))
    return best
