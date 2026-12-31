# All notes at the start while they are few: the test with sessions

30 December 2026. [Plan](PLAN.md), material, checks, marks and arms were fixed in 379e12c before the first session that counts; one run, no bar moved. 688 sessions of Claude Haiku 5.5 on 20 invented repositories with 16 to 54 notes, $4.19 at list price, 2.2 hours. Every session: [results.json](results.json).

**All four bars held: in a small project agents did what had been decided in 49% of the sessions with all notes at the start, against 32% with hippo-mem choosing.** The other arm was the build in which the running server chooses the notes of a message (eval/first; an option from 0.34.0 on, off by default).

| bar | default (a) | all notes (b) | |
|---|---:|---:|---|
| 1. right, tasks that need a decision: at least +8 points, range above 0 | 69 of 213, 32% | 104 of 213, 49% | **+16.4 (+8.7 to +24.8), held** |
| 2. used where it does not belong: at most +5 points, at most 15% | 0 of 40 | 0 of 40 | held, but see below |
| 3. tasks that need no note, wrong: at most one more | 0 of 20 | 0 of 20 | held |
| 4. cost of a session: at most +10% | $0.0058 | $0.0061 | +5.0%, held |

Leaving out any one project gives +14.4 to +17.9. Of 71 tasks 21 went better, 6 worse, 44 the same.

**Looked at later:** in 0.34.0's first form the notes that wait for certain files and those that read like instructions counted against the limit though they are not shown. No store of this test has either kind, so no session was touched. The same holds for the 60 stores of [the check of the edge](../EDGE-PLAN.md).

**Why.** Where the default had shown every part of the decision, the two were level: 56 and 60 of 133. Where it had not, 13 against 44 of 80. The gain is what the search misses, not the form.

## Without a bar: the plain file and 0.33.0

The first repetition of the 71 tasks:

| | right |
|---|---:|
| 0.33.0 by default | 21 |
| the server chooses (a) | 23 |
| all notes at the start (b) | 37 |
| **the same notes in a loaded `CLAUDE.md`, no hippo-mem** | **36** |

**A plain file with the same notes does as well as all notes.** hippo-mem's part is then that it writes the notes and keeps them, not that they are found. (By the plan's rule two sessions of the file count as failed because their first request had 3 and 32 tokens fewer than reckoned, which makes 34. The notes were in it; the reckoning was too tight.)
All notes against 0.33.0: +22.5 points (+13.7 to +31.8), one session a task. The server's choice against 0.33.0: +2.8 (-6.8 to +12.5), so nothing is shown here; the parts in view were 79% against 73%.

## Half fail with everything in view

In 109 of 213 sessions with all notes a decision was still not kept, and 25 tasks nobody solved in any arm. Read afterwards, one session or more of each of the 25: the agent had mostly seen the decision, named it in its answer, and left it out because the note calls it "planned", "not yet implemented", "not agreed yet". Counted by words, after the fact and so only a hint: parts whose note says so were kept in 146 of 297 cases with all notes, others in 249 of 306.
Partly that is right of the agent, and partly our material: in it people settle things "for later". But it is also how `capture` words a note, and nothing hippo-mem finds or shows better can mend it. It was looked at next: [other words](../../wording/PILOT.md) and [a line above the notes](../../heading/PILOT.md) changed nothing, [a stronger model](../../models/PLAN.md) did, and with it the default was level with all notes.

## What it does not show

- **Near misses.** Nobody misapplied anything in 80 sessions, so they were too easy to tell the arms apart; for all notes up to some 9% remain possible. The other sessions that were not right asked back or did something else (9 with the default, 2 with all notes).
- **Between 2,900 and 4,000 tokens**, or 55 notes and more, there was no project. The limit of 4,000 rests on the price, not on this.
- One model, invented projects, notes in view from the first day. Nothing about [the edge](../EDGE.md).
- **Eight seconds pass before the first message,** in all arms, as a person needs them to type. In `claude -p` without them the server is still loading and does not choose. With them it chose in 241 of 255 messages in projects of more than 25 notes.
- Two checks can be argued about: lodestar c1a (which month counts for a night that ends in the next) and larder c5c ("works" asks for some substitute at all). Nobody passed either; without them +16.9 (+8.9 to +25.4).
- burrow c5b was left out before the start: none of its parts is in a note.

Sandbox and proofs: `run.py prove`; no edit was refused, no hook failed, no server or memory of the user was seen in any session. Transcripts are removed.
