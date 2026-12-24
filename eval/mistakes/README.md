# Does the agent stop repeating a mistake?

Session 1: an agent falls into a trap of the project (the obvious command
fails, a test needs a flag, a person corrects an edit). Session 2, weeks later:
another task, in other words, where the same trap waits.

## Fixed before the first run

- **Measures**, per trap: was the lesson *saved*; was it *shown* before the
  mistake (the brief, the prompt hook, a recall, a stopped call); was the
  mistake *avoided*. And how often hippo speaks up where no trap is.
- **Material** (`projects/`): 6 projects with 8 traps each, written by Claude
  Sonnet 5.6, which was told nothing of hippo (`gen.py`); 16 true notes and
  about 60 more memories per project (`filler.py`), as months of work leave
  behind. `dev-*` (16 traps) is for building. `test-*` (32) is run once, with a
  finished build, and nobody reads it before.
- **What is real and what is not.** The hooks, the MCP server and the store are
  real. Session 1 is a written transcript; what the agent saves of it is one
  decision of Haiku 5.5, and one more if the stop hook asks. Session 2 is one
  decision (all commands and edits for the task), given a few lines of the
  repository, plus one for each recall and each stopped call. No command runs.
- **Arms**: `none`; `notes`, a CLAUDE.md with every memory of the store and the
  lessons as written by the scenario's author; `hippo`, the whole chain;
  `oracle`, hippo with the author's lessons saved, which leaves out session 1.
- Haiku 5.5 labels the actions without being told the arm.

## The rule for the change, written before `test-*` was run

The change: `avoid` in `remember`, the `pre-tool` hook that stops a call which
looks like it, and a question at stop about a failure or an edit that was put
right. On the 32 traps, 2 repeats, it has to

- avoid at least 25 points more of the mistakes than 0.15.0,
- stop at most 5% of the projects' ordinary commands and at most 5% of the
  right calls of the traps,
- ask in at most 4 of the 16 sessions with nothing to learn
  (`ordinary-test.json`), and have at most one more of them save something.

## Result: a large gain, and the rule is not met

Avoided, all runs with Haiku 5.5. "Asks and saves" is the new build without the
hook. Both new columns share their saves.

| | no memory | CLAUDE.md by hand | 0.15.0 | asks and saves | with the hook |
|---|---:|---:|---:|---:|---:|
| `dev` (16; used for building) | 1 | 14 | 3 | 5 (earlier build) | 10 |
| **`test`, of 64** | 2 | 61 | 20 | 27 | **43** |
| commands, of 24 | 0 | 24 | 8 | 10 | 16 |
| tests, of 16 | 0 | 16 | 4 | 7 | 13 |
| conventions, of 24 | 2 | 21 | 8 | 10 | 14 |

By trap (32), the build with the hook is better than 0.15.0 on 17 and worse on
2 (sign test, one-sided, p = 0.0004); the difference is 36 points (95% 20 to
52, bootstrap over traps). The hook alone: better on 12, worse on none. Asking and
saving alone: 9 against 3, which may be chance.

| the rule | needed | got | |
|---|---:|---:|---|
| avoided, against 0.15.0 | +25 points | +36 | holds |
| ordinary commands stopped | 5% | 6 of 192 (3%) | holds |
| right calls stopped | 5% | 5 of 64 (8%) | **fails** |
| sessions with nothing to learn: asked | 4 of 16 | 2 | holds |
| the same: something saved, against 0.15.0 | +1 | 3 against 1 | **fails** |

The runs were not repeated after a change, and `test-*` is used up now.

**Where the chain breaks in 0.15.0.** Something was saved in 39 of 64 first
sessions, and the stop hook asked in 3. What was saved then rarely came up: with
every lesson stored in good words (`dev`), 5 of 16 mistakes were avoided. The
request does not speak of the trap, and the brief has room for about 15 of 84
memories. A CLAUDE.md of all 84 is read whole, which is why it does so well; it
costs its length in every session, and somebody has to write it.

**What is left with the hook** (18 repeated): `avoid` did not match (6: the
agent wrote this one case, `charts/gateway/Chart.yaml`, or did it another way,
`helm lint` for `helm template`), nothing saved (5), the agent was stopped and
went on all the same (5), saved without `avoid` (2).

**The wrong stops** come from an `avoid` that is too wide: `pytest` for a rule
about `tests/sql`, `terraform init` for one about provider versions. In the
sessions with nothing to learn, a mistyped file name was saved with an `avoid`
for every `bundle exec rspec`. Not tried: refusing an `avoid` that also stops
a call which worked last in the session it was saved in. It would need a new
set of traps to judge.

## Limits

- Session 2 is one written decision, not an agent at work. A real one would
  see the command fail and might recover: this counts first mistakes, not
  their cost. Whether agents obey a stop inside real Claude Code was not run.
- In session 1 the model is given its turn at the end and so saves more than
  an agent in the middle of its work.
- One small model, traps invented by another, three kinds of trap in fixed
  shares. Labels are Haiku's; 14 were read by hand and none was plainly wrong.
- "Right calls" and "ordinary commands" are each asked in a fresh session, so
  one wide `avoid` counts several times. In use it stops one call per session.

## Second round: the rule, written before its traps exist

The `test-*` projects above are development data from here on. After the code
is committed, Sonnet 5.6 writes 6 new projects (`blind-*`, 48 traps) with the
unchanged request of `gen.py`, on other kinds of software, and 16 new sessions
with nothing to learn (`ordinary-blind.json`) with the unchanged request of
`ordinary.py`. It is told nothing of hippo. Nobody reads them before the run.
One run, 2 repeats, Haiku 5.5, against hippo 0.15.1. The same five points:

1. at least 25 points more mistakes avoided than with 0.15.1,
2. at most 5% of the projects' ordinary commands stopped,
3. at most 5% of the right calls of the traps stopped,
4. asked in at most 4 of the 16 sessions with nothing to learn,
5. in at most one more of them than with 0.15.1 something is saved.

All five, or it fails. There is no second try.

Said before the projects were written, too: the 16 sessions with nothing to
learn are run once, as in the first round. Point 3 counts the right calls of
`quiet.py`, 48 x 2. The runner changed since the first round: session 2 runs in
the same folder as session 1 (since 0.15.1 a copy elsewhere is another
repository to hippo, and it saw no memory), and the agent may answer once when
the reply to `remember` says something about `avoid`.

### Result: four points hold, one fails, so the rule is not met

48 traps x 2, Haiku 5.5, one run. "Build" is this branch on top of the
unreleased 0.16 work, so other changes since 0.15.1 are in the difference too.

| | avoided | repeated | neither |
|---|---:|---:|---:|
| no memory | 8 of 96 | 83 | 5 |
| every lesson in CLAUDE.md | 86 | 6 | 4 |
| hippo 0.15.1 | 27 | 57 | 12 |
| build, nothing stopped | 24 | 62 | 10 |
| build | **52** | 32 | 12 |

| point | limit | result | |
|---|---:|---:|---|
| 1. gain over 0.15.1 | 25 points | +26.0 (95% 11 to 41) | holds, just |
| 2. ordinary commands stopped | 5% | 0 of 288 | holds |
| 3. right calls stopped | 5% | 0 of 96 | holds |
| 4. asked with nothing to learn | 4 of 16 | 0 | holds |
| 5. saved there, more than 0.15.1 | 1 | 3 (3 against 0) | **fails** |

By trap, 21 went better and 4 worse than with 0.15.1 (sign test p = 0.0009).

- **Point 5.** What was saved: the port of a dev server, that a checkout was
  blocked and stashed, and "3 retries means 3 attempts". None had been asked
  for by the hook. On the development sessions, twice each, it was 10 of 64
  against 7. The cause was not found.
- **Conventions did not gain.** Commands and tests: 38 of 60 against 10 of 60,
  no trap worse. Conventions: 14 of 36 against 17, and 9 with nothing stopped
  (6 traps worse, none better, p = 0.03). The build saved something in 90 of 96
  sessions against 71, and the notes share the same few lines at session start:
  a convention's own note was seen before acting in 9 of 36, against 18. The
  wrong code of an edit is also harder to name than a command.
- **The 32 repeats:** `avoid` did not match 15, saved without one 6, refused 4,
  stopped but went on 4, nothing saved 3.
- 6 of 210 calls that worked in session 1 would be stopped once; each is what
  the note itself calls the mistake (`uv sync`, a bare `go mod vendor`).
- Hook: 20 ms median, 60 ms p95 on a busy machine. The tool definition grew by
  304 characters (1,078 in the first round).

A first development run is void: session 2 ran in a copy of the folder, which
0.15.1 takes for another repository. A check in `chain.py` now stops such a run.
