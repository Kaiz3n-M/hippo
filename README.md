# hippo

Long-term memory for AI agents, served over [MCP](https://modelcontextprotocol.io).
One Rust binary, CPU only, and no LLM calls to save or recall anything.

```
you> where do I live these days?
agent → recall("where do I live these days?")
hippo → #200 [user.city] User moved from London to Berlin in September; lives in Kreuzberg now. (2026-12-18)
```

An agent stores short facts as it works: preferences, project details, decisions.
Later it asks for what is relevant and gets a few lines back, about 17 tokens on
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
- **The results are honest.** The benchmark is in the repo, the tuning is done on
  one half of the data and reported on the other, and the weak spots are listed
  below.

## How it works

```
remember ──► SQLite (WAL) ──► in-memory index per namespace
                                │
recall(query)                   ▼
  1. candidates:  BM25 (stemmed, idf)  ∪  sentence-embedding cosine
  2. first stage: cosine + β·word-alignment + γ·weakest-word-match
  3. rerank:      cross-encoder on the top 20 (question + memory read together)
  4. abstain:     best score below the threshold → "no memory"
  5. reply:       a few compact lines under a token budget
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
cargo install --git https://github.com/<you>/hippo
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
| **hippo (default)**: hybrid + rerank | **79%** | 93% | 8% | **31%** | ~88 ms |
| hippo, `HIPPO_NO_RERANK=1`: hybrid only | 72% | 100% | 38% | 20% | 0.2 ms |
| baseline: keywords only (BM25) | 67% | 100% | 43% | 6% | 0.2 ms |
| baseline: sentence embeddings only | 62% | 100% | 32% | 11% | 0.2 ms |

Full per-kind tables: run `hippo bench --sweep`. Results with the shipped
defaults on all 368 questions: run `hippo bench`.

**The threshold is a trade-off, and you can move it.** The default reranked
scorer on the held-out half:

| `HIPPO_THRESHOLD` | off-topic silent | near-miss silent | answered |
|---:|---:|---:|---:|
| -8.5 | 73% | 8% | 89% |
| **-5.6 (default)** | 93% | 8% | 79% |
| -4.2 | 100% | 19% | 74% |
| 2.5 | 100% | 62% | 60% |

**Tokens.** A `recall` reply averages **17 tokens**. Pasting every memory in the
namespace into the prompt would cost about 2,400 (estimated at 4 characters per
token). That comparison flatters any retrieval system, so take it as "why
retrieval" rather than "why hippo". The comparison that matters is the table
above.

### Known limits

- **Zero-overlap questions and abstention pull against each other.** A question
  that shares no words with its answer looks a lot like an unrelated question.
  With the reranker and no abstention, hippo finds 73% of zero-overlap answers in
  the top 3. Under the default threshold that falls to 34% (both figures over all 368 questions). Lower the threshold
  if recall matters more to you than silence.
- **Near misses mostly get an answer.** "Who is Miso's vet?" returns the memory
  about Miso. It costs about 15 tokens and the model can see that the vet isn't
  mentioned, but hippo doesn't abstain there. Catching those reliably needs
  reading comprehension that a 22M-parameter classifier doesn't have.
- **The dataset is small and synthetic** (368 questions, written by a model).
  The numbers compare scorers against each other; they don't predict accuracy on
  your data. Running a public long-term-memory benchmark (LongMemEval, LoCoMo) is
  on the roadmap.
- **Search is exhaustive.** Brute-force cosine over each namespace is
  sub-millisecond at thousands of memories and fine at tens of thousands. Past
  that, it needs an approximate nearest-neighbour index.

## Configuration

| env / flag | default | |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | SQLite file |
| `HIPPO_HOME` | `~/.hippo` | models and default database |
| `HIPPO_NAMESPACE` / `-n` | `default` | namespace when a call names none |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec repo id or local folder |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder repo id or local folder |
| `HIPPO_NO_RERANK=1` | off | hybrid only: about 400× faster recall, somewhat lower quality |
| `HIPPO_NO_MODEL=1` | off | keywords only, no downloads |
| `HIPPO_THRESHOLD` | per scorer | abstention threshold (see the trade-off table) |

## Development

```sh
cargo test                          # unit tests + an MCP stdio round trip (offline)
cargo run --release -- bench        # benchmark with the shipped defaults
cargo run --release -- bench --sweep --failures   # retune and list every miss
python3 eval/build_dataset.py       # regenerate the dataset (asserts its own rules)
```

## Roadmap

- LongMemEval / LoCoMo results
- int8 reranker and batched SIMD scoring, to bring reranked recall under 30 ms
- approximate nearest-neighbour index for 100k+ memories
- recency weighting and time-aware questions ("what did I decide last week?")
- import and export (JSONL), and an HTTP transport

## License

MIT
