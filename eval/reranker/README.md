# A reranker tuned for short facts: rule and recipe

Question: does `ms-marco-MiniLM-L6-v2`, fine-tuned on short facts about a user
or a project, answer more questions and stay silent more reliably than the
original? Same architecture, tokenizer and size, so hippo loads it with
`--reranker <folder>` and no new code.

## Ship rule (written before any training)

The scale and offset of the scores (which is what lambda and the threshold
do) are folded into the classifier's weights, so hippo's constants stay as
they are. Everything is chosen on the development questions only: the even
half of `eval/dataset.json`, `eval/dev_dataset.json`, `eval/fresh/dev.json`
(323 answerable, 46 off-topic, 82 near misses; the shipped model: 282
delivered, silent on 44 and 50).

All of these, or it is not proposed:

1. Development, mean over at least 5 seeds of the final recipe: delivered
   at least 288 (+6), off-topic silence at least 44, near-miss silence at
   least 58 (+8). No seed below the shipped model on any of the three.
2. The three used held-out sets (dataset odd half, `heldout_dataset`,
   `fresh/test`), run once at the end: at least 242 of 306 delivered, 55 of
   56 off-topic, 51 of 93 near misses. A sanity check, not evidence.
3. Wrong-store silence (`cross.py`, copied from `eval/fusion` at 0bbfd65: each
   development set's questions asked of another set's memories, 902
   questions) no lower than hippo 0.12.0's 681. Development data, so it may be
   used while choosing. No seed below it. (Added before any training and
   before any result on this test, after the first commit of this rule; by
   then only the shipped model and two public rerankers, mxbai-rerank-xsmall-v1
   and bge-reranker-v2-m3, had been scored, on the development sets.)
   And, added after the first trial model: no more than 5.6 memories per
   answered development question (the shipped model: 5.1). That model's five
   extra answers at a scale of 0.4 came with 10 memories in every reply,
   since the floor for runners-up then stopped nothing; with replies as
   short as today's, one was left.
4. LoCoMo and LongMemEval_S, run once at the end: delivered, and any@5
   without abstention, not lower by more than 0.5 points.
5. Recall time within noise of the shipped model's.
6. The model proposed is the seed with the median development result, not
   the best one.
7. Passing only earns a blind test on questions written by someone else after
   the weights are frozen. That decides.

## Result: fails the rule, nothing frozen

2026-12-22. No recipe came near rule 1 (288 delivered and 58 near misses).
Training moves hippo along the trade between answering and staying silent, to
a better curve, but not to more answers at the length of today's replies.
The used held-out sets, LoCoMo and LongMemEval were therefore not run, and the
rule's five seeds were cut to three: the shortfall is 14 answers, the seeds
differ by 2.

Development questions, 323 answerable, 46 off-topic, 82 near misses, 902 asked
of the wrong store. Scale and offset tuned per model on these same questions.
"D" is trained on the made-up stores (96,298 questions), "E" on 36,000 of them
with mxbai-rerank-xsmall-v1's scores as a second target. Both are mixed with
the original weights, 80% to 20%.

| | delivered | off-topic | near miss | wrong store | memories per answer | gained, lost |
|---|---:|---:|---:|---:|---:|---:|
| **shipped** | **282** | 44 | 50 | 681 | 5.0 | |
| shipped, tuned to 58 near misses | 239 | 46 | 58 | 804 | | |
| D, seed 1 | 273 | 44 | 59 | 750 | 5.1 | 5, 14 |
| D, seed 2 | 274 | 44 | 58 | 749 | 5.2 | 5, 13 |
| D, seed 3 | 272 | 44 | 60 | 748 | 5.0 | 5, 15 |
| E, seed 1 | 272 | 46 | 58 | 759 | 4.7 | 3, 13 |
| E, seed 2 | 271 | 46 | 58 | 768 | 4.9 | 3, 14 |
| E, seed 3 | 272 | 46 | 58 | 756 | 5.6 | 4, 14 |

With 60% instead of 80%, D's three seeds deliver 282, 279 and 279 with 52, 51
and 53 near misses and 706, 709 and 724 wrong-store questions silent: about the
shipped model's answers, and a little more silence.

hippo itself, given the folder of D seed 1 (`bake.py`), gives the replay's
numbers on all six sets (273, 44, 59, 750), and with E seed 1 at a longer
reply 290, 44, 52. Recall p50, four interleaved runs of `fresh_dev`: shipped
24.5 to 27.2 ms, D 24.7 to 30.3, E 24.3 to 26.4.

**Extra measurements, asked for later and not in the rule.** Order without a
threshold, at the settings of the table (scales differ, so these move by a few):

| | any@1 | any@3 | any@10 |
|---|---:|---:|---:|
| shipped | 287 | 307 | 315 |
| D, seeds 1, 2, 3 | 291, 289, 287 | 308, 309, 309 | 317, 317, 317 |
| E, seeds 1, 2, 3 | 294, 289, 293 | 311, 310, 311 | 316, 316, 316 |

No seed's difference is significant (E seed 1, any@1: 12 gained, 5 lost,
one-sided p 0.07), and at the settings that suit the hook E's any@1 was
between 285 and 294.

For the prompt hook (`hook.py`): an answer among the best three *and* past the
threshold, at the shipped model's silence, whatever the reply's length. Tuned
on all: shipped 282, E 289, 288, 290 (9, 8, 10 gained, 2 lost each), D 282,
280, 280 with 5 to 6 more near misses and 30 to 34 more wrong-store questions
silent. With scale and offset chosen on four fifths and counted on the rest
(`cv.py`):

| | right in 3 and shown | off-topic | near miss | wrong store |
|---|---:|---:|---:|---:|
| shipped | 282 | 44 | 50 | 681 |
| E, seeds 1, 2, 3 | 288.2, 285.8, 287.6 | 44.2, 43.4, 43.6 | 51.2, 50.8, 50.0 | 678, 682, 686 |
| D, seeds 1, 2, 3 | 282.3, 280.0, 281.0 | 42.6, 42.5, 42.6 | 54.8, 55.8, 54.8 | 707, 713, 706 |

So E gives the hook about 5 more right memories of 323 at equal silence. That
is small, was found by looking at a measure chosen late, and the recipe and
the mix were picked on the same questions the cross-validation counts, so it
is still optimistic. mxbai itself, three times the size, delivered 288 at 44,
50 and 681 (with no limit on the reply's length).

**What got worse.** D seed by seed loses 13 to 15 answers it used to deliver:
mostly questions about what a tool does ("What crate handles CLI flags?",
"Where can I see exceptions from production?") and things put in quite other
words. It gains "Which soccer club do I cheer for?", "What noise-cancelling
cans do I own?", "Where do I work out?", and stays silent on "Who is Pepper's
groomer?", "How many GitHub stars does dotsync have?".

**Tried on the way** (seed 1 each, all judged on the development questions, so
the recipes above are picked, not blind): groups of loose facts (287 at a
scale of 0.4, but only with 10 memories in every reply; 272 at the usual
length); stores with literal questions only (245 delivered, 64 near misses);
with software as Wikidata describes it and "we" for the store's project (264,
65); then roles of tools, habits and twice the off-topic questions (D). The
unmixed models are more silent and answer less. The mean of two models'
weights was no better. The templates for roles and habits were written after
reading which development questions were lost.

The run with literal questions had been trained on text with hippo's own hints
(`src/glossary.rs`), whose author is not recorded and may be a language model.
It and its data were deleted; `stores.py` now runs hippo with `--no-glossary`.

## Data

| source | used for | licence |
|---|---|---|
| [WikiSQL](https://github.com/salesforce/WikiSQL) | people's questions about table rows; near misses by leaving the answer's column out | BSD-3-Clause |
| [SimpleQuestions](https://github.com/askplatypus/wikidata-simplequestions) in Wikidata ids | people's questions about one fact | CC BY 3.0 |
| [Wikidata](https://www.wikidata.org) labels, aliases, classes, descriptions, uses | names and what things are | CC0 |
| [CLINC150](https://huggingface.co/datasets/clinc/clinc_oos) | requests no memory answers | CC BY 3.0 |
| [OASST1](https://huggingface.co/datasets/OpenAssistant/oasst1), English prompts by people (`synthetic` rows left out) | off-topic questions; keeping the original's scores | Apache-2.0 |
| [Taskmaster-1](https://github.com/google-research-datasets/Taskmaster) | keeping the original's scores on conversation | CC BY 4.0 |
| templates and word lists in `gen.py` and `stores.py` | personal and project facts | MIT, this repository |
| base: `cross-encoder/ms-marco-MiniLM-L6-v2` | starting weights, and the scores to keep | Apache-2.0 |
| E only: `mixedbread-ai/mxbai-rerank-xsmall-v1` | scores as a target (an encoder: it writes no text) | Apache-2.0 |

The templates and word lists were written by the agent that ran this
experiment (a language model): small, as the task allowed, but not nothing. The
table of habits is close to whole sentences. OASST1's prompts are people's by
its own account; nobody can rule out a pasted one.

Left out: SQuAD 2.0, QNLI, SNLI, Natural Questions, BoolQ, HotpotQA (CC BY-SA:
unclear whether share-alike reaches weights), TyDi QA, QAMR and QA-SRL (open
licence, but on Wikipedia text under CC BY-SA or non-commercial text), GooAQ
(scraped answers), NewsQA, Dialogue NLI, EmpatheticDialogues, DailyDialog,
SciQ (non-commercial), Quora question pairs and the zero-shot relation set of
Levy et al. (no clear licence), PersonaChat and Multi-Session Chat (unclear,
and LoCoMo's personas come from the latter), Synthetic-Persona-Chat (written
by a language model). These from memory of their licences, not checked again.

**Overlap** (`contamination.py`): anything sharing five words in a row in a
question, or six in a text, with 82 files of `eval/`, LoCoMo or LongMemEval_S
was dropped before training: 104,934 questions became 96,298, 150,000 pairs
110,369. Mostly common phrases. `eval/procedural` and `eval/staleness` were
not opened at all, so not compared either.

## Again

Python 3.12, torch 2.16.0, transformers 5.27.1, on an M3 Pro's GPU; about 13
minutes a model. Downloads go to DATA/wikisql, sq, clinc, oasst and tm1.

```sh
fetch_wikidata.py DATA                       # labels, classes, software
split_dev.py REPO SETS; cross.py SETS        # then HIPPO_BENCH_CANDS=DUMPS/x.jsonl hippo bench --rerank-top 60 SETS/x.json
gen.py DATA PAIRS                            # keep.jsonl: pairs for the original's scores
stores.py DATA TRAIN 1 700 HIPPO; cp PAIRS/keep.jsonl TRAIN
contamination.py REPO LOCOMO LONGMEMEVAL TRAIN
train.py BASE TRAIN OUT --seed 1 --steps 3000            # D; other settings are the defaults
# E: random.seed(1), shuffle the lines of groups.jsonl, keep the first 36,000
teacher.py label MXBAI TRAIN/groups.jsonl TRAIN/teacher.npy   # then train.py with --soft 0.05
compare.py DUMPS BASE OUT@0.8; hook.py ...; cv.py ...
bake.py BASE OUT@0.8 SCALE OFFSET FOLDER     # hippo --reranker FOLDER
```

If one were shipped: 91 MB, the same three files as today, Apache-2.0 weights
with a notice crediting the CC BY and BSD sources above.
