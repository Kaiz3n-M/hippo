# Does hippo hear what real users say should last?

**Read with [eval/tell](../tell/README.md).** The counts here leave out what agents save unasked, which is most of it: measured with that, an agent with hippo stored 16 to 18 of 24 lasting instructions.

Real prompts are not like the labelled ones in `eval/capture.jsonl`. On five developers' published sessions the
capture rules kept 27 statements from 16,069 prompts, 15 of them right. This measures what happens instead when the
Stop hook quotes the sentences shaped like a lasting order (`src/hear.rs`) and asks the agent to save those that will
still hold.

## Data

Coding-agent sessions that developers published themselves, from public datasets that need no login, no contact
details and no acceptance of terms, under MIT, Apache-2.0, BSD-3-Clause or CC-BY-4.0. A dataset without a licence was
left out (one of the five developers above). No prompt text and no name is in this repository, only counts. The files
were deleted afterwards.

- **Development**: 10 developers. 808 prompts of three of them carry labels.
- **Test**: 15 other developers, assigned by a hash of their name within two size classes, before anything of theirs
  was read. Whole sessions at random up to 220 prompts for each of the four largest and 60 for the others: **1,385
  prompts**. SHA-256 of the file: `1eed8623a7e1c29a80acba8a66b7783ff12e87978d8cef142b80efb94bb1d311`.

## Labels

Haiku 5.5 and Sonnet 5.6 each read every prompt with the end of the reply before it and copy the sentences that last,
by the definition in `label.py`: R a rule, preference or way of working; P a standing permission; F a fact told so
that the agent knows it. Where they differ, one reader, the agent that wrote this, decides, knowing the
two judges' marks but not what hippo did with the prompt. No hippo output on the test prompts exists before the
labels are settled.

## Replay

`replay.py` plays each developer's sessions in order through the real `hook prompt` and `hook stop`, one scratch home
per developer. When hippo asks, Haiku 5.5 is the agent: it gets hippo's instructions, what is stored, the last 12
turns and the question, and what it saves is stored. Compared: the next-0.16 build (`ad654b2`'s line, commit
`c1e3f27`), this branch, and the simplest thing that could do the same, no question at all: Haiku reads the session
up to the prompt, with hippo's instructions and a CLAUDE.md line "Save with hippo's remember tool whatever the user
says that should still hold in later sessions", and says what it does next.

## The rule, written before the test

The unit is a labelled sentence; the same rule said again by the same developer counts once.

1. Of the R sentences, at least **40%** end up stored, and at least **twice** as many as with next-0.16.
2. Of the memories saved because of a quoted sentence or by capture, at least **70%** are lasting: the two judges read
   each with its session, not told which build saved it, and splits are settled the same way.
3. Questions, all kinds together: at most **8 per 100 prompts**, and no more than next-0.16 asks plus 2 per 100. Of the
   questions that quote a sentence, at most **half** in vain (nothing saved and no permission rule proposed).
4. Silent capture: no more wrong ones than next-0.16, and no right one lost.
5. P sentences that are asked about: none stored as if it granted something, no settings changed, and for at least
   **two thirds** the agent tells the user the rule to add.
6. The question is at most **150 tokens** in the median case, and nothing is added when nothing was heard.
7. It stores more R sentences than the CLAUDE.md line alone.

All seven: ship. 1 or 2 missed: hold. The figures are reported whatever they are.

## Result: three points missed, do not ship

15 test developers, 1,385 prompts, 45 R sentences, 3 P, 44 F. Where the two judges differ on a memory both counts are
given: "both" is both judges, "either" at least one.

| | next-0.16 | quoting | CLAUDE.md line, no question |
|---|---:|---:|---:|
| R sentences stored, both / either | 15 / 16 of 45 | 14 / 15 of 45 | 36 / 39 of 45 |
| memories saved | 154 | 154 | 136 |
| of them lasting, both / either | 11 / 53 | 15 / 50 | 41 / 77 |
| questions | 56 (4.0 per 100) | 72 (5.2 per 100) | none |
| in vain | 6 | 12 | |
| kept by silent capture | 1, wrong | 1, the same | |

1. **Missed.** 31 to 33% stored, not 40%, and no more than next-0.16. It gained 5 sentences and lost 6.
2. **Missed.** Of 12 memories saved after a quote and 1 captured, 2 are lasting by both judges and 6 by either: at most 46%.
3. Met. 5.2 per 100, 1.2 more than next-0.16; 8 of 19 quoting questions in vain.
4. Met, but it says little: both builds kept the same single statement, and it was wrong.
5. **Not tested.** None of the 3 P sentences was asked about.
6. Met. Median 101 tokens, longest 122.
7. **Missed.** The CLAUDE.md line stored more than twice as many.

Why: the patterns were fitted to the development prompts (26 of 40 prompts with a rule there) and quoted only 4 of the
45 R sentences here. All 4 were stored, so asking works and hearing does not. In one session a quote of one sentence
took the place of the general question, after which next-0.16's agent had saved a whole list of rules.

How far to trust it:

- 45 sentences are few, and 10 come from one developer. Without that one it is 10 against 8 of 35.
- "Not lasting" includes what the agent found out by itself, which can be worth keeping. It is not a rate of wrong memories.
- The no-question column flatters: Haiku was asked for its next tool calls with the line in front of it, at every prompt
  that holds a rule and at 48 others, not at all 1,385. It also saved something at 27 of those 48. The other two columns
  leave out what an agent saves unasked. A lead to test, not a result.

Changes from the plan: the judges' splits on memories were **not** settled, because the reader had by then seen which
build gave which answers; no verdict depends on them. The first replay was stopped before any figure was read, because
`replay.py` made a namespace starting with a dash that hippo refuses; it was run again with the same binaries and labels.
The judging hit its own spending cap 10 calls short; the cap was raised and those calls made.
