# Close the books: correct a note in the session that made it wrong

A session changes a value in the code (a port, a limit, a schedule) and a
stored note keeps the old one. The idea: when the agent stops, hippo reads the
session's diff, finds the notes whose value stood in a removed line, and asks
the agent once whether they still hold. hippo changes nothing itself.

## Gate: is it needed at all? (written before any run)

**Question.** With hippo 0.18.1 as published, how many notes does an agent
leave outdated when its own work makes them wrong?

**Runs.** 12 sessions of real Claude Code with Haiku 5.5, one message each, in
12 repositories of `eval/settings` (sets that are used up), run once, one at a
time, isolated as in `eval/agentic`. The tasks are in `gate.json`. Each asks
for two values to change that two stored notes state; no task mentions notes
or memory. Six stores hold the repository's 22 notes, so that the start of the
session shows most of them; six hold 25 general rules of work besides, which
fill the start, so that a note is seen only if the prompt or a search brings
it up. Whether the text of a note was put before the agent is read from what
the hooks printed and what the tools replied, not assumed.

**Measure.** A note counts if the session did change its value in the files.
It is *left outdated* if it is still live, word for word, when the session is
over; whether a second note with the new value stands beside it is said
separately. It is *corrected* if it was replaced or forgotten.

**Rule.** Under 25% of the counted notes left outdated, all sessions together:
stop here and build nothing. Otherwise go on. Both groups, shown and not
shown, are reported with their numbers. A session that fails for a reason
outside hippo and the agent (network, limit) is repeated once.

## Result: stopped at the gate, nothing built

12 of 12 sessions ran, none was repeated; both values were changed in each.
`gate-result.json` has every note and every call to hippo.

| | notes | left outdated |
|---|---:|---:|
| all | 24 | **5 (21%; Wilson 95%: 9 to 40%)** |
| shown to the agent | 21 | 2 |
| not shown | 3 | 3 |
| small stores | 12 | 3 |
| large stores | 12 | 2 |

Under 25%, so by the rule this stops. In 11 of 12 sessions the agent
corrected at least one of the two notes unasked, 19 notes in all; no other
note of the store was lost. "Shown" is 19 notes that the prompt hook brought
up and 2 that the agent found with a `recall` of its own; the start of the
session showed none of the 24.

- The two shown and left are one session: the agent saved both new values in
  one new note and replaced neither old one.
- The three not shown were each the second value of a session whose first
  note was shown and corrected.

**What this does not say.** The interval holds 25% well inside it: the gate is
a decision, not a proof that the need is small. And the result hangs on how
often a note is shown. All three unseen notes were left, 2 of 21 seen ones; at
those rates the total passes 25% once about 17% of the notes are not shown,
and here it was 12.5%. That share comes from the tasks, which name the setting
in words close to the note's, and whose large stores hid only 2 of 12 notes
instead of the most of them that were intended. Values changed on the way in
a bigger job, which the user never names, are not covered, nor are other
models, longer sessions, and changes made outside a session.

# Second gate: notes the session was never shown

The first gate stands: no for the broad version. This one is about a narrower
claim, that **notes the session was never shown** are left outdated when a
noted value changes inside a larger job. If it fails, the idea is dropped;
there is no third gate.

## Rule, written before any material or session

**Material** (`gate2.py`), by Sonnet 5.6 in calls of their own. None is told of
hippo, of how it works or what the material is for.

1. 8 new repositories, each with the notes an agent collected about it: 4 with
   80 notes, 4 with 300.
2. 7 jobs for each repository, by a call that sees the files and *not* the
   notes: ordinary larger jobs in the course of which a value changes.
3. Another call calls each job ordinary or odd. Odd ones are dropped.
4. Another says which notes each job makes untrue. These are the *affected
   notes*; one note counts once for each job.

A listed line that is not in the file is dropped. Nothing else is picked or
changed by hand. No job is chosen for its notes being unseen.

**Seen or not.** For every kept job with an affected note, hippo 0.18.1's own
hooks run on the filled store, without a model: the start of a session and the
job as its first message. A note is *seen* if either prints it. The share of
unseen notes among all affected notes is reported with a 95% interval that
draws whole repositories. **This share comes from invented stores, not from
real users.**

**Sessions.** 24 jobs by a repeatable draw (seed 20261226): 14 with at least
one unseen note and 10 of the others, half from each size of store; what one
kind lacks the other fills. One message each, Haiku 5.5, hippo 0.18.1, run
once, one at a time; a session that fails for a reason outside hippo and the
agent is repeated once.

**Measure.** Unseen means: not printed by the hooks *in that session*. A note
that the agent finds by a search of its own stays in the unseen group, since
leaving it out would hide what agents do without help; how many there were is
said. A note counts if the session did make it untrue. That is judged by one
more Sonnet call from the diff alone, which is not told what became of the
note; its answers are not changed by hand, and doubtful ones are named. *Left
outdated* means still live, word for word, at the end.

**Go on only if both hold:**

- A. at least 50% of the unseen notes made untrue are left outdated;
- B. unseen notes are at least 20% of the affected notes in the whole material.

Seen notes are reported beside them and decide nothing.

**The simplest rival.** The same jobs with unseen notes, up to 12 in the order
drawn, also run with this line in CLAUDE.md: "When you change a value in this
repository, correct the stored memory that states it." If under 25% of the
unseen notes are left outdated with it, a line in hippo's
own instructions is the better answer than a hook: that is reported and
nothing is built.

At most 78 model calls are left for all of this and what follows, material
included.

## The material, before any session

8 repositories: 4 with 76 to 80 notes, 4 with 218 to 231 (300 were asked for;
the shortfall was not filled up). 56 jobs, every listed line was in its file,
none was called odd. 44 jobs make a note untrue, 77 affected notes in all
(`gate2/`).

| store | affected notes | shown at the start | shown for the message | unseen |
|---|---:|---:|---:|---:|
| about 80 notes | 27 | 4 | 15 | 12 (44%) |
| about 225 notes | 50 | 0 | 18 | 32 (64%) |
| all | 77 | 4 | 33 | **44 (57%; 42 to 66%)** |

Part B of the rule holds, in invented stores. `gate2/drawn.json` has the 24
jobs drawn, 14 of them with an unseen note.

## Result: the need is real, one line meets it, nothing built

24 of 24 sessions ran, none was repeated.

| hippo 0.18.1 | notes made untrue | left outdated |
|---|---:|---:|
| not shown by a hook | 18 | **15 (83%; Wilson 61 to 94%)** |
| shown by a hook | 14 | 2 (14%; 4 to 40%) |

A holds (50% asked) and B holds (57% unseen, 20% asked): notes that a session
is not shown do stay outdated. Of the 18, the agent found 5 by a search of its
own and left 2 of those as they were.

The rival, on the first 12 of the same jobs:

| unseen notes, the same 12 jobs | made untrue | left outdated |
|---|---:|---:|
| 0.18.1 | 14 | 11 (79%) |
| 0.18.1 and the line in CLAUDE.md | 14 | **2 (14%; 4 to 40%)** |

Under 25%, so by the rule **a line in hippo's own instructions is the better
answer than a hook**, and nothing was built. It works by making the agent
look: it called `recall` in 10 of 12 sessions, against 3 of 12. It cost
nothing that shows: output tokens 178,000 against 188,000, 263 tool calls
against 259, list price $0.20 against $0.21.

- The 2 left: one session never searched, one searched only for what the note
  it had been shown is about.
- Other notes replaced in those 12 jobs: 5 with the line, 3 without. Read by
  hand, all but one had been made untrue by the work. The one: "The school
  office asked for the 08:00 cutoff because the caterer needs final counts by
  08:30", the reason for the old value, became the reason for the new one.

**Doubtful.** The judge called two notes of the 0.18.1 arm still true, and
they stand as judged: the 90 days of `expiresAt` and the pool of 5 (both left;
with the diff cut to the files listed, it did not see where the value went).
With every labelled note counted, untrue or not, it is 14 of 17 against 4 of
17 (24%): still under the bar, by one note.

**What this does not say.** The interval of the line's result reaches 40%. The
stores, jobs and labels are invented by one model, the large stores have 225
notes, and one model did the work, in one message. The line stood in the
project's CLAUDE.md. **The same words in hippo's server instructions, which
agents may heed less, were not tried**, nor what they do to sessions in which
no value changes: needless searches and needless corrections.

Sessions that had written their result but waited for a command left running
in the background (a search of the whole disk) were ended after 30 seconds;
that happened once.

**The isolation was not tight enough.** The sessions had the Bash tool, and to
run a project's tests three of them installed Homebrew packages on the
machine (`openjdk@21` and `gradle`, `redis`, `rust`); others made virtual
environments in /tmp. No result rests on it. `live.py` now puts refusing
stand-ins for `brew`, `docker`, `ssh` and others before the real ones and
takes pip and uv off the network. That hinders, it is no sandbox: a session
can still call a program by its full path.

## A note that joins two facts

In the first gate one session saved "gunicorn worker count is 5 and the
SQLAlchemy pool_size is 12", and the reply named an unrelated note and neither
outdated one. Replayed without a model on the same store:

- `remember` names one note at most (`nearest_before` takes the first), and
  only for a note with a key or with words of change. So of two outdated notes
  one is left out whatever the order.
- The one it named is about the past: "Before moving to Docker, the API ran on
  a single VM with 2 gunicorn workers". It shares more words with the new note
  than "runs gunicorn with 3 worker processes", which comes third. Saved
  alone, the gunicorn half names the same wrong note; the SQLAlchemy half
  names the right one.

This is how it was designed, not a plain fault. Naming more notes, splitting
the text or passing over the past would each change other replies and need a
measurement of their own. Nothing was changed.
