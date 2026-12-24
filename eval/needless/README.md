# Do needless memories do harm, and can hippo save fewer?

`eval/tell` found about a third of what an agent saves unasked needless. Before anything is built: what does that cost?

## What would make a change worth a blind test

Written after a first look without a model (`harm.py`: does `recall` still return the right memory, how long are the
replies, what does the brief show) and after reading the saves of 13 live sessions, but before any answer was read or any
live save was judged. With a third of the store needless, at least one of:

- a model gives 3 points fewer right answers from `recall` than with the store of useful memories alone, and also fewer
  than with as many more *useful* memories (any growth costs something),
- replies of `recall` or the prompt hook are 10% longer than with as many more useful memories,
- in live sessions with 0.16.0 at least 10 memories per 100 prompts are needless by both judges, and saving them takes
  more than 5% of the cost of a session.

If none holds, no change is tested on new material and nothing is shipped.

## Result: none holds, so nothing was built or tested blind

All development data; no blind set was made, because there was nothing to test.

**Later answers** (`harm.py`). Four projects of `eval/mistakes`, about 83 useful memories each, 24 questions a project, Haiku 5.5
answering from `recall`'s reply. The needless 42 are 14 that the docs or code say, 14 about one task, 14 that repeat another.

| store | right answers, of 96 | right memory in the reply | it comes first | `recall`, tokens | prompt hook, tokens | useful memories in the brief |
|---|---:|---:|---:|---:|---:|---:|
| useful only | 92 | 100% | 71% | 274 | 74 | 14.0 |
| and 42 needless | 92 | 99% | 55% | 286 | 83 | 12.2 |
| and 42 useful ones of another project | 92 | 99% | 69% | 288 | 77 | 7.5 |

**Live sessions** (`gen.py`, `live.py`, `judge.py`). 12 projects with a README and one more document, three sessions of three
messages, twice each, through Claude Code with Haiku 5.5 and hippo 0.16.0: 216 prompts, 56 memories saved by the agent, 20
captured by the prompt hook, 4 of these for the session only.

- Needless among the 72 kept for good: 11 by each judge, 15% or 5.1 per 100 prompts. All but one were judged "the repository
  says it already", and nearly all are a bug that had just been fixed. The two judges agree on 7 of them.
- Nothing about one task was kept for good, and no one-off order: the two that were captured expire with the session.
- 38 of 861 model steps did nothing but save, needless or not (4.4%): the needless ones are about 1% of the steps.

| at least one needed | bar | found | |
|---|---:|---:|---|
| right answers lost, also against more useful memories | 3 points | 0 (2 lost, 2 gained) | no |
| longer replies than with more useful memories | 10% | `recall` -1%, hook +7% | no |
| needless per 100 prompts, and their cost | 10 and 5% | 5.1 and about 1% | no |

**Would a check in `remember` have found them?** (`covered.py`) No. The share of a memory's words found together in the
project's files hardly tells needless from useful (AUC 0.63 to 0.65). At 0.4 on all files it marks 3 of 15 needless and 7 of 61
useful, the date the user had asked to remember among them: the agent had also written it into a document.

## What this does not say

- 96 questions: a loss below about 3 points would not show. One small model, invented projects, stores of about 125.
- The needless memories of `harm.py` are written, not saved by an agent, and none is wrong. A wrong memory is another matter.
- The third in `eval/tell` came from a replay that asks the agent at each prompt what it does next, on an earlier build
  without "what the repo's code or docs show" in the instructions. Which of the two makes the difference was not measured.
- **The larger gap is the other way round**: of the 72 things dropped in passing (36, twice) only 27 or 28 were stored. All 24 the user
  asked for were.
- No wording, brief order or expiry was tried. The brief loses about 2 of 14 places to needless memories.
- For a few minutes the live run and the first answers ran together, six model calls at once instead of three.
