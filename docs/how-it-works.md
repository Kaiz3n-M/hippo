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

Search is exhaustive: brute-force cosine over each namespace is
sub-millisecond at thousands of memories and fine at tens of thousands. Past
that, it needs an approximate nearest-neighbour index, which hippo doesn't have
yet.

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
