# hippo

Long-term memory for AI agents, served over [MCP](https://modelcontextprotocol.io).
One Rust binary, CPU only, and no LLM calls to save or recall anything.

```
you> where do I live these days?
agent → recall("where do I live these days?")
hippo → #200 [user.city] User moved from London to Berlin in September; lives in Kreuzberg now. (2026-12-18)
```

An agent stores short facts as it works: preferences, project details, decisions.
Later it asks for what is relevant and gets a few lines back, about 30 tokens on
average, instead of a pasted history. When nothing stored answers the question,
hippo says `no memory` and the model answers without it.

## Why another memory server

Most memory layers call an LLM to extract facts on every turn, or call an
embedding API on every write and read. hippo does neither:

- **Saving and recalling a memory costs zero LLM tokens.** Nothing leaves the
  machine. The memories live in a single SQLite file.
- **It recalls by meaning, not just keywords.** "what car do I own?" finds
  "User drives a Tesla Model 3" even though the two share no words.
- **It says when it doesn't know.** Unrelated questions return `no memory`
  instead of the nearest noise. The threshold was tuned on held-out data and
  the result is published, trade-off included (see [Benchmark](#benchmark)).
- **Facts can change.** Give a fact a `key` (e.g. `user.city`) and a newer value
  replaces the old one. The old value stays in the database as history.
- **It's measured on public data too.** On
  [LongMemEval](https://github.com/xiaowu0162/LongMemEval) (419 long-conversation
  questions that hippo was never tuned on), `recall` returns the evidence for
  **92%** of questions in about 180 tokens, against 16,570 for pasting the
  history. It beats BM25 on every ranking metric.
- **The results are honest.** Both benchmarks are in the repo. Tuning is done on
  one half of our dataset and reported on the other. The score counts what `recall`
  actually returns to the agent, not an internal ranking. The weak spots are
  listed below, along with the ideas that didn't work.

## How it works

```
remember ──► SQLite (WAL) ──► in-memory index per namespace
                                │
recall(query)                   ▼
  1. candidates:  BM25 (stemmed, idf)  ∪  sentence-embedding cosine
  2. first stage: cosine + β·word-alignment + γ·weakest-word-match
  3. rerank:      cross-encoder on the top 20 (question + memory read together)
  4. abstain:     best score below the threshold → "no memory"
  5. reply:       the best memory, plus runners-up close to it; near-duplicates
                  newest first; compact lines under a token budget
```

- **Embeddings** come from [Model2Vec](https://github.com/MinishLab/model2vec)
  `potion-base-8M` (30 MB). This is a static model: it looks tokens up in a
  table and averages them, with no transformer pass, so a memory embeds in about
  0.2 ms.
- **Word alignment** checks each query word against the memory's words, either
  verbatim (stemmed) or by word-vector similarity, weighted by rarity. It helps
  with "dog" vs "cat": the memory is on topic, but the specific thing asked about
  is missing.
- **The reranker** is `cross-encoder/ms-marco-MiniLM-L6-v2`: a 22M-parameter
  BERT *classifier*, not a generative model. It runs in pure Rust via
  [candle](https://github.com/huggingface/candle). It reads the question and a
  candidate memory together and scores whether the memory answers the question.
  That is what lifts zero-overlap recall and abstention.
- **Models download once** to `~/.hippo/models`. Downloads use the operating
  system's certificate store, so they also work behind corporate TLS proxies.
  If a model can't be loaded, hippo falls back to keyword-only recall instead of
  failing.

## Install

```sh
cargo install --git https://github.com/Kaiz3n-M/hippo
```

or download a binary from the Releases page. The first run downloads about
120 MB of models. To skip the models entirely, set `HIPPO_NO_MODEL=1`
(keyword-only).

## Connect it to your agent

**Claude Code**

```sh
claude mcp add hippo -- hippo serve
# one memory namespace per project:
claude mcp add hippo -e HIPPO_NAMESPACE=my-project -- hippo serve
```

**Claude Desktop** (`claude_desktop_config.json`), **Cursor** (`~/.cursor/mcp.json`)
and **Gemini CLI** (`~/.gemini/settings.json`) all use the same shape:

```json
{
  "mcpServers": {
    "hippo": { "command": "hippo", "args": ["serve"] }
  }
}
```

## Tools

| tool | what it does | reply |
|---|---|---|
| `remember(text, key?, replaces?, tags?, namespace?)` | Stores a fact. A known `key` replaces the old value. Exact restatements are not stored twice. | `saved #42`, plus any near-duplicate memories so the agent can replace one |
| `recall(query, k?, budget?, namespace?)` | Up to `k` relevant memories within an approximate token budget | one line per memory, or `no memory` |
| `forget(id? \| key?, namespace?)` | Deletes a memory, or a key with its history | `forgot #42` |
| `list(limit?, key_prefix?, namespace?)` | Most recent memories | one line per memory |

The same operations work from the shell, which helps when debugging:

```sh
hippo remember "The atlas API listens on port 8080"
hippo recall "which port does atlas use" --scores
hippo recall "which port does atlas use" --explain   # every score part, no threshold
hippo list
hippo stats
```

## Benchmark

`eval/dataset.json` holds 219 memories a developer's agent might save, in three
namespaces, and 368 questions:

| kind | n | what it tests |
|---|---:|---|
| lexical | 79 | shares obvious words with the answer |
| paraphrase | 79 | same meaning, partial overlap |
| zero_overlap | 71 | **no** content words in common with the answer (checked by the build script) |
| update | 20 | a keyed fact that changed: only the latest value counts |
| namespace | 16 | the answer is in this project; a look-alike is in another |
| unknown | 73 | **near misses**: on topic, but the store does not hold the answer ("who is Miso's vet?" when only Miso's breed is stored) |
| offtopic | 30 | unrelated questions an agent may send at the start of a task |

The data comes from `eval/build_dataset.py`. An agent that never saw hippo's
code wrote it, except the off-topic set, which hippo's author added.

**Method.** Queries are split by position into dev (even) and test (odd).
`hippo bench --sweep` tunes each scorer on dev and reports test. The tuning
goal: **answer as many answerable questions as possible (answer in the top 3)
while staying silent on at least 90% of off-topic queries.** Every scorer gets
the same goal, so the comparison is fair.

**Results on the held-out half** (Apple M3 Pro, CPU):

| scorer | answered | off-topic silent | near-miss silent | zero-overlap hit@3 | recall latency (p50) |
|---|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | **79%** | 93% | 8% | **31%** | ~47 ms |
| hippo, `HIPPO_NO_RERANK=1`: hybrid only | 72% | 100% | 38% | 20% | 0.2 ms |
| baseline: keywords only (BM25 coverage) | 67% | 100% | 43% | 6% | 0.2 ms |
| baseline: sentence embeddings only | 62% | 100% | 32% | 11% | 0.2 ms |

"Answered" means the answer is in the top 3 once the threshold lets the question
through. `hippo bench` also checks what `recall` actually returns. With the
shipped defaults on all 368 questions, it delivers the answer for **80%** of
answerable questions, in **1.4 memories (about 31 tokens)** per reply on average.

Run `hippo bench --sweep` for the full per-kind tables, and `hippo bench` for
results with the shipped defaults on all 368 questions.

**The threshold is a trade-off, and you can move it.** The default reranked
scorer on the held-out half:

| `HIPPO_THRESHOLD` | off-topic silent | near-miss silent | answered |
|---:|---:|---:|---:|
| -8.5 | 73% | 8% | 89% |
| **-5.6 (default)** | 93% | 8% | 79% |
| -4.2 | 100% | 19% | 74% |
| 2.5 | 100% | 62% | 60% |

### LongMemEval (public benchmark)

[LongMemEval](https://github.com/xiaowu0162/LongMemEval) (Wu et al., ICLR 2025)
gives each question its own chat history, about 50 sessions and 245 user
messages. The question is whether the message holding the answer can be found.
hippo indexes each user message as one memory and is **not tuned on this data**:
the defaults above are used as is.

We follow the official retrieval protocol (`eval/longmemeval/convert.py --paper`):
LongMemEval_S (cleaned), user turns, and 419 questions after the official filter
(abstention questions and assistant-only evidence removed). `any@k` means some
evidence turn is in the top k; `all@k` means every evidence turn is. The repo's
paper-style summary reports `all@k`.

| scorer | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | **0.721** | **0.952** | **0.969** | **0.797** | **0.878** | **0.826** |
| hippo: hybrid only | 0.652 | 0.938 | 0.967 | 0.726 | 0.854 | 0.777 |
| baseline: sentence embeddings (potion-base-8M) | 0.613 | 0.919 | 0.950 | 0.678 | 0.816 | 0.742 |
| baseline: BM25 | 0.609 | 0.885 | 0.933 | 0.675 | 0.800 | 0.730 |

With its defaults, `recall` returned the evidence for **92%** of these
questions, in 2.8 memories (about 180 tokens) per reply. Pasting the history
would take about 16,570 tokens. Median recall time is about 160 ms here, because
chat messages are much longer than agent-written facts.

Two notes on comparing these with the paper:
- **Its retrieval tables are on LongMemEval_M**, whose histories are about 10×
  longer, so its numbers are not directly comparable. Compare against the BM25 row
  above, which was run on the same data.
- **NDCG is computed differently.** hippo uses the standard `1/log2(rank+1)`
  discount; the paper's code differs slightly.

`eval/longmemeval/REFERENCE.md` has the paper's tables and exact metric
definitions. `eval/longmemeval/README.md` explains how to reproduce the results.

**Tokens.** On our dataset a `recall` reply averages about **31 tokens**. Pasting
every memory in the namespace into the prompt would cost about 2,400 (estimated
at 4 characters per token). That comparison flatters any retrieval system, so
take it as "why retrieval" rather than "why hippo". The tables above are the
comparison that matters.

### Known limits

- **Zero-overlap questions and abstention pull against each other.** A question
  that shares no words with its answer looks a lot like an unrelated question.
  With the reranker and no abstention, hippo finds 73% of zero-overlap answers in
  the top 3. Under the default threshold that falls to 34% (both figures over all
  368 questions). Lower the threshold if recall matters more to you than silence.
- **Near misses mostly get an answer.** "Who is Miso's vet?" returns the memory
  about Miso. It costs a few tokens, and the model can see that the vet isn't
  mentioned, but hippo doesn't abstain. LongMemEval shows the same: hippo stays
  silent on only 3 of its 30 abstention questions. Catching these reliably needs
  reading comprehension that a 22M-parameter classifier doesn't have.
- **Our own dataset is small and synthetic** (368 questions, written by a model).
  LongMemEval is the external check.
- **Search is exhaustive.** Brute-force cosine over each namespace is
  sub-millisecond at thousands of memories and fine at tens of thousands. Past
  that, it needs an approximate nearest-neighbour index.

### Tried, measured, not shipped

Each of these was measured on the held-out half and left out:
- **A bigger reranker (MiniLM-L12, 33M parameters):** 75% answered vs 79%, at
  twice the cost.
- **A smaller reranker (TinyBERT-L2, 4M parameters):** 68%, worse than no
  reranker.
- **Larger embedding models (`potion-base-32M`, `potion-retrieval-32M`):** no
  gain over `potion-base-8M`.
- **Rewriting questions into the third person** ("where do I live" → "where
  does the user live") before reranking: 79% either way.
- **A learned answerability gate** (logistic regression over 8 signals) instead
  of one threshold: much better near-miss silence (35% vs 8%), but fewer answers
  and less off-topic silence. Not convincing on a few hundred training
  questions; it stays in `bench --sweep` as a diagnostic.
- **Reranking in small batches sorted by length:** slower than a single batch
  of 20.

## Configuration

| env / flag | default | |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | SQLite file |
| `HIPPO_HOME` | `~/.hippo` | models and default database |
| `HIPPO_NAMESPACE` / `-n` | `default` | namespace when a call names none |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec repo id or local folder |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder repo id or local folder |
| `HIPPO_NO_RERANK=1` | off | hybrid only: recall in about 1 ms instead of 50 to 150, somewhat lower quality |
| `HIPPO_NO_MODEL=1` | off | keywords only, no downloads |
| `HIPPO_THRESHOLD` | per scorer | abstention threshold (see the trade-off table) |

## Development

```sh
cargo test                          # unit tests + an MCP stdio round trip (offline)
cargo run --release -- bench        # benchmark with the shipped defaults
cargo run --release -- bench --sweep --failures   # retune and list every miss
# LongMemEval: see eval/longmemeval/README.md
python3 eval/build_dataset.py       # regenerate the dataset (asserts its own rules)
```

## Roadmap

- LongMemEval_M and LoCoMo results
- int8 reranker, to bring reranked recall under 30 ms
- approximate nearest-neighbour index for 100k+ memories
- time-aware questions ("what did I decide last week?")
- import and export (JSONL), and an HTTP transport

## License

MIT
