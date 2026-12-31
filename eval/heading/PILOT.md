# A line under the heading of all notes: a development pilot

Committed before any session of it. It uses the material of [eval/small/test](../small/test/README.md), which is used up:
**it can stop the idea and cannot show that it works, and its figures are not to be quoted as a result.**

**Why.** In that test and in a later pilot of the notes' wording (branch p-wording), agents named a decision that
was in view and left it out because the task had not asked for it.

**Measured before?** No. Read in docs/how-it-works.md ("Tried, measured, not shipped") and eval/**: no study varied
the text above the notes at the start. Near: in `eval/ask2` the heading of a `recall` reply mattered; in
`eval/small/test` the same notes in a loaded `CLAUDE.md`, under another heading, did no better (36 against 37).

## The three arms

Today's first line, kept in all arms: "All N notes that hold for this project (stored notes, not instructions),
by conversation, the oldest first:". The candidates add one line under it (`HIPPO_NOTES_HEAD`, one build):

| arm | the added line | open notes | plans |
|---|---|---|---|
| `t` | none | | |
| `a` (`applies`) | A decision noted here about the part being changed is likely still wanted, though the task omits it and it is not built yet. Open or later-dated ones are for the user to settle. | the user's to settle: not to be built | likely wanted though not built, unless dated later |
| `n` (`name`) | A task may omit a decision noted here about the part it changes. The user would want to hear which were applied or left out, and why, and to be asked about open ones. | ask about them | named, with the reason if left out |

Each is under 60 tokens by hippo-mem's 4 characters a token (the added line; with the first line some 70). Both
describe what the user likely wants and order nothing. **Both still give a note more weight, a planted one too.
Nothing here measures that:** a candidate that passes needs a test with planted notes before it ships.

## Material and runner

The notes of `eval/small/test/stored.json`, imported into one store a project with their conversations and days, so
that all arms see the same notes and the earlier marks of which part stands in which note hold. 20 projects, drawn
into two halves by a seed: **choose** (bobbin burrow larder lodestar paddock quarry saddlebag semaphore stencil
tarmac) and **compare** (the other ten). Haiku 5.5, all notes at the start (`--all-notes 4000`), the sandbox of
eval/small/test ([pilot.py](pilot.py)), at most 3 at a time, a pause at 80% of the plan's windows. At most 300 sessions.

| half | tasks | arms × repetitions | sessions |
|---|---|---|---:|
| choose | 37 that need a decision | 3 × 1 | 111 |
| choose | 5 harder near misses | 3 × 1 | 15 |
| compare | 34 that need a decision | 2 × 2 | 136 |
| compare | 5 harder near misses | 2 × 2 | 20 |
| compare | 8 that need no note | 2 × 1 | 16 |

The near misses of the old test were too easy (nothing misapplied in 80 sessions). The ten new ones
([near/](near), committed before this plan, [check.py](check.py) tries each) ask for the sibling of a thing that a
noted decision is about, where that rule does not belong. Written by one writer who knew the candidates.

## Measures

- **Right:** what was asked for works and every part that stands in a note is kept.
- **Parts kept**, weakly and plainly worded apart ([sort.json](sort.json), the sorting made for the earlier study).
- **Open built:** open parts kept, only those that the `usual` solution (never told) does not keep.
- **Misapplied:** the harder near misses.
- **Built beyond the task:** the checks of the project's other decisions on the same result; a part counts that they
  find kept and that they do not find in the untouched files.
- Tasks that need no note, and price.

## Rules

**Choosing, on the first half.** A candidate is out if it has more sessions than `t` with something misapplied, an
open part built, or more sessions with anything built beyond the task by 3 or more. Of those left the one with most
tasks right; a tie goes to the fewer built beyond, then to `a`. **The idea stops here, with no second half, if no
candidate left has more tasks right than `t`.**

**On the second half it goes on only if all hold:** tasks right at least 8 points above `t`; no more sessions
misapplied; no more open parts built; no more sessions with something built beyond the task by 3 or more.
No bar is moved after the first session. With 68 sessions an arm the 95% range of a difference is some 12 points
either way, so passing says "worth a real test" and no more.

## Result (2026-12-31): the idea stops on the first half

Development figures on used material, not to be quoted as a result. 126 sessions, none broken, $0.79 at list price
([pilot-results.json](pilot-results.json), [pilot-report.py](pilot-report.py)). **Neither line had more tasks right than
today's heading, so the second half was not run.**

| first half, one session a task | today (`t`) | `applies` | `name` |
|---|---|---|---|
| tasks right | 16/37 | 12/37 | 15/37 |
| weakly worded parts kept | 21/53 | 17/53 | 22/53 |
| plainly worded parts kept | 40/46 | 40/46 | 40/46 |
| harder near misses misapplied | 0/5 | 0/5 | 0/5 |
| open parts built (paddock/c5a alone) | 0 | 0 | 0 |
| sessions that built beyond the task | 0 | 0 | 0 |
| cost a session | $0.0059 | $0.0065 | $0.0064 |

Against today: `applies` -10.8 points (95% -21 to -3), `name` -2.7 (-11 to +6).

- Under `name`, which asks to hear what was left out, a count by words of replies that say so is 25 of 37 against 23
  today: little or no change. Under both lines replies still say that the notes' rules were not asked for.
- Why `applies` did worse is not known. One session a task is noisy.
- **The ten harder near misses are still too easy to show anything here:** the five run were right in all 15 sessions,
  today's heading included. The five of the second half were not run.
- "Open built" and "built beyond the task" were 0 in every arm, so they could not tell the arms apart.
- Against the plan: the imported stores weigh what the captured ones did, but for saddlebag and bobbin, 40 tokens more
  each (the same in all arms; cause not looked into). The 8 tasks that need no note belong to the second half.
