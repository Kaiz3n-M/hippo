#!/usr/bin/env python3
"""Convert a LongMemEval json file into hippo's bench dataset format.

    python3 convert.py data/longmemeval_s_cleaned.json data/lme_s_userturn.json
    python3 convert.py data/longmemeval_s_cleaned.json data/lme_s_session.json --granularity session

Each question gets its own namespace (its own haystack). Memories are
user turns by default; see --help for the other granularities and for
--paper, which applies the labelling and filtering of the official
LongMemEval retrieval script (src/retrieval/run_retrieval.py).

Stdlib only.
"""

import datetime
import argparse
import json
import statistics
import sys
from collections import Counter, defaultdict

GRANULARITIES = ("turn", "user-turn", "session")


def is_abs(item):
    return item["question_id"].endswith("_abs")


def unix(date):
    """'2023/05/20 (Sat) 02:21' -> unix seconds, read as UTC."""
    d = datetime.datetime.strptime(date.split(" (")[0] + " " + date.split(") ")[1], "%Y/%m/%d %H:%M")
    return int(d.replace(tzinfo=datetime.timezone.utc).timestamp())


def build_memories(item, granularity, max_chars):
    """Memories for one question: list of (id, text, session_id, has_answer)."""
    qid = item["question_id"]
    out = []
    seen = set()
    for sid, session in zip(item["haystack_session_ids"], item["haystack_sessions"]):
        # A few haystacks list the same session twice (identical content);
        # keep the first copy so memory ids stay unique.
        if sid in seen:
            continue
        seen.add(sid)
        if granularity == "session":
            user = [t for t in session if t.get("role") == "user"]
            text = "\n".join(t["content"] for t in user)
            if not text.strip():
                continue
            label = any(t.get("has_answer") is True for t in user)
            out.append((f"{qid}/{sid}", text, sid, label))
            continue
        for i, turn in enumerate(session):
            if granularity == "user-turn" and turn.get("role") != "user":
                continue
            text = turn["content"]
            if not text.strip():
                continue
            out.append((f"{qid}/{sid}/{i}", text, sid, turn.get("has_answer") is True))
    if max_chars:
        out = [(m, t[:max_chars], s, a) for m, t, s, a in out]
    return out


def expected_ids(item, mems, granularity, paper):
    """Return (expected ids, used_fallback)."""
    if is_abs(item):
        return [], False
    labelled = [m for m, _, _, a in mems if a]
    if paper:
        # Official script: a unit is relevant iff it is a user turn with
        # has_answer (turn), or an answer session with at least one such
        # user turn (session). Questions with none are excluded upstream.
        return labelled, False
    if granularity != "session" and labelled:
        return labelled, False
    answer_sessions = set(item.get("answer_session_ids") or [])
    return [m for m, _, s, _ in mems if s in answer_sessions], granularity != "session"


def has_user_label(item):
    return any(
        t.get("role") == "user" and t.get("has_answer") is True
        for s in item["haystack_sessions"]
        for t in s
    )


def strict_zero(item, granularity):
    """True if a non-abstention question has no has_answer label at this granularity."""
    if granularity == "turn":
        return not any(t.get("has_answer") is True for s in item["haystack_sessions"] for t in s)
    if granularity == "user-turn":
        return not has_user_label(item)
    # session: label from answer_session_ids (spec) -- zero only if none of them is in the haystack
    hay = set(item["haystack_session_ids"])
    return not any(s in hay for s in item.get("answer_session_ids") or [])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("input", help="LongMemEval json (e.g. longmemeval_s_cleaned.json)")
    ap.add_argument("output", help="hippo dataset json to write")
    ap.add_argument("--granularity", choices=GRANULARITIES, default="user-turn",
                    help="memory unit: every turn, user turns only (default), or one memory per session "
                         "(its user turns concatenated)")
    ap.add_argument("--limit", type=int, default=0, help="only the first N questions")
    ap.add_argument("--max-chars", type=int, default=0, help="truncate memory text to N chars (0 = no truncation)")
    ap.add_argument("--name", default=None, help="dataset name (default: derived from input and granularity)")
    ap.add_argument("--abs-kind", default="abstention",
                    help="kind label for _abs questions (hippo bench treats only 'unknown'/'offtopic' as "
                         "unanswerable, so pass --abs-kind unknown to score them as abstentions)")
    ap.add_argument("--paper", action="store_true",
                    help="match the paper's retrieval protocol: user-side has_answer labels only, drop abstention "
                         "questions and questions with no user-side label (single-session-assistant). "
                         "Then hippo's hit@k equals the official recall_any@k. Not valid with --granularity turn.")
    args = ap.parse_args()

    if args.paper and args.granularity == "turn":
        ap.error("--paper indexes user turns only; use --granularity user-turn or session")

    with open(args.input, encoding="utf-8") as f:
        data = json.load(f)
    if args.limit:
        data = data[: args.limit]

    memories, queries = [], []
    kinds = Counter()
    per_ns, chars = [], []
    fallback = Counter()
    dropped = Counter()
    zero_after = Counter()

    for item in data:
        qid = item["question_id"]
        kind = args.abs_kind if is_abs(item) else item["question_type"]
        if args.paper and (is_abs(item) or not has_user_label(item)):
            dropped[kind] += 1
            continue
        mems = build_memories(item, args.granularity, args.max_chars)
        exp, used_fb = expected_ids(item, mems, args.granularity, args.paper)
        if used_fb:
            fallback[kind] += 1
        if not exp and not is_abs(item):
            zero_after[kind] += 1
        dates = dict(zip(item["haystack_session_ids"], item.get("haystack_dates", [])))
        for mid, text, sid, _ in mems:
            m = {"id": mid, "text": text, "key": None, "namespace": qid}
            if sid in dates:
                m["created_at"] = unix(dates[sid])
            memories.append(m)
            chars.append(len(text))
        per_ns.append(len(mems))
        q = {"id": qid, "q": item["question"], "namespace": qid, "expected": exp, "kind": kind}
        if item.get("question_date"):
            q["now"] = unix(item["question_date"])
        queries.append(q)
        kinds[kind] += 1

    name = args.name or "longmemeval-{}-{}{}".format(
        "s" if "_s" in args.input else "m" if "_m" in args.input else "oracle" if "oracle" in args.input else "x",
        args.granularity, "-paper" if args.paper else "")
    with open(args.output, "w", encoding="utf-8") as f:
        json.dump({"name": name, "memories": memories, "queries": queries}, f, ensure_ascii=False)

    p = lambda *a: print(*a, file=sys.stderr)
    p(f"wrote {args.output}: {len(queries)} queries, {len(memories)} memories ({name})")
    p("questions per kind:")
    for k, v in sorted(kinds.items()):
        p(f"  {k:28s} {v}")
    if per_ns:
        p(f"memories per namespace: mean {statistics.mean(per_ns):.1f}, max {max(per_ns)}, min {min(per_ns)}")
        p(f"chars per memory: mean {statistics.mean(chars):.0f}, median {statistics.median(chars):.0f}, max {max(chars)}")
        exp_n = [len(q["expected"]) for q in queries if q["expected"]]
        if exp_n:
            p(f"expected ids per answerable query: mean {statistics.mean(exp_n):.2f}, max {max(exp_n)}")
    if dropped:
        p(f"dropped by --paper: {dict(sorted(dropped.items()))}")
    if fallback:
        p(f"fell back to answer_session_ids (no has_answer label at this granularity): {dict(sorted(fallback.items()))}")
    p(f"non-abstention queries with zero expected in output: {sum(zero_after.values())} {dict(sorted(zero_after.items()))}")
    p("non-abstention questions with no has_answer label per granularity (before any fallback):")
    for g in GRANULARITIES:
        z = Counter(("abstention" if is_abs(i) else i["question_type"]) for i in data
                    if not is_abs(i) and strict_zero(i, g))
        p(f"  {g:10s} {sum(z.values())} {dict(sorted(z.items()))}")


if __name__ == "__main__":
    main()
