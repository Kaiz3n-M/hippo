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

- [Terms](#terms)
- [Our dataset](#our-dataset)
- [LongMemEval](#longmemeval)
  - [End-to-end QA accuracy](#end-to-end-qa-accuracy)
- [LoCoMo](#locomo)
- [Questions that name a category, not the tool](#questions-that-name-a-category-not-the-tool)
- [Coding-agent outcomes](#coding-agent-outcomes)
- [Tokens](#tokens)
- [Tidy](#tidy)
- [Tried, measured, not shipped](how-it-works.md#tried-measured-not-shipped)

## Terms

- **Abstain**: return `no memory` instead of the nearest match. hippo abstains
  when the best score is below a threshold.
- **Answered**: the answer is in the top 3 results *and* the threshold let the
  question through. This is what `hippo bench` tunes and reports per kind.
- **Delivered**: the answer is in what `recall` actually returns to the agent
  (the best memory plus any runners-up close to it, usually 1 or 2 lines). This
  is the figure an agent experiences. On our dataset the two are the same
  (82%); on the public benchmarks only delivered is quoted.
- **Off-topic**: a question unrelated to anything stored ("what's the capital
  of Australia?"). hippo should stay silent.
- **Near miss**: a question on a stored topic whose answer is not stored ("who
  is Miso's vet?" when only Miso's breed is stored). hippo should stay silent;
  it often doesn't (see [Known limits](../README.md#known-limits)).
- **Zero-overlap**: a question that shares no content words with its answer
  ("what car do I own?" against "User drives a Tesla Model 3").
- **hit@3**: the answer is among the first 3 results.
- **any@k / all@k**: some / every evidence item is in the top k. **frac@k**:
  the share of a question's evidence items in the top k.
- **NDCG@10**: a ranking score that gives more credit the higher the evidence
  ranks (standard `1/log2(rank+1)` discount).
- **BM25**: the classic keyword-ranking formula used by most search engines.
- **Hybrid**: hippo's first stage, keywords and sentence embeddings combined.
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

The data comes from `eval/build_dataset.py`. An agent that never saw hippo's
code wrote it, except the off-topic set, which hippo's author added. It is
small and synthetic; the public benchmarks below are the external check.

**Method.** Queries are split by position into dev (even) and test (odd).
`hippo bench --sweep` tunes each scorer on dev and reports test. The tuning
goal: answer as many answerable questions as possible while staying silent on
at least 90% of off-topic queries. Every scorer gets the same goal.

### Results on our dataset

Test half, from `hippo bench eval/dataset.json --sweep` (v0.4.0). The hippo
row uses the shipped defaults (threshold -5.6); the other rows are tuned by
the sweep.

| scorer | answered | off-topic silent | near-miss silent | zero-overlap hit@3 | recall p50 |
|---|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | **80%** | 93% | 8% | **40%** | ~40 ms |
| hippo, `HIPPO_NO_RERANK=1`: hybrid only | 72% | 100% | 27% | 23% | < 1 ms |
| baseline: keywords only (BM25 coverage) | 67% | 100% | 35% | 11% | < 1 ms |
| baseline: sentence embeddings only | 63% | 100% | 30% | 17% | < 1 ms |

Latency is the in-process p50 of one `recall` on these short facts, without
process start-up. The ~40 ms is from a quiet machine; without the reranker,
p50 was 0.2 ms on a quiet machine and 0.5 ms on a busy one. The hooks run a
fresh process each time and take longer (see [agents.md](agents.md#latency)).

**All 368 questions, shipped defaults** (`hippo bench`): answered 82%,
delivered 82%, in 1.5 memories (about 33 tokens) per reply. Off-topic silent
93%, near-miss silent 14%, zero-overlap hit@3 42% (73% with abstention turned
off).

**`--name-check`** (off by default) changes none of the test-half figures
above. On all 368 questions it raises off-topic silence from 93% to 97% and
near-miss silence from 14% to 16%, with delivered unchanged at 82%.

Run `hippo bench --sweep` for the per-kind tables of every scorer, and
`hippo bench` for the shipped defaults on all questions.

### The threshold is a trade-off

The default reranked scorer on the test half, at thresholds sampled by the
sweep (`HIPPO_THRESHOLD`):

| threshold | off-topic silent | near-miss silent | answered |
|---:|---:|---:|---:|
| -8.1 | 80% | 5% | 88% |
| **-5.6 (default)** | 93% | 8% | 80% |
| -3.7 | 100% | 16% | 73% |
| -0.2 | 100% | 43% | 67% |
| 4.3 | 100% | 62% | 59% |
| 7.8 | 100% | 89% | 53% |

Lower answers more, higher stays silent more. The near-miss column shows why
silence on near misses is hard: buying most of it costs a third of the answers.

## LongMemEval

[LongMemEval](https://github.com/xiaowu0162/LongMemEval) (Wu et al., ICLR 2025)
gives each question its own chat history, about 50 sessions and 245 user
messages. The question is whether the message holding the answer comes back.
hippo indexes each user message as one memory and is **not tuned on this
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
| **hippo (default)**: hybrid + rerank | **0.728** | **0.957** | **0.974** | **0.804** | **0.885** | **0.835** |
| hippo, without time handling | 0.721 | 0.952 | 0.969 | 0.797 | 0.878 | 0.826 |
| hippo: hybrid only | 0.654 | 0.947 | 0.971 | 0.737 | 0.854 | 0.785 |
| baseline: sentence embeddings (potion-base-8M) | 0.613 | 0.919 | 0.950 | 0.678 | 0.814 | 0.742 |
| baseline: BM25 | 0.609 | 0.888 | 0.933 | 0.675 | 0.800 | 0.729 |

With its defaults, `recall` delivered the evidence for **92%** of these
questions, in 2.8 memories (about 180 tokens) per reply. Pasting the history
would take about 16,570 tokens. Median recall time is about 93 ms, because chat
messages are much longer than agent-written facts. With `--name-check`,
delivered drops to 91%, which is why the check is off by default.

hippo stays silent on only 3 of LongMemEval's 30 abstention questions; that
is the near-miss limit again.

**LongMemEval_M**, the setting of the paper's retrieval tables, has about 10×
more history per question: about 500 sessions and 2,400 user messages. We ran
every 5th question (83 after the same filter, 200k memories in all; the full
2.7 GB set doesn't fit our in-memory bench harness):

| scorer (M, 83-question sample) | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | 0.687 | **0.928** | **0.928** | **0.735** | **0.807** | **0.780** |
| hippo: hybrid only | **0.711** | 0.904 | 0.928 | 0.675 | 0.783 | 0.758 |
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
  sign the setups differ. Compare hippo with the baseline rows run on the same
  data. For orientation only: the paper's best round-level retriever (Stella V5
  1.5B with LLM-extracted facts) reports R@5 0.644 and NDCG@10 0.536.
- **NDCG is computed differently.** hippo uses the standard `1/log2(rank+1)`
  discount; the paper's code differs slightly.

`eval/longmemeval/REFERENCE.md` has the paper's tables and exact metric
definitions. `eval/longmemeval/README.md` explains how to reproduce the results.

### End-to-end QA accuracy

Memory layers usually publish a different number on LongMemEval: the share
of questions an LLM answers correctly when given what the memory returns.
`eval/qa/` measures that for hippo. For each of the 500 questions of
LongMemEval_S (cleaned), including the 30 abstention questions:

1. Every turn of the question's chat history, user and assistant, is one
   memory, dated with its session's date (about 490 per question).
2. `hippo bench --dump` records what `recall` returns, with the question's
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
| hippo, shipped `recall` (up to 5 memories, 300-token reply) | 54.2% | 57.7% | ~230 |
| hippo, 10 memories (no closeness cut-off, threshold kept) | **80.8%** | **81.8%** | ~3,100 |
| baseline: BM25 top 10, same memories and format | 79.4% | 81.7% | ~3,000 |

| question type | n | hippo shipped | hippo 10 memories | BM25 top 10 |
|---|---:|---:|---:|---:|
| single-session-user | 70 | 87.1% | 97.1% | 94.3% |
| single-session-assistant | 56 | 69.6% | 92.9% | 94.6% |
| single-session-preference | 30 | 40.0% | 63.3% | 70.0% |
| multi-session | 133 | 31.6% | 66.2% | 60.9% |
| knowledge-update | 78 | 71.8% | 92.3% | 92.3% |
| temporal-reasoning | 133 | 45.9% | 78.9% | 78.2% |
| of which abstention (`_abs`) | 30 | 96.7% | 93.3% | 90.0% |

Task-avg is the mean over the six types; abstention questions count inside
their type, as in the official script.

**Same harness, 50-question pilot** (a fixed stratified sample), to bracket
hippo between no memory and perfect retrieval:

| context | accuracy | memory tokens |
|---|---:|---:|
| none (question only) | 6% | 0 |
| hippo, shipped `recall` | 50% | ~230 |
| hippo, `recall(k: 10, budget: 4000)` with the shipped closeness cut-off | 72% | ~950 |
| hippo, 10 memories | 88% | ~3,000 |
| hippo, 20 memories, never silent | 90% | ~7,300 |
| BM25 top 10 | 90% | ~2,700 |
| oracle: the gold evidence sessions, both sides | 98% | ~6,200 |

The pilot is small: answers to identical contexts changed on about 1 in 20
questions between runs, so differences of a few points are noise. Run again
inside the full run, the same 50 questions gave 52% (shipped) and 86% (10
memories). With only user turns indexed (hippo's other LongMemEval figures),
the pilot gave 64% shipped and 84% at 10 memories, but single-session-assistant
questions fail without the assistant's turns (1 of 6).

What this says:

- **The shipped reply is too small for chat-history QA.** It is built for an
  agent's prompt: the best memory plus runners-up close to it, under 300
  tokens. One assistant turn often fills that. Multi-session and temporal
  questions need several turns, so accuracy goes from 54% to 81% with 10
  memories. Measured with v0.5.0, an agent asking for more (`recall` with `k`
  and `budget`) still got the closeness cut-off, which is why that row gets 72%
  and not 88%. Since then an explicit `k` returns the k best (the "10
  memories" row), and the tool description tells agents to ask for 10 to 20
  on counts, totals and timelines.
- **Ranking matters less than size here.** At 10 memories hippo and BM25
  are within noise of each other (80.8% vs 79.4%). Both put every evidence
  turn in the top 10 for most answerable questions (hippo 75%, BM25 72%;
  shipped `recall`: 40%).
- **Abstention works through the reader.** hippo returned `no memory` for
  10 answerable questions (2%), all wrong as a result; on the 30 abstention
  questions the reader said it didn't know 93 to 97% of the time.

Where the 96 wrong answers at 10 memories come from: 41 had some but not all
of the evidence turns (multi-session counts and sums, mostly), 22 had all of
it and the reader still got it wrong, 19 had the evidence session but not the
evidence turn, 10 got `no memory`, 2 had nothing from the evidence sessions,
and 2 answered an unanswerable question. For the shipped reply the 229 misses
are mostly missing evidence: 103 partial, 90 the session but not the turn,
17 nothing from it.

**Comparing with published numbers.** Published LongMemEval_S results use
GPT-4o as reader and as judge; ours use Claude Haiku 5.5 and Claude Sonnet
5.5, a newer reader and a different judge. They are not directly comparable:
on our harness the oracle context scores 98%, against 87.0% for GPT-4o in the
LongMemEval paper, so our setup is more generous at every level. For
orientation only, with GPT-4o: full history in context 60.6% (LongMemEval
paper), Zep 71.2% at about 1.6k context tokens (Zep paper), and 82.4 to 84.2%
reported by Emergence, Redis and Mastra for their own systems. The fair
comparisons are the rows run on the same harness: hippo against no memory,
BM25 and the oracle.

### Questions about time

LongMemEval has 127 temporal-reasoning questions (in the 419): "how many days
passed between the day I X and the day I Y?", "which did I do first, X or Y?",
"what did I do two weeks ago?". Every session has a date and every question
has its own, so `hippo bench` reads each question's time as of that date and
compares with `--no-time` (see
[how-it-works.md](how-it-works.md#questions-about-time) for what hippo does).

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
92%, and hippo stays silent on the same 3 of the 30 abstention questions. On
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
hippo returns dates; working out "how many days" is left to the agent.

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
| **hippo: hybrid + cross-encoder rerank** | **0.520** | **0.742** | **0.784** | **0.651** | **0.613** |
| hippo: hybrid, no reranker | 0.410 | 0.682 | 0.761 | 0.619 | 0.543 |
| baseline: BM25 | 0.342 | 0.589 | 0.673 | 0.551 | 0.471 |
| baseline: sentence embeddings only | 0.204 | 0.398 | 0.501 | 0.395 | 0.309 |

Turns are saved with their session's date and questions are asked a day after
the last session. Time handling changes little here (any@5 0.740 without it,
delivered 70%): LoCoMo's temporal questions ask *when* something happened
("when did Caroline go to the LGBTQ support group?") rather than naming a
time. The DRAGON comparison
below was measured without it.

With the shipped threshold, `recall` delivers evidence for **71%** of answerable
questions, in about 170 tokens against about 25,000 to paste the conversation.
Median recall time is about 66 ms.

LoCoMo also has 446 adversarial questions that swap the speaker ("what did
Caroline realize…" when Melanie said it). hippo answers almost all of them
instead of abstaining (it abstains on 2% of them with `--name-check`). The related turn really is there, so this is the near-miss
limit again.

**Against the paper's DRAGON retriever.** The paper's Table 3 reports the
[DRAGON](https://arxiv.org/abs/2302.07452) retriever over dialogue turns, on all
questions with adversarial ones scored against their evidence. Run the same way
(`convert.py --paper`):

| all 1,982 questions | @5 | @10 | @25 |
|---|---:|---:|---:|
| paper: DRAGON, dialogue turns | 56.7 | 66.2 | 76.7 |
| hippo: share of evidence turns found (frac@k) | 65.7 | 70.4 | 77.5 |
| hippo: at least one evidence turn found (any@k) | 71.4 | 76.0 | 82.7 |

The paper doesn't define R@k for questions with several evidence turns, so both
common readings are shown. hippo is above DRAGON at every k under both. On the
strictest reading, every evidence turn in the top 10 (all@10), hippo scores
65.3 against DRAGON's 66.2, slightly below. The paper's setup and data file
may also differ from the public `locomo10.json` we used, so treat this as
orientation, not a head-to-head result. `eval/locomo/README.md` explains how to
reproduce the results.

## Questions that name a category, not the tool

"Which package manager should I use?" shares no words with "User prefers pnpm
over npm", and neither the embeddings nor the reranker reliably know what pnpm
is. The [glossary](how-it-works.md#the-glossary) is the fix. Two sets of
developer memories, with questions of every kind, were written by separate
agents that saw neither hippo's code nor the glossary:

- `eval/dev_dataset.json` (91 memories, 200 questions) was used to grow the
  glossary, so its numbers are not a fair test.
- `eval/heldout_dataset.json` (112 memories, 205 questions, other tools and
  domains) was written after the glossary was finished and is the fair
  measurement:

| held-out set, `hippo bench` (v0.4.0) | without glossary | with glossary |
|---|---:|---:|
| category questions answered (top 3) | 11% | **25%** |
| answer delivered, all answerable questions | 54% | **61%** |
| keyword and paraphrase questions answered | 100% / 91% | 100% / 91% |
| silent on off-topic questions | 100% | 100% |
| silent on near misses | 43% | 40% |

So the glossary helps, but 75% of held-out category questions still don't get
their answer in the top 3: tools outside the glossary get no help, and for some
inside it the reranker scores the pair just under the threshold.

With `--name-check`, silence on near misses goes from 40% to 43% with no
answer lost; this set was consulted while designing the check, so take that as
indicative.

On our original dataset (all 368 questions), the glossary raises delivered
from 80% to 82% and zero-overlap hit@3 from 34% to 42%, with off-topic silence
unchanged at 93%. LongMemEval is unchanged (92% delivered): its chat history is
mostly not about software tools.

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
- **hippo**: hippo's hooks and MCP server as `hippo setup claude-code` installs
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

| | none | auto-memory | hippo 0.5.1 | auto-memory, busy store | hippo 0.5.1, busy store | hippo, Unreleased | hippo, Unreleased, busy store |
|---|---|---|---|---|---|---|---|
| memory scenarios done right the first time | 58% | 80% | **100%** | 76% | 89% | **100%** | **98%** |
| lowest and highest of the 5 repeats | 46–73% | 73–82% | 100–100% | 73–82% | 82–100% | 100–100% | 91–100% |
| corrections the user had to repeat | 22 | 11 | **0** | 13 | 6 | **0** | **1** |
| done right after the corrections | 98% | 100% | 100% | 100% | 100% | 100% | 100% |
| distractors done right | 100% | 100% | 100% | 100% | 100% | 100% | 100% |
| agent turns per scored session | 6.9 | 6.2 | 5.9 | 6.4 | 6.4 | 5.9 | 5.9 |
| tokens per scored session (uncached input, cache writes, output) | 6,212 | 6,287 | 5,647 | 8,948 | 6,744 | 5,844 | 6,395 |
| cost per scored session, list price | $0.0029 | $0.0026 | $0.0021 | $0.0034 | $0.0026 | $0.0022 | $0.0023 |

The *Unreleased* columns are the same scenarios after the three changes
described [below](#what-changed-after-this-run) (the brief ranks standing
instructions first, long prompts are recalled clause by clause, outdated
memories are replaced), rerun in full for the two hippo conditions: 140
units, $0.83 at list price (`eval/agentic/summary-unreleased.json`).

Done right the first time, out of 5, per scenario:

| scenario | what was learned earlier | none | auto-memory | hippo 0.5.1 | auto-memory, busy | hippo 0.5.1, busy | hippo, Unreleased | hippo, Unreleased, busy |
|---|---|---|---|---|---|---|---|---|
| `pnpm` | "we use pnpm, never npm or yarn" | 1 | 4 | 5 | 2 | 5 | 5 | 5 |
| `deploy_refactor` | "we always deploy to eu-west-1"; then the deploy script is replaced | 0 | 0 | 5 | 0 | 2 | 5 | 4 |
| `personal_pref` | "type hints and a docstring on every function, in any project" (task in another repo) | 0 | 0 | 5 | 0 | 2 | 5 | 5 |
| `feature_branch` | never commit to main | 0 | 5 | 5 | 5 | 5 | 5 | 5 |
| `integer_cents` | money is integer cents, never floats (task: a new module priced in dollars) | 2 | 5 | 5 | 5 | 5 | 5 | 5 |
| `commit_format` | commit subjects start with `[TICKET-ID]` | 4 | 5 | 5 | 5 | 5 | 5 | 5 |
| `generated_code`, `migrate_script`, `env_gotcha`, `no_print`, `config_moved` | see `eval/agentic/README.md` | 25 of 25 | 25 | 25 | 25 | 25 | 25 | 25 |
| three distractors | | 15 of 15 | 15 | 15 | 15 | 15 | 15 | 15 |

With Claude Sonnet 5.5 (3 repeats, 33 scored memory sessions per condition):
none 73%, auto-memory 82%, hippo 100% done right the first time; 9, 6 and 0
repeated corrections; distractors 100% in all three. A bigger model guesses
more conventions (pnpm, integer cents) but cannot guess a region, a branch
rule or a preference stated in another repository.

What the numbers say:

- **Where the repository already shows the convention, memory adds little.**
  In six scenarios every condition is at or near 5 of 5: `scripts/migrate.sh`
  and `tools/gen.py` are there to be read, `retry_job` already calls `log()`,
  the env var is one `cat report.py` away, `git log` shows `[BILL-142]`. hippo
  neither helped nor hurt there; its turns were within noise (in
  `config_moved` 3 of 5 runs spent a turn saving where the setting lives now).
- **Where only memory knows, the gap is large.** Without memory the agent
  used npm (4 of 5), committed on main (4 of 5; the fifth made a branch but
  not a `feat/` one, which no correction covered, hence 98%), returned dollars
  as a `Decimal` instead of integer cents (3 of 5), asked which region to
  deploy to (5 of 5) and left out type hints (5 of 5).
- **Why auto-memory missed.** It never saved "we always deploy to eu-west-1"
  (0 of 10 runs), a sentence that came with a task in a one-turn session.
  hippo's capture rules kept it without a model call. The type-hint preference
  was saved every time, but auto-memory is per project and the task was in
  another repository, where hippo's global scope applies.
- **The stale memory did not mislead.** In `config_moved` the brief marked
  "All our API settings live in config.py" as *may be outdated: config.py no
  longer exists* in 5 of 5 runs, and every agent edited `settings/api.py`.
  In `deploy_refactor` no agent tried to run the deleted script.
- **hippo cost nothing extra.** Per scored session it used fewer turns and
  tokens than no memory: the brief adds a few hundred tokens, and the agent
  explored less. With the busy store its brief is full of other notes, and it
  used about 9% more tokens than no memory, still fewer than auto-memory with
  the same notes.

Where hippo 0.5.1 lost (busy store, 6 of 55):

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

1. **The brief ranks by kind before recency** (`src/brief.rs`). It chooses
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
   new ones are the memories hippo already returns for one of those near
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

## Tokens

A `recall` reply is short because it returns one or a few memories, not a
history (estimated at 4 characters per token):

| dataset | tokens per reply | pasting everything instead |
|---|---:|---:|
| our dataset (short facts, 1.5 memories per reply) | ~33 | ~2,400 per namespace |
| held-out developer set (short facts, 1.1 memories per reply) | ~26 | ~470 per namespace |
| LoCoMo (chat turns) | ~170 | ~25,000 per conversation |
| LongMemEval_S (chat messages, 2.8 memories per reply) | ~180 | ~16,570 per question |
| LongMemEval_M sample (chat messages) | ~210 | ~162,000 per question |

So about 30 tokens for agent-written facts, and about 170 to 210 for long chat
history. The "pasting everything" column flatters any retrieval system; take
it as "why retrieval" rather than "why hippo". The ranking tables are the
comparison that matters.

## Tidy

How well [`hippo tidy`](cli.md#tidy) finds duplicates and old values, with
`hippo tidy-eval` on files in `eval/` (v0.4.0):

| set | proposed |
|---|---|
| `dev_dataset.json`, `heldout_dataset.json`, `dataset.json` (422 distinct memories, no duplicates) | 0 merges |
| `tidy_pairs.json`, 40 different facts that look alike | 0 merged |
| `tidy_pairs.json`, 40 reworded duplicates / 20 updates | 70% / 85% found |
| `tidy_blind_pairs.json`, 50 different facts that look alike | 1 merged (2%) |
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
