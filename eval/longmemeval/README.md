# LongMemEval for hippo

[LongMemEval](https://github.com/xiaowu0162/LongMemEval) (Wu et al., ICLR 2025) gives 500 questions, each with its own chat history (about 50 sessions, ~115k tokens in the `_s` setting) and labels for which sessions and turns hold the answer. Here it is used as a retrieval benchmark: can hippo surface the evidence turn or session in its top k?

The data is not committed (`eval/longmemeval/data/` is gitignored).

## Download

```sh
mkdir -p eval/longmemeval/data && cd eval/longmemeval/data
# current, cleaned release (recommended by the authors since 2025-09)
curl -LO https://huggingface.co/datasets/xiaowu0162/longmemeval-cleaned/resolve/main/longmemeval_s_cleaned.json
curl -LO https://huggingface.co/datasets/xiaowu0162/longmemeval-cleaned/resolve/main/longmemeval_oracle.json
# original release used in the paper (deprecated)
curl -L -o longmemeval_s.json https://huggingface.co/datasets/xiaowu0162/longmemeval/resolve/main/longmemeval_s
cd -
```

Each file is about 270 MB.

## Convert

```sh
cd eval/longmemeval
python3 convert.py data/longmemeval_s_cleaned.json data/lme_s_userturn.json                        # one memory per user turn
python3 convert.py data/longmemeval_s_cleaned.json data/lme_s_session.json --granularity session   # one memory per session
```

Each question becomes its own namespace, so every query searches only its own haystack. Memory ids are `question_id/session_id/turn_index` (or `question_id/session_id` for sessions).

Flags:

- `--granularity turn|user-turn|session`: `turn` indexes every turn, `user-turn` (the default) indexes user turns only, and `session` indexes one memory per session made of its user turns joined together. The paper's indexes also use user turns only.
- `--paper`: use the official retrieval script's protocol. Only user-side `has_answer` labels count, and abstention questions are dropped, along with the 51 `single-session-assistant` questions whose evidence is only on the assistant side. That leaves 419 questions. Use this when comparing against `REFERENCE.md`.
- `--abs-kind unknown`: `hippo bench` treats only the `unknown` and `offtopic` kinds as unanswerable. With the default kind `abstention`, the 30 `_abs` questions count as answerable misses.
- `--limit N` and `--max-chars N` make smaller runs.

Without `--paper`, a question that has no `has_answer` label at the chosen granularity falls back to every memory in its `answer_session_ids`. That covers 51 `single-session-assistant` questions under `user-turn`. The script prints this along with the other stats.

13 haystacks in `_s_cleaned` list the same session twice with identical content. The converter keeps only the first copy so ids stay unique, whereas the official script indexes both. The longest single user turn is 76,560 characters; use `--max-chars` if that matters.

## Run

```sh
hippo bench eval/longmemeval/data/lme_s_userturn.json
```

Each memory is saved with its session's date and each question is asked as of
its own `question_date`, so relative time ("two weeks ago") resolves as it
would have then. `--no-time` (hidden) turns time handling off, to measure what
it adds.

A query counts as a hit when any expected id is in its top k. That is the official `recall_any@k`. The paper's "Recall" columns are probably `recall_all@k`, so read `REFERENCE.md` before comparing numbers.

`bench` ends with a table of what `recall(k: 10)` shows against BM25's top
10, by question type. Two environment variables help with the larger runs:
`HIPPO_BENCH_DB=FILE` keeps the ingested store in FILE and reuses it next
time (every turn of LongMemEval_S, about 247k memories, takes minutes to
ingest), and `HIPPO_BENCH_CANDS=FILE` writes every question's candidates with
their raw scores and stops, for `replay.py`, which compares ways of filling a
10-memory reply offline:

```sh
python3 convert.py data/longmemeval_s_cleaned.json data/lme_s_turn.json --granularity turn
HIPPO_BENCH_CANDS=cands.jsonl cargo run --release -- --rerank-top 60 bench data/lme_s_turn.json
python3 replay.py cands.jsonl --half dev
```

## LongMemEval_M sample

The M file is 2.7 GB. `sample_stream.py` keeps every Nth question while it
downloads, so the whole file is never stored:

```sh
curl -sL https://huggingface.co/datasets/xiaowu0162/longmemeval-cleaned/resolve/main/longmemeval_m_cleaned.json \
    | python3 sample_stream.py 5 data/m_every5.json
python3 convert.py data/m_every5.json data/lme_m_every5_paper.json --paper
cargo run --release -- bench data/lme_m_every5_paper.json
```
