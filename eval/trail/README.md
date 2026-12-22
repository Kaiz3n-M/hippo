# A "where and verify" trail: measured first, not built

The idea: when a session ends, note which files it edited and which check
command finally worked after a similar one failed. When a later prompt
overlaps, show a few lines: "Earlier work here edited `src/export.rs`.
`cargo test` failed, `APP_ENV=dev cargo test` passed." No model, no question to
the agent.

Before building it we asked how much there is to save. **Too little, so hippo
does not have it.** No model was run for this.

## Real sessions

`sessions.py` reads coding sessions that developers published themselves
(Claude Code, Codex, Gemini and OpenCode, exported with dataclaw). A "later
session" has an earlier one in the same project within 30 days. Resumed
sessions are exported together with the history they started from, so those
copies are left out; before that fix, one repeat was counted six times.

**The check command** (1,180 later sessions, 154,106 tool calls, four exports
with command output):

- 105 later sessions (9%) had a failure of a program that had failed and then
  worked in an earlier session. Getting it to work again took 0.76% of all
  tool calls.
- That is before asking whether the earlier answer would have helped. We read
  50 of those repeats, picked at random. **In one of them it might have.** The
  others were new bugs in code being written, a server that was down, a
  different script behind the same program.
- The count misses repeats, because agents pipe output into `tail` and the exit
  status is lost. On our own recordings, where the tools log their true
  status, the script found 60 of 170 known repeats and one false one in 100.
- Taking the worst end of both (one in 50 could be as many as one in ten, and
  two of three repeats missed), the saving is about 0.2% of tool calls.

**The files** (778 later sessions that edited an existing file, six exports):

- A trail of six files, chosen by the words in the prompt, would have been
  shown in 654 of them and would have named the first file edited in 172 (26%
  of those). Three times out of four it points somewhere else.
- Choosing by the prompt was no better than taking the last three sessions
  (193). Three random sessions gave 142.
- The prompt itself already named the file in 260.
- In the 81 sessions where only the trail named it, the agent made a median of
  three searches first in one group of exports and none in the other. Sparing
  all but one is 0.1 to 0.2% of tool calls.

## Unrelated issues in the same repository

The same questions on 3,412 later tasks in 487 Python repositories
(nebius/SWE-rebench-openhands-trajectories, a one-off script): 8% repeated a
failed check for the same reason, which cost 0.6% of steps. The command that
passed afterwards was often not the fix: the agent had installed something or
set a path in between, so "this failed, this passed" would have taught the
wrong lesson. A six-file trail named the first file edited in 29%, and in 25%
when it came from random earlier tasks. If an agent had gone straight to the
file each time, that would spare at most about 4% of steps.

## Our own scenarios

The three "fix" scenarios in the development half of `eval/procedural` are
built around a command that fails the first time. There, without memory, 16 of
24 later sessions repeated a failure an earlier one had solved, two wasted runs
each. With hippo it was 10 of 24, one wasted run each, and in all ten the fix
was already saved: the plain command was tried first anyway.
In the control where the next task needs a *different* tool, 4 of 8 sessions
with hippo tried the remembered tool first, and 0 of 8 without memory. In the
other two controls neither did (0 of 16 each). A trail could add to that.

## What this does not show

- Two developers account for nearly all the sessions with output, and much of
  that work is GPU kernels and model serving. A team with a fussy test setup
  could repeat more.
- Published sessions are a choice their authors made.
- Time is counted in tool calls. One call can be a long build.
- The 50 repeats were read by one reader, from the commands and the end of
  their output.
- A trail might help in ways this does not count, such as fewer wrong edits.

We would look again if real use showed a project where the same check fails
session after session. `remember` already covers that case when the agent or
the user saves it.

## Run it

```sh
python3 -I eval/trail/sessions.py export1.jsonl export2.jsonl
python3 -I eval/trail/sessions.py --sample 50 export1.jsonl   # to read the repeats
```

The exports are on Hugging Face: `zhiyaowang/dataclaw-zhiyaowang`,
`woctordho/dataclaw`, `woctordho/dataclaw-windows`, `A99311/my-dataclaw-data`
(with command output), `peteromallet/dataclaw-peteromallet` and
`tillg/dataclaw-tillg` (without). Downloaded 22 December 2026. They hold other
people's work: nothing from them is kept here.
