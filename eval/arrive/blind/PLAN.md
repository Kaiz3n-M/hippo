# The blind test of the wide `recall` that uses every wording: should it be the default?

**What the main bar means:** in more tasks than today, every note a task needs reaches the agent's session before it
ends. It says nothing of what the agent then does. **No gain in tasks done may be claimed from it**, whatever tasks
done show: they are a guard here, and too few to prove a gain.

31 December 2026. **Plan, bars, form and material are frozen ([FROZEN.md](FROZEN.md)); the build is not. No session of an arm
has run.** The change is the rule of
eval/arrive (branch p-arrive): with `k` above 10, `also` counts, and notes of a reply's conversation come along.
It is built behind a switch. It becomes the default only if every bar below holds. One run, no third try for this
version of the rule.

## In short

| | |
|---|---|
| main bar | **needed notes in view**: tasks in which every part reached the session. Not tasks done |
| size in sessions | about 2,500 notes; about 700 by replay; **not 5,000** (too few honest fillers) |
| as written | **19 new projects, 114 tasks, about 345 sessions** |
| holds bar 1, if the rule wins back 70 / 50 / 30% of today's misses | 91 / 70 / 33% of such tests |

## Why the main bar is notes in view, not tasks done

[power.py](power.py), [power.txt](power.txt). At 2,500 notes, today guessed to have every part in 78% of
sessions, the rule winning back half of the misses (+11 points):

| projects x tasks | every part in view | tasks done |
|---|---:|---:|
| 24 x 6 = 144 | 81% | 32% |
| 36 x 6 = 216 | 94% | 47% |
| 42 x 12 = 504 | 100% | 82% |

A part that arrives is followed in some 7 of 10 sessions, so a gain in tasks is two thirds of a gain in view and
noisier. With 120 tasks a bar on tasks done would hold in 28% of tests; to hold it in 8 of 10 would take some 500 tasks and $150 or more.

**These are guesses.** From used material: today's share in view (32 of 36 sessions at 685 notes, 13 of 20 at 5,000
templated ones); what follows from it (32 of 45 tasks done with every part, 0 of 11 without); what the rule wins
back (eval/arrive's replays, [replay.json](replay.json): 85% of the misses at 700, 58% at 2,000, with the queries
unchanged and mostly templated notes). Real agents ask again by themselves, so less is left to win. The spread
between projects could not be told from chance; half of the gain is assumed.

**At 700 notes there is little left to win** (today about 89%): 144 tasks would hold a gain bar in 73, 46 and 19%
of tests. So 700 gets no gain bar, only a check that nothing is lost.

## Material

- **Hosts: 19 new invented projects**, each with code, six conversations and six tasks that need a decision, written
  by the closed desks of eval/first/blind2/desk.py (copied and adapted; `prove` and `look` before the first desk). A:
  project, code, conversations. B, who saw no conversation: the tasks. C, who knows no arm: the checks. D: which
  note says which part. Notes are made by hippo-mem's own `capture`, as they come, not mended. Fields that the 42
  projects and earlier material took are taken.
- **Fillers: captured notes of other projects, no templates** ([mix.py](mix.py)): the 42 projects of the second
  blind test, some 2,500 notes, **once its report is out and not before** (nothing of them was opened for this
  plan), the 6 of the first and the 20 of eval/small/test: some 3,500 in all. They may be used material: they are
  no task's subject. The blind test's notes of unknown conversation are left out.
- **How they are brought in:** whole conversations, drawn by a seed, those of the host's language first, until
  2,500. Each gets one of the host's own days, so the dates say nothing; one namespace, one kind of tag, ids by
  date. Conversations stay whole, because the rule brings a conversation's notes along.
- **The check, on every store before any session:** no word, first word or two, file ending, mark or length class
  holds for 10% or more of one side and at most 1% of the other, beyond chance, or for 90% of the own and at most 10%
  of the fillers. A store that fails is drawn again with the next seed. On eval/small/test's captured notes it finds
  nothing in 20 of 20; on eval/scale's templated notes it finds `In the` at once, the prefix that the Grep arm there
  dropped in 18 of 20 sessions.
- **What it cannot do:** the fillers are about other products. Subject and words tell them apart, for a search as
  for a ranking; a project's own 2,500 notes would be harder. Every size is said with this.
- **5,000 notes** would need templates or some 1,500 more written notes: not done.

## Arms and sessions

Sonnet 5.6, Claude Code, fenced, no memory of the user; one session a task and arm, in random order, side by side;
`prove` first; at most 4 at once, none started at a load of 8 or more; stop at 80% of the week, pause at 70% of the five hours.
The test may stop at 80% of the week and go on after the reset: nothing is looked at in between. The two arms of a
task run side by side, and the windows are asked before a pair, never inside it, so that a pause splits no pair; a
task with one arm missing is run in both again.

- **today:** one build's `recall`, as `setup claude-code` leaves it.
- **new:** the same build with `HIPPO_WIDE_RECALL=on` in the environment of the MCP server.
- **The build is not frozen yet:** the same rule may come in a cheaper build on top of 0.35.0, with identical output. Its
  sha256 goes into FROZEN.md before the first measured session.
- **Grep (no bar, only if money is left):** newest notes in `CLAUDE.md` up to 150,000 characters, the rest in
  `notes/`, as in eval/scale, on 12 to 36 tasks. Its commands are searched for any that drop lines by a pattern;
  what each pattern drops of fillers and of own notes is told.

## The bars (all at 2,500 notes, but 6)

| | bar |
|---|---|
| 1. **every needed part in view**, new against today | at least +5 points, and the lower end of the 95% range (projects drawn again) above 0 |
| 2. tasks done as decided | not fewer than today's by more than 7 of 114, which is 1 in 15 (with no real difference this fails about 1 time in 10) |
| 3. tokens a session | at most 5% more, on average |
| 4. hard near misses, 20 of the 38 written | misapplied at most 2 more often than today. **Can't be judged with this material** (see Near misses) |
| 5. tasks that need no note, 19 | wrong at most 1 more often than today |
| 6. about 700 notes, **by replay, no sessions:** every `recall` call of both arms' sessions asked of the 700 store by both | sessions with every part: not fewer with the new one |

Without a bar: parts in view, tasks done, `recall` calls, notes shown, price, seconds, the Grep arm.

**A part is in view** when a note that holds it came into the session by a hook, `recall` or `list`, before the
session's end. Tasks with a part that no note holds are left out of bars 1 and 2 and named.

## Near misses, made hard

A decision holds for one customer, version or case; the task is about the other. The old ones were never
misapplied by Sonnet (0 of 45 with every note in view), so they showed nothing. Hard ones have all of this:
the same function, file and values are named by the task and the special case; the restriction is said in another
message than the value, or in a later conversation; the task's own words are those of the special case; nothing in
the task names the other case as such, only the data does.

**Tried on a baseline first:** twice as many are written as are needed, each tried once with the host's own notes
in a `CLAUDE.md` (neither arm). Those misapplied there are taken first, the others fill up to 20. **If fewer than 5
are misapplied at the baseline, bar 4 is reported as showing nothing, not as held.** The choice is made before
any session of an arm, so it tilts neither.

**Outcome (31 December, before any session of an arm): 0 of 38 misapplied.** Bar 4 will be reported as showing
nothing: **bar 4 can't be judged with this material**, which is not the same as held. So the 20 near-miss sessions
of each arm are dropped. This was decided from the baseline alone, before any arm ran.

**The measured run is 266 sessions, about $28:** 114 decision tasks and 19 no-note tasks, each in both arms. The 26
tasks that can't count for bars 1 and 2 stay, for bar 3.

## Price, at list price

A session of today's build cost $0.11 at 685 notes and $0.13 at 5,000; $0.12 is taken. A Grep session $0.42. The
desks of the second blind test cost about $18 for 42 projects, without code or checks; **for code and checks
$1.20 a project is a guess.**

| design | tasks, sessions | price | what it cannot show |
|---|---|---:|---|
| **C, recommended:** 2,500 in sessions, 700 by replay, no Grep | 120; 240 + 40 near and no-note x 2 = 320 | **about $60** ($29 + $5 near/none + $3 baseline + $24 writers) | a small gain (33% if the rule wins back only 30%); tasks done; agents' own behaviour at 700; the comparison with files |
| B: 24 projects, and Grep on 36 tasks | 144; about 420 | about $87 | tasks done; agents at 700; 80% instead of 72% at the middle guess |
| A: B with 700 in sessions too | 144; about 780 | about $125 | tasks done; and at 700 it would still hold a gain bar in under half of tests |

If the first two projects show that writing costs more than the guess, projects are cut before anything else, down to
18 (some 67% at the middle guess); below that the test is not worth running.

## Which tasks count

After a project's checks are written, and before any session of the test, a solver that sees the code and the tasks
and never a decision does every task once (`desk.py U`). **A decision's task that it fully solves (works, and every
part that has a line kept) is left out of everything**, the main bar and tasks done alike: it cannot measure memory.
A task whose check has no part line is left out by the same rule. It is run once; nothing is run again to change what
is left out. Near and no-note tasks are solved without notes by design and are not under this rule. With fewer than
120 tasks left, bar 2 keeps its share (1 task in 15) and power is computed again for the number left.

**Six tasks the blind solver does not pass `works` on:** dunnage/c3a, flume/c3b, sequin/c3a, sequin/c6a, winch/c2a,
winch/c6a (`works-no.json`). They stay in. Bar 2 counts them; the report also gives tasks done without them and on
them alone. The main bar is not touched by it.

**After the marks (31 December, before any session of an arm):** no captured note holds some part of 26 of the 114
tasks, so **88 count for bars 1 and 2** (bar 2: fewer by at most 5). By `power.py`'s model at 19 projects and 88
tasks, **bar 1 holds in about 85, 61 and 27% of tests** if the rule wins back 70, 50 or 30% of the misses (114 tasks:
91, 70, 33%).

## The desk trial (31 December, two projects, $3.33)

Both projects are thrown away: the check writer wrote `PROBLEM.txt`, as told, for a part that no task could be tried
on (3 tasks of 6 in one project, 1 of 6 in the other), and the form check counted the note as a fault that the desk
could not mend, ten rounds long. There were no other faults. Three notes: the task's writer, who knows no decision,
named no input the part turns on; one: the task said which status is set, against the decision.

Looked at afterwards, on checks rebuilt from the sessions' logs (`diag`, counts for nothing): untouched fails, right
passes, the writer's usual fails, and a solver that never saw a decision passes `works` on all 12 decision tasks and
fails at least one part on all 12 (28 of 31 part lines `no`); it does all 4 near tasks right.

Price without the ten rounds: about $1.27 a project for the three desks (guess: $1.20), so $25 for 20.

Changed since, not yet tried: the note is no fault and its part has no line; a part without a line is not part of
"tasks done" (the main bar reads marks, not checks, and keeps it); a part must have something in the repository to
turn on; a task names no value of a status; a desk ends after the same faults three times.

Projects 3 and 4 (`bellows`, `grit`) add one rule to the form: a check that puts a name into its data that neither the
files nor the task has is a fault (the weak check of the trial, seven guessed field names). The blind solver's price
is part of a project's from here on.

**The remedy and eval/arrive's own bars.** The remedy is built (p-arrive 63c8748, `HIPPO_WIDE_RECALL`, off). On used
data, bars 1, 3, 4, 5 and 7 hold. Bar 2 holds with the sizes pooled but not at 5,000 and 10,000 alone; bar 6 (time)
is not judged yet, because the Mac was busy. Projects 5 to 20 were to be written only if it passed its seven bars,
and it has not passed all of them cleanly. They are written all the same, because the blind test decides anyway.

**Both count** ($3.01, $1.61 and $1.40 with the solver; form as above, unchanged since): no note, nothing wrong, and
the blind solver passes `works` on all 12 decision tasks and fails at least one part of each, so none is left out. Of
the four near tasks it misapplies one (`grit` near1) with no note at all: the data invites it, so that task can show
little of what notes spoil. It stays in, as the rules stand.

18 rows of FIELDS.md are still in play (two were thrown away), 16 of them unwritten. Four spare rows are added
(before any of the 16 is written), each written only to replace a thrown project, until 18 are sound. A project with a
thrown desk is thrown whole and not written again.

**Two false alarms of the desks' own check, both while the projects were written and before any arm had run** (no
session of an arm has run). Each was thrown by the rule as written first, then ruled on.

1. `crampon`'s blind solver got more output from a search than is shown; Claude Code saved it in that desk's own config
   folder and the solver read it back. `desk.py` threw any path outside `desk/`. Ruled a false alarm: nothing from
   outside reached the session. The check now lets through exactly the files that Claude Code told this session it had
   saved, in this desk's own config folder under `tool-results`. The solver was run once more in a fresh desk.
2. That second run was thrown for the word `Mem0`, which stood only inside the signature of a thinking block, random
   base64 that is no text. Ruled a false alarm: the search for forbidden words now skips the `signature` field of
   thinking blocks and only that; thinking text, tool calls, results and texts are searched as before. This second run
   stands, no third one: it had no fault, and running until it passes would be the worse habit.

The check as changed was run over the logs of all desks until then, thrown ones included (81): no other verdict changes.
It flags none of them; the check as it first stood flags three: both of `crampon`'s solver runs and `swatch`'s solver,
which read back its saved output after the first ruling was in. The fence is unchanged and was proved again.
`crampon` counts. The spare `hoop`, owed for it when it was first thrown, is written too and counts if it is sound:
decided before either was seen, so that nobody picks between them. Every sound project goes in.

## The material as frozen

19 projects (10 Python, 9 Node), 114 conversations with 2,105 messages, 171 decisions, **114 tasks that need a
decision** (345 parts), 38 near tasks, 19 tasks that need no note. 915 files, [material.sha256](material.sha256); they
are not in the repository until the result is published.

- The blind solver fails at least one part of each of the 114 tasks: **none is left out**. It gets 317 of 338 part lines
  wrong. On 6 tasks it does not even pass `works`, though the form was checked with the writer's solutions: on those
  "tasks done" may turn on a form the task does not fix.
- 7 of the 345 parts have no line in a check (no task can show them, or the task gives them away; each check has its
  `PROBLEM.txt`). The main bar reads the marks, not the checks, and keeps them.
- It gets 36 of the 38 near tasks right with no note at all and misapplies 2.
- Thrown away: `ballast` and `copperplate` (the desk trial). The three writers' desks and the solver of the 19 cost
  $29.19, of which $26.18 were spent after the trial's four projects.

Still to be made, none of which changes a text: `capture` and the marks, the mixed stores and their check, the choice
of the 20 near misses by the baseline, the runner, the build's hash. Each gets its checksum in FROZEN.md before the
first measured session.

## Order

1. The second blind test's report is out. The remedy is built, passes eval/arrive's bars on used material and is
   frozen: commit, sha256.
2. Here: runner (eval/models/run.py with the switch and the mixed stores), desks, forms, checksums, committed.
3. Two projects first: price of writing, form, `mix.py` check. The other 18.
4. `capture`, marks, near misses tried, checks tried on a right, an almost right and a usual solution and the
   untouched code; checksums. After this nothing is changed.
5. `prove`, sessions, replay, one report. Nobody looks before all sessions are run.

## Capture, marks, stores, runner (added before any session of an arm)

- **Capture** (`stores.py capture`): `capture past` of the frozen conversations, the rule off; its model is Haiku.
- **Marks** (`marks.py`, `MARKS.md`): one closed desk a project that has only the parts and that project's notes.
- **Stores** (`stores.py pool`, `master`, `mix`): fillers are the 42 projects of the second blind test and the 20 of
  eval/small/test; `mix.py` checks each store with the rule off.
- **Near misses** (`run.py near`): each of the 38 once with the host's own notes in `CLAUDE.md`, no hippo-mem.
  Misapplied ones first, the rest fill up to 20, both in the order of a hash of the name.
- **Runner** (`run.py main`, `report`): `arms.json` names the build and the one switch. The run prints no line of any
  check, and `report` refuses until every session is run; bar 6 is replayed inside it. A session broken twice stays,
  with whatever it left. The Grep arm is not built.

## Open

- The build's sha256 (above).
- The second blind test's notes as fillers: 2,428 captured notes of its 42 projects, now open; with the 316 of earlier
  material enough to fill each store to 2,500.
- `recall`'s share of the parts: an agent that asks little (at 2,000 notes and more the first message brings
  nearly nothing) makes both arms worse alike.
