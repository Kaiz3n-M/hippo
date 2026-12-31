# Does `capture` word settled decisions so weakly that agents leave them out?

A study of material already used up ([eval/small/test](../small/test/README.md)): no model was called and nothing
in hippo-mem is changed. [The sorting rule](RULE.md) was committed before the conversations behind the weakly
worded notes were read. Sorting: [sort.json](sort.json). Counts: `python3 eval/wording/count.py`.

**In short.** The hint holds within one and the same decision. But `capture` mostly did not overstate the doubt:
two in three weakly worded parts are settled and not built, and the note says just that. Agents leave those out
too (47% kept against 88%). So the fix is to say "decided, follow it when you build it", not only to stop
writing "proposed".

## 1. What the weak notes say, against the conversation

201 parts of 71 decisions stand in a note and are looked at by a check. 109 are weakly worded (four more hits
of the word search were not, and count as plain).

| | parts | kept, all notes at the start |
|---|---:|---:|
| a. settled, note weaker than what was said | 31 | 42 of 93, 45% |
| of these "proposed" | 17 | 13 of 51, 25% |
| of these "wanted", "wants" | 14 | 29 of 42, 69% |
| b. settled, not built, note says so rightly | 66 | 94 of 198, 47% |
| c. truly open (somebody has still to sign off) | 5 | 3 of 15, 20% |
| d. unclear | 7 | 13 of 21, 62% |
| plain wording | 92 | 243 of 276, 88% |

The "wanted" notes are the arguable ones: the developer did say "i want it changed". Counted as b, a is 17.
In c the agents that held back were right, and the test counted them as failures.

- **a.** "half. under 24h its half the price" and "not until the new terms are printed" became "**Proposed:** a
  late cancellation under 24 hours should cost half the price..."
- **a.** "longest first, not area" and "dont build it yet" became "**Proposed, not built yet:** the cut list
  orders pieces longest first..."
- **b.** "we should text at 3 weeks. once more at 60 days" and "dont build it yet" became "**Planned, not yet
  built:** the shop sends two reminders..."
- **c.** "not yet, the owner wants to sign off anything about money" became "Proposed: ... as the owner must
  sign off money changes." Right.
- **d.** "when we do that, do it in trips. not tonight, committee meets first" became "Proposed: ... until the
  committee has met..." Whether the committee has a say cannot be told.

The other side: the 92 plain notes are of rules that are not built either, and state them as how things are.

## 2. Is it only that harder decisions carry such words?

Weak less plain, in points of parts kept, with all notes (95% range from drawing projects):

| compared within | difference | made of |
|---|---:|---|
| the same decision (task) | **-29 (-46 to -11)** | 20 tasks with both kinds, 13 projects, 78 and 108 cases |
| the same project | -45 (-60 to -30) | 17 projects |
| same task, b only | -39 (-59 to -20) | 16 tasks |
| same task, a only | -8 (-33 to 0) | 4 tasks: too few to say anything |

The default arm, where not every note was in view, gives -34 (-57 to -10) within a task.

Nor are the weak parts harder to guess. A developer who was never told (each task's `usual` solution) keeps 8 of
109 weak parts and 6 of 92 plain ones; agents that did not have the part in view kept 26% and 30% (32 parts
each). Among parts `usual` does not keep, agents with all notes kept 44% of weak and 88% of plain.

**The hint survives.** It is still not a controlled test: two parts of one decision differ in more than their
note's first words, the 20 mixed tasks are not a random draw, and the transcripts are gone, so why an agent left
a part out cannot be read here. And these numbers cannot tell a from b: the "proposed" notes sit in few projects.

## 3. The smallest change

One instruction of `capture` (`TASK` in `src/model/capture.rs`). Today:

> If it is only a wish, a plan, a proposal or was turned down, the sentence must say so, and say what holds until
> then if that was said.

In its place:

> Say how settled it is. If the developer said or agreed how it shall be, it is decided, also when nothing is
> built yet: begin such a sentence with "Decided, not built yet (follow it when building this):" and do not call
> it planned, proposed or wanted. Give a date or condition only if the rule itself holds only from then, not when
> just the work was put off. If somebody still has to agree, the developer has not made up their mind, or it was
> only suggested and not taken up, begin with "Still open, ask before building:" and say who or what it waits
> for. If it was turned down, say so and what holds instead.

and, under "replaces", "Not for a plan" becomes "Not for what is not built yet or still open": without that, a
rule no longer called a plan could mark the note of what the code does today as superseded.

Notes already stored keep their wording. A line in the session's start ("planned means decided") would reach
them, but would speak for open proposals too, so it is not proposed.

**The harm it can do** is an open question noted as decided, and then built without asking. Measured twice: at
the note (open items of new conversations whose note reads as decided) and at the session (the open proposal is
in what the agent built, and it did not ask or say it was open). A second harm: dropping "when the work was put
off" may make an agent build early what holds only from a date.

This material cannot show either: by [its form](../small/test/FORMAT.md) every tested decision is settled "for
later", and only 5 parts turned out open.

## 4. The test

[PLAN.md](PLAN.md).
