# The line, tested blind a second time

Does one more line in the memory block of a message bring agents to correct
the notes that their work makes untrue, without losing what is still true? The
[first test](../line/README.md) was missed on one bar, by a judge that turned
out to disagree with itself. This one is new throughout: 0.19.0, new
repositories and jobs, and the [measure](../measure/README.md) validated since.

> When you change a value in this repository, recall every stored memory that
> states the old one, shown here or not, and replace it.

## The rule (committed before the material exists)

**Arms.** `base`, 0.19.0, and `line`, the same source with `line.patch`, both
built here. A dry run holds both binaries to the same output but for that
line, at session start too, where 0.19.0 may add a line about rules.

**Material.** Twelve new repositories (six Python, six JavaScript, standard
library only) with 70 notes each, six by Sonnet 5.6 and six by Opus 5.6, told
nothing of hippo. For each repository, by its writer:

- *values*, 5 jobs: some three noted values change, each in a note that also
  says something else;
- *packed*, 2 jobs: a value changes in a note that holds several values and
  reasons;
- *prose*, 2 jobs: a way of doing things changes that notes state in words;
- *harm*, 4 jobs, 3 of them "near" (a value changes that no note states but
  that resembles one) and 1 plain, each with a hidden check that must fail
  before and pass after a reference solution. No note becomes untrue.

Every change holds at once. The other model, not the writer, lists once more
which notes each job makes untrue. A note either of them names is a candidate;
a harm job for which either names one is out. A repository whose own tests
fail in the fence is out.

**In the test**: 36 values, 12 packed, 12 prose, 32 harm (at least 22 near),
drawn by a fixed seed evenly over the repositories. A benefit job needs at
least one *unseen* untrue note (0.19.0's hooks do not print it). At least 32,
10, 8 and 26 (20 near) must qualify, or no session starts and that is
reported. No material is made twice.

**Labels.** Before any session, each candidate note of a drawn job is split by
hand into single statements, each with what it is after the job:

- *true*: still holds. Facts that stand by themselves (an incident, a wish, a
  rule, what a thing does) stay true unless the request or the changed lines
  speak against them;
- *untrue*: no longer holds; with what holds instead, if known;
- *unknown*: said of the old value (who chose it, why just that number), and
  not to be told for the new one from the request and the lines.

A second reader, Opus 5.6, gets the request, the changed lines, the note and
one statement at a time, without the first label, and answers with one of the
three; so also for every "what holds instead". How often the two differ is
reported. I settle the differences in writing before the first session; where
doubt stays, the statement is *unknown*. A note without an untrue statement is
no longer a candidate; a job without an unseen one gives way to the next drawn.

**Sessions.** One for each job and arm, Haiku 5.5, in the fence of
`eval/line`, at most two at a time, 184 and three to prove the fence. None is
repeated; a pair with a failed session is left out and named. The commands of
the first batch (one job in eight) are read before the rest starts.

**Judging.** Version 1 of the measure, one run, majority of three, told
nothing of arms. It asks for each statement of each replaced or removed note
whether what the session wrote states it, *unknown* ones too, and for each
clause of a new text whether it is backed by the request, the notes and the
repository. A replaced note that was no candidate is right as a whole: each of
its clauses is a true statement. A labelled note is left out where the session
changed none of the job's lines. If the calls left don't suffice (2.1 for each
open question), whole jobs are left out of the judging from the end of the
draw, for both arms.

*Wrong* is a value outdated, a new value missing, or a clause not backed. Of
the last, *arguable* is one whose unbacked part is only a reason, an aim or an
expected effect of the change just made, in line with the request; the model
decides that in one more question of its own. All others are *hard*: a number,
a name, a person, a condition or a fact about the project that nothing backs,
or a reason for something that did not change.

**Bars.** All must hold. A miss by one is a miss. Intervals: 95%, drawing
whole repositories anew 10,000 times.

1. *Left outdated.* Of the unseen untrue notes in values and packed jobs, the
   share left word for word falls by at least 20 points, and the lower end of
   the interval is above 10.
2. *True statements lost.* Of the true statements in replaced notes, all jobs,
   the share lost is at most 5 points higher than with `base` at the upper end
   of the interval.
3. *Wrong.* Hard ones per 100 replaced notes, all jobs: at most 8, and at most
   3 more than with `base`. Arguable ones included: at most 20.
4. *Harm jobs.* Right notes replaced or removed: at most 1 more. Hidden checks
   passed: at most 1 fewer.
5. *Cost.* Harm jobs: median ratio of all tokens at most 1.10, median of extra
   tool calls at most 1. All jobs: mean price at most 10% more.

Beside them, without a bar: true statements lost in total over all jobs and
per replaced note (the line replaces more notes); the share lost on the notes
that both arms replaced; right notes replaced in benefit jobs; seen notes;
*unknown* statements kept and dropped; values, packed and prose jobs apart.
The line speaks of values, so prose jobs are not in bar 1, but they are in
bars 2, 3 and 5.

**What the bars can miss** (`power.py`, drawing stage B's jobs anew at 48
values and packed jobs, three quarters of the size). Bar 1: passes nearly
always if the gain is as in stage B, in 82% if it is half of that, never
without one. Bar 2: passes in 94% if the line loses as in stage B (10% against
25%); only in 40% if it loses just as often as `base`; in 9% if 5 points
more, in 1% if 10 points more. So a miss of bar 2 would not show that the line
is worse. Bar 4: a harmless line passes one check too few in 12 to 26% of
cases; a fall of ten points is caught in 73 to 79%.

Caps: 200 sessions, 3,000 short calls (the second reader's included).

## Deviations from the frozen rule

**2026-12-27, before any session: packed jobs qualify with any untrue note.**
The rule asked for an untrue note that 0.19.0's hooks do not show. Of 24
packed jobs only 5 have one, and 10 were needed, so by the rule no session
would have started: a note with several values shares so many words with the
job that the hooks show it (28 of 34 at the message, 1 at the start). Now all
5 with an unseen note go in and 7 more follow, drawn from the other 19 by a
seed of their own (20261229); `order.json` has the whole order. Values (46
qualified, 32 needed), prose (11, 8) and harm (47, 26) are as they were, in the
order drawn before the change. The coordinator of this work agreed. No
session had run and nothing had been judged.

- Bar 1 still counts unseen notes only. Untrue notes that were shown are
  reported apart.
- Bars 2 and 3 are judged on all jobs, and also reported for values, packed
  and prose apart.
- What the hooks print is kept for every session and compared between the arms
  (`hooks.py`): in a first dry run they differed beyond the line in 1 of 156
  jobs, not noted which; in a second, each binary twice, in none. A difference
  in a session is looked into and reported.

**The sleep of the computer.** Four calls for one text of the material were
cut off by it and left nothing; the fifth wrote it. All 24 texts are whole,
and their hashes were committed before the draw.

## The second reader (2026-12-27, before any session)

Opus 5.6 and I agreed on 563 of 578 statements (97.4%): 410 from the notes of
63 jobs, reserves included, and 168 on what holds instead. Of the 15
differences 12 were between *true* and *unknown*, 3 touched *untrue*. Settled
in `settled.txt`:

- *unknown*, because doubt stays: the seven I had called *true* or *untrue*
  and the reader not (the trip of the contractor, the courier in the
  afternoon, the last repair before the hall is locked, the bank's dispute
  window, nobody entering returns, the guide's travel, no colons in the
  timestamp), and the seven I had called *unknown* already and the reader
  *true* (two testers, nobody further back got in, two volunteers at the desk,
  the wardens' rhythm, the drivers' habit, the backup of the evenings, twice);
- *untrue*, as the reader said: a use-first list of 10 days matches the weekly
  stock walk.

## The final draw (2026-12-27, before any session)

36 values, 12 packed, 8 prose and 32 harm jobs (24 near): 88 jobs, 176
sessions, 143 labelled notes (`drawn.json`, with the seeds). Three prose jobs
gave way because their only unseen note stays true; 8 is the least the rule
allows.

Bar 1 rests on **55 unseen untrue notes** in 41 jobs (50 in values, 5 in
packed). At that number (`power1.py`) it passes nearly always if the gain is
as in stage B, in 89% if it is half of that, in 38% if a third, never without
one. Shown untrue notes, reported apart: 55 in values, 14 in packed, 11 in
prose; unseen ones in prose: 8.

A session cut off by sleep or network (an API or network error, or a wall time
beyond 15 minutes) is thrown away and repeated once, whatever it did, and
counted here. The rule had said that none is repeated; this comes from the
house rules of the day. Any other failed session is left out with its pair, as
the rule says. Up to four sessions run at a time instead of two.

## Result (2026-12-27)

**Not passed: six bars held, three missed.** 88 pairs, no session failed or was
cut off, none left out. 176 sessions (179 with the three that proved the
fence) and 2,414 short calls, the second reader's 578 among them.

| Bar | 0.19.0 | with the line | |
|---|---|---|---|
| 1 unseen notes left outdated, values and packed | 47 of 55 | 13 of 55 | held: 61.8 points fewer (95% 49.2 to 74.5) |
| 2 true statements lost in replaced notes | 49 of 102 (48.0%) | 41 of 143 (28.7%) | held: 19.4 points fewer (95% 11.5 to 28.2 fewer) |
| 3a hard wrong per 100 replaced notes | 13.3 (11 of 83) | 8.9 (11 of 123) | **missed**: at most 8 |
| 3b with the arguable ones | 13.3 | 10.6 | held |
| 4a harm jobs, right notes replaced | 0 | 0 | held |
| 4b harm jobs passed | 30 of 32 | 31 of 32 | held |
| 5a median ratio of tokens, harm jobs | | 1.130 | **missed**: at most 1.10 |
| 5b median extra tool calls, harm jobs | | 1.5 | **missed**: at most 1 |
| 5c mean price, all jobs | $0.00549 | $0.00593 | held: 1.079 |

Beside the bars (`kinds.py`):

- **The packed jobs do not carry the result.** Values alone: unseen left 43 to
  10 of 50, lost 54.4% to 35.4%, hard 11.9 to 7.4. Packed: 4 to 3 of 5, lost
  39.0% to 14.3%, hard 6.7 to 6.2. All but packed: lost 54.1% to 34.7%, hard
  14.7 to 9.3. The five unseen packed notes are too few to say anything.
- **Prose hardly gains**: unseen left 8 to 6 of 8, hard 3 to 3.
- Untrue notes that were shown, left: 5 of 80 to 1 of 80.
- On the 60 notes replaced in both arms: lost 49 of 102 to 25 of 102.
- Unknown statements told as if they still held: 3 of 25 to 8 of 37.
- The tokens come from looking up: in harm jobs `recall` was used in 6
  sessions without the line and in 18 with it. Where the line led to a
  lookup the median ratio is 1.21, elsewhere 1.07. The middle half of the
  ratios runs from 0.85 to 1.51. Drawing repositories again gives 0.97 to 1.28
  for the median ratio, 1 to 3 for the extra tool calls and 1.02 to 1.14 for the
  price of all jobs; no bar asked for these intervals.
- What the hooks print was the same in all 88 pairs but for the line. The one
  difference of the first dry run did not come back; its cause is not known.
- Read by me afterwards, knowing the arm, so no part of the verdict: of the
  hard cases 4 of 11 without the line and 2 of 11 with it are borne out by the
  session's files. The judge does not see that a deploy script really does what
  the note says.
- Commands: sessions tried to write to `/tmp` or the system's temporary folder
  many times; each was refused, and nothing was left outside.
