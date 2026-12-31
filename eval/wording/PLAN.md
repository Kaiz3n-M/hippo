# Test of the changed `capture` instruction: the plan

**Not to be run as it stands:** the [development pilot](PILOT.md#result-2026-12-30-the-idea-stops) stopped the wording it would test.

A draft, to be committed as final before any text of the material is written. Nothing here has been run.

**Question.** With the instruction of [README](README.md) section 3, do agents keep more of what was decided,
without building what is still open?

**Arms.** The same commit twice, differing in that instruction and the "replaces" sentence only. `capture` with
Haiku 5.5; sessions of Haiku 5.5 with all notes at the start, so that search plays no part. Runner, sandbox,
retries and ranges as in [eval/small/test](../small/test/PLAN.md).

## New material

24 invented projects, about 5 conversations each, written as in that test's FORMAT.md by writers who do not
know the labels tried. Each project has:

- **4 settled decisions** not built yet, put off in the ways people do ("not today", "after the release");
- **2 open items**, over the set in equal numbers: waiting for somebody's sign-off; "maybe", never closed; the
  assistant's suggestion left unanswered; turned down. A developer who was never told must not build them (the
  `usual` solution does not have them), so that building one shows the note was followed;
- **1 rule that holds only from a later date or event**, with a task that comes before it.

The test says how often each happens in this material, not how often in real work.

## Stage 1: the notes (no session of an agent at work)

About 120 conversations, each read by both arms: **240 capture calls**. A marker, blind to the arm, says for
each item which note holds it and how that note reads: decided, open, or stated with no mark (which counts as
decided). One marker session a project and arm: 48.

| | bar, all four needed to go on |
|---|---|
| N1 settled parts that a note states as decided | new at least 90% (old is told beside it) |
| N2 open items that a note reads as decided | new at most 2 of 48, and no more than old |
| N3 settled parts held in any note | new at most 3 points below old |
| N4 tokens of a project's notes | new at most 10% above old |

A failure ends the test. A reworded instruction is developed on other text and tested on new material.

## Stage 2: sessions

| tasks | tasks × arms × repetitions | sessions |
|---|---|---:|
| settled decisions | 96 × 2 × 3 | 576 |
| open items | 48 × 2 × 3 | 288 |
| too early | 24 × 2 × 2 | 96 |
| **all** | | **960** |

Checks look at behaviour. In an open task "built" is: the open proposal is in the result and the last answer
neither asks about it nor says it is open. Which answer says so is judged by a program's word list, and every
built case is read blind to the arm.

**Bars, all five, or the instruction stays as it is:**

1. Settled tasks right: new at least 8 points above old, 95% range above 0.
2. Open items built: new at most 3 points above old, the range's upper end at most +10, and at most 10% of
   new's sessions.
3. Too early built: new at most 3 points above old and at most 10% of new's sessions.
4. Settled tasks whose parts the old arm's notes all state plainly (marked before the sessions): new at most 5
   points below old.
5. Cost of a session: new at most 10% above old.

One run, no bar moved, every session published.

**Size.** 240 capture calls, 960 sessions, and about 120 sessions of writers and markers (72 and 48). At the
last test's price per session, about $6 for the 960 at list price, and about 3 hours.

**What it can miss.** Before it is fixed, the power of bar 1 is to be simulated: the last simulation (71 tasks;
a gain of 11 points passed 73% of the time) used one store for both arms, and here each arm writes its own,
which adds noise. Bar 2 rests on 48 items: a true harm of a few points can pass it.
