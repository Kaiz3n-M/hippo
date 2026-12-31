# Where a plain file no longer fits

Committed before anything is measured. **Used material (the 36 tasks of eval/models, a fourth time). No bar, and no
default hangs on any of it.** hippo-mem 0.34.0 as `setup claude-code` leaves it.

## The notes

The 685 notes of eval/small/test in one namespace, and made fillers, up to about 700, 2,000, 5,000 and 10,000
([scale.py](scale.py); no model is called). A filler is one of the 685 with other numbers, days, months and number
words, said of another product: `In the Otter app: ...`. So it reads like a needed note, is about something else,
and never contradicts what is true of the task. Round after round over the 685, the needed notes' copies first in
each round: at 700 the 15 fillers are all of needed notes. Every filler has its own day among the same 80, so the
needed notes are no newer or older than the rest.

**How hard they are** is said by the vectors: the share of fillers whose cosine to some needed note is 0.8 or more
(hippo-mem's own mark of a near duplicate) and 0.7 or more, by each encoder, beside the same share for the other
notes of the 685 (`scale.py hard`).

**What they are not:** a real project's notes of this number. A filler names another product in its first words,
which an agent can tell at once, and a ranking may too.

## Part 1, no sessions

For each task and size: the start hooks and the prompt hook with the task's first message, then `recall` with the
first and the second query. **The queries are real ones:** the first two `recall` calls of the `o` sessions of
eval/models' third part ([queries.json](queries.json); 1 or 2 a task, written by an agent that had the 685-note
store's answers; after the first, a query may lean on what that store said). A part of a task counts as reached when
a note that holds it was shown in full, by its number. Time per hook and recall, at `nice 15` on a machine with
other work: the times are rough.

| parts reached after 2 recalls, at 10,000 against at 700 | reading |
|---|---|
| no more than 10 points lower | what hippo-mem finds does not depend much on the number of notes |
| 11 to 20 lower | it does, somewhat |
| more than 20 lower | the default does not hold up at this size |

## Part 2, sessions: about 5,000 notes

Sonnet 5.6, the 36 tasks, one session a task in each arm, sides by side in random order.

| arm | |
|---|---|
| `o` | hippo-mem, no flag |
| `g` | no hippo-mem. `CLAUDE.md` holds the newest notes, as many as fit under the size from which Claude Code warns; all older ones are in `notes/`, a file a month, one dated note a line, and `CLAUDE.md` says to search them with Grep before deciding how something should behave |

`g` is what a careful file user can do, and hippo-mem's real rival here. **The size:** Claude Code's documentation
gives the warning from 40,000 characters a file with a 200K context window and from 150,000 (Sonnet 5.6, a later
model) with 1M. A probe before the sessions reads the context window that these sessions have; `CLAUDE.md` is filled
to just under the figure that goes with it.

Before the sessions `prove`, and a check that no file of notes outside the session's folder can be read. A session
of `g` is broken if hippo-mem was there or its first request is too small for its file. **Cost:** after the first 6
sessions, 72 × their mean; above $15, half the tasks by hash in both arms.

**Measures:** right; price and time a session; `recall` calls, and in `g` the searches of `notes/`; whether each
needed note reached the session (for `g`: in `CLAUDE.md`, or in what a tool call returned); tokens.

**What each outcome means** (points of the tasks run; "cheaper" is 10% or more a session):

| | reading |
|---|---|
| `o` 11 points or more ahead | at this size hippo-mem does better than a file and Grep |
| within 8 points, `o` cheaper | the same results for less, and notes that write themselves |
| within 8 points, `o` not cheaper | **Grep over files does as well: here too hippo-mem has nothing to offer but automatic notes** |
| `g` 11 points or more ahead | a file and Grep beat hippo-mem at this size |

One session a task is some 15 points either way on 36 tasks, more on 18: only a large difference says anything.

**The probe, before any session:** these sessions have a context window of 1,000,000 tokens, so `CLAUDE.md` is
filled to just under **150,000 characters**. It follows that the 102,408-character file of eval/models' third part
was under the warning too.
