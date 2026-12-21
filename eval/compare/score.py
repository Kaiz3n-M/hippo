#!/usr/bin/env python3
"""Score the rankings written by run.py, and turn them into QA contexts.

    python3 score.py retrieval runs/agentmemory.lme_paper_100*.jsonl
    python3 score.py abstention runs/agentmemory.dataset.jsonl
    python3 score.py dump --data lme_turn_qa100.json --k-default 10 --out ctx.jsonl runs/agentmemory.lme_turn_qa100*.jsonl

Metrics are hippo bench's (src/bench.rs):
- any@k: some expected memory in the top k; all@10: every one in the top 10;
  NDCG@10 with the 1/log2(rank+1) discount (answerable questions only).
- answered: an answerable question whose answer is in the top 3, the system
  having returned something. Silent: nothing returned. Off-topic and near
  miss ("unknown") questions should get silence.
- A system that exposes a score can be given a threshold, chosen as hippo's
  sweep chooses its own: on the even-numbered questions (dev), the threshold
  that answers the most while staying silent on at least 90% of off-topic
  questions; reported on the odd-numbered ones (test).

`dump` writes, per question, what the reader is shown, in the format of
`hippo bench --dump` (`#n text (YYYY-MM-DD)` per memory, the session date), for
run_qa.py's `x:` contexts: `default` (the system's default number of results)
and `k10`. A system that returns nothing gets `no memory`, as hippo does.
Stdlib only.
"""

import argparse
import datetime
import json
import math
import statistics
import sys

UNANSWERABLE = {"unknown", "offtopic"}


def load(paths):
    rows, metas = [], []
    for p in paths:
        for line in open(p, encoding="utf-8"):
            r = json.loads(line)
            (metas.append(r["meta"]) if "meta" in r else rows.append(r))
    return rows, metas


def merge_meta(metas, rows):
    if not metas:
        return {}
    m = dict(metas[0])
    for k in ("namespaces", "memories_ingested", "queries", "ingest_s", "wall_s"):
        m[k] = round(sum(x[k] for x in metas), 1)
    m["ingest_ms_per_memory"] = round(1e3 * m["ingest_s"] / max(m["memories_ingested"], 1), 2)
    lat = sorted(r["ms"] for r in rows)
    m["query_ms_p50"] = round(statistics.median(lat), 2)
    m["query_ms_p95"] = round(lat[int(0.95 * (len(lat) - 1))], 2)
    m["disk_bytes"] = max(x["disk_bytes"] or 0 for x in metas)
    m["peak_rss_mb"] = max(x["peak_rss_mb"] for x in metas)
    m["shards"] = len(metas)
    return m


def retrieval(rows):
    ans = [r for r in rows if r["expected"] and r["kind"] not in UNANSWERABLE]
    out = {"n": len(ans)}
    for k in (1, 5, 10):
        out[f"any@{k}"] = sum(bool(set(r["ranked"][:k]) & set(r["expected"])) for r in ans) / len(ans)
    out["all@10"] = sum(set(r["expected"]) <= set(r["ranked"][:10]) for r in ans) / len(ans)
    nd = []
    for r in ans:
        exp = set(r["expected"])
        dcg = sum(1 / math.log2(i + 2) for i, m in enumerate(r["ranked"][:10]) if m in exp)
        idcg = sum(1 / math.log2(i + 2) for i in range(min(len(exp), 10)))
        nd.append(dcg / idcg)
    out["ndcg@10"] = sum(nd) / len(nd)
    out["returned_nothing"] = sum(not r["ranked"] for r in ans) / len(ans)
    return out


def rates(rows, tau=None):
    """answered, off-topic silent, near-miss silent, zero-overlap hit@3 (None where a kind is absent)."""
    def silent(r):
        if not r["ranked"]:
            return True
        return tau is not None and r["scores"][0] < tau

    ans = [r for r in rows if r["kind"] not in UNANSWERABLE and r["expected"]]
    off = [r for r in rows if r["kind"] == "offtopic"]
    near = [r for r in rows if r["kind"] == "unknown"]
    zero = [r for r in ans if r["kind"] == "zero_overlap"]
    hit3 = lambda r: not silent(r) and bool(set(r["ranked"][:3]) & set(r["expected"]))
    f = lambda xs, fn: sum(map(fn, xs)) / len(xs) if xs else None
    kinds = sorted({r["kind"] for r in ans})
    return {"per_kind_hit3": {k: f([r for r in ans if r["kind"] == k], hit3) for k in kinds},
            "answered": f(ans, hit3), "offtopic_silent": f(off, silent), "nearmiss_silent": f(near, silent),
            "zero_overlap_hit3": f(zero, hit3), "n_answerable": len(ans), "n_offtopic": len(off),
            "n_nearmiss": len(near)}


def sweep(rows, data_order):
    """Threshold tuned on the even-numbered questions, reported on the odd ones."""
    pos = {qid: i for i, qid in enumerate(data_order)}
    dev = [r for r in rows if pos[r["id"]] % 2 == 0]
    test = [r for r in rows if pos[r["id"]] % 2 == 1]
    if any(r["scores"] is None for r in rows if r["ranked"]):
        return None
    cands = sorted({r["scores"][0] for r in dev if r["ranked"]})
    best = None
    for tau in [float("-inf")] + cands + [float("inf")]:
        s = rates(dev, tau)
        if s["offtopic_silent"] is not None and s["offtopic_silent"] < 0.9:
            continue
        if best is None or s["answered"] > best[1]["answered"]:
            best = (tau, s)
    tau = best[0]
    return {"tau": tau, "dev": best[1], "test": rates(test, tau), "test_no_threshold": rates(test)}


def date(ts):
    return datetime.datetime.fromtimestamp(ts, datetime.timezone.utc).strftime("%Y-%m-%d") if ts else "unknown date"


def reply(ids, mems):
    if not ids:
        return "no memory"
    return "\n".join(f"#{i + 1} {mems[m]['text']} ({date(mems[m].get('created_at'))})" for i, m in enumerate(ids))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", choices=["retrieval", "abstention", "dump", "meta"])
    ap.add_argument("ranked", nargs="+", help="run.py outputs (shards are merged)")
    ap.add_argument("--data", help="dataset json (abstention: question order; dump: memory texts and dates)")
    ap.add_argument("--k-default", type=int, help="dump: the system's default number of results")
    ap.add_argument("--out")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()
    rows, metas = load(a.ranked)
    meta = merge_meta(metas, rows)

    if a.what == "retrieval":
        res = {"retrieval": retrieval(rows), "meta": meta}
    elif a.what == "abstention":
        order = [q["id"] for q in json.load(open(a.data, encoding="utf-8"))["queries"]]
        res = {"all": rates(rows), "test": rates([r for r in rows if order.index(r["id"]) % 2 == 1]),
               "sweep": sweep(rows, order), "meta": meta}
    elif a.what == "meta":
        res = meta
    else:
        data = json.load(open(a.data, encoding="utf-8"))
        mems = {m["id"]: m for m in data["memories"]}
        with open(a.out, "w", encoding="utf-8") as f:
            for r in rows:
                row = {"id": r["id"], "q": None, "kind": r["kind"]}
                for name, k in (("default", a.k_default), ("k10", 10)):
                    ids = r["ranked"][:k]
                    text = reply(ids, mems)
                    row[name] = {"reply": text, "ids": ids, "tokens": (len(text) + 3) // 4}
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
        res = {"wrote": a.out, "questions": len(rows)}
    print(json.dumps(res, indent=None if a.json else 1, default=str))


if __name__ == "__main__":
    main()
