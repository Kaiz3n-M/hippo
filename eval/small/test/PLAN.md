# Do agents do better in a small project when a session starts with all its notes? The plan of the test

30 December 2026, fixed before a text of the material was written and before a session was run. [What led to it](../README.md). It starts when it is decided which default it has to beat.

**Question.** Should hippo-mem give all notes at the session start by default while they take at most 4,000 tokens?

## Material

20 invented repositories by [FORMAT.md](FORMAT.md), five each hoped to have about 15, 30, 45 and 60 notes, from 90 conversations. Written by agents (Sonnet) that know only the form: projects and conversations by one, tasks by another who has not seen what was decided, checks by a third who does not know the arms, which note says what by a fourth. `material.py` checks the form.
Notes are made by hippo-mem's own `capture` with Haiku 5.5, one store for each project; the conversations are spread over 1 October to 20 December 2026. Notes are not mended. **If a project's notes take more than 4,000 tokens, the oldest conversation without a tested decision and without the near miss is left out,** and the next, until they fit.

| tasks | arms with hippo-mem, sessions for each task and arm | sessions |
|---|---:|---:|
| 72 that need a decision (3 or 4 a project; 24 come as the second message of a session) | 3 | 432 |
| 20 near misses: something was settled for one customer, environment or version, or with an exception, and the task is about another | 2 | 80 |
| 20 that need no note | 1 | 40 |
| the 72, with the same notes in a loaded `CLAUDE.md` instead of hippo-mem | 1 | 72 |

## Sessions

Haiku 5.5 in Claude Code (`claude -p`) with Read, Edit, Write, Bash, Glob and Grep, in a new copy of the repository. No setting, hook, server, plugin or memory of the user; nothing can be installed or fetched, nothing outside of the session's folder be written and nothing of the user's read, proven first. Transcripts are removed.

- **a, the default:** the program and setup that are hippo-mem's default when the test starts, set down in `arms.json` and committed before the first session that counts.
- **b, all notes:** the same program with `setup claude-code --all-notes 4000`.
- **c, the file:** no hippo-mem; all notes of the store in `CLAUDE.md`, oldest first with their day, as in [sdebench/whole](../../sdebench/whole/README.md).

The arms of a task and a repetition stand together, in an order drawn by a seed; at most three sessions at once. No new session when 70% of the five-hour window or 85% of the week is used: the runner waits, and goes on.
**Did an arm get what it should?** For each session: which notes the hooks gave, and the tokens of its first request against what they weigh. A session in which an arm did not get its part, or that broke for another reason than the agent, is run once more; the second counts as it is, as failed if it broke again. More than 5% of an arm's sessions such: no verdict.

## What counts

A check runs in the folder after the session (`checks/`, each tried on a right solution, an almost right one, the usual one of somebody who was never told, and the untouched folder).

- **Right** (tasks that need a decision): what was asked for works, and every part of the decision that the check looks at **and that stands in a note** is kept. Which parts those are is marked before the first session; a part that `capture` lost is lost in all arms, and is told beside it. A task with no such part is left out of all arms, before the first session, and named.
- **Misapplied** (near misses): what was said for the one case stands where it does not belong.
- **Wrong** (no note needed): the check says `no`.

**Bars. All four, or all notes stay off by default:**

1. Right in b at least 8 points more often than in a, and the 95% range of the difference above 0.
2. Misapplied in b at most 5 points more often than in a, and in at most 15% of b's sessions.
3. In the tasks that need no note at most one more is wrong in b than in a.
4. A session of b costs on average at most 10% more than one of a, over the three kinds of task together, at list price.

Ranges: 10,000 draws of the 20 repositories with all that belongs to them, seed 1.
**Without a bar:** c against a and b on the repetition 1 of the 72 tasks, whatever it says; and right by size, by old and new conversation, for tasks as a second message, with parts in view and without, recalls, turns, seconds.

**One run.** No bar, check, mark or task is changed after the first session that counts; a check found wrong later is told, and the figures given with and without it. Misses are recorded. A trial of the runner on two throwaway projects, at most 12 sessions, does not count, and nothing of it is in the material.

What it can show: simulated with tasks as uneven as sde-bench's bugs, a true gain of 16 points passes the range of bar 1 in about 97% of such tests, one of 11 points in 73%, one of 7 points in 37%.

## Added before the first session that counts

Written while the material was made; no session of either arm on it had been run.

- **An edit in the repository that Claude Code refuses makes a session broken** (retried once, as above). In the first trial it refused every edit: the fence had put the shell's own files in a folder above the repository.
- **Form:** where a task asks to put something right that is there already, the untouched repository may pass `works`, but not all parts.
- Two tasks were given back to their writer because the function got too little to show the decision, or did not say from which edge it counts (saddlebag c2b, bobbin c5b).
- One `run.py` at a time in a work folder, by a lock.
- The trial took two rounds of at most 12 sessions on two throwaway projects. The first proved nothing: no agent could edit, and one session lost its folder to a `prove` that ran beside it.
