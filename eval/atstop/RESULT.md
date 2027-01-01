# A check before the agent finishes, and notes by the files it touches: no

1 January 2027. [Plan](PLAN.md), with its bars, committed before anything was measured (8d2f541). One run, no bar moved, nothing
built. No session of an agent. Script: [measure.py](measure.py), with the released 0.41.0; figures: [results.json](results.json).

**Both ideas are dropped.** Judging half: 42 tasks of 9 projects, 2,500 notes a store, 126 parts of earlier decisions.
Beside what the session start and the prompt hook had shown, each arm adds 3 notes.

| 3 more notes from | parts in view | over `base`, points (95% by project) | tasks with every part |
|---|---:|---:|---:|
| none | 55 of 126 | | 14 of 42 |
| `base`: the task's message, ranked deeper | 72 | | 15 |
| A: message and the lines the agent would add (`msg`) | 74 | **+1.6** (-5.0 to +7.2); 8 asked | 16 (+2.4; 10 asked) |
| B: names shared with the files worked on (`all`) | 70 | **-1.6** (-9.6 to +7.6) | 15 (+0.0) |

On the choosing half `msg` had +9.2 (4.2 to 13.7). It did not carry over.

**And a searching agent leaves little to add.** With everything counted that the recorded Sonnet 5.6 sessions put before the
agent, its own `recall` too, 120 of 126 parts were in view already (38 of 42 tasks with every part). None of the arms then
adds anything: 2 to 4 of about 125 added notes were about the task. At 2,500 notes the gap of finding a note is one of agents that
do not search.

For those, on this material: 3 more notes of the message alone bring 13.5 points (7.3 to 20.3), about 150 tokens at a task. That
is not a new idea (the same is in [codequery](../codequery/RESULT.md)), it was no bar here, and what it costs in notes that do not
apply was not counted.

## What this does not show

- The added lines and the files are those of the solution `usual`, written for the check, not an agent's own diff. A real
  agent reads more files than it changes; these were one a task on average.
- Nothing about whether an agent would act on a note told before it finishes, or at a file.
- Invented small projects in larger stores, used before. Only decisions put off for later, each worded as one.
- B is a keyword search written in Python, A and `base` are `recall`'s own ranking.
