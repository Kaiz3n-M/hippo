# Notes of one conversation shown together: does the agent mend more bugs? The rule

Written and committed on 29 December 2026 before any session. No bar moves afterwards, every counted session is reported, and there is **no second run**, whatever comes out.

**Question.** `p-parts` (c9b13d3, eval/together) makes the prompt hook bring up to two more notes of a conversation from which it already shows two that were saved close by. More of a decision's parts then stand before the agent; that was measured there. Does the agent mend more bugs with it?

## What this can and cannot show

- **It is not blind.** These bugs led to the change and the rule of p-parts was worked out on them. A gain here is no independent confirmation; it says that the notes, once shown, are used.
- **Only a large difference can show.** The first run had 81 sessions a side and an interval about 35 points wide. "No clear difference" does not mean "no difference".
- **It can only act on 17 of the 27 bugs.** Tried without a model before this was written: on the bug reports the hook of both builds says the same, character for character, for the other ten (`rounding`, `parseflag`, `findhashtags`, `trimstats`, `drainplan`, `sched`, `slugify`, `listmerge`, `hostallow`, `under2camel`). They stay in, as they were agreed; differences there are chance. Over all 27, own notes shown go from 82 to 114, bugs with all of theirs shown from 5 to 9, characters from 27,769 to 34,206.
- A memory vendor (Hindsight) made the test so that memory decides; one small library, one model, our own runner. See [the first run](../live/README.md).
- There is no arm without memory and none with a file, so nothing is said about these.

## Arms

| | build | sha256 |
|---|---|---|
| without | `c05ddcc`, the commit p-parts branched from | `ff99c1688d1cd871b540e8632710acf58618c5accfbe190f38c368504ba2a6ee` |
| with | `c9b13d3` | `0e51cd3aef2b308174db587bcfefa7866bbf93581c943f75b5a482d14875a72b` |

Between the commits only `src/engine.rs`, `src/hook.rs`, `src/origin.rs` and texts and scripts of p-parts differ, no dependency. The text inside the two files differs only by the two strings that p-parts added. They were not built again to prove it. Both write the same hooks at `setup`.

**Stores**: one for each bug, byte-identical copies for both arms and every session. They were rebuilt for p-parts from the record of the first run, as the first ones had been deleted. Checked: each bug's own notes are all there, word for word, in the same order, from one conversation. What is not as it was: the numbers are lower by four, the time inside a conversation is found by the words, and the few notes that had been kept for all projects belong to `boltons`. Nothing was read again by a model.

## Sessions

- 27 bugs of the first run, both arms, three sessions: **162**. The 6 amended bugs are left out.
- Model (`claude-haiku-5-5`), prompt, tools, limits (60 turns, 15 minutes), container image, fence and scoring are the code of [../live](../live/RULE.md), which only learned to take two builds.
- Run by run, bug by bug; the two arms of a bug stand next to each other, a fixed seed draws which is first. Two sessions at once. The folder of a session is called `a` or `b`, which tells the agent nothing.
- **Smoke, at most 4, not counted**, on amended bugs: one that looks for what it must not reach, and one in each arm.
- **Solved** and **broken** as in the first rule: the hidden test, the visible one and the module's old tests on a fresh copy. A broken session is repeated once; broken twice counts as not solved. All are listed.

## Main figure

**Solved with minus solved without**: the share for each bug, the mean over the 27, a 95% interval by resampling the bugs 10,000 times.

- **Gain**: the whole interval is above 0.
- **Harm**: the whole interval is below 0.
- Otherwise **no clear difference**, and it is called so whatever the sign, without "nearly" or "a trend".

Recorded without a claim: how many of a bug's own notes hippo-mem put before the agent (start, prompt and tool hooks), sessions in which that was all of them, `recall` calls, characters added, turns, cost, time, and each bug's difference.

## Stops

- At 85% of the five-hour limit: wait for the reset, then go on.
- The week's figure more than 3 points above that of the first session: no new session starts, and it is reported as unfinished, without a verdict. Others' use of the plan counts in.
- Any sign that a session reached the network, a hidden test or the owner's files: stop, and what was counted is void.
- No look at interim figures to decide anything.
