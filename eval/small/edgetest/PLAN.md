# Just over the limit: the brief, or the newest conversations? The plan of the test with sessions

31 December 2026, committed before the first session. It is check (b) of [EDGE.md](../EDGE.md), section 7. [What led to it](../EDGE-PLAN.md): with the newest conversations 85% of what a task needs was in view, with the brief 59%, and of an old decision as much as before.

**Question.** A project's notes take a little more than 4,000 tokens. Does an agent that gets the newest conversations, whole, and the line "N older ones are NOT here: only a search finds them (recall)" do worse where the decision is an old one that is left out? And does it do better where the decision is there?

## This is no fresh blind test

The 20 repositories, their tasks, checks and marks are those of [the test of all notes](../test/README.md), and the edge was reckoned on the same ones. The code was not fitted to them, but the idea was kept because of what they showed, so a result here is worth less than one on new material. **It has to be said wherever a figure of this test is quoted. If it passes, that allows an option, or a careful default that says this, and no more.**

What it cannot show besides:

- One model (Haiku 5.5), invented projects.
- 80 to 89 notes a store, about 4,100 to 5,200 tokens: only just over the limit, and 86% of the notes are among the newest. Nothing about larger ones up to twice the limit, where the newest are a smaller part.
- A store is one repository's notes with those of others mixed in. The foreign notes are about code that is not there: easier to tell from the task than another area of the same project, and an oddity no real project has. Both arms have them, the newest conversations more of them.
- To be left out, the decision's conversation was put first, before those that it followed in truth.
- How often people ask about something old. The two parts are therefore given apart, never as one figure.

## Stores

For each of the 71 tasks that counted, about 80 notes, more where these fit the limit: all conversations of its repository, others' by lot, spread over 1 October to 20 December. Twice, with the same conversations: with the decision's as the **oldest**, so that it is left out; and at a place by lot, moved towards the newest until it is **in view**. The program itself says whether it is over the limit and what is in. Made and tried before the first session (`run.py stores`, [stores.json](stores.json)): 142 stores, in each the decision out or in as it should be.

## Arms

The same build ([arms.json](arms.json) has its sha256; code of ec42651, whose full suite passed: 947 tests), set up by its own `setup claude-code`. It has the all-notes default planned for 0.34.0, but not the option `--first-note`, which is off there by default:

- **a, the brief:** as it is.
- **b, the newest conversations:** `HIPPO_NEWEST_NOTES=1`.

The prompt hook, `recall` and all else are the same in both. In b the brief's own notes of the project are not shown beside the newest ones.

| decision | tasks | arms | times | sessions |
|---|---:|---:|---:|---:|
| left out | 71 | 2 | 3 | 426 |
| in view | 71 | 2 | 1 | 142 |

Before the first session the fence held (`run.py prove`), and 40 of 40 starts of Claude Code without a model, one for each project and arm with the decision left out, got what they should (`run.py dry`).

Model, fence, proofs, checks and what makes a session broken (run once more; over 5% of an arm broken twice: no verdict) are those of [the test](../test/PLAN.md), without its reckoning of the first request's tokens: here the hooks' own output is held against what the store should give. At most three sessions at once, and four on this computer with those of other tests; none starts while somebody is timing. It waits at 70% of the five hours and stops at 85% of the week.

## Bars

**Right** is what it was there: what was asked for works, and every part of the decision that the check looks at and that stands in a note is kept.

1. **Left out:** b right at most 5 points less often than a, and the lower end of the 95% range of the difference not under -15.
2. **In view:** b right at least 5 points more often than a.

Ranges: 10,000 draws of the 20 repositories, seed 1. Both held: as said above. One missed: the newest conversations stay off, and what missed is told.

**Counted without a bar, where the decision is left out, both arms:**

- how often it searched (`recall`), and how often the search brought a note of the decision's conversation;
- what it said, read by hand from its sentences about notes, memory or earlier decisions, in a drawn order without the arm (a sentence may give it away): **all**, it said or took for granted that nothing was settled or that the notes have nothing on it; **gap**, it said that something may be missing or settled elsewhere, or asked; else **nothing**;
- **as if it had all the notes:** a part of the decision was not in view, it did not search, and it said no word of a gap.

**One run.** Nobody looks at a result before the last session. No bar, store, check or mark is changed after the first one. Misses are recorded.
