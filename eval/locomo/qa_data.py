#!/usr/bin/env python3
"""LoCoMo questions in the shape eval/qa/run_qa.py reads, so that its reader and judge run on them unchanged.

    python3 convert.py locomo10.json locomo.json
    hippo ... bench locomo.json --dump dump.jsonl
    python3 qa_data.py locomo10.json locomo.json locomo_qa.json
    python3 ../qa/run_qa.py --data locomo_qa.json --dump dump.jsonl --context hippo:model --questions all --out results.jsonl

Only the questions in locomo.json (so a sample of it works too) that have an answer: adversarial ones are left out.
Temporal questions get the judge prompt of LongMemEval's temporal questions (off-by-one days accepted), the others its
default one; run_qa.py's evidence columns do not apply. Stdlib only.
"""

import datetime
import json
import sys


def main():
    raw, bench, out = sys.argv[1:4]
    answers = {f"{c['sample_id']}/q{j}": qa.get("answer") for c in json.load(open(raw)) for j, qa in enumerate(c["qa"])}
    items = []
    for q in json.load(open(bench))["queries"]:
        if q["kind"] in ("unknown", "adversarial") or answers.get(q["id"]) is None:
            continue
        now = datetime.datetime.fromtimestamp(q["now"], datetime.timezone.utc)
        items.append({
            "question_id": q["id"],
            "question_type": "temporal-reasoning" if q["kind"] == "temporal" else "multi-session",
            "question": q["q"],
            "answer": answers[q["id"]],
            "question_date": now.strftime("%Y/%m/%d (%a) %H:%M"),
            "answer_session_ids": [], "haystack_dates": [], "haystack_session_ids": [], "haystack_sessions": [],
        })
    json.dump(items, open(out, "w"))
    print(f"{len(items)} questions", file=sys.stderr)


if __name__ == "__main__":
    main()
