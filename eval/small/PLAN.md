# All notes at the start by default, while they are few? The plan

30 December 2026, before anything here was measured. No model is called. Development only: all material is used up.

## What is known, and what is not

- [whole](../whole/README.md) built `--all-notes` and kept it off: a session that needs nothing gets about 2,700 tokens more at 50 notes (its bar 8). It measured 50, 320 and 1,000 notes of one library at one prompt, reckoned
  that 2,400 to 3,400 tokens would pay for themselves *if* agents did as well as with a file, and named 3,000.
- [sdebench/whole](../sdebench/whole/README.md) then ran it: 68 of 81 bugs against 53 by default, with 320 notes, at 2.6 times the cost of a session. It says itself that this is no proof for small projects.
- Not known: how much of what is needed a *small* project misses today, as it grows; how that is over a session of several messages; what share of a session's cost all notes would be there; whether the default should change. That is asked here.

## 1 and 2: what stands before the agent

**Projects that grow conversation by conversation.** (a) 14 invented projects of six conversations each, read by `capture`: six of [unseen/blind](../unseen/blind/RESULT.md) and eight of [together](../together/PLAN.md) (both sets, the conversations of a name taken as one project).
After each conversation, in the order of their days, the project has the notes so far: 5 to about 80. (b) sde-bench's bugs in stores of about 10, 20, 40, 60 and 100 notes: the bug's own conversation and others of the same library, drawn with a seed, whole conversations.
Sizes are put in classes by the notes that hold: up to 7, 8 to 14, 15 to 29, 30 to 49, 50 to 79, 80 to 130, named 5, 10, 20, 40, 60, 100.

**First tasks.** Every task whose decision has been settled by then. (b): the bug report as sde-bench puts it.
**Sessions.** The 18 of six to eight messages in unseen/blind, whole project only, and with fewer conversations where all their decisions are settled already.
**Messages that need nothing:** `open` and `ordinary` of unseen/blind, `open` and `small` of together.

**Arms:** `today`, the build of 0.33.0 at its defaults; `server`, the build frozen for eval/first, whose running server chooses the notes (being reworked, a development figure); `all`, 0.33.0 with `--all-notes 24000`.
Hooks only, run as Claude Code runs them. Not in it: what the agent gets by `recall` and the second look, so `today` is somewhat too low.

**Measured:** the parts of the decision that stand in a shown note, by those that any note of the store holds, after the start, and after the message; tasks with all parts; characters of the start and of each message, by 2.7 a token; notes said twice in a session.
Means over tasks, 95% ranges by drawing projects again (b: bugs).

## 3: the price

List prices as in [whole/cost.py](../whole/cost.py). What a session of 5, 20 and 60 requests costs is taken from our recorded sessions (tokens read from the cache, written to it, and answered, by request); where none is that long, continued by the growth seen, and said so.
All notes add: written to the cache once, read at each further request; and once more in full if nothing is cached. Less what the prompt hook then no longer says.
From the code and, where it can be done with hooks alone, tried: compaction, resume, subagents, several projects, global, private and team notes, and the step at which the notes stop fitting.
For the edge, reckoned from the shown numbers: just above the limit, the newest whole conversations up to the limit with today's prompt hook, against today.

## 4: the harm

Only what our records say: applies, needless, sdebench/whole, second.

## What is proposed, and by which rule

A limit out of 1,000, 2,000, 3,000, 4,000, 6,000 and 8,000 tokens: **the largest at which a project just under it makes a session of 20 requests at most 10% dearer**, for Haiku 5.5 and for Opus 5.6, with a cache of five minutes.
**No proposal at all if `today` already has 90% of the parts in view at the first task in projects under that limit**, or if `server` has them.
Whether agents then do better is for a test with sessions; it is designed here and not run.
