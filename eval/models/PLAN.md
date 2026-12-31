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
