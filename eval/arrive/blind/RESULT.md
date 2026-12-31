# Result: the wide `recall` does not become the default

31 December 2026. One run, as [PLAN.md](PLAN.md) and [FROZEN.md](FROZEN.md) say: Sonnet 5.6, 266 sessions, stores of
about 2,500 notes, build `9b3b8f08` (commit 39c3f53), the new arm differing only by `HIPPO_WIDE_RECALL=on`.
**Bar 1 is missed.** By the plan the rule stays off, and there is no third try for this version of it.

| bar | today → new | verdict |
|---|---|---|
| 1. every needed part in view: at least +5 points, lower end of the 95% range above 0 | 80 → 85 of 88, +5.7 points (95% 0.0 to +12.5) | **missed**: the lower end is 0.0, not above it |
| 2. tasks done: fewer by at most 5 of 88 | 47 → 50 | held |
| 3. tokens a session: at most 5% more | 93,394 → 90,933 (-2.6%) | held |
| 4. hard near misses | no sessions | **can't be judged with this material** (not the same as held) |
| 5. no-note tasks wrong: at most 1 more | 0 → 0 of 19 | held |
| 6. about 700 notes, by replay: sessions with every part not fewer | 163 → 172 of 176 | held |

**Today's version already had every part in view in 80 of 88 tasks (91%), where the plan guessed 78%.** Only 8 tasks
were left to win. The rule brought 5 of them into view and lost none; they lie in three projects (flume, tawyer,
wicker), too few for the range over projects to leave 0.

**No gain in tasks done may be claimed.** Tasks done were a guard here, too few to show a gain. Without the six tasks
the blind solver does not pass `works` on: 43 → 46 of 84; those six alone: 4 → 4.

**Added after a study of the sessions ([LOST.md](LOST.md)): the line on tasks done says little.** In 69 cases, both arms together, every part was in view and the task not
done. In 56 of them the decision had been put off "for later"; the agent found it, left it out and said so, and the check counts that as not done. Bar 1 is not touched by this.

Without a bar: parts in view 254 → 261 of 267, `recall` calls 245 → 232, notes shown a session 45.2 → 41.1, price
$11.64 → $11.47, 33 s a session in both.

## What was left out, and why

- **26 of the 114 decision tasks, from bars 1 and 2:** some part is in no note that capture kept (317 of 345 parts
  are). Their sessions count for bar 3. Which: see `result.json`.
- **The 20 near-miss sessions of each arm, and with them bar 4:** the baseline, the host's own notes in a `CLAUDE.md`
  and no hippo-mem, misapplied 0 of 38. Decided from the baseline alone, before any arm ran.
- **Large stores (5,000 notes and more) were not part of this test**, so it says nothing about them. Nor was the Grep
  arm run, nor were agents run at 700 notes (bar 6 is a replay).

## The run

- All 133 pairs are in; no session broke twice. No result of either arm was looked at before that, and no frozen file
  had changed when the report ran.
- **One pair was not side by side:** today's arm of hopper/c2a timed out at 900 s and was run again, about 15 minutes
  after its partner.
- Other work on the machine held the build locks at times and the run waited. No plan limit stopped it.
- Price: $23.29 for the 266 sessions; about $28 with capture, marks, trials and the baseline; the writing of the
  material, $29.19, comes on top.

## Numbers per task, and the material

[result.json](result.json) has each of the 133 tasks in both arms: parts in view, done, tokens, `recall` calls, notes
shown. No session text is in it.

The material of the 19 projects ([material.sha256](material.sha256)) is **not in the repository yet**. The plan has it
there once the result is published, and it goes in only after the nudge test, which uses the same projects, is done
with it.
