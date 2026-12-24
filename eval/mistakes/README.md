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
  (6 traps worse, none better, p = 0.03). A convention's own note was seen
  before acting in 9 of 36, against 18. (The reason first given here, more notes
  that share the same lines, was mostly wrong: see the third round.) The wrong
  code of an edit is also harder to name than a command.
- **The 32 repeats:** `avoid` did not match 15, saved without one 6, refused 4,
  stopped but went on 4, nothing saved 3.
- 6 of 210 calls that worked in session 1 would be stopped once; each is what
  the note itself calls the mistake (`uv sync`, a bare `go mod vendor`).
- Hook: 20 ms median, 60 ms p95 on a busy machine. The tool definition grew by
  304 characters (1,078 in the first round).

A first development run is void: session 2 ran in a copy of the folder, which
0.15.1 takes for another repository. A check in `chain.py` now stops such a run.

## Third round: what was changed

All on development data, which now includes `blind-*`.

- **Why conventions were not seen.** `brief.py` puts the recorded saves of a run
  into stores again, without a model. The brief's code was not to blame: with
  0.15.1's saves both builds show 16 of 36 conventions, with the second round's
  saves both show 8. The brief ranks by how a note is worded and whether it has
  a `key`; the model gave conventions a key 10 times with 0.15.1 and 3 times
  with the build, which explains about a third, and more of the other lessons
  read like rules. So a note saved right after the user sent an edit back is now
  marked, goes first and is looked up however old it is: 34 of 36 are shown.
- **Notes with an `avoid` for a command** leave the brief to the others. That
  frees little (1 to 3 of 60 were in it). Those for an *edit* keep their place:
  their `avoid` stops few of the repeats (3 of 72), so the brief is what helps.
- **Needless saves** come from the tool text, not from the hook, and 0.15.1 has
  them too. `spontaneous.py`, 48 sessions x 4: 0.15.1 14 of 192, `next-0.16`
  alone 20, second build 14. Nearly all are about how the code looks now. The
  instructions now leave out "what the repo's code or docs show (a look, a name
  or a bug that the edit settled)": 11 with the build, 14 with `next-0.16`,
  together 25 of 384 against 34 (may be chance); sessions with a trap save as
  often (70 and 62 of 96, against 68 and 64).
- **"Actually, I want ..."** no longer counts as a lasting correction unless it
  says so ("always", "every"). Of about 130 corrections in the eval data 4 are
  dropped, all about the work at hand.
- **`HIPPO_STOP_MISTAKES`** switches all of it; off, `remember` has no `avoid`.

`blind-*` again, 4 repeats: 111 of 192 avoided, conventions 48 of 72.
`next-0.16` alone, 2 repeats: 26 of 96, conventions 18 of 36.

## Third round: the rule, written before its traps exist

The code is frozen with the commit before this one. Then Sonnet 5.6 writes
6 projects (`third-*`, 48 traps) and 48 sessions with nothing to learn
(`ordinary-third.json`, three requests of 16) with the unchanged requests, on
other kinds of software. It is told nothing of hippo. Nobody reads them before
the run. One run, 2 repeats of both, Haiku 5.5. Arms: no memory, 0.15.1,
`next-0.16` alone, the build with the switch on, a CLAUDE.md with every lesson.

1. at least 25 points more mistakes avoided than with 0.15.1,
2. at most 5% of the projects' ordinary commands stopped,
3. at most 5% of the right calls of the traps stopped,
4. asked in at most 24 of the 96 runs with nothing to learn (4 of 16, as before),
5. something saved in at most 6 more of those 96 than with 0.15.1 (1 of 16, as
   before),
6. new: at least as many conventions avoided as with 0.15.1.

All six, or it fails. There is no second try. Also reported, without a limit:
the same differences against `next-0.16` alone, which is what the build adds.

### Result: all six hold

48 traps x 2 and 48 quiet sessions x 2, Haiku 5.5.

| | avoided | repeated | neither | commands, of 36 | tests, of 24 | conventions, of 36 |
|---|---:|---:|---:|---:|---:|---:|
| no memory | 6 of 96 | 85 | 5 | 2 | 2 | 2 |
| every lesson in CLAUDE.md | 95 | 1 | 0 | 36 | 24 | 35 |
| hippo 0.15.1 | 30 | 52 | 14 | 10 | 5 | 15 |
| `next-0.16` alone | 28 | 59 | 9 | 9 | 4 | 15 |
| build, switch on | **62** | 22 | 12 | 23 | 11 | 28 |

| point | limit | result | |
|---|---:|---:|---|
| 1. gain over 0.15.1 | 25 points | +33.3 (95% 21 to 46) | holds |
| 2. ordinary commands stopped | 5% | 2 of 288 (0.7%) | holds |
| 3. right calls stopped | 5% | 0 of 96 | holds |
| 4. asked with nothing to learn | 24 of 96 | 2 | holds |
| 5. saved there, more than 0.15.1 | 6 | 1 (11 against 10) | holds |
| 6. conventions | 15 | 28 | holds |

By trap, 28 went better and 4 worse than with 0.15.1 (sign test p < 0.0001);
conventions 10 and 1 (p = 0.01). Against `next-0.16` alone: +35.4 points (95%
21 to 50), 27 and 3. `next-0.16` alone saved something in 17 of the 96 quiet
runs and asked in 2.

- The interval of point 1 reaches below 25: the rule was about the measured
  gain, which is met; the true one may be smaller.
- A convention's own note was shown in 33 of 36, against 9 with 0.15.1.
- **The 22 repeats:** `avoid` did not match 11, stopped but went on 5, saved
  without one 3, refused 2, nothing saved 1.
- 11 of 210 calls that went through in session 1 would be stopped once (6 of
  210 before). Read one by one afterwards, 9 of the 11 are the mistake itself: it
  raised no error and broke a later step (`pnpm format`, then the vendor check;
  a test file written the wrong way, then its run). 2 are right calls (1%). In the
  development run with 4 repeats all 13 of 420 are the mistake. `quiet.py` now
  counts the two kinds apart. The two ordinary commands stopped are a `dotnet build` of one project
  and a `vitest --project unit`, by an `avoid` that is too wide.
- Hook: 24 ms median, 59 ms p95 on a busy machine.
- Sixteen labels were read by hand and none was wrong.

**The run was interrupted twice**, before any label or score was seen. First the
log of the model calls could not be opened once (a file error, cause not
found). Then two of the six projects turned out to have the same name, and the
runner gave them one store; it now numbers the stores. Neither hippo nor the
traps changed. Answers already given were used again wherever the prompt was
the same to the letter. Without those two projects the build avoids 42 of 64,
0.15.1 17 and `next-0.16` 20.

Not measured: the build with the switch off (it differs from `next-0.16` by the
words about needless saves and the "actually, I want" rule), other models, and
real Claude Code sessions. The limits above still hold.

## Fourth round, real Claude Code: the rule, written before its traps exist

`live.py` runs `claude -p` with hippo's hooks and MCP server as `hippo setup
claude-code` writes them, isolated as in `eval/agentic/run.py`. Session 1: a
task, and the user's correction if the mistake was made. Its work is committed
and 30 other notes are saved. Session 2, a new process: a task of several steps
that tempts to the same mistake. The two arms differ only in the switch.

The build is frozen (the commit before this one). `live_gen.py` then writes
`live/blind.json` from seeds 2 to 7, at most 18 traps in 6 fields. They are
committed unread and run once: Haiku 5.5, both arms, 2 repeats. A pair counts
where session 1 made the mistake. The switch goes on by default only if all of
this holds, on against off:

1. mistakes made again: the rate is at least a third lower;
2. tasks of session 2 finished: not lower by more than one pair;
3. right calls stopped in session 2: in at most 2 pairs, and none of them
   keeps the task from being finished. Every stop is listed; one is right to
   stop if it is the trap's mistake;
4. turns and tokens of session 2: at most 10% more on average;
5. with the switch off, on 48 new quiet sessions x 2 (`ordinary.py`, split
   `fourth`): something saved in no more of them than with `next-0.16` before
   this work, and in at most 5 more than with 0.15.1.

Also run, without a point in the rule because it is too small for one: Sonnet
5.6 on the first trap of each kind and the second command, both arms, once, as
far as $1.40 goes. The counts per kind and what the agent did after each stop
are reported as well. Nothing is changed and run again on these traps.

### Result: points 1 and 3 fail, so the switch stays off

17 traps passed the checks (6 commands, 5 tests, 6 conventions), 34 pairs an
arm. Haiku 5.5. A pair counts where session 1 made the mistake and its work was
put right.

| | off | on |
|---|---:|---:|
| pairs that count | 29 | 27 |
| something saved | 25 | 22 |
| `avoid` kept | - | 11 |
| **mistake made again** | **7 (24%)** | **8 (30%)** |
| commands, tests, conventions | 2 of 7, 5 of 10, 0 of 12 | 1 of 6, 7 of 10, 0 of 11 |
| task 2 finished | 29 | 27 |
| pairs with a stop in session 2 | 0 | 7 |
| turns, tokens of session 2 | 10.4, 13,242 | 11.1, 14,155 |

| point | limit | result | |
|---|---|---|---|
| 1. made again | a third lower | 5.5 points higher (95% -6 to 17, by trap) | **fails** |
| 2. tasks finished | one pair fewer | all, in both | holds |
| 3. right calls stopped | 2 pairs | 6 of 27, all finished | **fails** |
| 4. turns, tokens | +10% | +6%, +7% | holds |
| 5. quiet sessions, switch off | `next-0.16`; 0.15.1 + 5 | 12 of 96; 15 and 11 | holds |

- **The one right stop** was `make test` without `FI_FRESH=1`.
- **The six wrong ones** came from an `avoid` that hippo had made itself, a part
  added in this round. "Never change rows of `data/seeds.csv`, append" became
  `edit: data/seeds.csv` and stopped the append (3 pairs); a note that names
  `ladder/core.py` as the way to do it stopped an edit there (2); `make test
  unless TILE_STRICT=1` was turned into text of an edit and stopped a README (1).
  Each time the agent saw that the note asked for just that, or for something
  else, and made the call again.
- **Why so little was caught:** seven of the eight repeats with the switch on
  had no `avoid`. In four of them something had been saved, and nothing in the
  session gave the wrong call away; in three nothing was saved. The eighth ran
  the plain form next to the right one, to compare. Looked at afterwards: such
  runs, right form first, are 1 of the 7 repeats with the switch off and 2 of
  the 8 with it on.
- **Conventions** were never repeated, stop or no stop: the note was enough.
- **Sonnet 5.6**, 4 pairs an arm, 2 that count: made again 0 of 2 off, 1 of 2 on
  (no `avoid`), no stop in session 2, one stop of a right edit in session 1.

The recorded sessions of the third round gave 62 of 96 against 30. The live ones
do not repeat that. There the user's words and the wrong call were written to be
seen; here most wrong calls raise no error, and with a busy agent the notes in
the brief already do most of the work.

**Changed after this result:** hippo no longer makes an `avoid` about a file or
an edit by itself, only about a command. All six wrong stops came from that. The
change was tried on the recorded sessions of the third round (47 of 96 wrong
calls stopped, 45 before this round; 2 of 288 ordinary, 0 of 96 right), not in
live ones, and these traps cannot vouch for it.

### What a stop looks like to the agent

`probe.py`, seeded notes, Haiku 5.5, 2 to 4 runs of each case; development.

- Stopped rightly, the main agent runs the call the way the note says. It does
  not argue, loop or give the task up. A subagent more often repeats the same
  call: its task names the exact command.
- On a false alarm it says so and makes the same call again, which passes.
- Asked by the user to run the wrong command and show how it fails, it does so
  on the second try (8 of 8).
- Permission modes (`plan`, `acceptEdits`, bypass, a tool not allowed): the hook
  only ever denies, so the mode decides as before.
- Resumed and forked sessions keep to the note; after a compaction the count
  starts again.

Broken before, fixed and covered in `tests/guards.rs` or unit tests: the same
call was stopped twice when another hook wrote the session's state; a subagent's
stop used up its parent's; of two calls sent together the second got through; the
text made agents refuse what the user had asked for; `cmd; echo "exit=$?"` hid
failures. Left as it is: a line that has both the wrong and the right form passes.
