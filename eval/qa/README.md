# End-to-end QA on LongMemEval_S

The retrieval figures in [docs/benchmarks.md](../../docs/benchmarks.md) say
whether `recall` returns the evidence. This harness measures what memory
layers usually publish instead: **QA accuracy**. For each LongMemEval_S
question, what hippo returns goes to a reader LLM, which answers; a judge LLM
grades the answer against the gold one with the official LongMemEval prompts.

Results: see [docs/benchmarks.md](../../docs/benchmarks.md#end-to-end-qa-accuracy).
`summary.json` holds the numbers we report (no dataset text).

## Run

You need the cleaned LongMemEval_S file (see `eval/longmemeval/README.md`) and
the Claude Code CLI, logged in. Python 3, stdlib only.

```sh
# 1. one memory per turn, user and assistant (all 500 questions, ~275 MB)
python3 eval/longmemeval/convert.py data/longmemeval_s_cleaned.json /tmp/lme_turn.json --granularity turn

# 2. what recall returns for every question, with the question's date as "now"
#    (ingests ~247k memories: about 6 minutes on a busy laptop, plus the recalls)
cargo run --release -- bench /tmp/lme_turn.json --dump /tmp/dump_turn.jsonl

# 3. reader + judge; cached in results.jsonl, so reruns only pay for what is missing
python3 eval/qa/run_qa.py --data data/longmemeval_s_cleaned.json --dump /tmp/dump_turn.jsonl \
    --context hippo:default --context none --context oracle --questions pilot --out results.jsonl
python3 eval/qa/run_qa.py ... --questions all --context hippo:default --context hippo:k10_open
python3 eval/qa/run_qa.py ... --summary --summary-json summary.json   # tables from the cache only
```

`--questions pilot` is a fixed stratified sample of 50 (each question type,
and the 30 abstention questions as their own stratum, in proportion; chosen by
a hash of the question id). `--jobs` sets how many questions run at once
(default 4).

## Contexts

| `--context` | what the reader gets |
|---|---|
| `hippo:default` | `recall` as the MCP tool answers it without `k`: up to 10 memories about the question in 1,500 tokens (until 0.8.0: up to 5 close to the best one in 300 tokens, and the long reply only for a counting, total or list question); `no memory` below the threshold |
| `hippo:k10_budget` | `recall(k: 10, budget: 4000)` as v0.5.0 answered it: runners-up must still be close to the best memory |
| `hippo:k10` | `recall(k: 10)`: the 10 best once the threshold passes, in 4,000 tokens |
| `hippo:k10_open` / `hippo:k20_open` | `recall(k: 10)` / `recall(k: 20)`, never `no memory` |
| `hippo:bm25_k10` | baseline: plain BM25 top 10 over the same memories, same line format |
| `none` | nothing: the reader answers from the question alone |
| `oracle` | the gold evidence sessions, both sides, with their dates (as the paper's oracle setting) |

| `hippo:model` | model mode, `recall` without `k`: the model's pick among the top 30 candidates (see below) |
| `hippo:model_k10` | model mode, `recall(k: 10)` |
| `hippo:model_strict` | model mode, `no memory` whenever the model says its pick is not enough (not shipped) |
| `hippo:model_hybrid`, `hippo:model_k10_hybrid` | the shipped rule applied to `model` and `model_k10` (see below) |

`hippo bench --dump` writes, per question, each hippo variant's reply text
exactly as the MCP `recall` tool returns and renders it (`#id text (YYYY-MM-DD)`, the date
being the session's date), the dataset ids it showed, and its size. It runs
with the shipped parameters, time-aware recall on, and the question's own
date as "now".

## Model mode

With `--mode model` (stage `recall`, or `deep` with `--llm-stages deep`), `hippo bench --dump` also records what `recall` returns
in [model mode](../../docs/how-it-works.md#model-mode-opt-in): one model call
per question, run `HIPPO_LLM_JOBS` at a time (default 4), with the time it
took (`model_secs`), the memories it picked (`model_picked`), the searches it asked for in stage `deep` (`model_queries`), and what the model said of its pick (`model_answerable`, `model_direct`) and whether CPU `recall` is silent there (`model_cpu_silent`). `HIPPO_LLM_CACHE=<dir>` keeps every model reply by
prompt, so a rerun costs nothing; `HIPPO_BENCH_DB=<file>` keeps the ingested
store, so a rerun skips the ingest.

```sh
HIPPO_LLM_CACHE=/tmp/llmcache HIPPO_LLM_JOBS=6 \
  cargo run --release -- --mode model --llm-max-calls 100000 bench /tmp/lme_turn.json --dump /tmp/dump_model.jsonl
python3 eval/qa/run_qa.py ... --dump /tmp/dump_model.jsonl --context hippo:model --context hippo:model_k10
```

The `model_mode_full_500` numbers in `summary.json` were dumped before `no memory`
followed the CPU threshold (the model's "not enough" silences a reply only
where CPU `recall` is silent too); that rule was applied to the recorded
replies, from `model`, `model_strict` and `default`, and changed 3 of 500.

## Models and isolation

The reader is `claude-haiku-5-5` and the judge `claude-sonnet-5-5`, both called as

```
claude -p --safe-mode --setting-sources "" --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
    --disable-slash-commands --no-session-persistence --tools "" --output-format json \
    --model claude-haiku-5-5 --system-prompt <...> [--effort low]
```

from an empty temporary directory: no CLAUDE.md, settings, hooks, plugins,
MCP servers, skills or tools, and no session saved. (`--bare` would be
simpler but accepts only an API key, not a logged-in subscription.) The CLI
still adds a short block about the environment (date, directory, account),
about 650 input tokens per call; the reader prompt gives the question's date
explicitly. The judge runs with `--effort low`; the reader with the model's
default effort.

**Why the judge is Sonnet, not Haiku.** We first graded with Haiku and
checked it by hand. On 300 pilot gradings Haiku and Sonnet disagreed 36
times, always Haiku saying "no" where Sonnet said "yes". We read 11 answers
with the evidence in context that Haiku had graded wrong: 9 were right by our
reading (a correct "1,998", "$300", "3 days ago", "4 months ago"...), and
Sonnet agreed with our reading on all 11. On a random sample of 30 gradings,
Sonnet matched our reading on 29 (the 30th is a borderline abstention) and
Haiku on 28. Haiku as a judge undercounts by roughly 10 points. The papers
use GPT-4o, which this does not reproduce either.

## Prompts

Reader system prompt: `You are a helpful assistant answering a user's
question from your memory of past chats.` Reader prompt: the official
step-by-step template from LongMemEval's `src/generation/run_generation.py`,
with "history chats" replaced by memories and one sentence added about
missing information:

```
I will give you several memories from past chats between you and a user, each with the date it was said. Please answer the question based on the relevant memories. Answer the question step by step: first extract all the relevant information, and then reason over the information to get the answer. If the memories do not contain the information needed, say that you don't know.


Memories:

{memories}

Current Date: {question_date}
Question: {question}
Answer (step by step):
```

With no memory (`none`): `Please answer the question. Answer the question
step by step: first extract all the relevant information, and then reason
over the information to get the answer. If you do not have the information
needed, say that you don't know.` followed by the date and question.

Judge system prompt: `You are a strict, careful grader.` Judge prompts:
verbatim from LongMemEval's `src/evaluation/evaluate_qa.py`
(`get_anscheck_prompt`): one for single-session-user, single-session-assistant
and multi-session; temporal-reasoning adds tolerance of off-by-one day counts;
knowledge-update accepts an answer that also mentions older values;
single-session-preference grades against a rubric; the 30 `_abs` questions use
the abstention prompt (correct when the response says the question can't be
answered). As in the official script, a reply containing "yes" is correct.

## Metrics

- **accuracy**: share of questions judged correct, all types together.
- **task-avg**: the mean of the six per-type accuracies (abstention questions
  count inside their own type, as in the official script).
- **ctx tokens**: size of the memory block given to the reader, at about four
  characters per token (hippo's own estimate). **reader in/out**: tokens the
  API reported, including the CLI's ~650-token preamble and the reader's
  thinking.
