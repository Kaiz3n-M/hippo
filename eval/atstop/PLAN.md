# A check before the agent finishes, and notes by the files it touches: is there anything to find?

Written before anything was measured. No model but hippo-mem's own, no session of an agent.

## The ideas

A needed note often does not come with the message. Two later moments that every agent passes, whether it searches or not:

- **A, before it finishes:** a Stop hook searches with what the agent added (its diff) and hands over up to 3 notes not shown yet.
- **B, at the files it works on:** when the agent first opens a file, up to 3 notes that share names with it (words only, no vectors).

[codequery](../codequery/RESULT.md) searched with code that the **message** named, and found it no better than ranking the message's own
results deeper. A differs: the query is the code the agent **wrote**, which holds the choices it made. B differs: exact names, at
files the agent works on. Both have to beat that same simple baseline.

## Material

The 19 projects of the [blind test of wide recall](../arrive/blind/PLAN.md) (used material, nothing tuned on it for these ideas): stores of
2,500 notes, the decision tasks of which every part is in some note, marks of which note says which part.
- **Shown today:** the note ids that the session start and the prompt hook printed in that test's recorded sessions of arm `a`.
- **What the agent would add:** the lines added by the solution `usual` to the project's files (what somebody does who has the task and was never
  told), test files left out. It stands in for the agent's diff.
- **Files worked on (B):** the files, as they were, that `usual` changes. A real agent opens more, and this choice favours B.

## Arms, each 3 notes beside what was shown, released 0.41.0

- **base:** `recall` with the task's message(s), `k` 50: the first 3 not shown.
- **A**, settings: `d700` the added lines, first 700 characters; `d1500`, first 1,500; `file` one query a changed file (1,500 each),
  notes taken by turns; `msg` the message and then the added lines, first 1,500.
- **B**, settings: BM25 over the notes (the store's 2,500), `all` every word of the files and their paths, `names` only words that
  stand in the code as an identifier (with `_`, inner capital, before `(`, or a file's name), split into their parts.

Projects in alphabetical order: the 1st, 3rd, ... choose; the 2nd, 4th, ... judge. For A and for B the setting with most parts in view on
the choosing half is taken and run once on the judging half. No setting is added after.

## Bars (judging half, each idea for itself)

Parts of the decision in view = shown today or among the 3.
1. At least **+8 points** more than `base`, 95% range over projects (bootstrap, 10,000) above 0.
2. Tasks with **every** part in view: at least **+10 points** more than `base`.

Both hold: worth a test with agents. Else dropped.

Reported without a bar: gain over no extra notes; the same with everything counted as shown that the recorded session put before
the agent (its own `recall` too), which is what is left for an agent that searches; the share of added notes that are about the task's decision.
