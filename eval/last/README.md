# "The agent ignored my rule": which of three was it?

`hippo last "<rule>"` should say whether the rule was never stored, was stored
but not shown (and why), or was shown. Before this, nothing in hippo could: the
session's state keeps the numbers of memories shown, for `since`, but not when
or how, drops them on compaction, has no reasons, and no command reads it.
`hippo recall` tells whether something is stored now, not what a session got.

## The rule, written before the thirty cases exist

**Cases.** Written by Sonnet 5.6 (`write.py`), which is told what the notes and
the complaint are for and nothing of how hippo works; a call for each project's
notes and a call for its cases. The three projects: "firmware for e-ink signs at
bus stops (C++, PlatformIO)", "a data pipeline for a network of public libraries
(Python, dbt, Airflow)", "a Ruby on Rails app for a group of veterinary
clinics". They are written after this rule and the code are committed. The user
names the rule in their own words, 2 to 8 of them. The cases the code was
developed on come from the same instructions for four other projects, with 60
rules written by hand for matching a rule to its note, and count for nothing
here.

**Play** (`run.py`). Each case has a store of its own: the project's 45 notes,
8 of the user's, 25 of a third project. One session through the real hooks: its
start, three prompts, and in every third case a `recall` by the agent. Then
`hippo last "<rule>"`, once.

**The truth is not taken from hippo's record.** *Shown*: the note's line, with
its number and first 40 characters, is in the raw output of a hook or tool.
*Not shown*: it is stored and is in none. *Never stored*: the writer says so.
So a case written as "shown" that hippo did not show counts as what happened.

**The thirty** are the first ten of each truth in the order written; of "not
shown", from the cases written as such, the first two of each cause: another project's, expired, replaced, saved
later, not matched. (With fewer than ten, all there are, and it is said.) The
others are run and reported beside them.

It passes only if all of these hold:

1. At least 28 of the 30 sorted right, about the right note where there is one.
2. "Shown" is said of no note that was not, in any case played.
3. No reason given is false, in any case played. For the first four causes the
   reason must be that cause, for every event of the session. For "did not
   match", at least as many messages must score below the threshold, by
   `hippo recall --explain` of the build before; for "no room at the start",
   the brief must have been full.
4. For every event played, the numbers noted as shown are exactly those in the
   raw output.
5. What hooks and server print is the same, byte for byte, as with the build
   before.
6. The prompt hook takes at most 1.0 ms more at the median of paired
   differences, runs interleaved, both alone and with a server that has the
   database open (`speed.py`); the build before is also run against itself.
7. After `hippo forget`, by this build and by the one before, no row of the
   notes names the memory, and the tables never hold a word of a memory or a
   prompt. (Each event keeps the highest number given out by then, a counter
   that SQLite keeps anyway.)
8. The notes stay within 2,000 events, and the build before opens the store,
   recalls, saves and forgets as usual.

Beside it, for comparison: what `hippo recall "<rule>"` alone would have
said, taking "no memory" for never stored and anything else for shown.

Whatever comes out is written below. Nothing is changed after the run.
