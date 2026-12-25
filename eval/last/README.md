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

## Result: failed

Run once, on the code of the commit before this record. 14 model calls in all,
8 for development and 6 for these cases, $0.46 at list price.

| | needed | came out | |
|---|---|---|---|
| 1. sorted right, of the thirty | 28 | **26** | failed |
| 2. "shown" said of a note that was not | 0 | 0 of 66 | held |
| 3. false reasons | 0 | 0 of 66 (in small stores only: see "Full stores") | held |
| 4. numbers noted = raw output | all | 66 of 66 | held |
| 5. output as before, byte for byte | all | 66 of 66 | held |
| 6. prompt hook, ms more: alone | at most 1.0 | +0.88 (95% -2.02 to +3.20) | held |
| 6. with a server open | at most 1.0 | **+2.99** (+0.05 to +5.26) | failed |
| 7. nothing left after forgetting, either build | 0 rows | 0 rows, no word in the files | held |
| 8. 2,000 events; the build before works | yes | yes (`tests/last.rs`, `older.py`) | held |

The build before against itself: -0.57 ms (-3.36 to +1.61) alone and +0.21 ms
(-1.78 to +3.52) with a server. The machine was busy (load 17), so the timing
cannot tell 1 ms from none; it still counts as failed.

A longer run made afterwards to look into it (30 rounds, n=1,200; it replaces
nothing) came out the other way round: +2.03 ms (+0.52 to +3.82) alone, -0.26 ms
(-1.77 to +1.20) with a server; the build before against itself -0.06 and
-0.66. So the note may cost up to some 2 ms of a hook of 145 ms, and "at most
1 ms" is not shown. `older.py` was written after the rule, for points 7 and 8.

The thirty: never stored 8 of 10, not shown 9 of 10, shown 9 of 10. **All 66
are worse: 47 right** (never 13 of 15, not shown 21 of 31, shown 13 of 20). The
thirty flatter it, since the third project's cases and most of the second's
come after them. `hippo recall` alone: 15 of the thirty, 28 of 66.

All 19 misses are in finding which memory the user means; none is in the record.

- 14 were told "Not stored: no memory of any project says this" of a rule that
  is stored. That sentence is false there, though point 3, which looks at
  reasons only, does not count it. The right note was named right below, as
  "the closest, if you meant that", first in 13 and second in 1, with whether
  it was shown.
- 5 got the answer for another note. In 3 of them, one among the thirty, the
  answer was "shown": true of the note printed, not of the rule asked about.
  Point 2 as written counts the note named; by the rule asked about it would
  have failed too. That reading was settled before the run (`run.py`).

On the last 44 development cases, which the cut-off was fitted to, it was 27 of
the thirty and 39 of 44: already under the bar.


# Second version: the user picks

The first version decided from the user's words which memory they meant, and was
wrong too often. This one never does. `hippo last` lists what the session got,
`hippo last "#12"` says of one memory whether it was shown, or why not, and
`hippo last "use pnpm"` lists the five closest memories, likeliest first, each
with that same answer. It says that hippo can't tell which one is meant, and
that the rule is probably not stored if none is.

Changed for time: a prompt for which nothing matched writes nothing to the
database (a line in the session's state, which the hook writes anyway); a note
is one transaction, and moves the write-ahead log into the database once that
has 100 pages, where the first version let it grow to 1,000, which every next
hook read through first; and a running server no longer looks through its index
again because of a note (a unit test holds it to that).

## Rule, written before the new cases

All cases so far, the 66 of the first test included, are development only here.

**Cases.** 168 from Sonnet 5.6 (`write.py --even`), 14 calls: 7 new projects,
8 cases each of never stored, not shown and shown. "Not shown" are, per project,
two each of another project's, replaced and not matched, one each of expired and
saved later. The writer knows nothing of how hippo works. The projects: "a
browser extension that saves recipes (TypeScript, Vite, WebExtensions)", "a Rust
service that routes parcels for a courier cooperative (Axum, Postgres, Kafka)",
"a Django site for a community theatre's tickets and volunteers", "an iOS app
for tracking houseplants (Swift, SwiftUI, CloudKit)", "the infrastructure of a
small hosting company (Terraform, Helm, Argo CD)", "a Unity puzzle game for
mobile (C#, Addressables)", "a payroll system for a chain of bakeries (Java,
Spring Boot, Oracle, Maven)". If a reply is not JSON, that call is made once
more. Played once, by `pick.py`.

**Truth** does not come from hippo's record: shown is what the raw output
holds; the rest is worked out from the store, and from the scores that `recall
--explain` of the build before gives right after each prompt.

It passes only if all of these hold:

1. Of the stored rules the right memory (for a replaced one: the old one) is
   among the candidates in at least 90%: 101 of 112. With that many the 95%
   interval of a bare pass is 83% to 94%; were the true share 80%, 101 or more
   would come out less than once in 100 times. It is also reported how often it
   is first. By the way: how often `hippo recall "<rule>"` lists it.
2. Every status and every reason printed for any candidate is true, and so is
   the whole answer for the right memory by its number: 0 wrong. A line that
   `pick.py` does not know counts as wrong.
3. For rules never stored, nothing is printed but the fixed sentences, the
   candidates and what is said of each: no claim that the rule was stored or
   shown.
4. The numbers noted as shown are exactly those in the raw output, for every
   event played, and the output of hooks and server is the same, byte for byte,
   as with the build before.
5. After `hippo forget`, by this build and by the one before, no row and no
   session file names the memory in a note, and no note holds a word of a memory
   or a prompt. (Each event keeps the highest number given out by then, a counter
   that SQLite keeps anyway.) At most 2,000 events in the database and 100 silent prompts a
   session. The build before opens the store, recalls, saves and forgets
   (`older.py`, `tests/last.rs`).
6. The prompt hook takes at most 1.0 ms more at the median of the paired
   differences, with the upper end of its 95% interval at most 2.0 ms, in each of
   three settings: alone, with a server that has the database open, with 1,000
   memories; 1,000 interleaved rounds each (`speed2.py`). The build before is
   measured against itself in the same rounds: where that interval is not within
   1.0 ms of zero the result is "can't tell", which is not a pass. At most three
   attempts, all reported. Measured on a quiet machine, later than the rest.
   Reported beside it: prompts with and without a reply apart, and how long a
   `recall` takes right after a hook.

## Result: all six points held

Run once, on the code of the commit before this record; what was changed later
is below. 14 model calls, $0.49 at list price, none repeated. 168 cases: 56 never
stored, 58 not shown, 54 shown (4 written as shown were not, and 2 the other way
round; what happened counts).

| | needed | came out | |
|---|---|---|---|
| 1. right memory among the five | 101 of 112 | 110 of 112, 98.2% (95% 93.7% to 99.5%) | held |
| 2. wrong statuses and reasons | 0 | 0, in 1,298 lines about 840 candidates and 112 whole answers (small stores only: see "Full stores") | held |
| 3. never stored: claims beyond the list | 0 | 0 of 56 | held |
| 4. numbers noted = raw output; same bytes | all | 168 of 168; 168 of 168 | held |
| 5. nothing left, bounds, the build before | yes | yes (`older.py`, `tests/last.rs`) | held |
| 6. time, three settings | median 1.0 ms, upper end 2.0 ms | +0.70 ms and +0.97 ms at most | held |

The right memory came first in 105 of 112 (93.8%, 87.7% to 96.9%), second in 5,
and was missing in 2: "no panicking shortcuts" (never call `unwrap`) and "safe to
process twice" (idempotent consumers), both notes of another project that share
no word with what was asked. Not shown 56 of 58, shown 54 of 54. `hippo recall`
with the same words lists it in 74 of 112 (66.1%): it looks only in this project
and leaves out what is expired or replaced.

What this does not say: that a user picks the right one, and that a rule nobody
stored is recognized as such. For those 56 five memories are listed too, under
the sentence that the rule is probably not stored if none is it.

On the 150 development cases it was 114 of 115, 107 of them first. There
`pick.py` found one wording to be false in 6 lines: "it matched, but others
matched better", said of notes that came close behind the best match but under
the threshold. It now says "others matched better, and at most a few are shown".

## Changed after the run

A fault found by reading, not by the cases, in how a running server tells that
only notes were written (`Engine::index`, `last::mark`). A server saved, forgot
or replaced a memory itself; then the database was restored under it from a copy
made before, which brought the old mark back; and the server went on with
memories the database no longer had. The release before looked again. A test
showed it (`a_copy_restored_over_the_servers_own_writes_is_seen`). Now a server
skips the look only if it has itself written nothing but notes since it read the
mark, and a mark counts only while all three triggers behind it are there.

This touches when a server looks through its index again, and nothing of
matching, noting or wording. Checked by playing the same 168 cases once more, to
see that nothing else moved, which is no new result: all 168 answers and all 112
whole answers are the same, clock times aside, and the figures above come out the
same. The time (point 6) was measured on the changed code:

## The time

First attempt, 2026-12-25, on an M3 Pro in ordinary use (load 3.6 at the start,
8.6 at the end). 1,000 interleaved rounds a setting; differences from the build
before, in ms, with the 95% interval of their median. The hook takes about 82 ms
in all.

| | the build before, again | this one | |
|---|---|---|---|
| alone, 80 memories | +0.10 (-0.33 to +0.44) | +0.14 (-0.27 to +0.55) | held |
| beside a server, 80 memories | -0.08 (-0.35 to +0.28) | +0.15 (-0.11 to +0.40) | held |
| 999 memories | +0.22 (-0.30 to +0.58) | +0.70 (+0.34 to +0.97) | held |

Only prompts that got a reply: +0.56, +0.57 and +0.54. Beside the rule: a
`recall` right after a hook takes 1.9 ms more (+1.55 to +2.20) on 66 ms, since it
writes its note too.


# Full stores: reasons that were false

**Both tests above were passed on stores of 78 notes, and 0.17.1 and 0.17.2 gave
false reasons in larger ones.** A project had 45 notes there. A session start
looks at every memory with a key, the 60 newest without one and up to 40 older ones the user corrected; 45 are never
more than that, so no case could show what is said of a memory it does not look
at. That was "it did not make the start brief: no room". The check could not
have found it either: it asked only whether the brief was nearly full. It came
out by chance, in eval/obey, where 52 of 72 rules in stores of 310 had never
been looked at.

`full.py` goes through every reason in stores of 332 to 357 memories (twelve of
those that eval/obey fills, dated over half a year, with memories added that
are expired, replaced, another project's, another session's, corrected, or read as an instruction, 16
playbooks and a manifest), and works out each time what the code did. Twelve
events a store, a session each. It was written with the mending, on the same
stores: it says what is wrong, and is no blind test.

| | 0.17.1 | mended |
|---|---|---|
| lines read | 7,653 | 8,916 |
| true | 5,011 | 8,429 |
| **false** | **342** | 0 |
| no ground for it | 1,787 | 0 |
| "hippo can't know why" | 513 | 487 |

(More lines after, since a start's note names more memories, and all in a note are asked about.)

What was false, and what it says now:

- **Session start, "no room"**: false for 150 of 281, which it never looked at. Now "it was not among
  those a session start looks at: it has no key, and is older than the 60 newest
  without one". A start notes all it looked at, so this is no guess. For a
  start that an older hippo noted, `last` says that it can't know.
- **Prompts, "below the threshold", of a playbook**: false for 180. They fitted, as did the one shown; one at most
  is. Now "it did not surely fit the prompt, or another playbook fitted better".
- **`recall`, "not among the closest"**: false for 12. They were closer than one in the reply, and gave way to the
  reply's length or its limit. Now it names what can have been the cause, and not which it was: "not
  close enough to what the agent asked, not of the time it asked about, or it
  did not fit".

What had no ground:

- **Prompts, "below the threshold"**: 1,787 of 3,004. Only the 20 closest by words and word vectors are
  compared in full and get a score. Now "not among the closest few, which alone
  are compared in full, or below the threshold". Which of the two is not noted:
  most prompts match nothing, and those write nothing to the database.

Mended by reading the code, and not or hardly met in these stores: a fact from a manifest held back from a
prompt that does not ask for it ("others matched better" before); "about
something else than was asked", which was said of every memory over the
threshold and holds for the best one; and "no room" at a prompt, which also hit a
memory that would have fitted but came after one that did not. The reasons of
model mode and "its name only" were read, not played.

Still true of it: where more than 30 memories match a question about a time,
`last` can't tell why one was left out, and says so (485 of the 487).

The start hook takes 0.94 ms more (95% +0.64 to +1.15, 300 interleaved rounds in a
store of 309, on 40 ms; the same build against itself +0.08) and its note about 1.9 kB.
The text of a session start is the same, byte for byte, in all 330 rounds.
