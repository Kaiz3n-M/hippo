#!/usr/bin/env python3
"""Replay `hippo bench` candidate dumps to compare ways of filling a 10-memory reply.

    HIPPO_BENCH_CANDS=cands.jsonl hippo --rerank-top 60 bench data/lme_s_turn.json
    python3 eval/longmemeval/replay.py cands.jsonl --half dev

The dump holds, per question, every first-stage candidate with its raw
scores (the cross-encoder's for the first stage's top 60), its date, its
length and the sentence similarity between the top 60. This script re-ranks
them the way `recall(k: 10)` does (reranker + lambda * first stage, time
window bonus, comparison events lifted, threshold) with variations, and
prints, per question type: the share of questions the reply leaves silent,
whose reply holds every evidence memory, the mean share of evidence shown,
and the mean reply size in tokens. These are the "Tried, measured, not
shipped" figures in docs/how-it-works.md.

`--replies` instead replays what `recall` returns as the MCP tool answers it,
without k and with k = 10, under the 0.8.0 rules and the current ones (see
docs/benchmarks.md, "A fuller reply by default"), for every question
type.

Stdlib only.
"""

import argparse
import json
import math
import re
from collections import defaultdict

LAMBDA, TAU, MARGIN_RR, WINDOW_BONUS = 3.0, -5.6, 6.0, 1 / 3
NEG = float("-inf")


def scores(r, rerank_n):
    """Engine scores in first-stage order, as `ranked_with`; and the scores before time hints."""
    cs = r["cands"]
    sc = [c["rr"] + LAMBDA * c["fs"] if i < rerank_n and c["rr"] is not None else NEG
          for i, c in enumerate(cs)]
    own = list(sc)
    top = max(sc, default=NEG)
    eids = [c["eid"] for c in cs]
    if math.isfinite(top):
        for j, e in enumerate(r["events"]):
            if e in eids:
                i = eids.index(e)
                sc[i] = max(sc[i], top - 0.01 * (j + 1))
    if r["window"]:
        lo, hi = r["window"]
        for i, c in enumerate(cs):
            if lo <= c["at"] < hi:
                sc[i] += WINDOW_BONUS * MARGIN_RR
    return sc, own


def order(sc, cs):
    return sorted(range(len(cs)), key=lambda i: (-sc[i] if math.isfinite(sc[i]) else math.inf, -cs[i]["fs"]))


def engine(rerank_n=20, k=10, session=0.0, mmr=0.0, rrf=0, rr_min=None):
    """Best k by engine score, optionally penalising a session already shown (same date),
    similarity to what is shown (MMR), or fusing ranks with the first stage and BM25 (RRF).
    `rr_min`: past the best, only candidates the reranker scores at least this (as
    `recall_many` keeps runners-up for a counting question; comparison events stay)."""
    def pick(r):
        cs = r["cands"]
        sc, own = scores(r, rerank_n)
        if max(own, default=NEG) < TAU:
            return []
        idx = order(sc, cs)
        if rr_min is not None:
            idx = idx[:1] + [i for i in idx[1:] if (cs[i]["rr"] is not None and i < rerank_n
                                                   and cs[i]["rr"] >= rr_min) or cs[i]["eid"] in r["events"]]
        if rrf:
            fs = {i: p for p, i in enumerate(sorted(range(len(cs)), key=lambda i: -cs[i]["fs"]))}
            bm = {i: p for p, i in enumerate(sorted(range(len(cs)), key=lambda i: -cs[i]["bm25"]))}
            en = {i: p for p, i in enumerate(idx)}
            val = {i: 1 / (rrf + en[i]) + 1 / (rrf + fs[i]) + 1 / (rrf + bm[i]) for i in range(len(cs))}
            return sorted(range(len(cs)), key=lambda i: -val[i])[:k]
        if not (session or mmr):
            return idx[:k]
        pool = [i for i in idx[:max(rerank_n, k)] if math.isfinite(sc[i])]
        taken, per = [], defaultdict(int)
        while pool and len(taken) < k:
            def adjusted(i):
                v = sc[i] - session * per[cs[i]["at"]]
                if mmr and taken and i < len(r["sim"]):
                    v -= mmr * max((r["sim"][i][j] for j in taken if j < len(r["sim"])), default=0.0)
                return v
            best = max(pool, key=adjusted)
            taken.append(best)
            pool.remove(best)
            per[cs[best]["at"]] += 1
        return taken
    return pick


def bm25(k=10):
    def pick(r):
        idx = [i for i, c in enumerate(r["cands"]) if c["bm25"] > 0]
        return sorted(idx, key=lambda i: -r["cands"][i]["bm25"])[:k]
    return pick


def same_budget_as_bm25(inner):
    """Fill, best first, the tokens BM25's top 10 takes for this question; skip what overflows."""
    def pick(r):
        budget = sum(r["cands"][j]["len"] + 1 for j in bm25()(r))
        out, used = [], 0
        for j in inner(r):
            t = r["cands"][j]["len"] + 1
            if not out or used + t <= budget:
                out.append(j)
                used += t
        return out
    return pick


def evaluate(qs, pick):
    agg = defaultdict(lambda: [0, 0, 0, 0.0, 0.0, 0])
    for r in qs:
        if not r["expected"]:
            continue
        sel = pick(r)
        shown = {r["cands"][j]["id"] for j in sel}
        found = len(set(r["expected"]) & shown)
        toks = sum(r["cands"][j]["len"] + 1 for j in sel)
        for kind in (r["kind"], "all"):
            a = agg[kind]
            a[0] += 1
            a[1] += not sel
            a[2] += found == len(r["expected"])
            a[3] += found / len(r["expected"])
            a[4] += toks
            a[5] += found > 0
    return agg


# What `recall` returns as the MCP tool answers it (`mcp::answer`), replayed.
FLOOR, MANY_K, MANY_BUDGET, SHORT_BUDGET = -10.5, 10, 1500, 300
POOL, LONG_TOKENS, LONG_FREE = 2, 400, 3


def words(q):
    return [w for w in re.split(r"[^\w']+", q.lower()) if w]


def wants_many(q):
    """`many::wants_many`."""
    w = words(q)
    pair = lambda a, b: any(x == a and y == b for x, y in zip(w, w[1:]))
    if "ago" in w:
        return False
    plural = any(a in ("which", "what") and len(b) > 3 and b.endswith("s") and not b.endswith("ss")
                 and b not in ("was", "does", "has", "is", "this", "its") for a, b in zip(w, w[1:]))
    return (any(pair(*p) for p in (("how", "many"), ("how", "much"), ("how", "often"), ("how", "frequently"),
                                   ("number", "of"), ("all", "the"), ("every", "time"), ("each", "time"),
                                   ("so", "far")))
            or any(x in w for x in ("total", "altogether", "combined", "list"))
            or (("which" in w or "what" in w) and pair("have", "i") and plural))


def reply(k=None, now=True):
    """The memories `recall` shows: `now` for the current rules, else 0.8.0's."""
    def pick(r):
        cs = r["cands"]
        # Now every reply without k is the one 0.8.0 gave counting questions.
        many = k is None and (now or wants_many(r["q"]))
        n = k or (MANY_K if many else 5)
        size = POOL * n if now and (k or many) else n
        rerank_n = max(20, min(4 * size, 60)) if (k or many) else 20
        sc, own = scores(r, rerank_n)
        if max(own, default=NEG) < TAU:
            return []
        idx = order(sc, cs)
        if k is None and not many:
            idx = [i for i in idx if sc[i] >= sc[idx[0]] - MARGIN_RR][:n]
        else:
            if many:
                idx = idx[:1] + [i for i in idx[1:] if (cs[i]["rr"] is not None and i < rerank_n
                                                       and cs[i]["rr"] >= FLOOR) or cs[i]["eid"] in r["events"]]
            idx = idx[:size]
        budget = 400 * n if k else (MANY_BUDGET if many else SHORT_BUDGET)
        out, used = [], 0
        for place, i in enumerate(idx):
            if len(out) == n:
                break
            t = cs[i]["len"] + 1
            if now and (k or many) and place >= LONG_FREE and t > LONG_TOKENS:
                continue
            if not out or used + t <= budget:
                out.append(i)
                used += t
            elif not now and k is None and not many:
                break  # 0.8.0's short reply ended at the first memory that did not fit
        return out
    return pick


def replies(qs):
    kinds = ("multi-session", "single-session-preference", "knowledge-update", "temporal-reasoning",
             "single-session-user", "single-session-assistant", "all")
    print("| reply | type | n | some evidence | every evidence | share of evidence | tokens |")
    print("|---|---|---:|---:|---:|---:|---:|")
    for name, pick in (("recall, 0.8.0", reply(None, False)), ("recall, now", reply()),
                       ("recall(k: 10), 0.8.0", reply(10, False)), ("recall(k: 10), now", reply(10))):
        agg = evaluate(qs, pick)
        for kind in kinds:
            n, silent, every, frac, toks, some = agg[kind]
            print(f"| {name} | {kind} | {n} | {some / n:.3f} | {every / n:.3f} | {frac / n:.3f} | {toks / n:.0f} |")
        sizes = [sum(r["cands"][j]["len"] + 1 for j in pick(r)) for r in qs]
        print(f"| {name} | every question, answerable or not | {len(qs)} | | | | {sum(sizes) / len(sizes):.0f} |")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cands", help="JSON lines written by `hippo bench` with HIPPO_BENCH_CANDS set")
    ap.add_argument("--half", choices=["dev", "test", "all"], default="dev",
                    help="even-numbered questions (dev), odd (test), or all")
    ap.add_argument("--replies", action="store_true",
                    help="replay recall's replies (without k, and k = 10), 0.8.0 against now, by type")
    args = ap.parse_args()
    with open(args.cands, encoding="utf-8") as f:
        qs = [json.loads(line) for line in f]
    if args.half != "all":
        qs = qs[args.half == "test"::2]
    if args.replies:
        return replies(qs)
    variants = {
        "BM25 top 10": bm25(),
        "rerank 20 (0.5.1)": engine(20),
        "rerank 40 (shipped for recall with k)": engine(40),
        **{f"rerank 40, runners-up with rr >= {m}": engine(40, rr_min=m) for m in (-11, -10.5, -10, -9.5)},
        "rerank 60": engine(60),
        "rerank 40, BM25's tokens": same_budget_as_bm25(engine(40, k=30)),
        **{f"rerank 60, session penalty {p}": engine(60, session=p) for p in (0.5, 1, 2, 4)},
        **{f"rerank 60, MMR {m}": engine(60, mmr=m) for m in (1, 2, 4)},
        "rerank 60, RRF with first stage and BM25": engine(60, rrf=60),
    }
    print("| variant | type | n | silent | every evidence | share of evidence | tokens |")
    print("|---|---|---:|---:|---:|---:|---:|")
    for name, pick in variants.items():
        agg = evaluate(qs, pick)
        for kind in ("multi-session", "temporal-reasoning", "all"):
            n, silent, every, frac, toks, _ = agg[kind]
            if n:
                print(f"| {name} | {kind} | {n} | {silent / n:.3f} | {every / n:.3f} | {frac / n:.3f} | {toks / n:.0f} |")


if __name__ == "__main__":
    main()
