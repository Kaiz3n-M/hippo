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

### How firm it is: the judge is not

LOST or WRONG in three readings of the same replacements:

| version | first | second | third | in two of three |
|---|---|---|---|---|
| L, of 40 | 3 | 5 | 20 | 5 |
| 1, of 37 | 6 | 2 | 7 | 4 |
| 2, of 37 | 8 | 5 | 10 | 6 |
| 3, of 43 | 3 | 3 | 13 | 4 |

56 replacements were flagged at least once, 10 every time. In no reading does
a version meet both conditions: 1 halves the losses in the second, but leaves
8 notes outdated against 5. The versions can't be told apart on losses with
this many sessions and this judge.

**What was learned**

- *The comparison finds the parts.* Without a model it spoke on 5 of 29 older
  development replacements (one a real loss, four parts that had become
  untrue) and on 13 of L's 40 here.
- *Telling the agent does little.* In version 2 the reply named a part 11
  times, and one note was mended. Often it had dropped the part knowingly.
- *Wording keeps text, also when it should not.* With version 1 agents copy
  the note and change the number, and the old reason now stands behind the
  new value: "28 days, a line drawn after complaints" that led to 21.
- *A reason belongs to the old value.* Whether it still holds is often not to
  be known from the repository; keeping it and dropping it can both be wrong.

**For bar 2 of eval/line** this means: 4 against 0 was one reading by the same
kind of judge. The verdict there stays, no bar is moved, but the number is
less firm than it looks. A next test needs a judge whose agreement with
itself is measured first, for example a list of the statements in each note,
each marked beforehand as true or untrue after the job.

`prototype.patch` holds the line, the longer wording and the comparison with
its reply, behind switches; `src/` is 0.18.1 again.

**Deviations of eval/line, once more in one place:** 23 benefit jobs instead of
30, and a 19th call where its rule allowed 18. None here.
