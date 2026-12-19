#!/usr/bin/env python3
"""Convert LoCoMo (locomo10.json) into hippo's bench dataset format.

    curl -fsSLO https://raw.githubusercontent.com/snap-research/locomo/main/data/locomo10.json
    python3 convert.py locomo10.json locomo.json

Each conversation is its own namespace. Every dialogue turn becomes a memory,
"Speaker: text", with the photo caption appended when the turn shares an image
(as the LoCoMo paper does). A question's expected memories are its evidence
turns. Categories, as in the LoCoMo repo: 1 multi-hop, 2 temporal,
3 open-domain, 4 single-hop, 5 adversarial (no answer in the conversation;
scored here as an abstention, kind "unknown").

Stdlib only.
"""

import argparse
import datetime
import json
import re
import sys
from collections import Counter

KINDS = {1: "multi_hop", 2: "temporal", 3: "open_domain", 4: "single_hop", 5: "unknown"}


def unix(date):
    """'1:56 pm on 8 May, 2023' -> unix seconds, read as UTC."""
    d = datetime.datetime.strptime(date.strip(), "%I:%M %p on %d %B, %Y")
    return int(d.replace(tzinfo=datetime.timezone.utc).timestamp())


def norm_evidence(e):
    """'D1:3' -> 'D1:3'; tolerates the dataset's few typos ('D:11:26', 'D30:05')."""
    m = re.match(r"D:?(\d+):0*(\d+)", e.strip())
    return f"D{m.group(1)}:{m.group(2)}" if m else None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("input")
    ap.add_argument("output")
    ap.add_argument("--no-adversarial", action="store_true", help="drop category 5 questions")
    ap.add_argument("--paper", action="store_true",
                    help="retrieval protocol of the paper's Table 3: adversarial questions are scored like the "
                         "others, against their evidence turns (kind 'adversarial'), instead of as abstentions")
    args = ap.parse_args()

    data = json.load(open(args.input))
    memories, queries = [], []
    dropped = Counter()
    for conv in data:
        ns = conv["sample_id"]
        c = conv["conversation"]
        ids = set()
        last = 0
        n = 1
        while f"session_{n}" in c:
            at = unix(c[f"session_{n}_date_time"])
            last = max(last, at)
            for i, turn in enumerate(c[f"session_{n}"]):
                text = f"{turn['speaker']}: {turn['text']}"
                if turn.get("blip_caption"):
                    text += f" [shares a photo: {turn['blip_caption']}]"
                mid = f"{ns}/{turn['dia_id']}"
                ids.add(turn["dia_id"])
                # Turns within a session keep their order.
                memories.append({"id": mid, "text": text, "key": None, "namespace": ns, "created_at": at + i})
            n += 1
        for j, qa in enumerate(conv["qa"]):
            cat = qa["category"]
            if cat == 5 and args.no_adversarial:
                continue
            if cat == 5 and not args.paper:
                expected = []
            else:
                ev = [norm_evidence(e) for e in qa.get("evidence", []) for e in e.split(";")]
                expected = [f"{ns}/{e}" for e in ev if e in ids]
                if not expected:
                    dropped[KINDS[cat]] += 1
                    continue
            queries.append({
                "id": f"{ns}/q{j}",
                "q": qa["question"],
                "namespace": ns,
                "expected": expected,
                "kind": "adversarial" if cat == 5 and args.paper else KINDS[cat],
                "now": last + 86400,
            })
    out = {"name": "locomo10", "memories": memories, "queries": queries}
    json.dump(out, open(args.output, "w"))
    kinds = Counter(q["kind"] for q in queries)
    print(f"{len(memories)} memories in {len(data)} conversations, {len(queries)} queries: {dict(kinds)}",
          file=sys.stderr)
    if dropped:
        print(f"dropped (no evidence turn found): {dict(dropped)}", file=sys.stderr)


if __name__ == "__main__":
    main()
