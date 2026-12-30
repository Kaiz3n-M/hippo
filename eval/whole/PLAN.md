# All notes at the session start, while they are few

Written before anything here was built or measured. Development only: the bugs of [sdebench](../sdebench/) and both sets of [together](../together/) are open.
No figure from here is a claim about agents; that needs a run with sessions.

## Seen before this was written

- In [sdebench/live](../sdebench/live/README.md) the arm with the plain file fixed 47 of 81 bugs, hippo-mem 40, no memory 3.
- **That file was not loaded in every session, as the document there says.** In all 99 sessions the first request had as many tokens as without the file
  (difference -2 to +5; the whole file is about 23,000). The agent found it in the folder and opened it, or not. Of the 81 sessions, 44 read all the bug's own notes from it
  and 39 of those fixed the bug; 34 read none of them and 6 did; 3 read some and 2 did. The agent chose, so this is no comparison, but "all notes in every session" was not tried.
  Why it was not loaded is not known. (Found later: README.md.)
- 62,623 characters of it were 22,889 to 22,965 tokens: 2.7 characters a token.
- Claude Code gives the model at most 10,000 characters of one hook's output, else the first 2,000 and a file name. Each hook of an event is measured on its own (its hooks reference).

## What is compared

1. `today`: the brief (1,500 characters), as in 0.31.0 (the control binary).
2. `whole`: every note that today's brief could show, grouped by conversation, else by day; superseded ones out. In as many hooks as it needs, each under the limit.
3. `index`: all of them, a number and the first 60 characters each.
4. `filled`: notes up to a budget, one hook (9,500 characters) and 3,000 / 8,000 / 24,000 tokens. "The ones most used first" can only be tried where use is known: hippo-mem keeps
   what was shown for seven days, and these stores have no use. Here it is the newest first, and it is said so.
5. The prompt hook with `whole`: a line of numbers in place of notes that the session start gave.

A file that Claude Code loads by itself (`.claude/rules`) is not built: it speaks with the voice of the user's own instructions, and notes are not that.

Stores: 50, 320, 1,000 and 5,000 notes; 27 bugs with their own notes and others', and the two sets of `together`.

## Rule

The setting is offered if bars 1 to 7 hold. It is **on by default only if bar 8 holds too**. The budget that the documents name is the largest at which the arithmetic of bar 9 is not worse than `today`.

1. While all fit the budget: every own note that is not left out for a reason of today's is in view after the start, 100%, at every size that fits.
2. Notes of other projects, ended, private, replaced, instruction-like ones and secrets: none in the output, in tests of each kind. A note that the prompt hook only points at was given in this session, and has not changed since.
3. Setting off: output of session start and prompt is the same byte for byte as the control's, on every store.
4. Above the budget: the same byte for byte as today's.
5. Time of the session start, medians of at least 40 pairs: off at most +3% (upper end of the 95% range +5%); on, within the budget, at most 20 ms more for the slowest part; on, above the budget, at 5,000 notes at most 5 ms more.
6. No part is over 10,000 characters, and the tokens reckoned are not more than 10% under the real ones where those are known.
7. With `whole`, what the prompt hook adds at a prompt that bears on given notes falls by at least 70%; at a prompt that needs nothing it does not grow.
8. **A session that needs nothing**: what it gets in all (start and prompts) is not more tokens than `today`, at every size that fits the budget. If it is more, the default stays off.
9. Arithmetic at list prices, with cache: what a session of 1, 7, 30 and 100 requests costs more, in tokens written and read and in dollars; and how many more fixed bugs in a hundred would be needed for the same cost a fixed bug.

A failed bar is reported as failed. Changes after the first measurement are listed below with their reason.

## Changes after the first measurement

1. First form: at a prompt that bears on given notes the hook's text fell by 69.9% (50 and 320 notes); **bar 7 asks for 70% and was missed**. The rest was a line about changed values,
   repeated at each prompt. It now stands once behind the notes at the start, and is left out where only numbers are shown.
2. First form: **bar 5 was missed with the setting on**: +26 ms at 50 notes, +70 ms at 320, +218 ms at 1,000 (above the budget) and +8 ms at 5,000. It read and prepared every note before
   it found that they do not fit. Now it looks at the newest 400 first.
3. Two notes of which one seems to say that the other has changed are marked so where the hook or `recall` shows a few that match. Over all notes these marks were mostly wrong
   (170 in 35 stores; "boltons dropped Python 2.6" was called superseded by a note on something else, and parts of a decision by another part of it). They are left out here:
   "newest value only" is what the store knows as replaced.
4. After change 2 and 3 bar 5 was measured again, and also with budgets of 3,000, 8,000 and 12,000 tokens, which the plan did not name. 24,000 still misses it. The results are in README.md.
5. The most is 8,000 tokens, where bar 5 holds. 24,000 only with `HIPPO_TEST_ALL_NOTES_MOST`, for a test with agents.
