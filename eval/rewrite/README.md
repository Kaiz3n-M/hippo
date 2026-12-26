# What a replacement drops

[eval/line](../line/README.md): one line in the prompt's block halves the
unseen notes that stay outdated, but 4 of 36 replacements lost or garbled
something that was still true; the line was not released. Here: can a
replacement keep the rest of the old note?

**Work before.** `eval/correct` counted whole notes lost, never a part of one.
`eval/books` noted that a note with two facts is hard to match, not what
becomes of the second fact. `remember` quotes the note it replaced, cut after
120 characters, and does not say what the new text lacks.

## Development: the plan, before the material

The 53 jobs of the blind test are spent; they are used for nothing here, only
the kinds of failure are (a reason lost, a condition lost, a detail invented).
Losses are too rare in ordinary jobs to tell four versions apart, so the
material is made hard on purpose: three new small repositories by Sonnet 5.6
with 45 notes each, two in three of which join a value with a reason, a
condition or a second fact, and three jobs each that change several noted
values. Figures from it say which version is better, not how often it happens.

| version | line in the prompt | reply of `remember` |
|---|---|---|
| L | as tested in eval/line | as in 0.18.1 |
| 1 | tells to keep the rest of the note | as in 0.18.1 |
| 2 | as L | names what the new text lacks |
| 3 | as 1 | as 2 |

Nine jobs, one session each and version: 36 sessions, and 3 that prove the
fence; at most 40. L runs first; the comparison in the reply is built on its
replacements and on those of eval/line's development. Counted: of the notes
replaced, those LOST or WRONG by the judge of eval/line (blind to the
version); labelled notes left outdated; for the reply, how often it speaks
although nothing true is missing; tokens and price.

**On to a blind test only if** a version loses at most half of what L loses
and leaves at most one more note outdated than L. Between versions that do,
the one with fewer losses; between equals 2, then 1, then 3. Otherwise this
stops here.

## Development: result

39 sessions (36 and 3 for the fence), none failed. LOST or WRONG of the notes
replaced; labelled notes left outdated, of 45:

| version | lost or wrong | left | the reply spoke | price |
|---|---|---|---|---|
| L | 3 of 40 | 5 | | $0.0060 |
| 1 | 6 of 37 | 8 | | $0.0064 |
| 2 | 8 of 37 | 8 | 11 | $0.0063 |
| 3 | 3 of 43 | 2 | 6 | $0.0063 |

**By the rule it stops here**: at most half of L's losses would be 1. No blind
test, nothing ships.

The verdicts look uneven: "Production sends reminders at 18:00" without its
two reasons was FINE in L and LOST in 2. So the same sessions are read twice
more in another order. Written before that: the decision above stands
whatever comes out; the readings only say how firm it is.
