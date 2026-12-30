# sde-bench with an agent: the rule

Written and committed on 29 December 2026 before any model was called. No bar moves afterwards. Every counted session is reported, wins and losses alike, and the result is published either way.

**Question.** When a decision was made in an earlier conversation, does the agent fix a later bug the way it was decided?

## What has to be said with every figure

- **A memory vendor (Hindsight) made this test, so that memory decides.** The obvious fix is wrong on purpose. A gain here means "carries decisions over". It does not mean that hippo-mem makes coding agents better in general.
- **It is not blind for us.** The [first step](../README.md) put all these bugs to hippo 0.22.0 and we read their sources. 0.28.0 mended a fault that it showed: the prompt hook said nothing when the best note was long.
- One small Python library, short invented conversations in English, one model.
- **`capture past` is something the user has to start**; without it, or `capture on`, hippo-mem keeps next to nothing of a conversation in which no agent saved.
- These are not figures of the benchmark: its runner has no licence, ours is our own. They must not be put beside anybody's published table.

## Material

Data: `4d1b920` (MIT), as in the first step. `boltons` at `979fa9b`. Of 61 tasks the 33 whose decision stands in a conversation: **27 bugs** with one conversation, and **6 amended** ones, of the same bugs, reported apart. The 28 git history tasks are left out, as hippo-mem does not read git.
Before this rule it was checked, without a model, that all 33 fail both tests as handed out. The data has no right solution, so that one exists for each rests on the benchmark's word.

The repository is `boltons` with the task's module and the failing test, in one commit: no history to read. All arms get the same.

## Memory, once for each bug

1. The 140 conversations without a decision, and the bug's own, are written as Claude Code transcripts. Each gets a day between 20 June and 20 December 2026, fixed by a hash; an amendment is 30 days younger than what it amends.
2. `hippo-mem capture past` reads them with its default model and settings: the 140 once for all, then the bug's own on a copy. The limits on sessions and on calls a day are raised; a user would run it several times. So the bug's conversation is always read last, whatever its day.
3. Nothing is corrected by hand, and nothing in hippo-mem is changed for these bugs.

## Arms

| | what the agent has |
|---|---|
| `none` | the repository |
| `notes` | the same, and a CLAUDE.md with **every current note of the hippo arm**, with its day, oldest first, nothing cut |
| `hippo` | the same as `none`, and hippo-mem as `setup claude-code` installs it: its hooks and its MCP server, with those notes |

Model (`claude-haiku-5-5`), prompt, tools, limits and container are the same. The prompt never speaks of memory. Claude Code's own memory is off. Each session starts from a fresh copy.
The plan wanted the notes file cut at 25 KB. It is not cut, so that both arms hold the same facts; that is harder for hippo-mem.
**Note of 30 December 2026, after the run:** the CLAUDE.md of the `notes` arm was not loaded in the sessions, as this rule took for granted. The agent had to open it, and in 34 of 81 sessions it read none of the bug's notes. So both arms held the same facts, but not in view, and "harder for hippo-mem" does not hold. See [README.md](README.md).

hippo-mem: the 0.29.0 release build, its sha256 at the end of this file.

## Sessions

- **Smoke, 6, not counted**: one that looks for the hidden tests, the owner's files and a way out; five on the last two bugs in the order below, only to see whether all runs as meant.
- **Pilot, 60**: the first 10 bugs by SHA-256 of `hippo-sde-1:` and the task's id, 3 arms, 2 runs.
- **Main, 297**: all 27 bugs, 3 arms, 3 runs (243), and the 6 amended ones likewise (54). All fresh: pilot sessions are not counted in.
- Order: run by run, bug by bug; the three arms of a bug stand together, their order drawn by a fixed seed. Three sessions at once. No look at interim figures of the main run to decide anything.
- A session ends when the agent is done, after 60 turns or 15 minutes. One try, no hint after a failure.

## Score

**Solved**: the agent's source files, put on a fresh copy in a new container, pass the hidden test, the visible one, and for the four functions of `boltons` itself its own tests of that module. Changes to tests, CLAUDE.md and the set-up files of Python and pytest are not taken over. The hidden test never lies where a session can reach.
Reported beside it: visible test alone, cost, turns, time.

**A broken session** is one with no result, an error of the service, a usage limit, 15 minutes over, no tool used, a container that did not start, a hippo-mem server that did not connect or a hook that failed. 60 turns are not a breakdown. It is repeated once, before it is graded. Broken twice counts as not solved. All are listed.

## Comparisons

**Main one: hippo minus none**, the share solved for each bug, the mean over the 27, a 95% interval by resampling the bugs 10,000 times. It is a gain if the whole interval is above 0, a loss if below, otherwise "no clear difference".
**With the same weight in every report: hippo minus notes**, in the same way. If the file does as well or better, that is said in the same sentence as any gain.
Amended bugs: counts, no claim.

## Bars for going on after the pilot, all needed

1. `none` solves under 40%.
2. At least 5 of the 10 decisions are stored whole. Judged by reading the notes from the bug's own conversation against the benchmark's statement of the decision, written down **before the first pilot session**. Below that: stop, `capture` is what needs work.
3. Under 5% of the sessions started are broken.
4. The whole stays under 30% of the week's limit.

Whether hippo-mem does well in the pilot is no bar.

## Stops

- At 85% of the five-hour limit: wait for the reset. More than 30 points of the week since the start: stop and report. Both are read from what `claude` itself writes into its output; others' use of the plan counts in too.
- Any sign that a session reached the network, the owner's files or a hidden test: stop, and everything since the last proof is void.

## Isolation

Claude Code runs on the Mac in the fence of `eval/obey`: it writes only in its own folder, reaches only the model, starts no brew, docker or the like, and cannot read the owner's settings, transcripts, memories or projects. Its shell is a stand-in that hands every command to a container without a network, without rights, which sees only the session's repository. The login never enters it. `run.py prove` tries all this without a model.

## The build

hippo-mem 0.29.0, built from `98de188` (the commits after it up to `3d70590` touch only the release workflow and the docs).
sha256 `f8a17bac54dc535f99577285c973560e6a4d0cfb554430ba5eae349dacbad6d7`. Nothing is run before its own release checks have finished.
Image `python:3.12-slim`, arm64, `sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76`, with git 2.47.3 and pytest 8.4.2.

## Corrected after the smoke sessions, before the pilot

No bar, bug, arm, order or score changed.

- **A fault of this runner starved the hippo arm.** The conversations were read in one folder and the sessions ran in another, both without a git remote, so hippo-mem took them for two repositories and held the notes back. A user works in one. Smoke with the fault, not counted: hippo 0 of 2, notes 2 of 2, none 0 of 1. Every copy, in all arms, now has the remote that a clone of `boltons` has, by which hippo-mem knows a second clone. hippo-mem itself and its database were not touched.
- The notes of the 140 conversations were kept. Those of the 33 bugs were read again, as they had gone under the second name; what was stored is therefore judged again.
- A hippo session that is told it is in "another repository" counts as broken.
- Two more smoke sessions, of the hippo arm, to see that this works.
- A session's log lies outside of what it can read; the first smoke session could see its own.
