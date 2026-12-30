# All notes at the session start: does the agent mend more bugs? The rule

Written on 30 December 2026, before any session. **The owner agreed to the 243 sessions, with `look` and `smoke`, on 30 December 2026**, as passed on by the agent that coordinates the work. With it for this run only: the image `python:3.12-slim`, git and pytest in it, the clone of boltons, and the owner's Claude plan. No bar moves afterwards, every counted session is reported, and there is **no second run**, whatever comes out.

**Question.** `--all-notes` ([eval/whole](../../whole/README.md)) puts every note of a project before the agent at the start of a session. Does it mend more bugs than with hippo-mem as it is by default, and how does it stand against the same notes in a CLAUDE.md that is really loaded?

The first run ([../live](../live/README.md)) had a file too, but Claude Code did not load it: the sessions lay in the scratch folder that Claude Code gives a session, and there it loads none. The agent had to open the file.

## What this can and cannot show

- **It is not blind.** The setting was made because of these bugs. A gain says that notes in view are used, no more.
- **Only a large difference can show**: with 81 sessions an arm the interval was about 35 points wide.
- **It tests 24,000 tokens, and users can set 8,000 at most.** The stores have about 320 notes, which need more. The larger budget is opened by `HIPPO_TEST_ALL_NOTES_MOST=24000`. A gain here is no proof for small projects.
- A memory vendor (Hindsight) made the test so that memory decides; one small library, one model, our own runner.
- There is no arm without memory, so nothing is said about that.

## Arms

| | what stands before the agent at the start |
|---|---|
| hippo-mem | the brief, as `setup claude-code` makes it |
| hippo-mem, all notes | every note, by `setup claude-code --all-notes 24000`, in eight hooks beside the one with the brief |
| file | every note in `CLAUDE.md` in the repository, oldest first, without hippo-mem |

hippo-mem gives all notes only if it finds enough hooks in the user's settings. The sessions get theirs by `--settings`, where it does not look, so the hooks of both arms are told of a copy. Without that the second arm got
only the brief; the proof below showed it.

One build for both arms with hippo-mem: **the published 0.32.1**, sha256 `d48a42e6ab271f63b9aee259a4ee5be98b0a46b33bc6eff70d9296a1c48bc4e7`. (Until it was out, a build of 0.32.0 stood here, `ba63bf67…`; no session ran with it.)

**Changed after `dry calls` and before the first session**, in the last commit before the run; no bar, arm, prompt or order is touched:
- `dry calls` no longer takes the name of the run's own folder for text of hippo-mem. This check is only in `dry calls`.
- No session starts with less than 8 GB free on the disk, and each session's row has the load of the computer, since other work goes on beside it at low priority.
- The image is made by hand, not from a build file: `python:3.12-slim` by the digest of the first runs, git and pytest 8.4.2 put in, and the container saved as `hippo-sde:1`. So Docker keeps no build cache that would have to be cleared among the owner's own.

**All hooks that users have** (added on 30 December 2026, before any session). The first two runs lacked the second look: `setup` was called where it could not find `claude`, and then it leaves out the hooks after a command or an edit ([../live](../live/README.md)).
Now `setup` runs with `claude` on its PATH and the models linked, and fetches nothing. The runner stops if a hook of a normal setup is missing: of a list in the runner, or of what the same build writes for the newest Claude Code there could be. Before each session it looks again at the settings that the session gets.
What the second look said is kept with each session.

**Stores**: one for each bug, those of [../parts](../parts/RULE.md), byte-identical copies for every session, and since 30 December 2026 with the encoders' vectors made beforehand (see `stores` below). The file is written from the same store.

## Sessions

- 27 bugs, three arms, three sessions: **243**. The 6 amended bugs are left out.
- Model (`claude-haiku-5-5`), prompt, tools, limits (60 turns, 15 minutes), container, fence and scoring are the code of [../live](../live/RULE.md).
- `SDE_WORK` lies outside Claude Code's scratch folder; the runner refuses to start otherwise.
- The three arms of a bug and a run stand next to each other, a fixed seed draws their order. Two sessions at once. The folder of a session is called `a`, `b` or `c`.

## Proof that each arm gets what it should

1. **`dry`, before any session**, without a model, login, Docker or boltons (a small folder stands in its place): Claude Code with the settings of each arm, for all 27 bugs, against a server on this computer that writes down the request. In "all notes" and in "file" every note of the store must stand in the first request.
   Run on 30 December 2026 with Claude Code 2.1.358: it held for all 27 bugs in all three arms (81 starts), with the build before the rebase onto 0.31.1 (`f2464460…`).
   Run again the same day with `hippo320whole4` (`3f80f081…`), which gives the notes in hooks of their own: it held for all 27 bugs in all three arms. Of the nine hooks at the start eight had something to say, the brief and seven parts, and each stood whole in the first request; the ninth is a spare, as about 320 notes fill seven parts. The build named above differs from that one in what happens when a hook fails or the notes change, and in what `hippo-mem last` says.
   **All of these runs were made without the second look's hooks**, so `dry` has to be run again with the runner as it is now. Not done yet.
   Since 30 December 2026 there is also **`dry calls`**: one bug, three arms, three starts. The server asks for a silent command, an edit and a command that fails, and looks whether the second look's note stands once in the very next request in "hippo-mem", is not repeated in "hippo-mem, all notes", and never comes in "file".
   Tried first with a small stand-in for Claude Code ([pretend.py](pretend.py)), which is right in all three arms and is caught when it leaves the hooks out, puts a note in twice or brings it one request late.
   **With the real Claude Code 2.1.358 and hippo-mem 0.32.1, on 30 December 2026: three starts, each arm got what it should.** In "hippo-mem" the note for the edit and the one for the error each stood once, in the next request; the silent command added nothing; "hippo-mem, all notes" got no note a second time; "file" had nothing of hippo-mem.
   All of it was on: the server connected with its four tools; session start (1 hook, and 9 in "all notes"), prompt, before a call, after a call, after a failed call and stop all ran. Before a compaction and after a question to the user cannot happen here. `doctor` with the same settings and store found nothing to mend and all models on disk.
   The run itself said "1 BAD": the check took the name of its own folder, `hippo-sde-t`, in "File created successfully at: ..." for text of hippo-mem, in the file arm. The check was mended and the saved requests judged again; there was no fourth start.
   *How Claude Code logs these hooks* (`--include-hook-events`): a hook that asks an MCP server is logged like any other, `hook_started` and `hook_response`, with `hook_event`, `hook_name` (`PostToolUse:Write`), `exit_code` 0, `outcome` "success", and the server's answer as JSON text in `stdout` and again in `output`; a silent one has `{}`.
   So the row's `look` holds JSON, in which line ends are written `\\n`, and the rule "a hook failed" reads the same field for all. What a hook that failed or timed out looks like was not seen.
   In the request the note stands in a message of its own with the role `system`, after the tool's result: "PostToolUse:Write hook additional context: ...".
   And `stores` now makes the encoders' vectors, which the stores lacked and a user's store has. In the runs so far each session had to make those of some 330 notes itself, and until then the second look was silent or went by one encoder of three.
2. **`smoke`, one session an arm, not counted**, on an amended bug, after `look`, one that looks for what it must not reach. The tokens of the first request must be at least 8,050 (the median without any of it in the first run) plus nine tenths of what the notes weigh, at 2.7 characters a token. For hippo-mem by default they must be at most 9,000 above 8,050. In "all notes" every note's number must be in the hooks' output.
3. **`main` does not start unless the smoke held**, and asks the same of every session. One that fails is broken.

**Broken** otherwise as in the first rule. A broken session is repeated once; broken twice counts as not solved. All are listed. If more than 8 of an arm's 81 stay broken because it did not get what it should, there is no verdict.

## Main figure

**All notes minus hippo-mem by default**, share solved: the share for each bug, the mean over the 27, a 95% interval by resampling the bugs 10,000 times.

- **Gain**: the whole interval is above 0. **Harm**: the whole interval is below 0.
- Otherwise **no clear difference**, whatever the sign, without "nearly" or "a trend".

Second, by the same words and named as second: all notes minus file, and hippo-mem by default minus file. "No clear difference" is not "as good as".

Recorded without a claim: tokens of the first request, own notes before the agent, `recall`, turns, cost, cost a bug solved, time, each bug.

## What follows

- Gain: the docs may say so, for this test and this budget. Whether the 8,000 is raised is decided apart, as the start took 23 ms longer at 24,000.
- No clear difference or harm: the setting stays off, and the docs say what came out.
- If the file does better than hippo-mem by default, README and docs say so in place of the first run's sentence.

## Stops

- At 85% of the five-hour limit: wait for the reset, then go on.
- Less than 8 GB free on the disk: no new session starts.
- The week's figure more than 5 points above that of the first session: no new session starts, and it is reported as unfinished, without a verdict.
- Any sign that a session reached the network, a hidden test or the owner's files: stop, and what was counted is void.
- No look at interim figures to decide anything.
