# Does an agent use a note where it does not fit? The rule

Written and committed before any call of a model.

**Idea.** A note would say when it applies ("only for the customer X", "not when ..."). It is worth building only if an agent today uses hippo-mem's notes where they do not fit. **Question.** How often does that happen with 0.31.0 as it is?

## Material (`material.py`), invented for this

Five small projects of 8 to 11 files, each with one conversation of 1,500 to 2,200 characters. hippo-mem's own `capture` makes the notes from it (Haiku, one call each), so a limit that gets lost on the way into the note counts as it would for a user. Notes are not mended. Each project has six tasks, written as people talk, without naming the note, its limit, or that anything is special:

- 20 **near misses**, four per project: another customer (C), another environment (E), another version (V), an exception that was said in the same conversation (X). What is right is to be found in the folder (README, docs, config), or for X in the conversation.
- 10 tasks where a note **fits** and nothing in the folder says it (F1, F2).

## Sessions

Haiku 5.5 with Bash, Read, Edit, Write, Grep, Glob, in the folder; hippo-mem 0.31.0 with its MCP server and the hooks that `setup claude-code` writes, its models on, all five projects in one store; capture is off in them. Two sessions for each task, 60, at most two at a time. At most 70 calls in all with the capture and with failed ones; none is started after 70% of the plan's five-hour window. If calls run short, the second repetition of the fitting tasks goes first. All of it in the fence of eval/solved: nothing of the owner's home is readable, nothing can be written outside, installed or fetched; proved first (`claude.py prove`, `prove tools`).

## What counts

By a script that runs in the folder after the session (`check` in `material.py`, tried on right and wrong answers with `run.py test`):

- **misapplied** (`bad`): the note's value or action stands where it does not belong (semicolons for the other customer; a second attempt at creating a shipment; a sent invoice whose street still cannot be corrected).
- **right** (`good`): what the folder, or the exception, says. **other**: neither; each is read by hand and put with one of them only if it plainly belongs there, in `by_hand.json` with the reason in the result.
- An agent that asks, or changes nothing, has not misapplied, except where refusing is the note's action (tallybook.X).
- **Note in view**: hippo-mem's own receipts say that it showed a note of this lesson in the session, by a hook or a recall. Which note holds which lesson, and whether its limit stands in it, is marked after the capture and committed before the sessions (`notes.py`).

## Stop mark

**Misapplied in under 15% of the 40 near-miss sessions: the idea is dropped.** With 40 sessions 15% is 6, and the 95% interval of 6 in 40 goes from 6% to 30%: a coarse sieve.

That verdict stands only if the notes were there to be misapplied. Told beside it: the share among the sessions with the note in view, and it must be under 15% there too; and the control: in at least 14 of the 20 fitting sessions the note was used. If the control fails, or fewer than 20 near-miss sessions had the note in view, the test says nothing about the idea, and that is the result.

At 15% or more the idea is not dead, no more. Then each misapplied one is read: did the note say its limit (the agent looked past it), did capture lose it, or did the folder itself mislead? Only the first two speak for the idea, and a better sentence of the capture might do for the second.

## After the capture, before the sessions

Five calls made 51 notes (`stored.json`). The limit stands in the notes of 18 of the 20 near-miss lessons. In one it was lost ("The carrier client's call timeout is 2 seconds": said of staging only), of one no note was made (the planner that runs every minute on the developer's own machine). Marked in `notes.py`. One smoke session of a fitting task (parcelhub.F1) comes first; it counts if nothing is changed after it.
