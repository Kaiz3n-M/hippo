#!/usr/bin/env python3
"""End-to-end QA accuracy on LongMemEval_S: retrieved context -> reader LLM -> judge LLM.

    python3 run_qa.py --data longmemeval_s_cleaned.json --dump dump.jsonl \\
        --context hippo:default --questions pilot --out results.jsonl

Contexts:
  hippo:<variant>  what `hippo bench --dump` recorded for the question
                   (variants: default, k10, k10_open, k20_open, bm25_k10)
  none             no memory at all (the reader sees only the question)
  oracle           the gold evidence sessions, both sides, with their dates
  x:<name>:<variant>  another memory system's context, from --xdump <name>=<file>
                   (written by eval/compare/score.py dump; variants default, k10)

The reader and the judge are Claude models called through the Claude Code
CLI (`claude -p`), isolated from the user's setup: safe mode, no settings,
hooks, MCP servers, slash commands or tools, no session saved, run in an
empty directory. Every call is cached in --out (JSON lines), so a rerun only
pays for what is missing. --summary prints accuracy from the cache.

Stdlib only. See README.md for the prompts and how the numbers were made.
"""

import argparse
import concurrent.futures as cf
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter, defaultdict

TYPES = ["single-session-user", "single-session-assistant", "single-session-preference",
         "multi-session", "knowledge-update", "temporal-reasoning"]

# Reader: the official LongMemEval step-by-step template (src/generation/run_generation.py),
# with "history chats" replaced by retrieved memories, plus one sentence on unanswerable
# questions (the official template has none; LongMemEval scores abstention).
READER = (
    "I will give you several memories from past chats between you and a user, each with the date "
    "it was said. Please answer the question based on the relevant memories. Answer the question step "
    "by step: first extract all the relevant information, and then reason over the information to get "
    "the answer. If the memories do not contain the information needed, say that you don't know.\n\n\n"
    "Memories:\n\n{}\n\nCurrent Date: {}\nQuestion: {}\nAnswer (step by step):"
)
READER_NONE = (
    "Please answer the question. Answer the question step by step: first extract all the relevant "
    "information, and then reason over the information to get the answer. If you do not have the "
    "information needed, say that you don't know.\n\n"
    "Current Date: {}\nQuestion: {}\nAnswer (step by step):"
)

# Judge: verbatim from the official src/evaluation/evaluate_qa.py (get_anscheck_prompt).
# Rows are appended, so a regraded question appears twice in --out; the last one wins.
_BASE = ("I will give you a question, a correct answer, and a response from a model. Please answer yes if "
         "the response contains the correct answer. Otherwise, answer no. If the response is equivalent to "
         "the correct answer or contains all the intermediate steps to get the correct answer, you should "
         "also answer yes. If the response only contains a subset of the information required by the "
         "answer, answer no. ")
_TAIL = "\n\nQuestion: {}\n\nCorrect Answer: {}\n\nModel Response: {}\n\nIs the model response correct? Answer yes or no only."
JUDGE = {
    "default": _BASE + _TAIL,
    "temporal-reasoning": _BASE + (
        "In addition, do not penalize off-by-one errors for the number of days. If the question asks for "
        "the number of days/weeks/months, etc., and the model makes off-by-one errors (e.g., predicting 19 "
        "days when the answer is 18), the model's response is still correct. ") + _TAIL,
    "knowledge-update": (
        "I will give you a question, a correct answer, and a response from a model. Please answer yes if "
        "the response contains the correct answer. Otherwise, answer no. If the response contains some "
        "previous information along with an updated answer, the response should be considered as correct "
        "as long as the updated answer is the required answer.") + _TAIL,
    "single-session-preference": (
        "I will give you a question, a rubric for desired personalized response, and a response from a "
        "model. Please answer yes if the response satisfies the desired response. Otherwise, answer no. "
        "The model does not need to reflect all the points in the rubric. The response is correct as long "
        "as it recalls and utilizes the user's personal information correctly.\n\nQuestion: {}\n\nRubric: "
        "{}\n\nModel Response: {}\n\nIs the model response correct? Answer yes or no only."),
    "abstention": (
        "I will give you an unanswerable question, an explanation, and a response from a model. Please "
        "answer yes if the model correctly identifies the question as unanswerable. The model could say "
        "that the information is incomplete, or some other information is given but the asked information "
        "is not.\n\nQuestion: {}\n\nExplanation: {}\n\nModel Response: {}\n\nDoes the model correctly "
        "identify the question as unanswerable? Answer yes or no only."),
}

CLAUDE_FLAGS = [
    "--safe-mode", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
    "--disable-slash-commands", "--no-session-persistence", "--tools", "", "--output-format", "json",
]


def is_abs(item):
    return item["question_id"].endswith("_abs")


def stratum(item):
    return "abstention" if is_abs(item) else item["question_type"]


def pilot(data, n=50):
    """A fixed stratified sample: each stratum in proportion, chosen by a hash of the id."""
    by = defaultdict(list)
    for it in data:
        by[stratum(it)].append(it)
    out = []
    for s, items in sorted(by.items()):
        items.sort(key=lambda it: hashlib.sha1(it["question_id"].encode()).hexdigest())
        out += items[: max(1, round(n * len(items) / len(data)))]
    return out


def approx_tokens(s):
    """Same rule as hippo (about 4 characters per token)."""
    return (len(s) + 3) // 4


def oracle_context(item):
    gold = set(item.get("answer_session_ids") or [])
    parts, seen = [], set()
    rows = sorted(zip(item["haystack_dates"], item["haystack_session_ids"], item["haystack_sessions"]))
    for date, sid, sess in rows:
        if sid not in gold or sid in seen:
            continue
        seen.add(sid)
        turns = "\n\n".join(f"{t['role']}: {t['content'].strip()}" for t in sess)
        parts.append(f"### Session {len(parts) + 1}:\nSession Date: {date}\nSession Content:\n\n{turns}\n")
    return "\n".join(parts)


def evidence(item, ids):
    """(gold turns shown, gold turns, gold session shown) for the memory ids a context showed."""
    gold_s = set(item.get("answer_session_ids") or [])
    gold_t = {f"{item['question_id']}/{sid}/{i}"
              for sid, sess in zip(item["haystack_session_ids"], item["haystack_sessions"])
              for i, t in enumerate(sess) if t.get("has_answer") is True}
    return len(gold_t & set(ids)), len(gold_t), any(i.split("/")[1] in gold_s for i in ids if "/" in i)


class Claude:
    def __init__(self, model, effort, max_retries=6):
        self.model, self.effort, self.max_retries = model, effort, max_retries
        self.cwd = tempfile.mkdtemp(prefix="hippo-qa-")  # empty: nothing to discover

    def __call__(self, prompt, system):
        cmd = ["claude", "-p", *CLAUDE_FLAGS, "--model", self.model, "--system-prompt", system]
        if self.effort:
            cmd += ["--effort", self.effort]
        err = ""
        for attempt in range(self.max_retries):
            t, p = time.time(), None
            try:
                p = subprocess.run(cmd, input=prompt, capture_output=True, text=True, cwd=self.cwd, timeout=300)
                d = json.loads(p.stdout)
                if not d.get("is_error") and d.get("result") is not None:
                    u = d.get("usage", {})
                    return {
                        "text": d["result"].strip(),
                        "in": u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
                        + u.get("cache_read_input_tokens", 0),
                        "out": u.get("output_tokens", 0),
                        "usd": d.get("total_cost_usd", 0.0),
                        "secs": round(time.time() - t, 2),
                    }
                err = str(d.get("result") or d.get("api_error_status"))
            except (json.JSONDecodeError, subprocess.TimeoutExpired) as e:
                err = f"{type(e).__name__}: {(p.stderr if p else '')[:300]}"
            time.sleep(min(120, 5 * 2 ** attempt))
        raise RuntimeError(f"claude failed after {self.max_retries} tries: {err[:500]}")


READER_SYSTEM = "You are a helpful assistant answering a user's question from your memory of past chats."
JUDGE_SYSTEM = "You are a strict, careful grader."


def load_cache(path):
    rows = {}
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            for line in f:
                if line.strip():
                    r = json.loads(line)
                    rows[(r["context"], r["question_id"])] = r
    return rows


def build(item, ctx, dumps, xdumps=None):
    """(prompt, context text or None, memory ids shown)."""
    qdate = item["question_date"]
    if ctx.startswith("x:"):
        _, name, variant = ctx.split(":", 2)
        d = xdumps[name][item["question_id"]][variant]
        return READER.format(d["reply"], qdate, item["question"]), d["reply"], d["ids"]
    if ctx == "none":
        return READER_NONE.format(qdate, item["question"]), None, []
    if ctx == "oracle":
        c = oracle_context(item)
        return READER.format(c, qdate, item["question"]), c, []
    variant = ctx.split(":", 1)[1]
    d = dumps[item["question_id"]][variant]
    # Dumps made before the fix in `hippo bench --dump` listed ids past the
    # first memory the token budget cut; the reply shows one memory per header.
    shown = len(re.findall(r"(?m)^#\d+ ", d["reply"])) if variant != "bm25_k10" else len(d["ids"])
    return READER.format(d["reply"], qdate, item["question"]), d["reply"], d["ids"][:shown]


def grade(item, response, judge):
    kind = "abstention" if is_abs(item) else item["question_type"]
    tmpl = JUDGE.get(kind, JUDGE["default"])
    return judge(tmpl.format(item["question"], item["answer"], response), JUDGE_SYSTEM)


def regrade(row, item, judge):
    """Keep the cached answer, grade it again with this judge."""
    j = grade(item, row["response"], judge)
    row = dict(row, judge=j["text"], correct="yes" in j["text"].lower(), judge_model=judge.model)
    row["grader"] = {k: j[k] for k in ("in", "out", "usd", "secs")}
    return row


def run_one(item, ctx, dumps, reader, judge, xdumps=None):
    prompt, context, ids = build(item, ctx, dumps, xdumps)
    r = reader(prompt, READER_SYSTEM)
    j = grade(item, r["text"], judge)
    n_t, all_t, ev_s = evidence(item, ids) if ids else (0, None, None)
    return {
        "context": ctx, "question_id": item["question_id"], "type": item["question_type"],
        "abstention": is_abs(item), "question": item["question"], "answer": str(item["answer"]),
        "context_tokens": approx_tokens(context) if context else 0,
        "no_memory": context == "no memory", "gold_turn_shown": n_t > 0 if ids else None,
        "gold_turns": [n_t, all_t], "gold_session_shown": ev_s, "shown_ids": ids,
        "response": r["text"], "judge": j["text"], "correct": "yes" in j["text"].lower(),
        "reader": {k: r[k] for k in ("in", "out", "usd", "secs")},
        "grader": {k: j[k] for k in ("in", "out", "usd", "secs")},
        "reader_model": reader.model, "judge_model": judge.model,
    }


def why_wrong(r):
    """Coarse cause of a wrong answer, for hippo contexts (where the memory ids are known)."""
    if not r["context"].startswith(("hippo:", "x:")):
        return "n/a"
    if r["no_memory"]:
        return "abstained (no memory)"
    if r["abstention"]:
        return "unanswerable, answered anyway"
    if not r["gold_session_shown"]:
        return "no evidence session shown"
    if not r["gold_turn_shown"]:
        return "evidence session, not the evidence turn"
    n, total = r.get("gold_turns") or (1, 1)
    return "all evidence shown, answer wrong" if n >= total else "some evidence shown, answer wrong"


def summarize(rows, ctxs):
    print("| context | n | accuracy | task-avg | " + " | ".join(t.replace("single-session-", "ss-") for t in TYPES)
          + " | abstention | ctx tokens | reader in/out | judge in/out | usd |")
    print("|---|" + "---:|" * (len(TYPES) + 9))
    out = {}
    for ctx in ctxs:
        rs = [r for r in rows if r["context"] == ctx]
        if not rs:
            continue
        acc = lambda xs: sum(r["correct"] for r in xs) / len(xs) if xs else None
        per = {t: acc([r for r in rs if r["type"] == t]) for t in TYPES}
        n_per = {t: sum(r["type"] == t for r in rs) for t in TYPES}
        absr = [r for r in rs if r["abstention"]]
        present = [v for v in per.values() if v is not None]
        mean = lambda k1, k2: sum(r[k1][k2] for r in rs) / len(rs)
        s = {
            "n": len(rs), "accuracy": acc(rs), "task_avg": sum(present) / len(present),
            "per_type": per, "n_per_type": n_per, "abstention": acc(absr), "n_abstention": len(absr),
            "context_tokens": sum(r["context_tokens"] for r in rs) / len(rs),
            "reader_in": mean("reader", "in"), "reader_out": mean("reader", "out"),
            "judge_in": mean("grader", "in"), "judge_out": mean("grader", "out"),
            "usd_total": sum(r["reader"]["usd"] + r["grader"]["usd"] for r in rs),
            "wrong": dict(Counter(why_wrong(r) for r in rs if not r["correct"])),
        }
        f = lambda v: "–" if v is None else f"{100 * v:.1f}"
        print(f"| {ctx} | {s['n']} | **{f(s['accuracy'])}** | {f(s['task_avg'])} | "
              + " | ".join(f"{f(per[t])} ({n_per[t]})" for t in TYPES)
              + f" | {f(s['abstention'])} ({len(absr)}) | {s['context_tokens']:.0f} | "
              f"{s['reader_in']:.0f}/{s['reader_out']:.0f} | {s['judge_in']:.0f}/{s['judge_out']:.0f} | "
              f"{s['usd_total']:.2f} |")
        out[ctx] = s
    for ctx, s in out.items():
        if ctx.startswith(("hippo:", "x:")):
            print(f"wrong answers, {ctx}: {s['wrong']}")
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--data", required=True, help="longmemeval_s_cleaned.json")
    ap.add_argument("--dump", help="JSON lines from `hippo bench --dump` (needed for hippo:* contexts)")
    ap.add_argument("--context", action="append", default=[],
                    help="repeatable: hippo:<variant>, x:<name>:<variant>, none, oracle")
    ap.add_argument("--xdump", action="append", default=[], help="repeatable: <name>=<file> for x:<name>:* contexts")
    ap.add_argument("--questions", default="pilot",
                    help="pilot (50 stratified), pilot:N (N stratified), all, or a number N (first N)")
    ap.add_argument("--out", required=True, help="results cache (JSON lines); appended to")
    ap.add_argument("--reader-model", default="claude-haiku-5-5")
    ap.add_argument("--judge-model", default="claude-sonnet-5-5",
                    help="cached answers graded by another judge are graded again (the answer is kept)")
    ap.add_argument("--reader-effort", default="", help="--effort for the reader (default: the model's)")
    ap.add_argument("--judge-effort", default="low")
    ap.add_argument("--jobs", type=int, default=4, help="concurrent questions")
    ap.add_argument("--summary", action="store_true", help="only print accuracy from the cache")
    ap.add_argument("--summary-json", help="also write the summary here")
    args = ap.parse_args()

    with open(args.data, encoding="utf-8") as f:
        data = json.load(f)
    if args.questions == "pilot":
        qs = pilot(data)
    elif args.questions.startswith("pilot:"):
        qs = pilot(data, int(args.questions.split(":")[1]))
    elif args.questions == "all":
        qs = data
    else:
        qs = data[: int(args.questions)]
    wanted = {it["question_id"] for it in qs}
    ctxs = args.context or ["hippo:default"]

    cache = load_cache(args.out)
    if not args.summary:
        dumps = {}
        if any(c.startswith("hippo:") for c in ctxs):
            with open(args.dump, encoding="utf-8") as f:
                for line in f:
                    r = json.loads(line)
                    dumps[r["id"]] = r
        xdumps = {}
        for spec in args.xdump:
            name, path = spec.split("=", 1)
            with open(path, encoding="utf-8") as f:
                xdumps[name] = {r["id"]: r for r in map(json.loads, f)}
        reader = Claude(args.reader_model, args.reader_effort)
        judge = Claude(args.judge_model, args.judge_effort)
        # an x: context covers only the questions its dump has (a system that ran on fewer)
        has = lambda c, it: not c.startswith("x:") or it["question_id"] in xdumps[c.split(":")[1]]
        todo = [(it, c) for c in ctxs for it in qs if has(c, it)
                if (c, it["question_id"]) not in cache
                or cache[(c, it["question_id"])].get("judge_model") != args.judge_model]
        print(f"{len(todo)} calls to make ({len(qs)} questions x {len(ctxs)} contexts, "
              f"{len(qs) * len(ctxs) - len(todo)} cached)", file=sys.stderr)
        lock = threading.Lock()
        t0, done = time.time(), 0
        with open(args.out, "a", encoding="utf-8") as out, cf.ThreadPoolExecutor(args.jobs) as pool:
            futs = {}
            for it, c in todo:
                old = cache.get((c, it["question_id"]))
                job = (regrade, old, it, judge) if old else (run_one, it, c, dumps, reader, judge, xdumps)
                futs[pool.submit(*job)] = (it, c)
            for fut in cf.as_completed(futs):
                it, c = futs[fut]
                try:
                    r = fut.result()
                except Exception as e:  # keep going; a rerun retries what is missing
                    print(f"FAILED {c} {it['question_id']}: {e}", file=sys.stderr)
                    continue
                with lock:
                    out.write(json.dumps(r, ensure_ascii=False) + "\n")
                    out.flush()
                    cache[(c, it["question_id"])] = r
                    done += 1
                if done % 10 == 0:
                    print(f"  {done}/{len(todo)} in {time.time() - t0:.0f} s", file=sys.stderr)
        print(f"wall time {time.time() - t0:.0f} s", file=sys.stderr)

    rows = [r for (c, q), r in cache.items() if q in wanted and c in ctxs]
    s = summarize(rows, ctxs)
    if args.summary_json:
        with open(args.summary_json, "w") as f:
            json.dump({"questions": args.questions, "n_questions": len(qs), "contexts": s}, f, indent=1)


if __name__ == "__main__":
    main()
