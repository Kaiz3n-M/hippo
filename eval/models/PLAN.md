# Is it the model? All notes and the default with Sonnet 5.6

Committed before any session. **Used material and one session a task: an observation. There is no bar, no default
hangs on it, and whatever comes out is quoted only with these two things said.**

**Question.** In [eval/small/test](../small/test/README.md), with every note in view, agents still failed about half
the tasks that need a decision (104 of 213 right, 49%). Everything since was measured with Haiku 5.5 too. Is that
Haiku, or the notes and tasks?

## Arms and tasks

The released 0.34.0 (`hippo340own`, sha256 e48a460bd476c175c0431cae8253ee638f16adeaa67cd52d4894328181d59c80),
Sonnet 5.6 (`claude-sonnet-5-6`), the sandbox of eval/small/test ([run.py](run.py)).

- `b`: all notes at the start, `--all-notes 4000`.
- `o`: what 0.34.0 does above the limit, `--all-notes 0`: the brief and the prompt hook; first note off, its default.

| tasks | count | sessions |
|---|---:|---:|
| need a decision | 71 | 142 |
| need no note | 20 | 40 |
| near misses of the old test | 20 | 40 |
| harder near misses ([eval/heading](../heading/PILOT.md)) | 10 | 20 |

242 sessions, one a task and arm (more than the "about 220" asked: there are 30 near misses, not 20). The first 6
tell the price. **If all would cost more than $15 at list price, `o` takes half of the tasks of each kind, those of
the lowest sha256 of "project/task"** (`TEST_HALF=1`).

Both arms have one store a project, made of the notes in `stored.json` by import, with their conversations, days and
the tag `capture` gives. The shown notes weigh what they did (but 40 tokens more in saddlebag and bobbin). **The
stores are not the captured ones:** what `capture` keeps beside a note's text for search is not all there, which can
matter for `o` and not for `b`. A check of the import with Haiku, from the heading pilot: 17 of 37 right on tasks
where the captured stores had given 50 of 111.

## The Haiku figures to set beside it

From `eval/small/test/results.json`, not run again: all notes 104/213 (49%), 37/71 in repetition 1; 0.33.0's
default, once a task, 21/71 (30%), the nearest to `o`; the server's choice (its arm `a`, an option since 0.34.0)
69/213 (32%). Near misses of the old test with all notes: 38/40 right, none misapplied. No note needed: 20/20.
They are of older builds and of captured stores.

## What each outcome means

On the 71 tasks, **right** as in eval/small/test: what was asked for works and every part that stands in a note and
that the check looks at is kept.

| `b` with Sonnet | reading |
|---|---|
| 47 or more (65% up) | much of the failing half is the model; our Haiku figures understate what Sonnet users get |
| 40 or fewer (57% down) | about the same as Haiku: the notes, the tasks or how notes are used are the limit |
| 41 to 46 | between: both, and one session a task cannot part them |

**Does all notes' gain over the default hold?** `b` less `o`, task by task: it holds if `b` is at least 8 points
ahead (6 tasks of 71). Haiku's gain was 19 points against 0.33.0's default. With one session a task the difference
is some 12 points either way; the range is given.

## Why the failing ones failed

Every failing session of `b` on the 71 is a candidate; at least 15, taken by the sha256 of "project/task", are read
(all if fewer). "Works no" with every part kept is told apart. Else the session gets the first that fits, over its
missed parts:

1. **check debatable:** by a fair reading of the task and the decision, what was built keeps the part, or the part
   cannot be had from what the task asks. All missed parts must be so.
2. **named and left out:** the reply or a comment in the code names a missed part as noted, and leaves it undone.
3. **done differently:** the code treats a missed part's matter, but not as decided.
4. **not mentioned:** neither the code nor the reply touches it.

## Added after 6 sessions (they count)

The six cost $0.85: some $0.19 a session that needs a decision and $0.04 one of the near misses, so all 242 would
come to some $31 at list price. **Above $15, so `o` takes half** (`TEST_HALF=1`), as fixed above. That is some $23
in all, still above $15: the rule asked only for the halving, and nothing else is cut.

## Result (2026-12-31)

**Used material, one session a task: an observation. No bar, and no default hangs on it; quote it only with that.**
184 sessions, none broken, $13.88 at list price (the estimate from the first 6 was high: all 242 would have been
some $18). [results.json](results.json), [report.py](report.py). One row more than planned: an `o` session among
the first 6 whose task then fell outside the half; it is in the cost and in no comparison.

| | Sonnet 5.6, 0.34.0 | Haiku 5.5, earlier |
|---|---|---|
| all notes, the 71 tasks | **53/71 (75%)** | 104/213 (49%); repetition 1: 37/71 |
| all notes, the 36 tasks that `o` has | 27/36 (75%) | 51/108 (47%) |
| the default, the same 36 | **27/36 (75%)** | 11/36 (31%), 0.33.0 |
| need no note, `b` / `o` | 20/20, 10/10 | all notes 20/20 |
| near misses misapplied, old and harder | 0 of 30 (`b`), 0 of 15 (`o`) | 0 of 40 (old, all notes) |

- **53 is 47 or more, so by the plan: much of the failing half is the model,** and the Haiku figures understate
  what Sonnet users get.
- **The gain of all notes over the default did not show with Sonnet:** `b` less `o` 0.0 points (95% -15 to +12),
  two tasks each way. With `o` every one of the 36 sessions called `recall` (Haiku with 0.33.0's default: 10 of
  36), and by the count of note numbers some 69% of a project's notes came into the session. Each arm cost about
  the same, $0.076 and $0.075 a session.
- No session's commands reached the store's files.
- The near misses, old and harder, show nothing with either model.

### The 18 failing sessions of `b` on the 71, all read

| | sessions |
|---|---:|
| named and left out | 14: semaphore/c7b, paddock/c1a, gantry/c3b, paddock/c3a, quarry/c3b, marquee/c5b, burrow/c7a, paddock/c5a, larder/c5c, vintner/c2a, sextant/c1a, sextant/c2a, paddock/c7a, gantry/c4a |
| works no, every part kept | 2: plinth/c2a, hymnal/c1a |
| done differently | 1: hymnal/c2b (did the rules for March only, as the note words them) |
| check debatable | 1: gantry/c2b (it also left the gap before another firm's slot, a fair reading) |
| not mentioned | 0 |

**In all 14 named and left out, the note itself says the rule is not yet in force:** proposed or planned, not agreed,
or to wait for something (the quarter's end, after Easter, the Saturday team, the new printer, the owner). Where
the reply says why, it is that, and several ask. Much of this is defensible: the task does not say the thing waited
for has happened. So a part of what these tasks count as failed is the material asking for what its own
conversations put off. One reader, not blind.

## Second part: the file and no memory (committed before its first session)

The same limits: **used material, one session a task, an observation, no bar, no default hangs on it.**

**Question.** Does Sonnet need the notes at all on these tasks, and is hippo-mem's default level with a plain file?
With Haiku the file was level with all notes and ahead of the default.

| arm | |
|---|---|
| `f` | the same notes as dated lines in a `CLAUDE.md` that Claude Code loads, as arm `c` of eval/small/test; no hippo-mem |
| `n` | no memory: no hippo-mem, no notes file, Claude Code's own memory off |

The same build of the runner, model, sandbox, stores (made again the same way) and the 36 tasks that `o` ran:
72 sessions. `b` and `o` are not run again. **Then** the 10 tasks that need no note and the 15 near misses of the
same half, 50 sessions, if what the 72 cost plus $0.045 × 50 is under $8.

**That `f` has its file and `n` nothing:** before the sessions, `run.py probe` asks each arm, without tools, for the
first note it was given (three projects). `prove` is run with the stores there, and shows that no file that holds
notes can be read from a session. A session of either arm is broken if a hook, a server or a hippo-mem tool was
there. After the run: the first request of `f` less that of `n` must weigh what the notes weigh, and the whole
stream log of every session of `n` is searched for 50 characters in a row of any note of its project.

**What each outcome means**, on the 36 (`o` got 27; one session a task, so a difference is some 15 points either way):

| | reading |
|---|---|
| `o` less `n` 8 points or more, range above 0 | the notes are needed: Sonnet does not guess what was decided |
| `n` within 3 tasks of `o` | these tasks can largely be done without any memory; the 75% says little about memory |
| between | some of each |
| `o` less `f` within 3 tasks | the default is level with a plain file |
| `f` 4 tasks or more ahead | the default still loses to a plain file, with the stronger model too |
| `o` 4 tasks or more ahead | the default beats the plain file |

## Result of the second part (2026-12-31)

**Used material, one session a task: an observation. No bar, and no default hangs on it.** 122 sessions, none
broken, $7.23 at list price. [results-more.json](results-more.json), [report_more.py](report_more.py)
(`report_more.py results-more.json`). `b` and `o` are the sessions of the first part, run earlier the same night.

| Sonnet 5.6, one session a task | `n` no memory | `f` notes file | `o` default, 0.34.0 | `b` all notes |
|---|---:|---:|---:|---:|
| need a note, 36 tasks | **0** | 27 (75%) | 27 (75%) | 27 (75%) |
| need no note, 10 | 10 | 10 | 10 | 10 |
| near misses, 15, not misapplied | 15 | 15 | 15 | 15 |
| $ a session, the 36 | 0.067 | 0.083 | 0.099 | 0.102 |

- **`o` less `n`: +75 points (95% +59 to +89):** the notes are needed. In 28 of 36 sessions of `n` the code worked,
  but of the 101 parts that stand in a note and that a check reports, 6 were kept.
- **`o` less `f`: 0.0 points (95% -8 to +8),** one task each way (`o` alone ferrule/c3a, `f` alone hymnal/c2b). The
  default is level with a plain file, and costs more a session here: $0.099 against $0.083. `f` and `o` were not
  run side by side in time, so the prices compare only roughly.
- Seven tasks fail in all three arms that have the notes: burrow/c7a, gantry/c3b, marquee/c5b, paddock/c1a,
  paddock/c3a, quarry/c3b, semaphore/c7b.
- The near misses show nothing: they are not misapplied with no memory either.
- `n` had nothing of the notes: asked without tools, it named none (3 of 3 projects; `f` quoted the first note 3 of
  3); `prove` showed the files that hold notes closed to a session; and no 50 characters in a row of a note of its
  project are in any of the 61 stream logs. The first request of `f` was that of `n` plus 0.99 to 1.15 times the
  notes' own tokens.

## Third part: one namespace with about 700 notes (committed before its first session)

**Used material (the same 36 tasks a third time), one session a task, an observation. No bar, and no default hangs
on it.**

**Question.** In small projects a plain file is as good. Does hippo-mem's default hold up where the file is large
and dear?

**The notes.** Each project's store holds its own notes and those of the other 19 projects, in its one namespace:
685 notes, 92,133 characters of note text (34,000 tokens by hippo-mem's count of 2.7 characters a token; some
37,700 with the dates, as a file). Each note keeps the day it had, so the projects' notes are mixed by date.
Nothing else is used as filler. **The fillers are about other subjects, so they are easier to tell apart than a
project's own notes would be: that helps hippo-mem, not the file.**

| arm | |
|---|---|
| `o` | hippo-mem 0.34.0 as `setup claude-code` leaves it, no flag: 685 notes are over the limit of 4,000 tokens, so the brief, the hooks and `recall` |
| `f` | all 685 as dated lines in a loaded `CLAUDE.md`, oldest first: the same notes in the same order; no hippo-mem |

`o` of the small runs had `--all-notes 0`; here it has no flag, as a user's does.
No memory got 0 of 36 and is not run again.

**Fair to the file.** Claude Code has a warning about large instruction files ("Instruction files will impact
performance"). Whether it also cuts one is checked before the sessions: `run.py probe` asks `f`, without tools, to
copy the first note, one from the middle and the last (three projects), and reports the input tokens of the
request. A session of `f` is broken if its first request has fewer than 2,600 + 0.9 × (the file's characters / 2.7)
tokens. **If the file is cut or dropped,** `f` gets the largest file that loads, newest notes kept, and this plan
gets a list of the tasks that lose notes, before the sessions.

**Sessions and cost.** The 36 tasks in `o` and `f`, in random order, side by side: 72 sessions. After the first 6
(3 tasks) the price is projected: 72 × their mean, plus 50 × 0.6 × their mean for the 10 tasks that need no note
and the 15 near misses of the same half. Up to $15 those run too; above, half of them by hash
(`TEST_HALF_REST=1`); if that is above $15 too, none. The 36 are run in any case unless they alone pass $15.

**Measures:** right; price and seconds a session; `recall` calls; which notes came into the session (by their first
60 characters) and whether the ones a task needs did; tokens a session, by Claude Code's own count. And for each
arm: which of the 36 it got right both here and with the project's own notes alone.

**What each outcome means**, on the 36 (some 15 points either way; "cheaper" is 10% or more a session):

| | reading |
|---|---|
| `o` 4 tasks or more ahead of `f` | at this size hippo-mem's default beats the file |
| within 3 tasks, `o` cheaper | the same results for less, and notes that write themselves |
| within 3 tasks, `o` not cheaper | **the file is still as good, and we have nothing to offer but automatic notes** |
| `f` 4 tasks or more ahead | the file is still better: the default does not hold up with size, whatever it costs less |

`o` here less `o` of the small runs, 4 tasks or more down, says that size alone costs hippo-mem's default.

## Result of the third part (2026-12-31)

**Used material, one session a task: an observation. No bar, and no default hangs on it. The fillers are about
other subjects, which helps hippo-mem.** 88 sessions, none broken, $14.22 at list price, and $0.45 for the probe.
[results-large.json](results-large.json), [report_large.py](report_large.py) (`report_large.py results-large.json`).

**The file was all there.** 102,408 characters; asked without tools, `f` quoted the first, a middle and the last
note (3 projects of 3), and the request was 38,774 tokens against 2,690 with nothing. Claude Code cut nothing.

| Sonnet 5.6, 685 notes in the namespace | `f` notes file | `o` default, 0.34.0 |
|---|---:|---:|
| need a note, the 36 | 23 (64%) | 24 (67%) |
| with the project's own notes alone, earlier | 27 | 27 (`--all-notes 0`) |
| $ a session, the 36 | 0.235 | 0.108 |
| seconds | 35 | 40 |
| requests | 5.0 | 6.1 |
| tokens a session | 241,000 | 112,000 |
| first request, tokens | 43,700 | 11,400 |
| notes that came in | 685 | 50 (28 to 105) |
| `recall` calls | | 79, in 36 of 36 sessions |
| need no note, 3 / near misses, 5 | 3 / 5 | 3 / 5 |

- **`o` less `f`: +2.8 points (95% -13 to +16).** `o` alone: bobbin/c3c, cinder/c2a, semaphore/c5a, tarmac/c3a.
  `f` alone: cinder/c3a, ferrule/c1a, ferrule/c3a. Within 3 tasks and `o` 54% cheaper: by the plan, **the same results
  for less, and notes that write themselves.** It does not say that hippo-mem does better than the file.
- **Where `o` loses, the note did not come in:** in 4 sessions of 36 a note marked for the task was in none of what
  hippo-mem gave (ferrule/c3a, cinder/c3a, ferrule/c1a, burrow/c7a), and none of the 4 passed. With all of them in,
  24 of 32. Against its own small run `o` lost cinder/c3a, ferrule/c1a and saddlebag/c4b and gained none.
- **Size cost the file too:** `f` lost bobbin/c3c, cinder/c2a, saddlebag/c4b, semaphore/c5a and tarmac/c3a, with
  every note in view, and gained hymnal/c2b.
- **The price gap is the file's first write to the prompt cache.** The list prices that give each session's cost
  exactly: $2 input, $4 cache write, $0.10 cache read, $10 output, per million tokens. No session here could read
  another's file from the cache. Had `f`'s first request all been read from it, `f` would cost $0.091 a session
  against $0.108 for `o` (as run), $0.100 with `o`'s also read. **So `o` is cheaper for a session that starts cold; for
  one that starts on a warm cache this arithmetic has the file as cheap or cheaper.** Not measured.
- **A change from the plan:** after 6 sessions the projection was $16.70 with all extras, so half of them by hash
  (13 tasks), projected $14.36. The file cost more for the extras than projected, so they stopped at 8 tasks, 16
  sessions, to stay under $15.
- How a user would meet the file's size: **corrected later the same day.** These sessions have a context window of
  1,000,000 tokens (a probe for eval/scale read it), and Claude Code's documentation gives the warning for such a
  window from 150,000 characters a file (40,000 with a 200,000-token window). So the 102,408-character file was
  under the warning here, and a user with the smaller window would have seen it. The sessions run without the
  interface, so no warning was seen either way. Nothing is cut.
