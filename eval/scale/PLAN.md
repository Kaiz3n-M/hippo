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

## Result of part 2 (2026-12-31), at 5,000 notes

**Used material, one session a task: an observation. No bar, and no default hangs on it.** 40 sessions, none broken,
$10.79 at list price. [part2.json](part2.json), [report.py](report.py) (`report.py part2.json`). After 6 sessions the
projection was $18.36, so by the plan half the tasks by hash. The 6 had run 3 tasks, 2 of them outside the half:
the table is the half, 18 tasks; with those 2 it is 20.

| Sonnet 5.6, about 5,000 notes | `o` hippo-mem default | `g` newest notes in `CLAUDE.md`, the rest for Grep |
|---|---:|---:|
| right, 18 tasks | **7** | **9** |
| right, all 20 run | 8 | 10 |
| the same 18 with 685 notes (hippo-mem / whole file) | 11 | 9 |
| the same 18 with the project's own notes | 12 | 12 |
| $ a session | 0.126 | 0.419 |
| seconds / requests | 41 / 6.7 | 54 / 8.2 |
| tokens a session | 134,000 | 597,000 |
| first request, tokens | 11,300 | 61,100 |
| needed parts that reached the session | 45 of 53 | 53 of 53 (18 of them in `CLAUDE.md`) |
| `recall` calls / searches of `notes/` | 68 | 78 |

- **`o` less `g`: -11.1 points (95% -33 to +11).** `g` alone: bobbin/c2b, marquee/c4a, plinth/c5b. `o` alone: gantry/c3b.
  By the plan's table, **a file and Grep beat hippo-mem at this size**, by the smallest margin that counts as that:
  two tasks of 18, the range crosses 0, and on all 20 run it is -10.0, between the table's rows.
- **hippo-mem loses on finding:** in 7 of the 18 sessions a needed part never reached the agent, and none of the 7
  passed. With all parts there it got 7 of 11. Grep, over plain files, brought every part to all 18 sessions.
- **The file user still got only 9 of 18:** to have the note in the session is not to follow it.
- **hippo-mem costs 70% less a session.** Unlike with 685 notes this does not rest on a cold cache alone: had every
  first request been read from the cache, `g` would cost about $0.21.
- Both fall with size on these 18: 12 and 12 with own notes, 7 and 9 here.
- How far it goes: fillers name another product in their first words, which helps whoever searches; the grep arm's
  `CLAUDE.md` is filled to the warning's size, which a user may not do.
