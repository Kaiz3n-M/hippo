# Benchmarks

[Back to the README](../README.md)

Everything here can be re-run from the repo: our own datasets are in `eval/`,
and the converters for the two public benchmarks are in `eval/longmemeval/`
and `eval/locomo/`. Figures on our datasets were re-measured with v0.4.0.
Latency figures were measured on an Apple M3 Pro, CPU only, where matrix
products use Apple's Accelerate library. Elsewhere it is slower: on Linux
(ARM64, in Docker on the same Mac, 11 cores) recall on short facts took about
130 ms at the median with v0.4.0, against about 340 ms with v0.3.1's encoder,
with identical results.

- [Summary of the main results](#summary-of-the-main-results)
- [Terms](#terms)
- [Our dataset](#our-dataset)
- [LongMemEval](#longmemeval)
  - [End-to-end QA accuracy](#end-to-end-qa-accuracy)
  - [Several memories: recall with k against BM25](#several-memories-recall-with-k-against-bm25)
  - [Only what is about the question](#only-what-is-about-the-question)
  - [A fuller reply by default](#a-fuller-reply-by-default)
- [LoCoMo](#locomo)
- [Questions that name a category, not the tool](#questions-that-name-a-category-not-the-tool)
- [Facts that changed](#facts-that-changed)
- [Coding-agent outcomes](#coding-agent-outcomes)
- [Doing multi-step work again](#doing-multi-step-work-again)
- [Model mode](#model-mode)
  - [CPU mode against model mode](#cpu-mode-against-model-mode)
  - [Deep recall](#deep-recall)
- [Other rerankers](#other-rerankers)
- [Cues](#cues)
  - [Cues in model mode](#cues-in-model-mode)
- [Latency](#latency)
- [Tokens](#tokens)
- [Tidy](#tidy)
- [Tried, measured, not shipped](how-it-works.md#tried-measured-not-shipped)

## Summary of the main results

The first three rows are retrieval: whether `recall` returns the memory or
message that holds the answer. *Delivered* means the evidence is in what
`recall` actually returns to the agent, after the threshold. The last row is
an LLM's final answer, graded.

| dataset | what it is | delivered | tokens per reply | recall p50 |
|---|---|---:|---:|---:|
| ours (`eval/dataset.json`) | 219 short developer facts, 368 questions | 86% | ~86 | ~34 ms |
| [LongMemEval_S](https://github.com/xiaowu0162/LongMemEval) | ~245 chat messages per question, 419 questions | 91% (0.8.0's reply) | ~470 | ~93 ms |
| [LoCoMo](https://github.com/snap-research/locomo) | 10 long two-person chats, 1,536 answerable questions | 80% | ~485 | ~66 ms |
| LongMemEval_S, end-to-end QA | all 500 questions; Claude Haiku 5.5 answers, Claude Sonnet 5.5 grades | QA accuracy 83% (`recall`), 87% (`recall(k: 10)`; BM25 top 10: 79%) | ~1,100 / ~1,550 | – |

- **Ours:** on the held-out half, hippo-mem answers 82% of answerable questions,
  against 68% for BM25 keyword search and 64% for embeddings alone, while
  staying silent on 93% of off-topic questions. The dataset is small and
  synthetic, written by an agent that hadn't seen hippo-mem's code.
- **LongMemEval** (ICLR 2025), not tuned on (bar two time-handling choices,
  made on half its questions): some evidence message is in the top 5 for 95.7%
  of questions (BM25: 88.8%), and every evidence message for 80.4% (BM25:
  67.5%). Counting and total questions ("how many...", "how much in total")
  get up to 10 memories without asking, hence the larger average reply.
- **LoCoMo** (ACL 2024): read the way the paper's Table 3 can be read, hippo-mem is
  above the paper's DRAGON retriever at k = 5, 10 and 25 (65.7 / 70.4 / 77.5
  against 56.7 / 66.2 / 76.7). On the strictest reading it is slightly below
  (65.3 against 66.2 at 10). Setups and data versions may differ.
- **LongMemEval QA** (0.9.0 and later): the default `recall` reply,
  up to 10 memories about the question, answers 83% (83.2%; 66.2% on 0.7.0,
  whose reply was the best match and close runners-up in 300 tokens); with
  10 memories asked for, 87% (86.6%; 83.6% on 0.7.0), against 79% for BM25's
  top 10 in about twice the tokens. The prompt hook keeps its small replies.
  On a 50-question pilot, no memory scores 6% and the gold evidence 98%. Our
  reader and judge are not the GPT-4o of published results, so those numbers
  are not comparable; see
  [End-to-end QA accuracy](#end-to-end-qa-accuracy).
- **Coding-agent outcomes**: in 11 scripted multi-session coding tasks run
  through Claude Code (Haiku 5.5, 5 repeats), the agent did what an earlier
  session taught it, first time, in 98% of runs with hippo-mem 0.11.0, 82% with
  Claude Code's auto-memory and 62% with none (54, 45 and 34 of 55). Earlier
  runs gave 100% (0.5.1 to 0.7.0), 80% and 58%; with 45 newer, unrelated
  memories in the store hippo-mem 0.7.0 got 98%. In three more tasks where the
  earlier session is irrelevant, every setup got 100%.
  Synthetic and small; see
  [Coding-agent outcomes](#coding-agent-outcomes).

Methods, every table, the threshold trade-off and how to reproduce:
this page.

The comparison with other local memory servers is in [comparison.md](comparison.md).

## Terms

- **Abstain**: return `no memory` instead of the nearest match. hippo-mem abstains
  when the best score is below a threshold.
- **Answered**: the answer is in the top 3 results *and* the threshold let the
  question through. This is what `hippo-mem bench` tunes and reports per kind.
- **Delivered**: the answer is in what `recall` actually returns to the agent
  (the best memory plus others about the question, about 4 short lines on
  our dataset). This is the figure an agent experiences. On our dataset the two are the same
  (82%); on the public benchmarks only delivered is quoted.
- **Off-topic**: a question unrelated to anything stored ("what's the capital
  of Australia?"). hippo-mem should stay silent.
- **Near miss**: a question on a stored topic whose answer is not stored ("who
  is Miso's vet?" when only Miso's breed is stored). hippo-mem should stay silent;
  about half the time it doesn't (see [Known limits](limits.md)).
- **Zero-overlap**: a question that shares no content words with its answer
  ("what car do I own?" against "User drives a Tesla Model 3").
- **hit@3**: the answer is among the first 3 results.
- **any@k / all@k**: some / every evidence item is in the top k. **frac@k**:
  the share of a question's evidence items in the top k.
- **NDCG@10**: a ranking score that gives more credit the higher the evidence
  ranks (standard `1/log2(rank+1)` discount).
- **BM25**: the classic keyword-ranking formula used by most search engines.
- **Hybrid**: hippo-mem's first stage, keywords and sentence embeddings combined.
- **Rerank / cross-encoder**: a small classifier that reads the question and a
  candidate memory together and scores whether the memory answers it.
- **Retrieval, not QA**: every public-benchmark figure below measures whether
  the evidence comes back from `recall`, except [End-to-end QA
  accuracy](#end-to-end-qa-accuracy), where an LLM answers from what `recall`
  returns and another grades the answer.

## Our dataset

`eval/dataset.json` holds 219 memories a developer's agent might save, in three
namespaces, and 368 questions:

| kind | n | what it tests |
|---|---:|---|
| lexical | 79 | shares obvious words with the answer |
| paraphrase | 79 | same meaning, partial overlap |
| zero_overlap | 71 | **no** content words in common with the answer (checked by the build script) |
| update | 20 | a keyed fact that changed: only the latest value counts |
| namespace | 16 | the answer is in this project; a look-alike is in another |
| unknown | 73 | **near misses**: on topic, but the store does not hold the answer |
| offtopic | 30 | unrelated questions an agent may send at the start of a task |

The data comes from `eval/build_dataset.py`. An agent that never saw hippo-mem's
code wrote it, except the off-topic set, which hippo-mem's author added. It is
small and synthetic; the public benchmarks below are the external check.

**Method.** Queries are split by position into dev (even) and test (odd).
`hippo-mem bench --sweep` tunes each scorer on dev and reports test. The tuning
goal: answer as many answerable questions as possible while staying silent on
at least 90% of off-topic queries. Every scorer gets the same goal.

### Results on our dataset

Test half, from `hippo-mem bench eval/dataset.json --sweep` (unreleased: [value
hints](how-it-works.md#value-hints) and the [qualifier
check](how-it-works.md#the-qualifier-check)). The hippo-mem row uses the shipped
defaults (threshold -5.6); the other rows are tuned by the sweep.

| scorer | answered | off-topic silent | near-miss silent | zero-overlap hit@3 | recall p50 |
|---|---:|---:|---:|---:|---:|
| **hippo-mem (default)**: hybrid + rerank | **83%** | 93% | 51% | **46%** | ~34 ms |
| hippo-mem, `HIPPO_NO_RERANK=1`: hybrid only | 75% | 100% | 57% | 31% | < 1 ms |
| baseline: keywords only (BM25 coverage) | 68% | 100% | 65% | 11% | < 1 ms |
| baseline: sentence embeddings only | 64% | 100% | 35% | 17% | < 1 ms |

In 0.7.0 the first three rows read 82% / 93% / 51% / 43%, 73% / 100% / 57% /
29% and 68% / 100% / 65% / 11%, and the last 64% / 100% / 32% / 17%: the
value hints add a zero-overlap answer ("which zone are booking timestamps
persisted in?" finds "…in UTC"), and the qualifier check changes nothing on
this half. With 0.6.1's glossary the hippo-mem row read 80%, 93%, 51%, 40% and
30 ms (same machine, same load, interleaved).

Latency is the in-process p50 of one `recall` on these short facts, without
process start-up, on an Apple M3 Pro under load (load average 6 to 18).
Without the reranker, p50 was 0.2 ms on a quiet machine and 0.5 ms on a busy
one. The hooks run a fresh process each time and take longer (see
[agents.md](agents.md#latency)).

Without the attribute check (`--no-attribute-check`), near-miss silence on
the test half was 8%, 27% and 35% in the first three rows (with 0.6.1's
glossary).

**All 368 questions, shipped defaults** (`hippo-mem bench`): answered 85%,
delivered 86% (227 of 265; 225 in 0.8.0, 224 in 0.7.0), in 3.9 memories
(about 86 tokens) per reply (1.5 and 32 in 0.8.0: see [a fuller reply by
default](#a-fuller-reply-by-default)). Off-topic silent 93%, near-miss silent 58% (56% in 0.7.0, 14%
without the attribute check), zero-overlap hit@3 52% (77% with abstention
turned off). With
0.6.1's glossary: answered 82%, delivered 82% (218), near-miss silent 55%,
zero-overlap 42% (73%). Most of the zero-overlap gain is on the
even-numbered half, whose questions were looked at while the glossary was
rewritten; the odd-numbered (test) half goes from 40% to 43%.

**`--name-check`** (off by default) changes none of the test-half figures
above. On all 368 questions it raises off-topic silence from 93% to 97% and
near-miss silence from 56% to 58%, and delivered goes from 85% to 84%.

Run `hippo-mem bench --sweep` for the per-kind tables of every scorer, and
`hippo-mem bench` for the shipped defaults on all questions.

### The threshold is a trade-off

The default reranked scorer on the test half, at thresholds sampled by the
sweep (`HIPPO_THRESHOLD`):

| threshold | off-topic silent | near-miss silent | answered |
|---:|---:|---:|---:|
| -8.1 | 80% | 49% (5%) | 88% |
| **-5.6 (default)** | 93% | 51% (8%) | 80% |
| -3.7 | 100% | 59% (16%) | 73% |
| -0.2 | 100% | 73% (43%) | 67% |
| 4.3 | 100% | 81% (62%) | 59% |
| 7.8 | 100% | 89% (89%) | 53% |

Lower answers more, higher stays silent more. In brackets, near-miss silence
without the attribute check: the threshold alone buys most of it only at the
cost of a third of the answers. The check gets half of it at no cost, because
it looks at what the question asks for, not at how close the memory is.

### A fresh set: qualifiers, sibling attributes and values

A spot test of 29 questions against 16 coding memories, after 0.7.0, had
three misses: "who is the release owner for the search service?" got "Release
owner for the payments service is Priya", "what font does our logo use?" got
"Our logo colour is #1E90FF", and "what region is the production database
in?" got nothing against "Prod Postgres lives in eu-west-1". Before any
change for them, a new set was written: `eval/fresh/` (`build.py` writes
it), 60 memories (personal, a Go backend, a React Native app) and 133
questions in two halves, each with every memory. Besides the usual kinds it
has answerable questions whose answer is a value (a region, a port, a
version) or whose qualifier is written another way ("prod" for
"production", "my mother's" for "my mum's"), and near misses whose
attribute is stored for another qualifier or whose sibling attribute is.
The changes were made on `dev.json` (and our other sets); `test.json` was
run once at the end. `spot.json` is the spot test (its 16 memories and 29
questions rewritten from the report: the three misses are verbatim).

`hippo-mem bench`, shipped defaults, 0.7.0 → now. Near misses are counted where
recall says `no memory`; the ones by kind are counted by the bench's
ranking, which agrees with it on these sets except one sibling near miss of
the test half.

| | test half (run once) | development half | spot test |
|---|---:|---:|---:|
| answer delivered | 37 → 37 of 39 | 38 → 39 of 40 | 19 → 20 of 20 |
| silent on near misses | 5 → **13** of 21 | 6 → 14 of 21 | 2 → 6 of 6 |
| — attribute stored for another qualifier | 1 → **7** of 9 | 1 → 7 of 9 | 1 → 3 of 3 |
| — a sibling attribute stored | 2 → 3 of 7 | 3 → 5 of 7 | 0 → 1 of 1 |
| — other near misses | 1 → 2 of 5 | 2 → 2 of 5 | 1 → 2 of 2 |
| silent on off-topic questions | 6 → 6 of 6 | 5 → 5 of 6 | 3 → 3 of 3 |

The first run of the test half delivered 36 of 39: "what's the name of the
production database?" lost its answer to the production API memory, whose
value hint said "a domain name". That hint was reworded (hints now avoid
words a question asks for), and the table shows the run after that one fix.
What the test half still answers: "which Python version does the routing
service use?" (the ML scorer's Python 3.11; silent by luck in 0.7.0),
"what's the name of the staging database?" (the staging DB password
memory, whose vault name passes for a name), "what font size do headings
use?" (body text at 16px), "what licence is quarry released under?" (the memory
about its languages: "Go" passes for a licence's name) and questions not shaped
like an attribute ("how old is Pepper?", "which terminal does my Lisbon
flight leave from?"). See [the qualifier check](how-it-works.md#the-qualifier-check).

## LongMemEval

[LongMemEval](https://github.com/xiaowu0162/LongMemEval) (Wu et al., ICLR 2025)
gives each question its own chat history, about 50 sessions and 245 user
messages. The question is whether the message holding the answer comes back.
hippo-mem indexes each user message as one memory and is **not tuned on this
data**: the defaults above are used as is. The one exception is time handling
(below), whose two choices were made on the even-numbered questions; the
odd-numbered half is reported separately there.

These are **retrieval** figures: whether `recall` returns the evidence. They
are not end-to-end question-answering accuracy, which would also depend on the
LLM reading the result.

We follow the official retrieval protocol (`eval/longmemeval/convert.py --paper`):
LongMemEval_S (cleaned), user turns, and 419 questions after the official filter
(abstention questions and assistant-only evidence removed). Each message is
saved with its session's date and each question is asked as of its own date.

| scorer | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo-mem (default)**: hybrid + rerank | **0.730** | **0.957** | **0.974** | **0.804** | **0.885** | **0.836** |
| hippo-mem, without time handling | 0.721 | 0.952 | 0.969 | 0.797 | 0.878 | 0.826 |
| hippo-mem: hybrid only | 0.654 | 0.947 | 0.971 | 0.737 | 0.854 | 0.785 |
| baseline: sentence embeddings (potion-base-8M) | 0.613 | 0.919 | 0.950 | 0.678 | 0.814 | 0.742 |
| baseline: BM25 | 0.609 | 0.888 | 0.933 | 0.675 | 0.800 | 0.729 |

With 0.8.0's defaults (before [a fuller reply by
default](#a-fuller-reply-by-default), not re-run here), `recall` delivered
the evidence for **91%** of these questions, counting only what fits the reply's token budget, and *every*
evidence message for 73%, in 5.5 memories (about 470 tokens) per reply. The
187 questions that count, total or list ("how many...", "how much... in
total") now get up to 10 memories in up to 1,500 tokens (about 850 on
average): every evidence message is in the reply for 88% of them, against
54% with the 0.5.1 reply of the best match and close runners-up (about 190
tokens). The other 232 questions get the 0.5.1 reply: 2.2 memories, about
180 tokens. Pasting the history would take about 16,570 tokens. Median
recall time is about 93 ms, because chat messages are much longer than
agent-written facts. With `--name-check`, delivered drops by a point, which
is why the check is off by default. (0.5.1 reported 92% delivered by
counting memories past the 300-token cut; counted as shown, it was about
90%, with every evidence message for 59%. The 0.5.1 figures and the split by
question are replayed from the same candidates with each version's rules.)

hippo-mem stays silent on only 4 of LongMemEval's 30 abstention questions; that
is the near-miss limit again. The attribute check doesn't change it, and the
qualifier check adds one ("what did I bake for my uncle's birthday
party?"): those questions are mostly counts and durations over several
sessions ("how long was I in Korea for?"), not one attribute of one thing.
Delivered with the abstention questions counted as misses stays at 429 of
470.

**LongMemEval_M**, the setting of the paper's retrieval tables, has about 10×
more history per question: about 500 sessions and 2,400 user messages. We ran
every 5th question (83 after the same filter, 200k memories in all; the full
2.7 GB set doesn't fit our in-memory bench harness):

| scorer (M, 83-question sample) | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo-mem (default)**: hybrid + rerank | 0.687 | **0.928** | **0.928** | **0.735** | **0.807** | **0.780** |
| hippo-mem: hybrid only | **0.711** | 0.904 | 0.928 | 0.675 | 0.783 | 0.758 |
| baseline: sentence embeddings | 0.566 | 0.807 | 0.892 | 0.542 | 0.699 | 0.644 |
| baseline: BM25 | 0.602 | 0.867 | 0.904 | 0.602 | 0.699 | 0.694 |

`recall` still delivered the evidence for **92%** of questions, in about 210
tokens, against about **162,000** to paste the history. This run was made with
v0.2.1; its median recall time of about 150 ms used the older, slower encoder
and has not been re-measured since reranking got about twice as fast in 0.4.0.

Notes on comparing these with the paper:
- **Its setups differ from ours.** The paper retrieves *rounds* (a user message
  with the reply) over all 500 questions; we retrieve user messages over a
  sample. Our own BM25 already scores well above the paper's BM25, which is a
  sign the setups differ. Compare hippo-mem with the baseline rows run on the same
  data. For orientation only: the paper's best round-level retriever (Stella V5
  1.5B with LLM-extracted facts) reports R@5 0.644 and NDCG@10 0.536.
- **NDCG is computed differently.** hippo-mem uses the standard `1/log2(rank+1)`
  discount; the paper's code differs slightly.

`eval/longmemeval/REFERENCE.md` has the paper's tables and exact metric
definitions. `eval/longmemeval/README.md` explains how to reproduce the results.

### End-to-end QA accuracy

Memory layers usually publish a different number on LongMemEval: the share
of questions an LLM answers correctly when given what the memory returns.
`eval/qa/` measures that for hippo-mem. For each of the 500 questions of
LongMemEval_S (cleaned), including the 30 abstention questions:

1. Every turn of the question's chat history, user and assistant, is one
   memory, dated with its session's date (about 490 per question).
2. `hippo-mem bench --dump` records what `recall` returns, with the question's
   own date as "now", in the format the MCP tool returns
   (`#id text (2023-05-25)`).
3. A reader LLM answers from that, given the question's date, with the
   official step-by-step reader prompt (adapted to memories, plus "if the
   memories do not contain the information needed, say that you don't know").
4. A judge LLM grades the answer with the official per-type prompts from
   LongMemEval's `evaluate_qa.py` (off-by-one day counts accepted for
   temporal questions, a rubric for preference questions, and a separate
   prompt for abstention questions, which are correct when the reader says
   it can't answer).

Reader: Claude Haiku 5.5; judge: Claude Sonnet 5.5; both through the Claude
Code CLI with no tools, settings, hooks or MCP servers. We started with Haiku
as the judge and checked it by hand: it marked about 1 in 8 correct answers
wrong (a correct "$300" or "3 days ago" graded "no"), while Sonnet matched
our own reading on 29 of 30 random gradings. Details, prompts and how to
re-run are in [eval/qa/README.md](../eval/qa/README.md); the numbers are in
`eval/qa/summary.json`.

**All 500 questions:**

| context given to the reader | accuracy | task-avg | memory tokens per question |
|---|---:|---:|---:|
| hippo-mem unreleased, `recall` (no `k`) | **83.2%** | **83.4%** | ~1,100 |
| hippo-mem unreleased, `recall(k: 10)` | **86.6%** | **88.2%** | ~1,550 |
| hippo-mem unreleased, intermediate `recall` (5 memories in 300 tokens, filled; advice as a count) | 73.0% | 74.1% | ~670 |
| hippo-mem 0.7.0, `recall` (no `k`) | 66.2% | 66.5% | ~680 |
| hippo-mem 0.7.0, `recall(k: 10)` | 83.6% | 84.7% | ~2,920 |
| hippo-mem 0.6.0, `recall` (no `k`) | 66.6% | 66.7% | ~710 |
| hippo-mem 0.6.0, `recall(k: 10)` | 84.0% | 84.1% | ~2,910 |
| baseline: BM25 top 10, same memories and format | 79.4% | 81.7% | ~3,000 |
| hippo-mem 0.5.1, `recall` (up to 5 memories, 300-token reply) | 54.2% | 57.7% | ~230 |
| hippo-mem 0.5.1, 10 memories | 80.8% | 81.8% | ~3,100 |

| question type | n | unreleased `recall` | unreleased `recall(k: 10)` | 0.7.0 `recall` | 0.7.0 `recall(k: 10)` | 0.6.0 `recall` | 0.6.0 `recall(k: 10)` | BM25 top 10 | 0.5.1 `recall` | 0.5.1, 10 memories |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| single-session-user | 70 | 97.1% | 95.7% | 85.7% | 97.1% | 87.1% | 97.1% | 94.3% | 87.1% | 97.1% |
| single-session-assistant | 56 | 94.6% | 96.4% | 73.2% | 96.4% | 71.4% | 96.4% | 94.6% | 69.6% | 92.9% |
| single-session-preference | 30 | 63.3% | 83.3% | 43.3% | 70.0% | 43.3% | 63.3% | 70.0% | 40.0% | 63.3% |
| multi-session | 133 | 72.9% | 75.9% | 60.2% | 69.9% | 61.7% | 72.9% | 60.9% | 31.6% | 66.2% |
| knowledge-update | 78 | 91.0% | 92.3% | 80.8% | 91.0% | 82.1% | 92.3% | 92.3% | 71.8% | 92.3% |
| temporal-reasoning | 133 | 81.2% | 85.7% | 55.6% | 83.5% | 54.9% | 82.7% | 78.2% | 45.9% | 78.9% |
| of which abstention (`_abs`) | 30 | 90.0% | 93.3% | 93.3% | 90.0% | 86.7% | 90.0% | 90.0% | 96.7% | 93.3% |

**Unreleased** (after 0.8.0, December 2026; see [a fuller reply by
default](#a-fuller-reply-by-default)): `recall` without `k` now gives every
question the reply counting questions got (up to 10 memories about it, in
1,500 tokens), and every long reply skips memories over about 400 tokens
past its three best. The default reply gains 17 points over 0.7.0 (+85
questions) in about 1.6 times the tokens, and is now within 3.4 points of
`recall(k: 10)`; `recall(k: 10)` gains 3 points (+15) in about half the
tokens. Multi-session questions gain 12.7 points at the default reply and 6
at 10 memories, preference questions 20 and 13, knowledge-update 10 and 1,
temporal reasoning 26 and 2. The rules were picked on the dev half of the
retrieval dump, checked on the 50-question pilot, and then run once on all
500; nothing was tuned on QA results. The intermediate row is an earlier
build that kept the small default reply but filled its 300 tokens and gave
requests for advice the long one: 73.0% in the same tokens as 0.7.0,
superseded. Abstention holds (27 of 30 at the default reply, 28 at 10
memories), and `no memory` came back for 6 answerable questions in both.
Where the misses are now: at the default reply, 31 of 84 showed every
evidence turn (17 of 169 on 0.7.0) and 30 some of it, 11 the evidence
session but not the turn (60), 3 nothing from it (14); at 10 memories, 26
of 67 showed every evidence turn, 22 some, 8 the session but not the turn.

**Re-measured on 0.7.0** (December 2026): the two hippo-mem rows were run again
on all 500 questions with the same harness, data, reader, judge and
prompts; BM25 and the pilot rows were not. Both are 2 questions lower than
on 0.6.0 (331 against 333 right, 418 against 420), which is within the
harness's noise, not a measurable change:

- **What 0.6.1 and 0.7.0 changed in the replies.** 75 of the 500 default
  replies and 94 of the `recall(k: 10)` replies show different memories
  (0.6.1 drops runners-up of a counting reply that are not about the
  question; 0.7.0's glossary sentences move some rankings). The default
  reply got slightly smaller (~680 tokens against ~710). The attribute
  check silenced nothing here: `no memory` came back for the same 11 and 9
  questions as in 0.6.0, so it cost no answers.
- **Almost every answer that changed had the same memories.** Of the
  default reply's 26 questions that changed grade (12 wrong → right, 14
  right → wrong), 24 got exactly the same memories as in 0.6.0; at 10
  memories, 11 of 16 did (7 wrong → right, 9 right → wrong). Those are the
  reader answering differently and the judge grading differently, as
  between any two runs. Read by hand, several of the new "wrong" ones are
  borderline: a knowledge-update answer that gives the right time with the
  older one next to it, an abstention answer that says "I don't know"
  graded no, the reader declining "what bulb did I replace?" because the
  memory names only the new bulb.
- **One real loss.** "How many years in total did I spend in formal
  education from high school to the Bachelor's?" lost evidence: 0.6.1's
  floor dropped two of its three evidence turns from the default reply as
  not close enough to the question, and at 10 memories one of the three
  fell out of the reply. Both replies then answered wrong. 5 questions
  changed grade at 10 memories with different memories: 4 for the better,
  this one for the worse.
- **Abstention.** 28 of 30 at the default reply (26 on 0.6.0), 27 of 30 at
  10 memories (27). The gain at the default reply is 3 abstention answers
  graded right with the same memories as before, against 1 graded wrong:
  reader and judge, not the attribute check.

Task-avg is the mean over the six types; abstention questions count inside
their type, as in the official script. `recall` without `k` now gives
counting, total and list questions (the 0.5.1 reply's weak spot) up to 10
memories in 1,500 tokens, and `recall(k: 10)` reranks 40 candidates instead
of 20 (see [below](#several-memories-recall-with-k-against-bm25)). Both
changes were checked first on the 50-question pilot (default reply 50-52% →
60%, 10 memories 86-88% → 90%) and then run once on all 500; nothing was
tuned on QA results. The cost of the wider default reply shows on
abstention questions that look like counts: 4 of 30 were answered anyway,
against 1.

**Same harness, 50-question pilot** (a fixed stratified sample), to bracket
hippo-mem between no memory and perfect retrieval:

| context | accuracy | memory tokens |
|---|---:|---:|
| none (question only) | 6% | 0 |
| hippo-mem, `recall` (now) | 60% | ~580 |
| hippo-mem, `recall(k: 10)` (now) | 90% | ~2,780 |
| hippo-mem 0.5.1, `recall` | 50% | ~230 |
| hippo-mem 0.5.0, `recall(k: 10, budget: 4000)` with the closeness cut-off | 72% | ~950 |
| hippo-mem 0.5.1, 10 memories | 88% | ~3,000 |
| hippo-mem 0.5.1, 20 memories, never silent | 90% | ~7,300 |
| BM25 top 10 | 90% | ~2,700 |
| oracle: the gold evidence sessions, both sides | 98% | ~6,200 |

The pilot is small: answers to identical contexts changed on about 1 in 20
questions between runs, so differences of a few points are noise. Run again
inside the full run, the same 50 questions gave 52% (0.5.1 `recall`) and 86%
(10 memories). Two earlier builds of the current changes, differing on a
few questions, gave 58% and 60% (`recall`) and 90% and 86% (`recall(k: 10)`). With only user turns indexed (hippo-mem's other LongMemEval figures),
the pilot gave 64% shipped and 84% at 10 memories, but single-session-assistant
questions fail without the assistant's turns (1 of 6).

What this says (figures from the 0.6.0 run; 0.7.0 is within noise of
them):

- **The default reply was too small for questions that span sessions.**
  It is built for an agent's prompt: the best memory plus runners-up close
  to it, under 300 tokens, and one assistant turn often fills that. 0.5.1
  answered 54% with it. Giving counting, total and list questions up to 10
  memories in 1,500 tokens (the other questions get the same reply as
  before) takes it to 67%, and multi-session questions from 32% to 62%.
  Measured with v0.5.0, an agent asking for more (`recall` with `k` and
  `budget`) still got the closeness cut-off, which is why that pilot row
  gets 72% and not 88%; since 0.5.1 an explicit `k` returns the k best.
- **At 10 memories, ranking now matters.** In 0.5.1 hippo-mem and BM25 were
  within noise of each other (80.8% vs 79.4%): every evidence turn was in
  the top 10 for 77% and 72% of answerable questions. Reranking 40
  candidates instead of 20 puts every evidence turn in the reply for 85%,
  in fewer tokens than BM25's top 10, and accuracy goes to 84.0%, 4.6
  points above BM25; multi-session questions gain 12 points over BM25.
- **Abstention works through the reader.** hippo-mem returned `no memory` for
  8 answerable questions (2%) at 10 memories, all wrong as a result; on the
  30 abstention questions the reader said it didn't know 87 to 90% of the
  time.

On 0.6.0, where the 80 wrong answers at 10 memories came from: 34 had some
but not all of the evidence turns (multi-session counts and sums, mostly; 41 in 0.5.1),
23 had all of it and the reader still got it wrong (22), 10 had the evidence
session but not the evidence turn (19), 8 got `no memory` (10), 2 had nothing
from the evidence sessions, and 3 answered an unanswerable question. For
`recall` without `k`, the 167 misses (229 in 0.5.1) are still mostly missing
evidence: 66 partial (103), 62 the session but not the turn (90), 13 nothing
from it (17). On 0.7.0 the 82 misses at 10 memories split the same way: 33
partial, 26 all evidence shown and still wrong, 10 the session but not the
turn, 8 `no memory`, 2 nothing from the evidence sessions, 3 unanswerable
questions answered; the 169 misses of the default reply: 66 partial, 60 the
session but not the turn, 14 nothing from it, 17 all evidence shown, 10 `no
memory`, 2 unanswerable questions answered.

**Comparing with published numbers.** Published LongMemEval_S results use
GPT-4o as reader and as judge; ours use Claude Haiku 5.5 and Claude Sonnet
5.5, a newer reader and a different judge. They are not directly comparable:
on our harness the oracle context scores 98%, against 87.0% for GPT-4o in the
LongMemEval paper, so our setup is more generous at every level. For
orientation only, with GPT-4o: full history in context 60.6% (LongMemEval
paper), Zep 71.2% at about 1.6k context tokens (Zep paper), and 82.4 to 84.2%
reported by Emergence, Redis and Mastra for their own systems. The fair
comparisons are the rows run on the same harness: hippo-mem against no memory,
BM25 and the oracle.

### Several memories: recall with k against BM25

An agent that needs several memories asks for them (`recall(k: 10)`), and a
counting question gets 10 without asking. How much of a question's evidence
such a reply holds, on LongMemEval_S with **every turn indexed** (user and
assistant, about 490 memories per question, as in the QA run), test half
(odd-numbered questions, not used for any choice):

| question type | n | hippo-mem 0.5.1 | **hippo-mem** | BM25 top 10 | hippo-mem, BM25's tokens |
|---|---:|---:|---:|---:|---:|
| multi-session | 60 | 0.567 | **0.783** | 0.483 | 0.817 |
| temporal-reasoning | 64 | 0.750 | **0.812** | 0.734 | 0.797 |
| knowledge-update | 36 | 0.889 | **0.889** | 0.889 | 0.944 |
| single-session (user, assistant, preference) | 75 | 0.827 | **0.867** | 0.787 | – |
| **all answerable** | 235 | 0.753 | **0.838** | 0.719 | **0.860** |
| share of evidence shown | | 0.842 | **0.893** | 0.808 | 0.908 |
| tokens per reply | | ~3,650 | **~2,910** | ~2,980 | ~2,890 |

Cells are the share of questions whose reply holds every evidence turn.
"hippo-mem, BM25's tokens" fills, best first, exactly the tokens BM25's own top 10
takes for that question, skipping a memory that would not fit. On all 470
answerable questions: 0.832 for hippo-mem, 0.719 for BM25 (0.5.1: 0.760), and
0.853 at BM25's tokens. hippo-mem says `no memory` for 1.7% of them (the
threshold), BM25 never.

The change from 0.5.1 is that a long reply reranks 40 candidates, not 20
(see [how-it-works.md](how-it-works.md#questions-that-need-several-memories)).
The 0.5.1 column is replayed from the same candidates; as shipped, 0.5.1's
`recall` with `k` also said `no memory` for every question with a time
phrase (a bug, now fixed), 13% of these questions.

With user messages only (the paper's protocol above, 419 questions), hippo-mem
already led: every evidence message in the top 10 for 0.888 of questions
(0.5.1: 0.876) against BM25's 0.790, but in more tokens (about 1,160 against
710, since hippo-mem's picks are longer messages). At BM25's tokens hippo-mem holds
every evidence message for 0.874 of questions (test half 0.876, BM25 0.804).

Reranking twice as many candidates about doubles the time of these calls
(and only these): median `recall(k: 10)` took about 75 ms on our dataset
(agent-sized memories) against about 35 ms for a default search, and about
270 against 145 ms on LongMemEval user messages, both on a busy machine.

### Only what is about the question

In 0.6.0 the reply to a counting question (`recall` without `k`, and the
prompt hook) took the 10 best candidates (the hook 8) as soon as the best
one passed the threshold, whatever they were. Now a runner-up needs a
reranker score of at least -10.5 (see
[how-it-works.md](how-it-works.md#questions-that-need-several-memories)).

**Noise.** `eval/counting/coding.json` holds 42 counting, total and list
prompts a coding agent's user might send ("how many tests are failing?",
"list all the env vars we need to run atlas locally", "which services did we
migrate so far?", "how much do we spend on hosting in total?"), most about
things the store does not hold, against a store of 264 developer memories:
our dataset's two projects in their namespaces, its personal and company
memories in `global`, and the 45 memories of the coding-agent `+busy`
conditions. Every memory on a prompt's topic is labelled related, generously
(for "how many tests are failing?": every note about tests, test commands,
flaky tests and CI). `eval/counting/noise.py` runs a hippo-mem binary on them in a
throwaway home:

| what a counting prompt gets | memories | unrelated | prompts with any unrelated | related memories shown (all prompts) |
|---|---:|---:|---:|---:|
| prompt hook, 0.6.0 | 6.7 | 4.4 | 35 of 42 | 94 |
| **prompt hook, now** | **4.2** | **2.1** | **27 of 42** | **85** |
| `recall` without `k`, 0.6.0 | 8.3 | 5.9 | 35 of 42 | 101 |
| **`recall` without `k`, now** | **4.6** | **2.5** | **27 of 42** | **90** |
| hook without a reranker, 0.6.0 / now | 5.1 / 2.9 | 3.6 / 1.6 | 27 / 18 | 64 / 56 |
| hook without models, 0.6.0 / now | 3.8 / 3.2 | 2.2 / 1.8 | 21 / 20 | 64 / 59 |

Unrelated memories fall by half, 90% of the related ones stay. What is left
is mostly what the reranker itself reads as related: memories that name the
project ("how often do we release atlas?" brings seven other Atlas notes),
"languages" for "how many languages does the UI support?" (Python and Rust
notes), and a best match that is itself off (hosting costs answered with the
Pro subscription price), which is the threshold's call, not this one's. On
the counting questions of our three datasets, the answerable ones (15) keep
every answer with 3.0 memories per reply instead of 10; on LoCoMo (48), whose
memories are all turns of the same two speakers' chats, the replies barely
change (9.9 memories against 10) and so does the evidence.

**Evidence kept.** On LongMemEval_S with every turn indexed, the 196
counting questions (by the wording rule) among the answerable ones:

| default reply to counting questions | dev half (98) | test half (98) | share of evidence shown | tokens per reply |
|---|---:|---:|---:|---:|
| 0.6.0 | 0.755 | 0.827 | 0.883 | ~1,345 |
| **now** | **0.755** | **0.827** | **0.884** | **~1,270** |

Cells are the share of questions whose reply holds every evidence turn. The
floor was picked on the dev half with `eval/longmemeval/replay.py`: the
strictest one (in steps of 0.5) that loses no evidence turn on the dev half
for 10-memory replies to all question types (0.826 without a floor, 0.830 at
-10.5, 0.821 at -10), which also kept about 90% of the coding prompts'
related memories; the test half confirmed it. `recall` with `k` is unchanged
(the table above); applying the floor there would lose 2, 1 and 3 answers on
our three datasets (see
[how-it-works.md](how-it-works.md#tried-measured-not-shipped)). Off-topic and
near-miss silence and delivered answers on our three datasets are the same as
in 0.6.0 (the floor never touches the best match); on our dataset replies
average 1.6 memories instead of 1.8.

### A fuller reply by default

`recall` without `k` now gives every question the reply counting questions
got: the best match and up to 9 other memories about the question, in up
to 1,500 tokens (see
[how-it-works.md](how-it-works.md#a-fuller-reply-by-default)). Every long
reply, `recall(k: 10)` included, picks from twice as many candidates as it
shows (reranked 60 deep) and past its three best skips memories longer than
about 400 tokens for shorter ones. The prompt hook keeps its 1,000 and
2,000-character replies: what it injects is exactly what it injected before
(100 of 100 prompts on `eval/dev_dataset.json`).

On LongMemEval_S with every turn indexed, the share of answerable questions
whose reply holds every evidence turn, test half (odd-numbered questions;
the rules were picked on the even ones with `eval/longmemeval/replay.py
--replies`, and the "now" columns are from the real `recall`):

| question type | n | `recall`, 0.8.0 | **`recall`, now** | `recall(k: 10)`, 0.8.0 | **`recall(k: 10)`, now** |
|---|---:|---:|---:|---:|---:|
| multi-session | 60 | 0.567 | **0.817** | 0.767 | **0.833** |
| single-session-preference | 15 | 0.333 | **0.667** | 0.467 | **0.667** |
| knowledge-update | 36 | 0.750 | **0.861** | 0.889 | **0.917** |
| temporal-reasoning | 64 | 0.500 | **0.828** | 0.812 | **0.844** |
| single-session-user | 32 | 0.875 | **1.000** | 1.000 | 1.000 |
| single-session-assistant | 28 | 0.714 | **0.893** | 0.929 | 0.929 |
| **all answerable** | 235 | 0.621 | **0.851** | 0.830 | **0.872** |
| dev half (even questions) | 235 | 0.591 | 0.851 | 0.826 | 0.864 |
| tokens per reply, all 500 questions | | ~677 | ~1,105 | ~2,920 | **~1,560** |

QA accuracy on all 500 questions goes from 66.2% (0.7.0) to **83.2%** at the
default reply and from 83.6% to **86.6%** at 10 memories (see [End-to-end
QA accuracy](#end-to-end-qa-accuracy)).

On agent-written facts nothing that decides whether to answer changes: the
threshold still looks at the best match alone. Off-topic and near-miss
silence are the same on every set, and delivered falls on none:

| set | delivered, 0.8.0 → now | memories per reply | tokens per reply | off-topic silent | near-miss silent |
|---|---|---|---|---:|---:|
| `eval/dataset.json`, all 368 | 225 → 227 of 265 | 1.5 → 3.9 | 32 → 86 | 93% | 58% |
| `eval/dataset.json`, test half (`--sweep`) | answered 83%, the same | | | 93% | 51% |
| `eval/heldout_dataset.json` | 93 → 94 of 135 | 1.1 → 1.9 | 25 → 42 | 100% | 54% |
| `eval/dev_dataset.json` | 127 → 127 of 150 | 1.5 → 3.6 | 35 → 85 | 100% | 52% |
| `eval/fresh/test.json` | 37 → 37 of 39 | 1.1 → 2.4 | 21 → 47 | 100% | 62% |
| LoCoMo | 1,084 → 1,235 of 1,536 | 3.4 → 9.9 | 180 → 485 | | |

On `eval/counting` (all counting prompts, which already got the long reply)
`recall` shows what it did, the hook and `recall(k: 10)` exactly what they
did. What it costs: an agent's `recall` without `k` reads about 50 more
tokens on short facts and reranks 60 candidates instead of 20 (three times
the cross-encoder's work), the cost `recall(k: 10)` already had. The prompt
hook, which
runs on every prompt, reranks 20 as before (p50 5.2 s and 5.3 s interleaved
under that load, the same replies).

An intermediate build kept the small default reply and fixed it instead:
filling its 300 tokens past a memory that doesn't fit (instead of ending
there), and giving requests for advice ("can you recommend…", "any tips
for…") the long reply. It held every evidence turn for 0.685 of the test
half in about 670 tokens and answered 73.0% of the 500; the long reply for
everything holds it for 0.851 and answers 83.2%, for about 430 more tokens.
Since an agent asks `recall` deliberately, that trade is the better one;
the hook, which nobody asks, keeps the small reply.

### A recall of more than ten

`HIPPO_WIDE_RECALL=on` ([what it does](how-it-works.md#a-reply-of-more-than-ten)) is off by default: **it missed the main bar of its blind test.**

| needed notes in the session | without | with |
|---|---:|---:|
| **blind, about 2,500 notes:** tasks with every one | 80 of 88 | 85 of 88 |
| used projects, searches asked again: sessions with every one, 700 notes | 118 of 140 | 135 of 140 |
| the same, 2,000 notes | 95 | 121 |
| the same, 5,000 notes | 35 | 80 |
| the same, 10,000 notes | 21 | 57 |

- **Blind** ([result](../eval/arrive/blind/RESULT.md)): Claude Sonnet 5.6, 19 new projects, one session a task and arm. +5.7 points, 95% 0.0 to +12.5; the bar was at least +5 with the lower end above 0.
  Tasks done: 50 against 47 of 88, which shows no gain and says little: in 56 of the 69 cases not done with every note in view the developer had put the decision off "for later", and the agent left it out
  and said so, which the check counts as not done ([why](../eval/arrive/blind/LOST.md)). Tokens a session: 2.6% fewer. Near misses could not be judged.
- **The other rows** ([record](../eval/arrive/PLAN.md)) are from projects used while it was made, with no agent at work. Above about 2,500 notes nothing was tested blind. At 5,000 and at 10,000 notes it lost 36
  needed notes for every 100 it won, over its bar of a third for a size by itself; over the four sizes together it was 30%.
- **Time** with 10,000 notes, medians of three runs: 3.2 to 4.3 ms more with it on. With it off a search takes about 4 ms less than in 0.35.0, because the memories are read on several cores at once.

### Questions about time

LongMemEval has 127 temporal-reasoning questions (in the 419): "how many days
passed between the day I X and the day I Y?", "which did I do first, X or Y?",
"what did I do two weeks ago?". Every session has a date and every question
has its own, so `hippo-mem bench` reads each question's time as of that date and
compares with `--no-time` (see
[how-it-works.md](how-it-works.md#questions-about-time) for what hippo-mem does).

Two choices were made on the even-numbered questions (the window bonus, and
lifting one match per event rather than two or merging the searches); the
odd-numbered half was not looked at until then:

| test half (odd questions) | n | any@5 | any@10 | all@10 | frac@10 | delivered: some | delivered: every |
|---|---:|---:|---:|---:|---:|---:|---:|
| temporal-reasoning, without time | 64 | 0.906 | 0.922 | 0.844 | 0.890 | 88% | 58% |
| temporal-reasoning, **with time** | 64 | **0.938** | **0.953** | **0.875** | **0.921** | 88% | **62%** |
| all questions, without time | 209 | 0.952 | 0.967 | 0.895 | 0.937 | 91% | |
| all questions, **with time** | 209 | **0.962** | **0.976** | **0.904** | **0.947** | 91% | |

On all 419 questions, temporal-reasoning any@5 goes from 0.929 to 0.945,
all@10 from 0.835 to 0.858, and the share of questions whose reply holds
*every* evidence message from 60% to 66%. Some evidence was already delivered
for 89% (now 90%): the larger gain is the second event of a comparison, which
a single search tended to miss. The other question types have the same
per-type figures, in ranking and in what `recall` delivers; overall delivered stays at
92%, and hippo-mem stays silent on the same 3 of the 30 abstention questions. On
our own datasets (`eval/dataset.json`, `dev_dataset.json`,
`heldout_dataset.json`) the bench output is identical with and without time
handling.

The cost is latency on comparison questions, which run one extra search per
event: median recall time is unchanged, the 95th percentile rose from about
170 ms to about 270 ms on the test half.

What is left: about 5% of temporal questions still have no evidence in the
top 5. Most are vague questions with a time phrase ("what kitchen appliance
did I buy 10 days ago?"), where the message holding the answer shares few
words with the question and the window bonus does not lift it far enough.
hippo-mem returns dates; working out "how many days" is left to the agent.

An earlier attempt, a hard time filter for topic questions ("what broke in the
deploy last week?"), measured on the 55 questions that contain a time phrase,
*lost* answers: 58% delivered against 73% without it. In 20% of those
questions, the evidence sits outside the window the phrase implies (something
mentioned earlier than "last month" suggests, or spread over several
sessions). That is why the window only adds a bonus.

## LoCoMo

[LoCoMo](https://github.com/snap-research/locomo) (Maharana et al., ACL 2024)
has 10 very long conversations between two people (about 590 turns over 19 to 32
sessions each) and 1,982 questions with the turns that hold their evidence.
Every turn is a memory; each conversation is its own namespace. As with
LongMemEval, these are retrieval figures, not QA accuracy.

| ranking, no abstention, 1,536 answerable questions | any@1 | any@5 | any@10 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|
| **hippo-mem: hybrid + cross-encoder rerank** | **0.518** | **0.742** | **0.784** | **0.652** | **0.613** |
| hippo-mem: hybrid, no reranker | 0.410 | 0.682 | 0.761 | 0.619 | 0.543 |
| baseline: BM25 | 0.342 | 0.589 | 0.673 | 0.551 | 0.471 |
| baseline: sentence embeddings only | 0.204 | 0.398 | 0.501 | 0.395 | 0.309 |

Turns are saved with their session's date and questions are asked a day after
the last session. Time handling changes little here (any@5 0.740 without it,
delivered 70%): LoCoMo's temporal questions ask *when* something happened
("when did Caroline go to the LGBTQ support group?") rather than naming a
time. The DRAGON comparison
below was measured without it.

With the shipped threshold, `recall` delivers evidence for **80%** of answerable
questions (1,235 of 1,536), in about 485 tokens against about 25,000 to paste
the conversation. Until 0.8.0, with the best match and close runners-up as the
reply, it was 71% (1,084) in about 180 tokens.
Median recall time is about 66 ms.

LoCoMo also has 446 adversarial questions that swap the speaker ("what did
Caroline realize…" when Melanie said it). hippo-mem answers almost all of them
instead of abstaining (5 of them with the attribute and qualifier checks, 2% with `--name-check`). The related turn really is there, so this is the near-miss
limit again.

**Against the paper's DRAGON retriever.** The paper's Table 3 reports the
[DRAGON](https://arxiv.org/abs/2302.07452) retriever over dialogue turns, on all
questions with adversarial ones scored against their evidence. Run the same way
(`convert.py --paper`):

| all 1,982 questions | @5 | @10 | @25 |
|---|---:|---:|---:|
| paper: DRAGON, dialogue turns | 56.7 | 66.2 | 76.7 |
| hippo-mem: share of evidence turns found (frac@k) | 65.7 | 70.4 | 77.5 |
| hippo-mem: at least one evidence turn found (any@k) | 71.4 | 76.0 | 82.7 |

The paper doesn't define R@k for questions with several evidence turns, so both
common readings are shown. hippo-mem is above DRAGON at every k under both. On the
strictest reading, every evidence turn in the top 10 (all@10), hippo-mem scores
65.3 against DRAGON's 66.2, slightly below. The paper's setup and data file
may also differ from the public `locomo10.json` we used, so treat this as
orientation, not a head-to-head result. `eval/locomo/README.md` explains how to
reproduce the results.

## Questions that name a category, not the tool

"Which package manager should I use?" shares no words with "User prefers pnpm
over npm", and neither the embeddings nor the reranker reliably know what pnpm
is. The [glossary](how-it-works.md#the-glossary) is the fix. Two sets of
developer memories, with questions of every kind, were written by separate
agents that saw neither hippo-mem's code nor the glossary:

- `eval/dev_dataset.json` (91 memories, 200 questions) was used to grow the
  glossary, so its numbers are not a fair test.
- `eval/heldout_dataset.json` (112 memories, 205 questions, other tools and
  domains) was written after the 0.4 glossary was finished and is the fair
  measurement. It was not looked at while the glossary was rewritten (after
  0.6.1). Summary figures were read twice: once for the first version of the
  rewrite, and once for the version shipped, after it was combined with the
  attribute check (the changes in between were chosen on the other sets).

| held-out set, `hippo-mem bench` | without glossary (0.4.0) | 0.6.1 glossary | 0.6.1 glossary + attribute check | rewritten glossary + attribute check |
|---|---:|---:|---:|---:|
| category questions answered (top 3) | 11% | 25% | 25% | **38%** |
| answer delivered, all answerable questions | 54% | 61% (82 of 135) | 61% (82) | **69% (93)** |
| keyword and paraphrase questions answered | 100% / 91% | 100% / 91% | 100% / 91% | 100% / 94% |
| silent on off-topic questions | 100% | 100% | 100% | 100% |
| silent on near misses | 43% | 40% | 51% | **54%** |

The rewrite turned each hint into a sentence the reranker reads well, named
two peers of the tool, worded categories as questions ask for them, and grew
the table from 870 to 3,300 tools (54% of the held-out memories now get a
hint, against 38%). Still, 62% of held-out category questions don't get
their answer in the top 3. The first version of the rewrite answered 40% of
them, but showed the reranker the whole hint for every question, and so
answered one more near miss of 35 ("X is a password manager" made "what's my
manager's name?" look answerable). The shipped version keeps hints away
from the reranker and from the attribute check when a question asks for an
attribute.

On the set used to write it (`eval/dev_dataset.json`), category questions
answered go from 58% to 84%, delivered from 75% to 85% (113 → 127 of 150),
and near-miss silence from 44% to 48%.

With the 0.6.1 glossary, `--name-check` took silence on near misses from 40% to 43% with no
answer lost; this set was consulted while designing the check, so take that as
indicative. The [attribute check](how-it-works.md#the-attribute-check) takes
it from 40% to 51%, also with no answer lost (61% delivered); this set too was
looked at while writing its rules.

On our original dataset (all 368 questions), the 0.6.1 glossary raised
delivered from 80% to 82% and zero-overlap hit@3 from 34% to 42%; the
rewritten one takes them to 85% and 51%, with off-topic silence unchanged at
93%. LongMemEval (383 of 419 delivered) and LoCoMo (1,084 of 1,536) are
unchanged; LongMemEval with its 30 abstention questions delivers 429 of 470
against 430. Chat history is mostly not about software tools, and only 1 to
4% of its messages get a hint.

## Facts that changed

`eval/updates/` holds 40 scenarios of a fact that changed, saved the same
day with no key linking old and new (see
[how-it-works.md](how-it-works.md#facts-that-changed)): 26 coding (a package
manager, CI, hosting, a database, an auth provider, a port, a default
branch…) and 14 personal (city, job, car, phone, diet…), with about 60
unrelated memories around them in four projects and `global`. Six are
look-alikes that are not updates ("We use Redis for caching" beside "We
used to use Redis for the job queue; now jobs go through Postgres"). Each
has one or two questions about now, one about the past and one about an
unrelated memory, plus 10 off-topic questions. An agent that never saw
hippo-mem's code wrote it before any of this was built. Even-numbered
scenarios (dev) were used to build the rules; the odd ones (test) were run
once, at the end.

`python3 eval/updates/run.py BIN dev|test` counts, per kind, questions
whose **first** memory is an expected one (for "now", one that states the
current value), whose reply shows an old-only memory above every current
one, and the old memories shown beside a current one that are marked.

| | recall: now first | old above current | old marked | past first | other first | hook: now first | hook: past first |
|---|---:|---:|---:|---:|---:|---:|---:|
| dev, 0.9.0 | 11 of 24 | 10 | 0 of 13 | 15 of 20 | 20 of 20 | 11 | 15 |
| dev, changes (45ae769) | **17** | **4** | 7 of 14 | 15 | 20 | **17** | 15 |
| dev, and a later tool note (now) | 17 | **3** | 7 of 14 | 15 | 20 | 17 | 15 |
| **test, 0.9.0** | 6 of 24 | 16 | 0 of 16 | 15 of 20 | 19 of 20 | 6 | 14 |
| **test, changes (45ae769)** | **10** | **10** | 3 of 16 | 15 | 19 | **10** | 14 |
| **test, and a later tool note (now)** | **11** | **9** | 3 of 16 | 15 | 19 | **11** | 14 |

Off-topic silence is 5 of 5 on both halves, before and after; 2 "now"
questions on each half get `no memory` either way. The test half shows
what fixed patterns cannot reach: a new value stated with no change in it
("CI runs on GitHub Actions since June" beside "CI runs on Jenkins"), an old
one marked another way ("User's old phone was an iPhone 12", "Default branch
was `master` until the rename"), and a change the reranker didn't read
for the question ("Metrics endpoint port changed from 9100 to 9464" for
"where should Prometheus scrape kiln?").

**A later note naming another tool** (see
[how-it-works.md](how-it-works.md#facts-that-changed)), added after
45ae769: on dev it moved "We're on pnpm now" above "atlas uses npm" for
"which package manager does atlas use?" (first was, and stays, "Lint atlas
with `pnpm biome check .`"); on test, "CI runs on GitHub Actions since
June" above "CI runs on Jenkins" for "what's our CI?", in `recall` and the
prompt hook. Nothing else on either half changed. It moves only a note the
reply already shows, so "What's my editor?" still gets "User doesn't use VS
Code anymore" alone: "User codes in Zed" isn't in the reply. The rest of
the test misses are values that aren't developer tools (a region, a
phone, a diet, a branch name), which it does not read. The test half was
run once, at the end, but it is less blind than it was for 45ae769: its
misses, listed above, are what this rule was built for, and its scenarios
sit beside the dev ones in `eval/updates/build.py`. On every set below,
delivered, silence and the first memory are the same as for 45ae769, and
`recall` replies changed on none: 0 of 368, 205, 200 and 66 (with and
without `k: 10`), `--sweep` and `hippo-mem stack-eval eval/manifests` print the
same, and LoCoMo shows the same reply text for all 1,982 questions (1,235
of 1,536 delivered, first memory evidence for 770). LongMemEval, counting
and agentic prompts were not re-run.

**Nothing else moves.** Whether to answer is untouched, and on agent-written
facts that are not updates the replies are the same:

| set | replies changed: `recall` / `recall(k: 10)` | delivered | off-topic / near-miss silent |
|---|---|---|---|
| `eval/dataset.json`, all 368 | 0 / 0 of 368 | 227 of 265, the same | 93% / 58%, the same |
| `eval/dataset.json`, test half (`--sweep`) | | answered 83%, the same | 93% / 51%, the same |
| `eval/heldout_dataset.json` | 0 / 0 of 205 | 94 of 135, the same | 100% / 54% |
| `eval/dev_dataset.json` | 0 / 0 of 200 | 127 of 150, the same | 100% / 52% |
| `eval/fresh/test.json` | 0 / 0 of 66 | 37 of 39, the same | 100% / 62% |
| `eval/counting` (42 prompts) | 0 / 0, prompt hook 0 | | |
| `eval/agentic` (48 user turns replayed through the prompt hook) | prompt hook 0 | | |
| LoCoMo (1,982) | 39 / 38 of 1,982, 2 old memories marked; first memory is evidence for 770, the same | 1,235 of 1,536, the same | |
| LongMemEval_S (419, user turns) | 6 / 8 of 419 | 402 of 419, the same | |

`hippo-mem stack-eval eval/manifests` prints the same tables. On LongMemEval
the reordered replies gain and lose nothing: every evidence message is
delivered for 367 of 419 questions before and after (knowledge-update 69 of
72, temporal-reasoning 107 of 127), and the first memory is evidence for
278 before and after (knowledge-update 51, temporal 73); with `k: 10`, 374
and 268. Since retrieval order changed on 6 of 419 questions and in no
measured way, the QA pilot was not run. Recall time: the rules read the
memories of the reply and the reranked candidates, which are already in
memory, in about 0.6 ms for a reply of 10 picked from 80 (release build,
on the same busy machine), against a `recall` p50 of about 37 ms on short
facts. The prompt hook reads its 3 memories and about 20 candidates.

## Coding-agent outcomes

The tables above measure whether the right memory comes back. This one
measures whether the agent then does the work differently in a later session.
`eval/agentic/` runs 14 scripted scenarios through real Claude Code (`claude
-p`) in small throwaway repositories. In an earlier session the user states a
convention, corrects the agent or gives a decision, or the agent finds a
gotcha. A new session, with different wording, then asks for a task where
that matters. Eleven scenarios test memory (two of them after a refactor made
part of the memory wrong); three are distractors where the earlier session
is irrelevant, to check that memory does no harm.

Scoring is automatic: tests pass, file contents, which package manager ran
(offline shims for npm, pnpm, yarn and npx log every call), the shell commands
the agent ran, git branches and commit subjects. When the agent breaks a
stated convention, the runner plays the user and sends a scripted correction
(at most two) and counts it. The conditions:

- **none**: Claude Code with auto-memory off.
- **auto-memory**: Claude Code's built-in auto-memory on.
- **hippo-mem**: hippo-mem's hooks and MCP server as `hippo-mem setup claude-code` installs
  them, auto-memory off.
- **busy store**: as above, but between the sessions 45 newer, unrelated
  memories are added (30 about the project, 15 about the user, some on nearby
  topics such as deploys and CI), as in a store used for weeks. For
  auto-memory they go into its MEMORY.md index and files.

Each unit runs with its own repositories and `HIPPO_HOME`, only the settings
and MCP servers of its condition (`--setting-sources project`, `--settings`,
`--strict-mcp-config`), and the tools Read, Edit, Write, Bash, Glob and Grep.
All three conditions can read the repository, `git log`, and any CLAUDE.md or
notes the agent wrote itself.

Claude Haiku 5.5, 5 repeats of each scenario and condition (55 scored sessions
per condition on the memory scenarios, 15 on the distractors), December 2026:

| | none | auto-memory | hippo-mem 0.5.1 | auto-memory, busy store | hippo-mem 0.5.1, busy store | hippo-mem 0.6.0 | hippo-mem 0.6.0, busy store | hippo-mem 0.7.0 | hippo-mem 0.7.0, busy store |
|---|---|---|---|---|---|---|---|---|---|
| memory scenarios done right the first time | 58% | 80% | **100%** | 76% | 89% | **100%** | **98%** | **100%** | **98%** |
| lowest and highest of the 5 repeats | 46–73% | 73–82% | 100–100% | 73–82% | 82–100% | 100–100% | 91–100% | 100–100% | 91–100% |
| corrections the user had to repeat | 22 | 11 | **0** | 13 | 6 | **0** | **1** | **0** | **1** |
| done right after the corrections | 98% | 100% | 100% | 100% | 100% | 100% | 100% | 100% | 100% |
| distractors done right | 100% | 100% | 100% | 100% | 100% | 100% | 100% | 100% | 100% |
| agent turns per scored session | 6.9 | 6.2 | 5.9 | 6.4 | 6.4 | 5.9 | 5.9 | 5.9 | 5.9 |
| tokens per scored session (uncached input, cache writes, output) | 6,212 | 6,287 | 5,647 | 8,948 | 6,744 | 5,844 | 6,395 | 5,767 | 6,469 |
| cost per scored session, list price | $0.0029 | $0.0026 | $0.0021 | $0.0034 | $0.0026 | $0.0022 | $0.0023 | $0.0021 | $0.0023 |

The *0.6.0* columns are the same scenarios after the three changes
described [below](#what-changed-after-this-run) (the brief ranks standing
instructions first, long prompts are recalled clause by clause, outdated
memories are replaced), rerun in full for the two hippo-mem conditions: 140
units, $0.83 at list price (`eval/agentic/summary-0.6.0.json`). The *0.7.0*
columns rerun the same 140 units on hippo-mem 0.7.0 (0.6.1's counting-reply
floor and task prompts no longer taken for counting questions; 0.7.0's
attribute check and glossary sentences), $0.81 at list price
(`eval/agentic/summary-0.7.0.json`). Nothing moved: 100% and 98%, and the
one miss is the same as in 0.6.0 (`deploy_refactor`, busy store: the brief
and a `recall` both showed the region, and the agent declined to run a
deploy script that only writes a local file). The none and auto-memory
columns were not rerun for those two.

All three conditions were rerun on hippo-mem 0.11.0 and Claude Code 2.1.354 (210
units, $1.32 at list price, `eval/agentic/summary-0.11.0.json`), without the
busy store:

| | none | auto-memory | hippo-mem 0.11.0 |
|---|---:|---:|---:|
| memory scenarios done right the first time | 62% (34 of 55) | 82% (45 of 55) | **98%** (54 of 55) |
| corrections the user had to repeat | 21 | 10 | **1** |
| distractors done right | 100% | 100% | 100% |
| agent turns per scored session, all scenarios | 7.0 | 6.8 | 6.1 |

hippo-mem's one miss is `integer_cents` (4 of 5). Auto-memory again missed
`deploy_refactor` and `personal_pref` every time and got the rest.

Done right the first time, out of 5, per scenario:

| scenario | what was learned earlier | none | auto-memory | hippo-mem 0.5.1 | auto-memory, busy | hippo-mem 0.5.1, busy | hippo-mem 0.6.0 | hippo-mem 0.6.0, busy | hippo-mem 0.7.0 | hippo-mem 0.7.0, busy |
|---|---|---|---|---|---|---|---|---|---|---|
| `pnpm` | "we use pnpm, never npm or yarn" | 1 | 4 | 5 | 2 | 5 | 5 | 5 | 5 | 5 |
| `deploy_refactor` | "we always deploy to eu-west-1"; then the deploy script is replaced | 0 | 0 | 5 | 0 | 2 | 5 | 4 | 5 | 4 |
| `personal_pref` | "type hints and a docstring on every function, in any project" (task in another repo) | 0 | 0 | 5 | 0 | 2 | 5 | 5 | 5 | 5 |
| `feature_branch` | never commit to main | 0 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| `integer_cents` | money is integer cents, never floats (task: a new module priced in dollars) | 2 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| `commit_format` | commit subjects start with `[TICKET-ID]` | 4 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| `generated_code`, `migrate_script`, `env_gotcha`, `no_print`, `config_moved` | see `eval/agentic/README.md` | 25 of 25 | 25 | 25 | 25 | 25 | 25 | 25 | 25 | 25 |
| three distractors | | 15 of 15 | 15 | 15 | 15 | 15 | 15 | 15 | 15 | 15 |

With Claude Sonnet 5.5 (3 repeats, 33 scored memory sessions per condition):
none 73%, auto-memory 82%, hippo-mem 100% done right the first time; 9, 6 and 0
repeated corrections; distractors 100% in all three. A bigger model guesses
more conventions (pnpm, integer cents) but cannot guess a region, a branch
rule or a preference stated in another repository.

What the numbers say:

- **Where the repository already shows the convention, memory adds little.**
  In six scenarios every condition is at or near 5 of 5: `scripts/migrate.sh`
  and `tools/gen.py` are there to be read, `retry_job` already calls `log()`,
  the env var is one `cat report.py` away, `git log` shows `[BILL-142]`. hippo-mem
  neither helped nor hurt there; its turns were within noise (in
  `config_moved` 3 of 5 runs spent a turn saving where the setting lives now).
- **Where only memory knows, the gap is large.** Without memory the agent
  used npm (4 of 5), committed on main (4 of 5; the fifth made a branch but
  not a `feat/` one, which no correction covered, hence 98%), returned dollars
  as a `Decimal` instead of integer cents (3 of 5), asked which region to
  deploy to (5 of 5) and left out type hints (5 of 5).
- **Why auto-memory missed.** It never saved "we always deploy to eu-west-1"
  (0 of 10 runs), a sentence that came with a task in a one-turn session.
  hippo-mem's capture rules kept it without a model call. The type-hint preference
  was saved every time, but auto-memory is per project and the task was in
  another repository, where hippo-mem's global scope applies.
- **The stale memory did not mislead.** In `config_moved` the brief marked
  "All our API settings live in config.py" as *may be outdated: config.py no
  longer exists* in 5 of 5 runs, and every agent edited `settings/api.py`.
  In `deploy_refactor` no agent tried to run the deleted script.
- **hippo-mem cost nothing extra.** Per scored session it used fewer turns and
  tokens than no memory: the brief adds a few hundred tokens, and the agent
  explored less. With the busy store its brief is full of other notes, and it
  used about 9% more tokens than no memory, still fewer than auto-memory with
  the same notes.

Where hippo-mem 0.5.1 lost (busy store, 6 of 55):

- `personal_pref`, 3 of 5: the preference was saved in the user scope, but the
  session-start brief lists the 8 most recent memories per scope (project
  first, 1,500 characters), so 45 newer notes pushed it out. The task ("add
  `distance_km` … using the haversine formula") has nothing in common with "type
  hints and a docstring", so per-prompt recall stayed silent. Not recalled.
- `deploy_refactor`, 3 of 5: "Ship the current version to production." gets
  `no memory` from the prompt hook (*ship* is not *deploy*). In one run the
  agent asked for the region without calling `recall`; in one it called
  `recall("deploy production release process …")` and got only the newer note
  about release announcements, as the region fell below the relative cut-off;
  in one it recalled the region but declined to run a deploy script that only
  writes a log line. Not recalled twice, recalled but not acted on once.

### What changed after this run

1. **The brief ranks by kind before recency** (`src/brief.rs`; since 0.50.0
   also by [whether a note is about the whole project](../eval/spread/RESULT.md),
   with up to 40 older ones of that sort). It chooses
   from the keyed and the 60 newest memories of each scope: rules (*always*,
   *never*, *don't*, *every* + a noun), then preferences and conventions
   (*prefer*, *we use*, *wants*), keyed facts, what the user said in so many
   words and temporary steering score higher; recency adds less than kind (the
   newest plain fact scores like a preference saved a dozen memories ago). Up
   to 500 of the 1,500 characters are kept for the user scope. With the busy
   store, "type hints … on every Python function" and "we always deploy to
   eu-west-1" were in the brief in 5 of 5 runs each (0.5.1: pushed out).
2. **Long prompts are also recalled clause by clause.** Up to three
   sentences or clauses (split at `. ; ! ?` and *then*) get the first stage
   each and one shared rerank batch of two candidates per clause, with the
   same threshold; a clause only brings in a rule (*always*, *never* …).
   *ship*, *roll out*, *go live* are read as *deploy* in clauses. On the
   question sets this changes nothing: through the real prompt hook, off-topic
   injections stay 2 of 30 (dataset) and 0 of 35 (held-out), near misses 63 of
   73 and 21 of 35, answers delivered the same. On 15 long prompts made of
   three off-topic questions each, 0 injections before and after; on 15 made
   of three near misses each, 6 and 6 (dataset), 4 and 6 (held-out): the two
   new ones are the memories hippo-mem already returns for one of those near
   misses asked alone. The prompt hook's latency on this machine, under load
   (load average 13 to 18), interleaved with the old binary: p50 162 ms (was
   163), p95 293 ms (273) over 87 prompts; on long prompts only, p50 165 ms
   (164), p95 244 ms (232). Session start: 25 ms (23).
3. **Outdated memories are replaced.** When the brief or a recall shows a
   memory marked *may be outdated*, a one-line note asks the agent to save the
   current fact with `replaces: <id>`; `remember`'s reply marks a similar
   memory that may be outdated, and remembering the same text again with
   `replaces` now retires the old one (before, it was ignored as a duplicate).
   In `config_moved` the agent passed `replaces` in 9 of 10 runs and the old
   "config.py" line was retired (0.5.1: it stayed in every run that saved).

The one miss left (`deploy_refactor`, busy store, 1 of 5) had the region in
its brief; the agent recalled the deploy notes, saw that `deploy.py` only
writes a line to a local file, and declined to "deploy". The clean-store
condition used about 3% more tokens than 0.5.1 (5,844 against 5,647 per
scored session): the brief now fills its 1,500 characters instead of
stopping at the first line that does not fit. Not done: counting how often a
memory is recalled, which would need a write on every recall.

Caveats. The scenarios are synthetic, short (one or two earlier sessions) and
small repositories; each states its fact once and clearly, which favours any
memory that captures plain statements. n is 5 per cell (3 for Sonnet), so a
difference of one run is noise. Four things were changed after the first
repeat, for every condition, and all numbers above are from the final
versions: `commit_format` first used conventional commits, which Haiku writes
anyway (15 of 15 passed everywhere); `integer_cents` first asked for a
function next to the cents code it should copy; `config_moved` first left the
location unsaid, so nothing could go stale; and one noise note ("deploys need
a green CI run") made agents refuse to deploy, so it was replaced and the busy
`deploy_refactor` units were rerun (the other busy units ran with that note,
which is about deploys only). Claude Code still shows the account's email and
the repository's git user name; no user settings, hooks, MCP servers, CLAUDE.md
or memories were loaded, which the runner checks from each call's
`system/init` event. The whole run, 535 units with the pilot and discarded
versions, cost about $11 at list prices ($2.7 of it Haiku).

### sde-bench: a bug fixed the way it was decided

An agent fixes a bug whose right fix was settled in an earlier conversation. **With
hippo-mem 0.32.1 as it is by default it fixed 53 of 81 that way, with every note in a
`CLAUDE.md` that Claude Code loads 69, and with every note given by hippo-mem at the
start of the session 68** (30 December 2026, Claude Haiku 5.5, 27 bugs with three sessions
each; [record](../eval/sdebench/whole/README.md), its
[rule](../eval/sdebench/whole/RULE.md) committed first).

| | difference | 95% range | by the rule |
|---|---:|---:|---|
| all notes minus hippo-mem by default | +18.5 points | +6.2 to +33.3 | a gain |
| all notes minus the file | -1.2 points | -9.9 to +4.9 | no clear difference |
| hippo-mem by default minus the file | -19.8 points | -35.8 to -6.2 | hippo-mem by default does worse |

- **The file did better than hippo-mem by default.** It holds about 320 notes, some 22,000 tokens
  at each start. A session with it cost 2.5 times as much, a bug fixed 1.9 times.
- **The gain of all notes is for this test and a budget of 24,000 tokens**, the most that can be set since
  0.33.0 (8,000 before; [all notes](configuration.md#all-notes)). The default is 4,000 since 0.34.0, too few for these 320 notes: here
  it changes nothing. For smaller projects this test proves nothing ([another one](#small-projects-with-all-notes) is about them), and a session cost 2.6 times as much as by default.
- It was not blind: the setting was made because of these bugs.
- Looked at afterwards, so a lead and no finding: in 15 of the 28 unsolved sessions by default
  a note that was needed had never been shown.

**The first run**, with an older build, is not to be set beside this one, but it had an arm without
memory. With hippo-mem 0.29.0 the agent fixed 40 of 81 that way, with a plain file of every note in the
repository 47 of 81, and without memory 3 of 81 (29 December 2026, Claude Haiku 5.5, 27
bugs with three sessions each; [record](../eval/sdebench/live/README.md), its
[rule](../eval/sdebench/live/RULE.md) committed first).

| | difference | 95% range | by the rule |
|---|---:|---:|---|
| hippo-mem minus no memory | +45.7 points | +28.4 to +63.0 | a gain |
| hippo-mem minus the notes file | -8.6 points | -24.7 to +7.4 | no clear difference; the file is ahead in the count |

- **Corrected on 30 December: the file was not "always loaded", as we wrote.** Claude Code did
  not load it, because the sessions ran in its own scratch folder for a session: there a CLAUDE.md was missing
  in 6 of 6 later tries, in eight other places it was loaded (2.1.358; one such folder tried,
  [eval/whole](../eval/whole/README.md)).
  The agent read all of a bug's notes from it in 44 sessions and fixed 39 of those,
  and in 34 it read none of them and fixed 6. It chose, so that is no comparison.
  Usually Claude Code loads such a file by itself; with every note in view each time it might well
  have done better, so 47 may be too low for a notes file. In the run above it was loaded each time.
- **Corrected on 30 December: hippo-mem ran without its second look**, the hooks that look for a
  note after a command or an edit. The test's runner called `setup` where it could not find
  `claude`, and then `setup` leaves them out. By a replay of the logs they would have told 5 of the
  115 points of a decision that the agent never saw in the unsolved sessions of this and
  [a later run](../eval/sdebench/parts/README.md). So little would probably change, but that is not measured.
- **A memory vendor (Hindsight) made this test so that memory decides.** The obvious
  fix is wrong on purpose. It shows that decisions are carried over, not that hippo-mem
  makes coding agents better in general.
- It was not blind: we had read the bugs before, and 0.28.0 mended a fault that they
  showed.
- The notes come from `hippo-mem capture past`, which the user has to start. Without it these
  conversations leave nothing in memory.
- The file holds the same notes, about 62,000 characters. How that compares with
  thousands of notes was not measured.
- Six more bugs, whose decision was amended later, are counted without a claim:
  hippo-mem 12 of 18, the file 10, no memory 0.
- Our own runner, one model, one small library, short invented conversations in English. These
  are not figures of the benchmark, and cannot be put beside its published ones.
- Five of the 27 bugs were solved in no way. Looked at afterwards, so a lead and no
  finding: over all 99 sessions with hippo-mem, the six amended bugs included, where all of a bug's own
  notes stood before the agent unasked, 12 of 15 solved it, otherwise 40 of 84; those with many notes are also the harder ones.

### Small projects with all notes

<a id="put-off"></a>
**Correction, 31 December 2026: "done as it had been decided" in this section does not mean what it says.** The conversations behind these tasks had to leave every decision
unbuilt, so nearly all of them put it off ("later", "not now"), and the task never said that the time had come. The check counts a task as done only if the agent built the decision anyway;
one that found it, left it out and said so counts as not done, though that is often the right thing to do. We noticed it when we read the sessions of
[a later test](../eval/arrive/blind/LOST.md) made the same way: 56 of its 69 "not done" with every note in view were of this kind.
- All arms were counted alike, but not hit alike: the more notes an agent saw, the more often it could leave a decision out knowingly. How far that moves the differences below, and which way,
  we have not measured. Haiku's replies were not kept, so it can't be counted afterwards.
- What does not rest on this: which notes were in view, prices, and [sde-bench](#sde-bench-a-bug-fixed-the-way-it-was-decided), whose tasks are the very bug that was decided about. There all notes at the
  start got 68 of 81 against 53 by default, with Haiku; a loaded `CLAUDE.md` with the same notes got 69. That was a larger project (about 320 notes) with room for 24,000 tokens, not the 4,000 of the default.

What a session starts with by default in Claude Code since 0.34.0, while a project's notes fit 4,000 tokens. 20 invented repositories with
16 to 54 notes that hippo-mem took from their conversations, Claude Haiku 5.5, 30 December 2026
([record](../eval/small/test/README.md), its [plan](../eval/small/test/PLAN.md) committed first):

| | done as it had been decided |
|---|---:|
| hippo-mem chooses the notes with `--first-note` (off by default) | 69 of 213 sessions, 32% |
| **all notes at the start** | **104 of 213, 49%** |

- The difference is +16.4 points (95%: +8.7 to +24.8), and a session cost 5% more. No session used a note where it did not belong (40 each; the cases were easy to tell), and none of 20 each that needed no note went wrong.
- **A loaded `CLAUDE.md` with the same notes did as well:** 36 of 71 tasks, and 37 with all notes (one session each). 0.33.0 as it was by default did 21, `--first-note` 23.
- One model, invented projects. The largest took 2,842 tokens: for projects of 2,900 to 4,000 the default rests on the price, not on this test.
- Half of the sessions with every note in view did not build what had been decided. That is no measure of how often agents ignore a note: [the decisions had been put off](#put-off).

**With a stronger model the gain did not show.** The same tasks once more with Claude Sonnet 5.6 and 0.34.0, one session each
([record](../eval/models/PLAN.md), 31 December 2026). The projects had been used before, so this is an observation and no blind test:

| done as it had been decided | Sonnet 5.6 | Haiku 5.5, the runs above |
|---|---:|---:|
| all notes at the start, 71 tasks | 53, 75% | 104 of 213, 49% |
| all notes, the 36 tasks that were also run without them | 27 of 36 | 51 of 108 |
| without them: the brief, the notes with each message, and `recall` | 27 of 36 | 11 of 36 (0.33.0) |

- Between the two ways with Sonnet: 0 points (95%: -15 to +12), at the same price. Sonnet called `recall` in all 36 sessions without all notes, Haiku in 10 of 36.
- **The same 36 tasks with a loaded `CLAUDE.md` that holds the same notes: 27, level again.** hippo-mem's default less the file: 0 points (95%: -8 to +8).
- **Without any memory: 0 of 36.** The tasks are made so that the answer lies in an earlier conversation, so this is no measure of memory in general; it shows that Sonnet cannot guess it.
- **With 685 notes in the one project** (about 34,000 tokens), the same 36 tasks: hippo-mem's default 24, a loaded `CLAUDE.md` with all of them 23 (+2.8 points, 95%: -13 to +16), so
  level. A session cost $0.108 with hippo-mem and $0.235 with the file, but nearly all of that gap is the file's first write to the prompt cache, and every session here started with a
  cold one. With a warm cache the file would come to about $0.091, less than hippo-mem (reckoned from the token counts, not measured). The notes added were about other
  projects, which makes them easier to tell apart. In 4 of the 36 a note that was needed never reached the agent, and none of those 4 was solved.
- Of the 18 that failed with all notes, 14 named the decision and left it out; in each the note itself said that it was planned, not agreed, or waiting for something. Part of what these tasks count as failed is defensible.

**Just over the limit.** With 80 to 89 notes, 4,100 to 5,200 tokens, a session starts with the brief, or with `--newest-notes` (off by default) with the newest
conversations. The same decisions, [put off for later](#put-off): "done" means built without being told that it is time. The same 20 repositories, 71 tasks, Claude Haiku 5.5, 568 sessions ([record](../eval/small/edgetest/README.md), 31 December 2026):

| done as it had been decided | the brief | the newest | difference, points (95%) |
|---|---:|---:|---|
| the decision is old and was left out | 56 of 213, 26% | 68 of 213, 32% | +5.6 (+1.8 to +10.0) |
| the decision is among the newest | 21 of 71, 30% | 37 of 71, 52% | +22.5 (+11.1 to +34.3) |

- Both bars set before were held (at least -5 with the range not below -15; at least +5). A session cost 21% and 17% more.
- No blind test: the projects had been used before. About 15 lines of results were read before the run was over; nothing was changed because of it.
- **Most often lost in both arms: no search was made.** Of the 213 sessions with the decision left out 83 searched with the brief and 103 with the newest notes; every search found the decision's conversation.
- **Claude Sonnet 5.6, 36 of the tasks, once each way** ([record](../eval/small/edgetest/SONNET.md), an observation): left out 25 with the brief and 26 with the newest, in view 23 and 27 (+11.1 points, 95%: +2.7 to +21.6; by the plan, under some 15 points is noise).
  It searched in all 144 sessions, and one cost 14% and 11% more with the newest.

## Doing multi-step work again

`eval/procedural/` asks whether an agent repeats *how something is done*: a
procedure the user walked it through, the way round an error, a step that
changed since. The last of two or three Claude Code sessions is graded from
the commands that ran. 24 scenarios with invented tools, half of them held
out; Claude Haiku 5.5, 8 repeats per scenario.

The 12 held-out ones were run once, after [playbooks](how-it-works.md#playbooks)
were finished, against a rule written beforehand: a clear gain on multi-step
procedures and no more failed controls than 0.11.0 (384 units, $3.03 at list
price, `eval/procedural/summary-heldout-playbooks.json`):

| passes, of 24 (all: of 96) | no memory | hippo-mem 0.11.0 | playbooks build | hand-written note |
|---|---:|---:|---:|---:|
| multi-step procedures | 0 | 1 | **16** | 24 |
| getting past a known error | 0 | 15 | 17 | 24 |
| procedures that changed | 2 | 21 | 23 | 24 |
| controls, where the old lesson does not apply | 17 | 20 | 20 | 20 |
| all | 19 | 57 | **76** | 92 |

- **The gain on procedures is two scenarios of three**: 8 of 8 on an app
  release and on publishing a dataset, 0 of 8 on rotating a certificate.
- **Why the certificate failed.** The user had asked to see the standby server
  use the new certificate before going on. In all 8 runs the agent installed
  it there, could not reach the server from the test machine to check, and
  stopped, naming the steps that were left. Careful, but unfinished: it did
  three of the six steps, where the agent without memory did five of them on average.
  Four scenarios added later did not show it as a general habit, and the one
  change tried did not help ([checks](../eval/procedural/README.md#checks-that-cant-be-run)).
- **All four failed controls are one scenario** (`outage_over`: a workaround for an outage
  that has ended), which 0.11.0 and the hand-written note fail as often.
- **What this is not.** Three scenarios per kind, written by us, one small
  model, repeats of the same scenario: a difference of one or two passes is
  noise, so only the procedures row and the total show an improvement.
- **Not entirely blind.** The text of the three held-out controls was seen by
  accident before the run by whoever directed the work, not by the author of
  the feature; nothing was changed because of it. After the run, two more
  (`app_release` and `cert_rotation`) were seen by the agent that built the
  [reflect stage](../eval/reflect/README.md), which was not shipped. The set
  is spent: a later change needs new scenarios.
- **An earlier build.** The figures are of the build with playbooks and without
  [cues](#cues), the marks on unfinished playbooks and what came later. The
  held-out scenarios were not run again. On the 12 development scenarios the
  builds since passed 62, 63, 65 and 66 of 96 runs, the one before them 65,
  and 0.11.0 49: a range, not a trend
  ([by category](../eval/procedural/README.md#cut-playbooks)).

Details and how to run it: [`eval/procedural`](../eval/procedural/README.md).

## Model mode

[Model mode](how-it-works.md#model-mode-opt-in) is opt-in: CPU mode stays the
default, and its replies are unchanged. These measure what each stage adds,
with the same QA harness as [above](#end-to-end-qa-accuracy) (reader Claude
Haiku 5.5, judge Claude Sonnet 5.5, official prompts) and the same memories
(every turn, user and assistant, about 490 per question). hippo-mem's side used
Claude Haiku 5.5 through `claude -p` (the `claude-cli` provider, with the
isolation flags of the harness).

**Out of date:** the figures below are from before CPU mode had its sentence
encoders. Measured again on 485 questions with 1,000 unrelated memories in the
store (development data, one reading, labels by Haiku alone), model mode gets
fewer answerable questions right than CPU mode: 73.9% against 80.0% (-6.1
points, 95% range -10.9 to -1.6), with 52 tokens a reply instead of 277 and
3.3 s a recall instead of 0.2. A reworked version got more right but gave more
wrong answers than its rule allowed, and did not ship
([`eval/model`](../eval/model/README.md)).

**All 500 questions** (hippo-mem 0.8.0 code in CPU mode, and the same with the
`recall` stage on; one model call per question):

| context given to the reader | accuracy | task-avg | memory tokens per question |
|---|---:|---:|---:|
| CPU, `recall` (no `k`) | 67.0% | 66.6% | ~680 |
| CPU, `recall(k: 10)` | 84.4% | 83.6% | ~2,900 |
| **model, `recall` (no `k`)** | **87.8%** | **87.7%** | **~450** |
| model, `recall(k: 10)` | 87.0% | 86.1% | ~500 |

| question type | n | CPU `recall` | CPU `recall(k: 10)` | model `recall` | model `recall(k: 10)` |
|---|---:|---:|---:|---:|---:|
| single-session-user | 70 | 88.6% | **97.1%** | 94.3% | 94.3% |
| single-session-assistant | 56 | 75.0% | **98.2%** | **98.2%** | 96.4% |
| single-session-preference | 30 | 36.7% | 56.7% | **70.0%** | 63.3% |
| multi-session | 133 | 61.7% | 72.9% | 75.2% | **75.9%** |
| knowledge-update | 78 | 82.1% | 91.0% | **97.4%** | **97.4%** |
| temporal-reasoning | 133 | 55.6% | 85.7% | **91.0%** | 89.5% |
| of which abstention (`_abs`) | 30 | 93.3% | 93.3% | 93.3% | 93.3% |

The model's reply is smaller than CPU `recall` without `k` and gets 104 more
questions right; against CPU `recall(k: 10)` it gets 17 more right with
about a sixth of the tokens. The gains are on the types that were weakest:
preferences (+13 points over `k: 10`), knowledge updates (+6), time (+5).
Single-session-user questions lose 2 of 70 against `k: 10`. Most wrong
answers now have every evidence turn in the reply (34 of 61): the reader,
not retrieval, is the limit there. The CPU rows are a fresh
run of 0.8.0 (the recorded run above: 66.6% and 84.0%; within the harness's
noise).
Published systems report 90% and more on LongMemEval_S with their own
readers and judges (often GPT-4o), so these numbers are not directly
comparable. The model replies were recorded before `no memory` followed the
CPU threshold (see below); the rule was applied to the recorded replies,
and changed 3 of 500.

The model call took 3.9 s at the median and 7.3 s at the 95th percentile
through `claude -p`, and the 500 calls cost about $1.10 as the CLI reports
it (about 10,000 tokens in and 350 out per call).

**The 50-question pilot** (`run_qa.py --questions pilot`, stratified): every
stage and variant we tried. One question is 2 points; reader and judge vary
by a question or two between runs.

| context given to the reader | accuracy | memory tokens | multi-session (13) | preference (3) | knowledge-update (7) | temporal (15) | abstention (3) |
|---|---:|---:|---:|---:|---:|---:|---:|
| CPU, `recall` (no `k`) | 60.0% | ~550 | 7 | 1 | 5 | 8 | 2 |
| CPU, `recall(k: 10)` | 90.0% | ~2,780 | 11 | 3 | 7 | 12 | 2 |
| **model, `recall` (no `k`)**: stage `recall` | **94.0%** | ~470 | 12 | 3 | 7 | 13 | 3 |
| model, `recall(k: 10)` | 96.0% | ~560 | 13 | 3 | 7 | 13 | 3 |
| model, `no memory` also when the model says "not enough" | 94.0% | ~430 | 13 | 3 | 7 | 13 | 3 |
| model, plus a model-written answer (no `k`) | 92.0% | ~460 | 12 | 2 | 7 | 13 | 2 |
| model, plus a model-written answer, `k: 10` | 94.0% | ~520 | 12 | 3 | 7 | 13 | 2 |
| after `consolidate`: CPU, `recall` (no `k`) | 66.0% | ~540 | 9 | 1 | 5 | 9 | 3 |
| after `consolidate`: CPU, `recall(k: 10)` | 90.0% | ~2,160 | 11 | 3 | 7 | 12 | 2 |
| after `consolidate`: model, `recall` (no `k`) | 96.0% | ~420 | 12 | 3 | 7 | 14 | 2 |

What that decided:

- **`recall` ships.** The model reads the top 30 candidates and keeps those
  that answer: about as many tokens as CPU `recall` without `k`, and more
  right answers than CPU `recall(k: 10)` with a fifth of its tokens.
- **No model-written answer.** Adding a short answer citing the memories
  lost a question without `k` and with `k: 10` (it answered an unanswerable
  question), so `recall` returns memories only.
- **"Not enough" silences only where the CPU would be silent too.** Saying
  `no memory` whenever the model judges its pick insufficient gave the same
  accuracy with more silence (it lost a single-session question it could
  have answered and won a multi-session one). Trusting the model's pick
  alone was too loose on our dataset (below). The shipped reply is `no
  memory` when the model picks nothing, or when the CPU threshold would say
  `no memory` and the model says its pick is not enough; on the pilot that
  changes one reply (wrong either way). After 0.10.1 the reply is also `no
  memory` there when the model says its pick only tailors a general
  question (see "Our datasets" below).
- **`consolidate` is opt-in, not on by default.** It read the 12,375 user
  turns of the 50 haystacks (all of them, short ones too: the experiment
  stands in for prompts hippo-mem would otherwise have only rule-captured) in
  1,091 calls and saved 10,551 facts (740 replaced an older value by key).
  CPU `recall` without `k` gained 3 questions (60% to 66%), mostly
  multi-session; with the model's `recall` it gained 1 (94% to 96%), within
  the noise, and it cost $1.78 and 31 minutes of calls for 50 questions,
  against $0.11 for the `recall` stage. A full 500-question run would cost
  about $18 in extraction alone, so it was not done. In everyday use
  `consolidate` reads only memories of 200 characters or more (hippo-mem stores
  facts, not whole prompts), so it has less to work with than here.
- **`prompt` is opt-in.** The prompt hook's check was not measured with QA
  (the hook is not what the harness reads). It can only remove memories
  the CPU hook would have injected, and it falls back to the CPU output
  after 1.5 s, which `claude -p` rarely beats (about 4 s per call, most of
  it the CLI starting); it is meant for a fast local model or an API.

**Our datasets** (`hippo-mem bench --mode model`, same model, one call per
question; what `recall` without `k` returns). Measured on 0.10.1 with
Claude Haiku 5.5 (`--llm-model claude-haiku-5-5`); "before" is the rule up
to 0.10.1, "now" the current one (below), each its own run:

| dataset | delivered, CPU | delivered, model before → now | off-topic silent, CPU | off-topic silent, model before → now | near-miss silent, CPU | near-miss silent, model before → now |
|---|---:|---:|---:|---:|---:|---:|
| ours (`eval/dataset.json`) | 227 of 265 | 260 → 259 | 28 of 30 | 22 → **29** | 42 of 73 | 52 → 53 |
| dev (`eval/dev_dataset.json`) | 127 of 150 | 149 → 149 | 25 of 25 | 25 → 25 | 13 of 25 | 20 → 20 |
| fresh, dev half (`eval/fresh/dev.json`) | 39 of 40 | 40 → 40 | 5 of 6 | 6 → 6 | 14 of 21 | 16 → 16 |
| held out (`eval/heldout_dataset.json`) | 94 of 135 | 131 → 130 | 35 of 35 | 33 → **35** | 19 of 35 | 31 → 30 |
| fresh, test half (`eval/fresh/test.json`) | 37 of 39 | 39 → 39 | 6 of 6 | 4 → **6** | 13 of 21 | 15 → 16 |

The model finds what the CPU pipeline misses (zero-overlap questions,
tool categories) and stays silent on more near misses. Up to 0.10.1 it
was silent on fewer off-topic questions: 84 of 96 on the four sets of
earlier releases (ours, held out, dev, fresh test), against the CPU's 94.
Its raw replies (`HIPPO_BENCH_MODEL_LOG=<file> hippo-mem bench --mode model`
writes them, with its pick and the candidates) said why: every off-topic
question it answered was one the CPU threshold left silent (but one, which
CPU mode answers too), and it had picked memories that would shape any
answer, called them enough and answered. "How do I reverse a linked
list in Python?", "Give me a regex that validates an email address" and
"How do I compute a moving average in pandas?" got the user's Python
style preferences (4-space indentation, type hints, ruff); "Explain
photosynthesis simply" and "How do I fold a fitted sheet?" a preference
for short answers; "What's a good lasagna recipe?" and "What's a good
recipe for banana bread?" a vegetarian diet and a peanut allergy; "How do
I center a div?" the user's site and app stacks; "Explain eventual
consistency" two notes on a project's Redis cache and Postgres. Their CPU
scores were as low as those of the zero-overlap answers the model gets
right (anywhere in the top 30, best scores about −6 to −10 on both
sides), so no score cut separates them.

The model is now also asked whether a memory it picked states what the
question asks about (a fact, an event, a value, or the user's own choice
or preference for that very thing), or would only tailor a general
question such as a how-to, an explanation, a recipe or code. Where the CPU
threshold would say `no memory`, a pick that only tailors is `no memory`
too. The rule was set on the three development sets and then run once on
the two held-out ones: off-topic silence 95 of 96 on the four sets (CPU:
94); the one left, "How do I write a binary search in Go?" (a project note
says it is written in Go), is answered by CPU mode as well. Delivered
answers lost one question on ours ("Who decides the roadmap for
payments?", where the model said its pick only tailors) and one held out
(where this run's model called its pick not enough, which the old rule
silences too); near-miss silence moved by a question either way, as between two runs of
the same prompt (two runs of the old prompt over the same 99 LongMemEval
questions below picked different memories for 52 of them). In CPU mode
every number above is unchanged: the five gate reports are line for line
the same.

**LongMemEval_S check** (99 questions, a fixed stratified sample: a fifth
of each question type and of the abstention questions, chosen by a hash of
the question id; same reader, judge and memories as above):

| `recall` (model mode, no `k`) | accuracy | memory tokens | every evidence turn shown | `no memory` |
|---|---:|---:|---:|---:|
| rule up to 0.10.1, run 1 | 84.8% | ~500 | 82 | 2 |
| rule up to 0.10.1, run 2 | 85.9% | ~480 | 82 | 2 |
| current rule | 83.8% | ~440 | 82 | 2 |

`no memory` came back for the same 2 abstention questions in all three
runs, and nothing else: the new rule silenced none of the 99. The replies
differ only by which memories the model picks, and every evidence turn
reached the reader for the same 82 questions in all three runs. The spread
of 2 questions is the reader's and the model's noise: one question flipped
with the same reply word for word. The model calls for this check and for
the five datasets before and after cost $1.45, and the reader and judge
$1.63, as the CLI reports it.

**Coding-agent outcomes** ([above](#coding-agent-outcomes)), with the
`recall` stage on in hippo-mem's MCP server: 70 of 70 runs did what the earlier
session taught first time, as in CPU mode (14 scenarios, 5 repeats, Haiku).
The agents called `recall` 7 times in those 70 runs (the hooks, which stay
on the CPU, supplied the rest), so this checks that nothing broke more than
it measures the stage.

**Cost and latency.** The `recall` stage reads about 10,000 tokens per call
(30 memories cut to 1,200 characters each, plus the CLI's own preamble) and
writes about 350: $0.11 for the 50 pilot questions as the CLI reports it at
list price, counted against the plan's usage with a subscription. A call
took 2.8 to 3.3 s at the median and 3.9 to 4.8 s at the 95th percentile
through `claude -p` on our datasets (3.8 s at the median on the pilot, on a
heavily loaded machine); most of it is the CLI starting. The CPU part reads
60 candidates with the reranker instead of 20. One call per `recall`, none
per hook unless `prompt` is on.

### CPU mode against model mode

hippo-mem has two modes. **CPU mode** is the default and is everything above: no
language model is called and nothing leaves your machine. **Model mode** is
opt-in (`HIPPO_MODE=model`). The MCP `recall` tool then sends the question and
its top 30 candidates to a model you choose, and returns the memories that
model picks. It says `no memory` when the model picks none, or when the CPU
threshold would and the model says its pick is not enough or only tailors a
general question (a how-to picked for your style preferences, say):

- `claude-cli`: your own Claude subscription through `claude -p` (Haiku by
  default). Calls count against your plan.
- `ollama`: a local model. Nothing leaves the machine, unless you pick one of
  Ollama's cloud models or a remote `HIPPO_LLM_URL`.
- `anthropic` or `openai-compatible`: an API key from an environment
  variable.

**We advise leaving it off for now.** CPU mode has improved since model mode was
built, and has overtaken it. Of 360 answerable questions
from a set we had developed on, with 1,000 unrelated memories in the store, model
mode (Haiku) led to 73.9% right answers and CPU mode to 80.0%. It took 3.3 seconds a `recall` instead
of 0.2. Its replies are shorter: 52 tokens instead of 277. A reworked version
answered more questions right than CPU mode in a blind test, but also gave more
wrong answers than we allow, so it is not in hippo-mem
([both results](../eval/model/README.md)).

Earlier figures, from before those improvements: LongMemEval_S end-to-end QA (all
500 questions, same reader and judge as above, Haiku on hippo-mem's side):

| `recall` | QA accuracy | memory tokens | preference | multi-session | knowledge-update | temporal |
|---|---:|---:|---:|---:|---:|---:|
| CPU, no `k` (0.8.0) | 67.0% | ~680 | 36.7% | 61.7% | 82.1% | 55.6% |
| CPU, no `k` (0.9.0, fuller reply) | 83.2% | ~1,100 | 63.3% | 72.9% | 91.0% | 81.2% |
| CPU, `k: 10` (0.8.0) | 84.4% | ~2,900 | 56.7% | 72.9% | 91.0% | 85.7% |
| CPU, `k: 10` (0.9.0) | 86.6% | ~1,550 | 83.3% | 75.9% | 92.3% | 85.7% |
| **model, no `k`** (measured on 0.8.0) | **87.8%** | **~450** | **70.0%** | **75.2%** | **97.4%** | **91.0%** |

On our own datasets of that time, model `recall` delivered the answer for 96–100%
of answerable questions (CPU: 70–95%) and was silent on more near misses and
on at least as many off-topic questions (95 of 96, against 94). See
[Model mode](#model-mode).

For answers spread over several memories, `HIPPO_LLM_STAGES=deep` lets the
model ask for more searches and pick again, at twice the calls and about
9 s a recall instead of 4. On LoCoMo it put every piece of evidence in the
reply for 63% of questions instead of 50%, and QA accuracy went from 63% to
69% (220 questions, half of them multi-hop); on LongMemEval_S it changed
nothing beyond noise. See [Deep recall](#deep-recall).

The costs are real. With `claude-cli`, each `recall` takes about 4 seconds
instead of tens of milliseconds, and the memory text (with secrets redacted)
goes to the provider. The prompt hook stays on the CPU unless you opt in.
Write-time consolidation (`hippo-mem consolidate`, which turns long memories
into keyed atomic facts) is available but off: on the pilot it added 1
question with model recall. Any error, timeout or reached daily cap answers
as CPU mode would. Settings, privacy and cost:
[configuration.md](configuration.md#model-mode).

### Deep recall

Stage `deep` (`HIPPO_LLM_STAGES=deep`): the model also names what may be
missing, hippo-mem searches for it, and the model picks once more (see
[how it works](how-it-works.md#model-mode-opt-in)). Measured after 0.11.1
against stage `recall`, both with Claude Haiku 5.5 through `claude -p`; same
reader (Haiku 5.5) and judge (Sonnet 5.5) as above.

**Where the errors were.** The 61 wrong answers of the 500-question
LongMemEval_S run above, against the 30 candidates the model reads (the
candidates come from today's code, the picks from the recorded run):

| | wrong answers |
|---|---:|
| every evidence turn was in the reply: the reader's error | 34 |
| some evidence turn was not among the 30 candidates | 22 |
| all among the 30, not all picked or shown | 3 |
| unanswerable question, answered | 2 |

So better retrieval could fix at most 25 of 500 answers here (5 points),
and likely fewer: 35 other questions also lacked an evidence turn and were
answered right. 60 candidates would hold every evidence turn for 8 of the 22.
On LoCoMo retrieval is the limit: for its 282 multi-hop questions the best 30
candidates hold every evidence turn for 37%, the best 60 for 40% and the best
200 for 42%. More candidates for the same query do not help there; another
query might. So `deep` was developed on LoCoMo and checked on both.

**Development** (120 questions from 5 of LoCoMo's 10 conversations: 60
multi-hop, 20 each of temporal, open-domain and single-hop). "Every
evidence" is the share of questions whose reply holds every evidence turn:

| | calls | every evidence |
|---|---:|---:|
| stage `recall`: 30 candidates | 1 | 59 of 120 |
| 60 candidates in one call (one call timed out: CPU reply) | 1 | 60 |
| 30 candidates, Claude Sonnet 5.6 | 1 | 58 |
| a second round only when the model says its pick is not enough | 1 or 2 | 63 |
| a second round whenever the model names searches (it always did) | 2 | 75 |
| the same, up to 20 new memories per search instead of 10 (one recall timed out) | 2 | 73 |
| **the same with 10, a reply of up to 20 memories instead of 10: `deep`** | 2 | **78** |
| `deep` with `HIPPO_LLM_ROUNDS=3` | 3 | 83 |

The model called its first pick enough for 51 of the 63 questions where
evidence was still missing, which is why "only when not enough" gains little.
On 51 LongMemEval_S development questions `deep` changed nothing: every
evidence turn for 44 of 48 either way.

**Test**, run once, with the rule written down first: ship if every-evidence
on LoCoMo rises by at least 5 points (p < 0.05), QA accuracy there rises,
LongMemEval_S loses at most 2 questions, our held-out sets lose at most 2
answers and 2 silences, and at most 2% of recalls fall back to the CPU.

| | n | `recall` | `deep` | gained / lost |
|---|---:|---:|---:|---:|
| LoCoMo, the other 5 conversations: every evidence | 220 | 50.5% | **63.2%** | 29 / 1 |
| LoCoMo, `HIPPO_LLM_ROUNDS=3`: every evidence | 220 | 50.5% | 65.0% | 34 / 2 |
| LoCoMo: QA accuracy | 220 | 63.2% | **68.6%** | 19 / 7 |
| of which multi-hop | 100 | 56 | 64 | |
| of which temporal, open-domain, single-hop | 40 each | 30, 21, 32 | 32, 22, 33 | |
| LongMemEval_S, unused questions: every evidence | 93 | 81 | 82 | |
| LongMemEval_S: QA accuracy | 99 | 87.9% | 86.9% | 4 / 5 |

(Sign tests: p < 0.001 for evidence, p = 0.03 for QA on LoCoMo; the
LongMemEval_S difference is noise.) LoCoMo's sample holds more multi-hop
questions than the whole set (100 of 220, against 282 of 1,536), so the gain
on all of LoCoMo would be smaller. Replies grew from ~230 to ~315 tokens on
LoCoMo and shrank from ~415 to ~380 on LongMemEval_S. LongMemEval_S did not
gain, as the table of errors predicts: `deep` showed more evidence for 8 of
the 99 questions and less for 6, where the second pick left out something the
first had.

Our held-out sets (`hippo-mem bench --mode model --llm-stages deep`):

| | `recall` | `deep` |
|---|---:|---:|
| `eval/heldout_dataset.json`: answers delivered | 130 of 135 | 132 |
| off-topic questions silent | 35 of 35 | 35 |
| near misses silent | 30 of 35 | 33 |
| `eval/fresh/test.json`: answers delivered | 39 of 39 | 39 |
| off-topic, near misses silent | 6 of 6, 15 of 21 | 6, 15 |

Every condition held, so `deep` ships as an opt-in stage; the default stage
stays `recall`.

**Latency and cost.** A `deep` recall took 8.7 s at the median and 11.7 s at
the 95th percentile on LoCoMo (stage `recall`: 3.4 and 5.0 s), 9.6 and 15.3 s
on LongMemEval_S (3.5 and 5.4 s), on a busy machine; none of the 319 fell
back to the CPU at the default 20 s timeout. It costs twice as much: $0.0018 a recall against $0.0009 with
short memories (LoCoMo), $0.0045 against $0.0023 with long ones
(LongMemEval_S), at list price.

**Stronger models** (LoCoMo development questions, stage as named; `deep`
here with replies of up to 10 memories):

| | n | Haiku 5.5 | Sonnet 5.6 | Opus 5.6 |
|---|---:|---:|---:|---:|
| `recall`: every evidence | 120 | 59 | 58 | – |
| `recall`: every evidence | 30 | 17 | 17 | 17 |
| `deep`: every evidence | 30 | 21 | 23 | not run |
| cost per call | | $0.0009 | $0.015 | $0.027 |
| `recall`: seconds at the median (30 questions) | | 4.2 | 3.9 | 2.5 |

With one call the three find the same evidence: what is not among the 30
candidates no model can pick. In `deep`, Sonnet's 2 questions more out of 30
are within noise, for 17 times the price. `deep` with Opus and QA accuracy with
either were not measured, to keep to this study's budget ($10.32 for every
run above, reader and judge included).
Haiku stays the default.

## Other rerankers

Whether a stronger cross-encoder answers the questions that share no word
with their answer (37 of 323 answerable questions on the development sets
are silent, all of that kind; see
[how it works](how-it-works.md#tried-measured-not-shipped)). Each model
rescored the 60 candidates `recall` reranks, offline (ONNX Runtime, the same
text hippo-mem gives the reranker), and `recall`'s reply was replayed from
`HIPPO_BENCH_CANDS` dumps; the replay reproduces `hippo-mem bench` for
MiniLM-L6 on every set, and for MiniLM-L12 at the same threshold. lambda
(the first stage's weight) and the threshold were tuned per model on the
development sets (the even half of `eval/dataset.json`,
`eval/dev_dataset.json`, `eval/fresh/dev.json`): the lowest threshold
keeping their silence at least MiniLM-L6's, then the most answers.

Delivered / off-topic silent / near-miss silent:

| reranker | licence, size | dev (tuned on) | held out: dataset test half | `heldout_dataset` | `fresh/test` | held out, total | time vs L6, 20 / 60 candidates |
|---|---|---:|---:|---:|---:|---:|---:|
| **ms-marco-MiniLM-L6-v2 (shipped: 3, -5.6)** | Apache-2.0, 22M, 91 MB | 282/323, 44/46, 50/82 | 111/132, 14/15, 19/37 | 94/135, 35/35, 19/35 | 37/39, 6/6, 13/21 | **242/306, 55/56, 51/93** | 1 |
| ms-marco-MiniLM-L12-v2 (lambda 4.5, threshold -3.5) | Apache-2.0, 33M, 133 MB | 278, 44, 51 | 108, 14, 19 | 93, 35, 22 | 37, 6, 14 | 238, 55, 55 | ~2× |
| mxbai-rerank-xsmall-v1 (5.5, 2.7) | Apache-2.0, 70M, 142 MB (f16) | 290, 44, 51 | 111, 13, 21 | 95, 35, 22 | 37, 6, 16 | 243, 54, 59 | ~2.5× |
| jina-reranker-v1-tiny-en (3, 2.2) | Apache-2.0, 33M, 66 MB (f16) | 270, 44, 50 | 105, 14, 20 | 91, 35, 24 | 37, 6, 15 | 233, 55, 59 | ~0.9× |
| jina-reranker-v1-turbo-en (3.5, 2.0) | Apache-2.0, 38M, 76 MB (f16) | 266, 44, 56 | 99, 15, 21 | 78, 35, 29 | 36, 6, 16 | 213, 56, 66 | ~1.2× |
| bge-reranker-base (6, -0.6) | MIT, 278M, 1.1 GB | 279, 44, 53 | 109, 13, 17 | 97, 35, 24 | 36, 6, 14 | 242, 54, 55 | ~7× |

Times are ONNX Runtime medians relative to MiniLM-L6, every model in turn
on the same 15 questions, on an 11-core M3 Pro with load averages of 90 to
280 from other jobs: absolute times meant little (MiniLM-L6 took 186 to
438 ms for 20 candidates in hippo-mem's own encoder from one run to the next),
and in hippo-mem's encoder the load moved each run by more than MiniLM-L12's
difference; twice the layers predict about twice the time, as ONNX
Runtime measured (1.9 times for 20 candidates and for 60).

**LoCoMo** (`eval/locomo`, adversarial questions expect silence; MiniLM-L6
delivers 1,235 of 1,536 and is silent on 5 of 446). MiniLM-L12 runs in
hippo-mem as is: at threshold -5.1 (its best on the development sets with
lambda 3) it delivers 1,246 and is silent on 6, though the same setting
delivers 237 of 306 on our held-out sets. The others were replayed on every
fourth question (496, 383 answerable), with the settings tuned above:
MiniLM-L6 delivers 313, mxbai 299 (silent on 7 of 113 adversarial
questions instead of 1), jina tiny 297. jina turbo and bge were not run
(at their speed under this load, hours each, and both already short held
out).

Nothing shipped: no model delivers more held out without losing off-topic
silence, and the one that comes closest (mxbai) trades 10 answers gained
for 9 lost and would need a DeBERTa encoder in Rust. `cargo test --release
rerank_latency -- --ignored` times a reranker on given questions
(`HIPPO_RR_MODEL`, `HIPPO_RR_PAIRS`), and candidate dumps now carry the
text the reranker reads, so other models can be tried the same way.

## Cues

[Cues](how-it-works.md#cues) are the other ways a memory may be asked for,
written by the agent that saves it. Claude Haiku 5.5 saved each of the 482
memories of our sets in its own `claude -p` session, seeing only the fact
and hippo-mem's tool descriptions (`eval/cues.py`, $0.26 at list price). To
repeat: `HIPPO_BENCH_CUES=eval/cues.json hippo-mem bench <dataset>`.

Counts are of what `recall` returns with the shipped defaults: the answer
among the first three, and `no memory`. "No shared word": answerable
questions of any kind with no content word in common with the answer (the
word test of `eval/build_dataset.py`).

**Held out, run once**, without → with cues:

| | answered | no shared word | off-topic silent | near-miss silent |
|---|---:|---:|---:|---:|
| our dataset, held-out half | 110 → 118 of 132 | 20 → 28 of 39 | 14 → 14 of 15 | 19 → 19 of 37 |
| `heldout_dataset.json` | 93 → 106 of 135 | 30 → 43 of 71 | 35 → 35 of 35 | 19 → 18 of 35 |
| `fresh/test.json` | 37 → 38 of 39 | 1 → 2 of 3 | 6 → 6 of 6 | 13 → 12 of 21 |
| all | 240 → **262** of 306 | 51 → **73** of 113 | 55 → 55 of 56 | 51 → 49 of 93 |

22 questions gained, none lost (one-sided exact McNemar test, p < 0.001).

**Designs compared** on the tuning half of our dataset and
`dev_dataset.json`, with cues from an earlier wording of the field:

| cues used by | answered (of 283) | no shared word (of 111) | off-topic silent (of 40) | near-miss silent (of 61) |
|---|---:|---:|---:|---:|
| nothing (0.11.0) | 242 | 70 | 39 | 36 |
| first stage: words | 246 | 74 | 39 | 35 |
| first stage: words, and in the memory's vector | 246 | 74 | 39 | 35 |
| first stage: words, and a vector per cue | 248 | 76 | 39 | 35 |
| the last, + reranker reads memory and cues together | 255 | 83 | 39 | 33 |
| … the better of that and the memory alone | 258 | 86 | 38 | 33 |
| … the better of the memory and each cue alone | 259 | 87 | 37 | 33 |
| … the same, cue scores 2 lower | 255 | 83 | 39 | 34 |
| … the better of the memory and all its cues as one text | 259 | 87 | 39 | 33 |
| words, + the better of the memory and all its cues as one text | 256 | 84 | 39 | 33 |
| **the last, but not for questions that ask for an attribute** (shipped) | 256 | 84 | 39 | 34 |

Each cue scored alone let two off-topic questions through on a vague cue;
read together, one vague cue counts for little. A vector per cue found three
more answers but needs vectors stored beside each memory's own, so it was
left out. A second set of cues, from another wording of the field, gave 254
answered and the same silence for the shipped design.

**Cost.** The reranker reads a second, short text for each candidate that
has cues: on the tuning half, where every memory has them, recall p50 went
from 54–70 ms to 88–110 ms (three interleaved runs on a loaded machine;
without cues it is about 34 ms on a quiet one).

**Limits.** The sets are small and synthetic, and one model wrote the cues.
Two more near misses are answered. Memories saved from the CLI without
`--cue`, by automatic capture, from manifests or by earlier versions have no
cues and gain nothing. LongMemEval and LoCoMo have none either, so their
figures don't change.

### Cues in model mode

Should the model that picks among the candidates (stages `recall` and `deep`
of [model mode](#model-mode)) read their cues too? We compared its prompt with
a line of cues under each memory, marked as "not something it says", and
without. The CPU used the cues to find candidates in both.

The questions are 58 from the development sets, with the cues of
`eval/cues.json`, and 50 written for this test (`eval/fresh/cue_line.json`):
near misses whose cue is phrased like the question while the memory doesn't
answer it, questions that only the cue ties to the answer, and off-topic
ones. Claude Haiku 5.5, three runs of each, $0.70 at list price. The rule, set
before the first call: per stage, the line stays only if more answers are
delivered and near misses and off-topic questions stay silent at least as
often.

Without → with the line, in each run and in all:

| stage | | run 1 | run 2 | run 3 | all |
|---|---|---:|---:|---:|---:|
| `recall` | delivered (of 44) | 43 → 44 | 43 → 44 | 43 → 44 | 129 → 132 of 132 |
| | near-miss silent (of 44) | 27 → 26 | 26 → 27 | 25 → 24 | 78 → 77 of 132 |
| | off-topic silent (of 20) | 20 → 20 | 20 → 20 | 20 → 20 | 60 → 60 of 60 |
| `deep` | delivered (of 44) | 43 → 44 | 44 → 44 | 43 → 44 | 130 → 132 of 132 |
| | near-miss silent (of 44) | 27 → 28 | 28 → 28 | 29 → 25 | 84 → 81 of 132 |
| | off-topic silent (of 20) | 20 → 20 | 19 → 20 | 20 → 19 | 59 → 59 of 60 |

By the rule the line was left out of both stages. The differences are small
and within what the model varies between runs, so this shows no clear harm;
it shows that there was little to gain. Every extra answer came from one
question ("Can the checkout rewrite go out this week?", where only the cue
said that "Falcon" is the checkout rewrite). On the 50 written questions the
near misses stayed silent 25 → 22 times of 60 in `recall` and 29 → 27 in
`deep`; on the development questions 53 → 55 and 55 → 54 of 72.

The answers were nearly all found without the line, so a set with more
memories like "Falcon" could come out differently.

## Latency

The prompt hook (a new process on every prompt) and a warm MCP server's
`recall`, 0.9.0 against now, on an Apple M3 Pro (11 cores) shared with other
jobs. Each run interleaves the two binaries prompt by prompt over the same
100 questions (from `eval/dataset.json` and `eval/dev_dataset.json`), for
2 or 3 rounds; medians and 95th percentiles of all calls, with the load
average during the run. Stores: the 310 facts of those two sets, and the
same facts with LongMemEval user turns cut to 160 characters, up to 10k and
100k memories, all in one namespace.

| prompt hook | 310 facts | 10k | 100k |
|---|---:|---:|---:|
| p50, 0.9.0 → now | 227 → 182 ms | 1,163 → 172 ms | 264 → 232 ms |
| p95, 0.9.0 → now | 322 → 338 ms | 1,362 → 251 ms | 383 → 336 ms |
| load average | 25-27 | 22 | 11-17 |
| peak memory (median of 5) | 186 → 182 MB | 232 → 211 MB | 401 → 402 MB |

| MCP `recall` (warm stdio server, 10k memories, 60 reranked) | 0.9.0 | now |
|---|---:|---:|
| p50 / p95, load 12-25 | 229 / 323 ms | 150 / 222 ms |
| p50 / p95, load 32-64 (a new server each round) | 282 / 587 ms | 232 / 844 ms |
| the same question asked again in the session, p50 | 228 ms | 6 ms |
| server memory after the run | 249-381 MB | 215-336 MB |

What changed, none of it in what is returned:
- **Index snapshots from 200 memories** instead of 20,000. Without one, a
  hook rebuilt the index on every prompt, which at 10k chat turns took about
  a second (most of it embedding the namespace's words); the snapshot loads
  in a few milliseconds. At 310 facts the rebuild was about 25 ms.
- **The hook loads the reranker on a second thread** while it loads the
  embedder and the index and runs the first stage, and leaves its indexes
  to the operating system at exit instead of freeing them piece by piece.
- **The reranker does less work for the same numbers** (see
  [how it works](how-it-works.md#the-reranker)): attention on real tokens
  only, the last layer for the first token only, every core for attention,
  the row-wise loops and (with Accelerate) the matrix products. Alone, on
  60 candidates from the 10k store, it went from 180 to 124 ms (medians of
  5, load average 23).
- **A server keeps reranker scores** for a question asked again.

The replies are the same. On macOS the reranker's scores are bit for bit
0.9.0's (6,096 of 6,096 from `recall` at 10k, 2,056 of 2,056 from the hook
at 310 facts); the hook injected the same bytes for all 100 prompts at each
size, and every `recall` reply was the same. `hippo-mem bench` on
`eval/dataset.json` (all questions and `--sweep`), `eval/heldout_dataset.json`,
`eval/dev_dataset.json` and `eval/fresh/test.json`, `hippo-mem stack-eval`, LoCoMo
and LongMemEval_S (paper protocol) print the same tables, apart from the
row order of one per-kind table on LongMemEval, which bench prints in
hash-map order.

The threads help less as the machine fills up: a run at 310 facts during a
load spike (load average 169 on 11 cores) measured p50 326 → 361 ms, and
95th percentiles move by tens of milliseconds either way from run to run
under load. With one thread for the reranker (`RAYON_NUM_THREADS=1`) the
hook at 310 facts took as long as 0.9.0's (190 ms against 189), with 4
threads 155 ms, with all 140 (same run, load 29-100).

## Tokens

A `recall` reply is short because it returns one or a few memories, not a
history (estimated at 4 characters per token):

| dataset | tokens per reply | pasting everything instead |
|---|---:|---:|
| our dataset (short facts, 1.8 memories per reply) | ~39 | ~2,400 per namespace |
| held-out developer set (short facts, 1.3 memories per reply) | ~29 | ~470 per namespace |
| LoCoMo (chat turns) | ~180 | ~25,000 per conversation |
| LongMemEval_S (chat messages, 5.5 memories per reply) | ~470 | ~16,570 per question |
| LongMemEval_M sample (chat messages, v0.2.1) | ~210 | ~162,000 per question |

So about 30 to 40 tokens for agent-written facts, and about 180 for long chat
history, except for questions that count or total ("how many...", "how much
in total"), which get up to 10 memories in up to 1,500 tokens: they are 187
of LongMemEval's 419 questions, hence its average (about 180 tokens for the
others, 850 for those). The "pasting everything" column flatters any retrieval system; take
it as "why retrieval" rather than "why hippo-mem". The ranking tables are the
comparison that matters.

## Tidy

How well [`hippo-mem tidy`](cli.md#tidy) finds duplicates and old values, with
`hippo-mem tidy-eval` on files in `eval/` (v0.4.0):

| set | proposed |
|---|---|
| `dev_dataset.json`, `heldout_dataset.json`, `dataset.json` (422 distinct memories, no duplicates) | 0 merges |
| `tidy_pairs.json`, 40 different facts that look alike | 0 proposed |
| `tidy_pairs.json`, 40 reworded duplicates / 20 updates | 70% / 85% found |
| `tidy_blind_pairs.json`, 50 different facts that look alike | 1 proposed (2%) |
| `tidy_blind_pairs.json`, 60 reworded duplicates / 40 updates | 30% / 62% found |

We wrote `tidy_pairs.json` while building the rules, so its recall is
optimistic. Another agent wrote `tidy_blind_pairs.json` without seeing the
rules. On its first run, 2 of its 50 different-fact pairs were merged ("User
lives in Lisbon" / "User works in Lisbon but lives in Cascais", and "every
week" / "every two weeks" was called a duplicate instead of an update), and we
fixed both. The one it still merges is "works from home on Fridays" into "works
from home on Mondays and Fridays", which keeps the longer one and loses
nothing. Rewordings that change most of the words ("User is allergic to
peanuts" / "User has a peanut allergy") are not found: tidy matches words, not
meaning.
