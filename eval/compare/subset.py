#!/usr/bin/env python3
"""Pick the question subsets used by the comparison, and write them as
hippo bench datasets (so hippo and every other system read the same file).

    # 100 LongMemEval questions for retrieval (paper protocol, user turns),
    # stratified by question type, chosen by a hash of the id
    python3 subset.py strat lme_paper.json lme_paper_100.json --n 100

    # the 100 questions of the end-to-end QA run (stratified like run_qa's pilot,
    # abstention questions as their own stratum), from the every-turn file
    python3 subset.py qa longmemeval_s_cleaned.json lme_turn.json lme_turn_qa100.json --n 100

A subset keeps the chosen queries and every memory of their namespaces (and
of `global`, which hippo searches with every namespace). Stdlib only.
"""

import argparse
import hashlib
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "qa"))
import run_qa  # noqa: E402  (the QA harness's own stratified sample)


def h(s):
    return hashlib.sha1(s.encode()).hexdigest()


def stratified(queries, n, key):
    by = defaultdict(list)
    for q in queries:
        by[key(q)].append(q)
    out = []
    for _, items in sorted(by.items()):
        items.sort(key=lambda q: h(q["id"]))
        out += items[: max(1, round(n * len(items) / len(queries)))]
    return out


def write_subset(data, ids, path, name):
    ids = set(ids)
    qs = [q for q in data["queries"] if q["id"] in ids]
    spaces = {q["namespace"] for q in qs} | {"global"}
    mems = [m for m in data["memories"] if m["namespace"] in spaces]
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"name": name, "memories": mems, "queries": qs}, f, ensure_ascii=False)
    print(f"{path}: {len(qs)} queries, {len(mems)} memories", file=sys.stderr)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("strat", help="stratified by kind, from a bench dataset")
    s.add_argument("data")
    s.add_argument("out")
    s.add_argument("--n", type=int, default=100)
    q = sub.add_parser("qa", help="run_qa's stratified sample, from the raw LongMemEval file")
    q.add_argument("raw", help="longmemeval_s_cleaned.json")
    q.add_argument("data", help="bench dataset converted with --granularity turn")
    q.add_argument("out")
    q.add_argument("--n", type=int, default=100)
    a = ap.parse_args()

    if a.cmd == "strat":
        data = json.load(open(a.data, encoding="utf-8"))
        ids = [x["id"] for x in stratified(data["queries"], a.n, key=lambda x: x["kind"])]
        write_subset(data, ids, a.out, f"{data['name']}-strat{a.n}")
    else:
        raw = json.load(open(a.raw, encoding="utf-8"))
        ids = [it["question_id"] for it in run_qa.pilot(raw, a.n)]
        data = json.load(open(a.data, encoding="utf-8"))
        write_subset(data, ids, a.out, f"{data['name']}-qa{a.n}")


if __name__ == "__main__":
    main()
