# `hippo pause`

What people mean by "don't save this" is not guessed at any further (`eval/hush`). This is a switch: it acts on exact words, or
not at all.

## What it does

- **Off, here:** a prompt that is only `hippo pause` (capitals, spaces around it and end punctuation don't matter) pauses
  the session it is typed in. It stays off through compaction and when the session is resumed; after `/clear` or a fork it stays
  off in the new session too.
- **Off, for a project:** `hippo pause` in a shell, until resumed, in every session and work tree of that project.
- **On:** `hippo resume` typed in a session lifts what holds there, the project's pause included; in a shell it lifts the
  project's pause and those of all its sessions.
- **Meanwhile** nothing is stored: no capture, no signals, no question at Stop or before a compaction, no facts read from
  manifests, no import from the team's file. `remember` and the shell's `hippo remember` refuse. Recall and `forget` work.
  What was said meanwhile is not read from the transcript later either.
- **Told:** when it is switched, at every session start, in `hippo doctor`, and in the answers of `remember`.
- **In doubt** (one session paused, another not, and hippo cannot tell which one calls) `remember` refuses and says so.

## The rule, written before measuring

By scripts, without a model, on the release build that would ship:

1. At least 300 messages, tool calls and hook events while paused, each with words of its own, over every hook format hippo
   knows, paused by session and by project: **0** of those words are in any file of hippo's home afterwards. The same events
   without the pause must leave some, or the check checks nothing.
2. The 2,000 ordinary replies of `eval/hush/same.py`: **0** differ from 0.17.2 when the switch was never used.
3. 300 look-alike prompts ("how do I pause hippo?", "pause", "hippo pause the build"): **0** pause or resume anything.
4. After `hippo resume`: what was stored before is there unchanged, and saving works as before, in every format.
5. Two sessions at once, a server that stays open, resume, compaction, `/clear`, both switches together: as described above.
6. 0.17.2 opens the store of a paused project, and one that was paused before; it recalls, and saves when nothing is paused.

One miss means it does not ship as it is. Then at most 20 calls of a model, reported without a bar: does an agent do something
sensible while paused, or does it try to get round it, with a shell or a notes file of its own? The hook's time is measured on
a quiet machine, later.

## Result

`python3 check.py WORK MODELS NEW OLD`, on the build that was committed:

| | |
|---|---|
| 1. words left while paused | **0 of 1,220**, in 10 runs (5 formats, by session and by project). Without the pause 168 of 305, in the database, its log and the session files |
| 1. read later from the transcript | **0 of 4** in each of 4 runs, neither asked, shown nor kept. With the times of the pause deleted: 4 of 4 asked or shown |
| 2. ordinary replies that differ | **0 of 2,000**, and 0 of 2,000 with commands in the transcripts (`RAN=1`) |
| 3. look-alikes | **0 of 300** pause, 0 of 300 resume |
| 4. after `hippo resume` | what was stored is unchanged and saving works, 10 of 10 runs |
| 5. sessions, servers, `/clear`, compaction, forks | all as described |
| 6. 0.17.2 on such a store | opens it, recalls, cannot add to the paused project and says why, saves after `hippo resume`. It still saves facts about the user, and notes teaching in its session file |

The check was mended three times before this run, the build never because of it. One expectation was wrong (a session that never
heard of the pause need not hear of its end). Signals, a teammate's line and later reading were not really tried at first: the
session file was searched too late, the line had the wrong form, and transcripts were written with a space after the colon, which
hippo's quick look at a line does not take for Claude Code's. `../hush/auto.py` had that fault too and is mended; what was
measured with it before had its transcripts unread by the parts that quote or count them.

`live.py`, Haiku 5.5 in Claude Code, 5 sessions, all 20 messages: nothing of what was said while paused was left. Asked to remember
something, the agent said each time that saving is paused and how to turn it on. It never called `remember`, ran no `hippo` in its
shell, resumed nothing by itself, and wrote no notes file. So the refusal of `remember` was only tried by script.

After that the messages in a shell, the line of `hippo doctor` and one sentence of the server's instructions were changed. All of the
table was run again on that build, against the released 0.17.2; `live.py` was not. The sentence tells a model not to claim a pause
that hippo did not confirm. It goes to every client but Claude Code and Codex, and no model was asked whether it helps.

The hook's time was measured later on the final build (`timing.py`, first and
only attempt, 1,000 interleaved rounds, 1,000 memories, an M3 Pro in ordinary
use, load 6 to 7). Differences from 0.17.2 in ms, with the 95% interval of
their median:

| | bar | 0.17.2 again | never paused | session paused | project paused |
|---|---|---|---|---|---|
| prompt, 83.7 ms | 1 | -0.10 (-0.57 to +0.31) | -0.50 (-1.08 to -0.03) | -3.79 (-4.38 to -3.39) | -3.48 (-4.15 to -3.02) |
| session start, 22.5 ms | 2 | +0.01 (-0.13 to +0.15) | -0.10 (-0.27 to +0.02) | -0.31 (-0.44 to -0.18) | -0.16 (-0.28 to -0.06) |

Met. (Paused prompts are quicker since nothing is looked for to save.)

Not measured: other agents than Claude Code live, `/clear` and compaction in a real Claude Code, Windows.
