# How it works

[Back to the README](../README.md)

```
remember ──► SQLite (WAL) ──► in-memory index per namespace
                                │
recall(query)                   ▼
  1. candidates:  BM25 (stemmed, idf)  ∪  sentence-embedding cosine
  2. first stage: cosine + β·word-alignment + γ·weakest-word-match
  3. rerank:      cross-encoder on the top 20 (question + memory read together)
  4. abstain:     best score below the threshold → "no memory"
                  (with --name-check, also when the question names something
                  no candidate mentions)
  5. reply:       the best memory, plus runners-up close to it; near-duplicates
                  newest first; compact lines under a token budget
```

hippo never calls an LLM. It uses two small models that score text and never
generate any: a static embedding model (about 30 MB) and a cross-encoder
classifier (about 95 MB). Both run on the CPU, inside the hippo process.

- **Candidates.** BM25 is the classic keyword-ranking formula; hippo stems
  words and weights them by rarity (idf). Sentence embeddings add candidates
  that share meaning but not words. Combining the two is the "hybrid" stage.
- **Embeddings** come from [Model2Vec](https://github.com/MinishLab/model2vec)
  `potion-base-8M`. This is a static model: it looks tokens up in a table and
  averages them, with no transformer pass, so a memory embeds in about 0.2 ms.
- **Word alignment** checks each query word against the memory's words, either
  verbatim (stemmed) or by word-vector similarity, weighted by rarity. It helps
  with "dog" vs "cat": the memory is on topic, but the specific thing asked about
  is missing.
- **The reranker** reorders the top candidates and decides abstention. See
  [below](#the-reranker).
- **Abstention.** If the best reranked score is below the threshold (-5.6 by
  default), recall says `no memory`. The threshold was tuned on the dev half of
  our dataset; the [trade-off table](benchmarks.md#the-threshold-is-a-trade-off)
  shows what moving it does. When the first stage can't possibly clear the
  threshold, the reranker is skipped altogether, which keeps unrelated prompts
  fast.
- **Reply.** The best memory, plus runners-up whose score is close to it.
  When two results say nearly the same thing, the newer one comes first, so an
  old fact doesn't win over its replacement.

## Keyed facts and superseding

`remember(text, key="user.city")` stores a fact under a key. Storing a new
value under the same key *supersedes* the old one: the old memory is kept in
the database as history but no longer returned. `forget(key=...)` removes a key
with its history. Exact restatements of an existing memory are not stored
twice, and `remember` replies with any near-duplicates so the agent can pass
`replaces` instead.

## Namespaces

A namespace is a separate pool of memories. With the default `auto`, the
project namespace is the name of the enclosing git repository, or `default`
outside a repository. `global` holds facts about you that every project
shares; `remember(..., scope: "global")` writes there, and `recall` always
searches the project namespace and `global` together.

## The glossary

About 870 well-known developer tools in 119 categories ("pnpm" is a JavaScript
package manager, "Sentry" is error tracking). When a memory names one, a short
plain sentence saying what it is goes into what is indexed, embedded and shown
to the reranker, never into what is returned. LongMemEval's authors fill the
same gap by having an LLM write extra facts for every memory; this is a lookup
table. Names that are also everyday words ("rust", "age", "linear") only count
when the sentence is about software.

It helps, but only partly: on a held-out set, category questions answered go
from 11% to 25%. See
[benchmarks.md](benchmarks.md#questions-that-name-a-category-not-the-tool).
Turn it off with `--no-glossary`; existing memories are re-embedded once, the
next time they are loaded with a different setting.

## The name check

Off by default (`--name-check` or `HIPPO_NAME_CHECK=1`).

A word the question capitalises mid-sentence ("Copilot", "AUR", "Spark") is a
name; months, days and generic computing acronyms ("API", "PR", "URL") are not.
If one of the question's names matches no candidate memory, verbatim or with
word-vector similarity of at least 0.5, nothing stored can be about it, and
hippo says so instead of returning the nearest topic: "Does the developer use
GitHub Copilot?" no longer returns the memory about their GitHub handle. Each
name may be found in a different memory ("Hawaii or Tokyo?").

What it changes (v0.4.0): no answers lost on our developer datasets; on all
368 questions of our dataset, off-topic silence 93% → 97% and near-miss
silence 14% → 16%; held-out near-miss silence 40% → 43%; LoCoMo unchanged at
70% delivered; LongMemEval 92% → 91% delivered. That last cost is why it is off
by default.

## The reranker

`cross-encoder/ms-marco-MiniLM-L6-v2`: a 22M-parameter BERT *classifier*, not a
generative model. It reads the question and a candidate memory together and
scores whether the memory answers the question. That is what lifts
zero-overlap recall and abstention: on our dataset's test half, answered goes
from 72% to 80% and zero-overlap hit@3 from 23% to 40% (see
[benchmarks.md](benchmarks.md#results-on-our-dataset)).

It runs in pure Rust on [candle](https://github.com/huggingface/candle)
tensors. The encoder packs the candidates instead of padding them to the
longest (short memories with glossary hints vary a lot in length, so padding
was about half the work), and fuses biases, GELU and layer norms into
vectorised in-place loops. Its scores match the candle-transformers BERT
encoder that hippo used before 0.4.0 to about 1e-5, at about half the cost.

## Questions about time

hippo reads relative time in a question as a window on when memories were
saved: *yesterday*, *last week*, *this month*, *last Friday*, *3 days ago*, *in
the past 2 weeks*, *recently*.

- **A question only about time** ("what did we decide last week?") lists what
  was saved in that window, best matches first.
- **A question with a topic** ("what broke in the deploy last week?") is
  answered by the topic, with the usual threshold. Among the results, those from
  the right time come first. A prompt that just mentions a date doesn't pull in
  everything from that week.

A hard time filter for topic questions was tried and lost answers on
LongMemEval; see [benchmarks.md](benchmarks.md#questions-about-time). Days are
UTC, padded by a few hours either side.

## Models

Models download once, from Hugging Face, to `~/.hippo/models`. Downloads use
the operating system's certificate store, so they also work behind corporate
TLS proxies. If a model can't be loaded, hippo falls back to keyword-only
recall instead of failing. See [configuration.md](configuration.md#models-and-offline-use).

## Storage and scale

Memories live in one SQLite file (WAL mode), so the server, hooks and CLI can
write at once; this was tested with 120 parallel writers and no lost writes. A
running server picks up writes made by the CLI or hooks without restarting.

### Large stores

Search is exact: every memory in the searched namespaces is scored, at any
size. What makes that affordable:

- **Building an index is cheap per memory.** Each process builds a namespace's
  index the first time it touches it, and hooks are new processes on every
  prompt. Words are stemmed once per distinct word, glossary names are looked
  up by word runs instead of scanning the whole table, and per-memory data sits
  in flat arrays.
- **Index snapshots.** A namespace with 20,000 or more memories saves its index
  next to the database (`memory.db-index/`, about 1.5 KB per memory). Later
  processes load it and catch up with whatever changed since, instead of
  re-reading and re-tokenising everything. A snapshot is only used with the
  model, glossary and hippo version it was built with, and from the database
  it was built from; a checksum covers every byte, so a damaged or cut-short
  file is ignored. It is written to a temporary file and renamed into place,
  so readers never see half of one. It is a cache: deleting the folder is
  safe, and backups don't need it.
- **Catching up, not rebuilding.** When a hook or the CLI writes while a server
  is running, the server updates the indexes it uses instead of rebuilding
  them. Every row carries a `rev`, a random number that SQLite triggers
  replace on every insert and every change to a column the index reads. An
  index (and a snapshot) remembers the rev of each memory it holds; catching
  up drops every memory whose (id, rev) is no longer live in SQLite and
  re-reads every live one it lacks at that rev. So in-place changes (an
  import backdating what it saved), ids that come back with other content
  after a restore from a backup, and edits made by any process or version of
  hippo are all picked up: the index always holds what a rebuild from SQLite
  would.
- **A fast exact cosine scan.** Embeddings sit in one contiguous array and are
  scanned with a vectorised dot product, on several threads past 32k memories.
  That dot product rounds a little differently from the plain one, so every
  memory within a proven rounding bound of the cut-off is rescored the plain
  way before the top 50 are picked: the result is the same as a plain scan,
  ties included (a unit test checks this on 37k vectors).
- **Listing doesn't search.** The session-start brief, `list` and `export` read
  SQLite directly instead of building the search index.

Measured with `hippo scale-bench` (hidden; it times loading the index and
recalling each query in a file against a real database), the hook commands and
a stdio MCP server. Memories are LongMemEval user turns cut to 160 characters,
all in one namespace; the 1M store repeats the 102k turns with their sentences
rotated. Apple M3 Pro (11 cores), shared with other jobs (load average about 6);
medians.

| | 10k memories | 100k | 1M |
|---|---:|---:|---:|
| prompt hook (recall with rerank), 0.4.0 | 3.1 s | 28.8 s | 291 s |
| prompt hook, now | 0.27 s | 0.25 s | 1.1 s |
| session-start hook, 0.4.0 → now | 2.9 s → 0.04 s | 28.1 s → 0.04 s | 286 s → 0.04 s |
| index load in a new process, now | 0.08 s (built) | 0.08 s (snapshot) | 0.9 s (snapshot) |
| first build from SQLite, once (writes the snapshot) | 0.1 s | 1.3 s | 11 s |
| recall, first stage only (warm, in process) | 1.0 ms | 2.5 ms | 19 ms |
| recall with rerank (server, warm), 0.4.0 → now | 48 → 41 ms | 62 → 42 ms | 220 → 59 ms |
| server, next recall after another process wrote, 0.4.0 → now | 3.0 s → 0.03–0.06 s | 28.5 s → 0.06–0.10 s | 306 s → 0.22–0.31 s |
| memory (RSS) with both models loaded, 0.4.0 → now | 320 → 320 MB | 640 → 480 MB | 3.6 → 2.1 GB |
| snapshot on disk | – | 170 MB | 1.45 GB |

The 0.4.0 figures at 1M are single runs. Most of the 1M prompt hook is now
reading the 1.45 GB snapshot. The first stage at
1M is mostly the cosine scan (about 1 GB of vectors per query), which is
memory-bound; it is still well under the reranker's cost, so hippo has no
approximate nearest-neighbour index (see the README's Known limits).

Results don't change with any of this. `hippo bench` prints the same tables
on both eval sets. On the 100k store, 184 of 199 replies are identical to
0.4.0's. The other 15 come from ties between identical copies of a memory
(LongMemEval repeats some turns): mostly a different copy is returned, and on
3 queries the tied copies crowd different runners-up out of the candidate
list. 0.4.0 broke such ties in hash-map order, so two runs of 0.4.0 itself
differ on 19 of the 199, those 3 included. Ties now go to the oldest memory,
the same on every run.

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
| **hippo (default)**: hybrid + rerank | **80%** | 93% | 8% | **40%** | ~40 ms |
| hippo, `HIPPO_NO_RERANK=1`: hybrid only | 72% | 100% | 38% | 20% | 0.2 ms |
| baseline: keywords only (BM25 coverage) | 67% | 100% | 43% | 6% | 0.2 ms |
| baseline: sentence embeddings only | 62% | 100% | 32% | 11% | 0.2 ms |

"Answered" means the answer is in the top 3 once the threshold lets the question
through. `hippo bench` also checks what `recall` actually returns. With the
shipped defaults on all 368 questions, it delivers the answer for **82%** of
answerable questions, in **1.4 memories (about 31 tokens)** per reply on average.
The hippo row uses the shipped defaults; the others are tuned by the sweep.
`--name-check` changes none of these test-half figures.

Run `hippo bench --sweep` for the full per-kind tables, and `hippo bench` for
results with the shipped defaults on all 368 questions.

## Tried, measured, not shipped

Each of these was measured and left out. The percentages are "answered" on the
test half of our dataset, measured with the version named; they are not
directly comparable with today's 80%, because the defaults and the bench (which
now searches project and global memory together, as the agent does) have
changed since.

Measured with v0.1.0 (before the glossary; the shipped scorer answered 79%
then):
- **A bigger reranker (MiniLM-L12, 33M parameters):** 75% answered vs 79%, at
  twice the cost.
- **A smaller reranker (TinyBERT-L2, 4M parameters):** 68%, worse than no
  reranker.
- **Larger embedding models (`potion-base-32M`, `potion-retrieval-32M`):** no
  gain over `potion-base-8M`.
- **Rewriting questions into the third person** ("where do I live" → "where
  does the user live") before reranking: 79% either way.
- **Reranking in small batches sorted by length:** slower than a single batch
  of 20.

Measured with v0.4.0:
- **A learned answerability gate** (logistic regression over 8 signals)
  instead of one threshold: better near-miss silence (32% vs 8%), but fewer
  answers (73% vs 80%) and less off-topic silence (87% vs 93%). Not convincing
  on a few hundred training questions; it stays in `bench --sweep` as a
  diagnostic.

Measured during 0.4.0 development, before the name check shipped:
- **Missing-word signals for near misses:** the idf-weighted share of question
  words the best memory lacks, the rarest such word, and how much the reranker
  score *rises* when one word is deleted from the question (it should, if the
  memory doesn't cover that word). Combined with the score in a tuned cut-off,
  none separated near misses from paraphrased answers on the dev questions,
  and none held up on the test half.
- **The name check on the best memory only,** instead of on every candidate:
  more near misses caught ("which Berlin restaurant?" against a London one),
  but on LoCoMo delivered fell from 70% to 59%, because the best turn is often
  the other speaker's, and questions name months the turns don't. Months and
  days are now not names; that change was made after seeing LoCoMo, so LoCoMo
  is not a clean held-out test of the name check.
- **A stricter name check,** counting every all-caps word as a name and
  needing one memory to match all of a question's names: silence on held-out
  near misses rose to 57%, but it silenced "what port does the API listen on?"
  against "the backend server listens on port 8080", and LongMemEval delivered
  fell from 92% to 85% ("Hawaii or Tokyo?" questions).
