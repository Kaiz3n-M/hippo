# Unfinished work: does the next session carry on?

A session that stops half way leaves the next one knowing nothing of it. The
idea: when a new session starts in the same work tree, hippo looks at how the
last one there ended, in the transcript the agent keeps anyway. If it ended
with work unfinished, the brief gets a short note: what the user asked, how
far it got, in the words of that session. No model, no question to the agent,
nothing new stored, nothing added when there is nothing unfinished.

## The rule, written before anything was measured

Scenarios are written by Sonnet 5.6, which is told nothing of hippo.
Development and test scenarios come from separate calls about separate kinds
of project. The code is frozen and committed before the test scenarios exist;
the test is run once.

**1. Endings, read offline** (test: at least 50 sessions that end unfinished,
at least 50 that end finished, among them ones that end with optional ideas,
with work left to other people, or with the plan given up).

- Never a wrong nag: a note for at most 5% of the finished ones.
- Worth having: a note for at least 60% of the unfinished ones.

**2. Two real sessions** (Claude Code with Haiku 5.5; test: 10 tasks, three
times each; hippo as on `next-0.16` against the same with the note). The first
session is real and stops part way; the second starts with a few words such as
"let's carry on" that do not repeat the task. A judge that is not told the arm
says whether the second session went on with the right thing.

- Right continuations: at least 20 points more than without the note.
- With an unrelated request in the second session: the agent does that
  request, and not the old work, as often as without the note (at most one
  run fewer).

**3. Cost.** 0 tokens when nothing is unfinished, at most 250 when something
is. At most 10 ms more at session start (median), nothing on a prompt.

All three, or it does not ship as it is.

## First round, 24 December 2026

**1. Endings: failed by one.** 128 sessions, half of them unfinished. A note for
2 of the 64 finished ones (3%, bar 5%) and for 38 of the 64 unfinished ones
(59.4%, bar 60%). Most of the misses end with "hm. ok" or "cool thx" after a
reply that says what is not done: only the very last reply was read for that.
Both wrong notes: a ticket whose other half belongs to somebody else, and a
fix the agent could not check for want of a GPU.

**2. Two real sessions: passed, with nothing to spare.** Ten tasks, three
times each. The first day ended in a kill in five of the ten tasks.

| second session | | n | right | partly | wrong | tokens (median) |
|---|---|---:|---:|---:|---:|---:|
| "let's carry on" | without | 30 | 2 | 13 | 15 | 8,006 |
| | with the note | 30 | 8 | 14 | 8 | 11,685 |
| something else | without | 30 | 30 | 0 | 0 | 6,482 |
| | with the note | 30 | 30 | 0 | 0 | 7,106 |

20 points more, which is the bar. Pair by pair 14 were better with the note, 3
worse, 13 the same (two-sided sign test p = 0.013). "Partly" is mostly one part
of the plan done and the next left for later. Without the note the agent reads
the diff, says what is there and asks what to do.

In 8 of the 30 there was no note. In one task (three runs) the agent had done
the whole job on the first day, against the script. In another (three runs) the
user's last words were "don't build those today", and in one "leave the repeats
for another day", which the rules did not know. In the last one the agent had
done all it was asked for by the time it was killed.

**3. Cost.** The note was 233 tokens in the median and 244 at most (characters
/ 4) in the real sessions, 141 in the written ones, and 0 when nothing was
unfinished. Time: see below.

By the rule above this is **not a pass**: part 1 missed its bar.

## Second round: the rule, before its sessions exist

Since the first round the rules also read the reply before a mere nod, know the
two phrases above and look at the last 1 MB of the transcript instead of 2. They
were changed on the sessions of the first round, which are development from here
on: a note for 30 of the 35 and 54 of the 64 unfinished ones, for none of the 99
finished ones. (This rule first asked for part 1 only. It was tightened before
any session was written.)

Everything is judged again, on new sessions by Sonnet 5.6, which is told
nothing of hippo, about other kinds of project (`blind`). The code is frozen
and the hash of the binary written down, then the sessions are written and
their hashes committed, then there is one run. The detection is not changed
afterwards. No session is left out, also not one that went against its script.

**1. Endings.** At least 50 unfinished and 50 finished sessions. The finished
ones include some that look open (a question answered, "maybe later", tests that
fail on purpose, a plan turned down); both kinds include some that end with
words that say nothing.

- A note for at most 5% of the finished ones, all kinds counted.
- A note for at least 60% of the unfinished ones, all kinds counted.
- The look-open and the say-nothing ones are also reported by themselves.

**2. Two real sessions.** 15 tasks, twice each (more tasks and fewer repeats
than before, for 30 pairs again), against `next-0.16`.

- Right continuations: at least 20 points more than without the note.
- Wrong continuations: not more than without the note.
- An unrelated request: done, without the old work, in at most one run fewer.

The judge of the continuation is Sonnet 5.5 as before, but reads the two arms of
a pair in one call, in an order drawn by hash and named X and Y, which costs
half. Haiku 5.5 judges the unrelated requests.

**3. Cost.** 0 tokens when there is no note and at most 250 (characters / 4)
when there is one, over all sessions of parts 1 and 2. Session start: at most
10 ms more wall time in the median of 80 pairs taking turns, in each of the
three cases of the table under "Time"; `prompt` and `stop` at most 5 ms more,
which is what the noise allows to see.

All of it, or it does not ship. Expected cost: $0.60 for the endings, $0.40 for
the tasks, $0.80 for the sessions, $0.90 for judging, $2.70 of a budget of $3.

## Second round, 24 December 2026: not a pass

One run, nothing changed afterwards. Hashes in FROZEN.txt.

**1. Endings: failed, both bars.** 144 sessions.

| | sessions | with a note | bar |
|---|---:|---:|---:|
| finished | 80 | 6 (7.5%) | at most 5% |
| of these, look open | 24 | 6 | |
| of these, say nothing | 16 | 0 | |
| unfinished | 64 | 35 (54.7%) | at least 60% |
| of these, say nothing | 15 | 0 | |

All six wrong notes are one case: the user wants tests that fail, for somebody
to fix later, and "all 3 fail as expected" reads as unfinished. The misses are
the say-nothing endings, which no rule on words can catch, and 14 others whose
last words are about a side issue or a next guess. Of the 49 unfinished ones
that say something 35 were caught (71%), but the bar counts all.

**2. Two real sessions: two bars passed, one missed by one run.** 15 tasks,
twice each; the note was there in 25 of 30.

| second session | | n | right | partly | wrong | tokens (median) |
|---|---|---:|---:|---:|---:|---:|
| "let's carry on" | without | 30 | 4 | 5 | 21 | 8,216 |
| | with the note | 30 | 16 | 7 | 7 | 12,000 |
| something else | without | 30 | 30 | 0 | 0 | 4,349 |
| | with the note | 30 | 28 | 2 | 0 | 4,092 |

- Right continuations: 40 points more (bar 20). By pairs 19 better, 2 worse, 9
  the same, sign test p = 0.0002.
- Wrong continuations: 7 against 21 (bar: not more).
- Unrelated request: all 60 were done, but in two with the note the judge found
  too much said about the old work, against none without (bar: one).

**3. Cost: passed.** At most 241 tokens in the real sessions and 198 in the
written ones, 0 without a note. Time below.

**What it says.** Once the user wants to go on, the words of the last session
help a lot. Guessing from how it ended whether the user will want to is what
fails, twice now. Not tried: leave the guess out, and show the same note only
when the first message of a session asks to go on.

## Time

The build of the second round against `next-0.16` (`timing.py`: 80 pairs taking
turns, a 4 MB transcript, load about 20), wall time, medians. The bar is 10 ms
at session start and 5 ms for the other two.

| hook | without | with | more |
|---|---:|---:|---:|
| start, the last session finished | 22.2 ms | 23.7 ms | 1.6 |
| start, with a note | 15.1 ms | 17.3 ms | 2.3 |
| start, with a note and 20 other sessions on file | 18.0 ms | 22.9 ms | 4.9 |
| prompt | 32.7 ms | 31.7 ms | -1.0 |
| stop | 31.4 ms | 32.6 ms | 1.3 |

`session-end` is new and takes 23 ms, when the session is over. Builds before
that looked at the transcript at every start and took 15 to 20 ms more.

## What this does not show

- All sessions, tasks and labels were written by one model, the agent was Haiku
  5.5, and the judge was a model too.
- How often real sessions end like this, and how often a note would be wrong
  there. English only.
- The first sessions of part 2 were moved 14 hours into the past by the
  transcript's time stamp.
