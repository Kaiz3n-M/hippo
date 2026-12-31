# All notes at the start by default, while they are few? What it would show and cost

**Tested since with 688 agent sessions: all four bars held, +16.4 points (+8.7 to +24.8). [Result](test/README.md).** What follows was written before it.

[The plan and its rule](PLAN.md) were committed before. No model was called: this says what stands before the agent and what it costs, **not whether agents then do better**. All material was used before, so these are development figures.
`measure.py` (build, run, report, edge, check), `price.py`, means by size in `sizes.json`.

**A small project already misses a good part from about 20 notes on, and all notes cost little there.** Up to 14 notes today's start and first message show nearly everything. The rule gives a limit of **4,000 tokens**: some 55 to 75 notes. A test with sessions has to decide; it is designed below and has not been run.

## 1 and 2: in view, by size

14 invented projects that grow conversation by conversation (605 tasks), and sde-bench's 33 bugs in stores cut to size. Tokens are characters by 2.7. "Server": the build of eval/first whose server chooses the notes, a development figure.

| notes (median) | start today, tokens | all notes, tokens | parts in view at the start today | with the first message: today | server | all notes | all parts there: today / server |
|---|---:|---:|---:|---:|---:|---:|---|
| invented, 6 | 382 | 408 | 100% | 100% | 100% | 100% | 100 / 100% |
| 11 | 617 | 706 | 91% | 99% | 99% | 100% | 95 / 95% |
| 23 | 671 | 1,270 | 52% | 82% (74 to 91) | 84% | 100% | 66 / 69% |
| 39 | 696 | 2,149 | 30% | 78% (71 to 84) | 86% | 100% | 55 / 73% |
| 59 | 696 | 3,175 | 19% | 72% (65 to 79) | 83% | 100% | 49 / 68% |
| sde-bench, 11 | 670 | 951 | 81% | 96% | 96% | 100% | 82 / 82% |
| 19 | 687 | 1,519 | 56% | 87% (79 to 94) | 87% | 100% | 63 / 63% |
| 39 | 689 | 2,956 | 45% | 86% (77 to 93) | 84% | 100% | 64 / 55% |
| 59 | 694 | 4,432 | 38% | 85% (76 to 92) | 84% | 100% | 64 / 55% |
| 99 | 693 | 7,256 | 39% | 86% (77 to 93) | 85% | 100% | 64 / 58% |

"100%" for all notes is so by construction: parts that no note holds are left out. Below about 25 notes the server leaves the choice to the hook, so both are the same.

**Sessions of six to eight messages** (18, whole projects of 50 to 63 notes): of what a message needs, 68% (57 to 79) has been shown by then today, 72% with the server; in 28% and 44% of the sessions nothing needed is missing. Today says 3.9 notes a session twice, once at the start and once at a message or in two messages.
All notes: 2,696 tokens at the start against 697, then 208 against 908 with the messages, none twice. **Over such a session 1,300 tokens more, not 2,000.**

## 3: the price

A session as in 507 of our own with Haiku 5.5: 11,200 tokens in the first request, 1,500 more and 600 answered with each. The longest had 30 requests, so 60 is reckoned on. List prices as in eval/whole, answers at $0.50 and $20 a million. Added to a session of 5 / 20 / 60 requests:

| all notes, tokens | Haiku 5.5, cached (5 minutes) | nothing cached | Opus 5.6, cached | in dollars, 20 requests, Haiku / Opus |
|---:|---|---|---|---|
| 1,000 | +0.7 / 0.0 / -0.4% | +1.0 / 0.2 / -0.4% | +0.7 / 0.0 / -0.3% | 0.0000 / 0.000 |
| 2,000 | +4.6 / 2.0 / 0.8% | +6.9 / 3.7 / 1.3% | +4.4 / 1.6 / 0.6% | 0.0003 / 0.009 |
| 3,000 | +8.6 / 4.0 / 1.9% | +12.7 / 7.2 / 3.0% | +8.1 / 3.3 / 1.5% | 0.0006 / 0.018 |
| **4,000** | **+12.5 / 6.1 / 3.1%** | +18.5 / 10.7 / 4.7% | +11.8 / 4.9 / 2.4% | 0.0009 / 0.026 |
| 6,000 | +20.4 / 10.1 / 5.3% | +30.1 / 17.8 / 8.1% | +19.2 / 8.3 / 4.2% | 0.0016 / 0.044 |
| 8,000 | +28.3 / 14.1 / 7.6% | +41.7 / 24.8 / 11.6% | +26.6 / 11.6 / 6.0% | 0.0022 / 0.062 |

By the rule (at most 10% with 20 requests, both models) it is 4,000; 6,000 misses it by a hair with Haiku. The bar that kept it off in eval/whole, "a session that needs nothing costs no more", is still missed from about 20 notes on.

**Where it meets other things.** *Tried with the hooks:* after a compaction and after `/clear` all notes come again (paid for once more); on a resume the notes do not, but today's brief does; notes of another project never come; the user's own notes for all projects stay in the brief's 1,500 characters (16 of 61 shown) and count towards no limit.
*Read in the code:* a subagent gets neither, today or then; notes from teammates count as the project's, so a pull can take a project over the limit; notes marked as instructions stay out, notes for certain files wait for them.
A default needs one more hook up to about 3,200 tokens and two at 4,000, so it reaches nobody before `setup` is run again, and not the plugin.

**The edge.** One note too many, and the next session has 72% in view instead of 100%, without a word. Reckoned on projects up to half as large again as the limit, the newest whole conversations up to the limit with today's prompt hook beside them:

| limit | today | newest whole conversations | more |
|---:|---:|---:|---|
| 1,000 | 82% | 83% | +1 (-9 to 10) |
| 1,500 | 78% | 86% | +8 (3 to 14) |
| 2,000 | 73% | 88% | +15 (9 to 21) |
| 2,500 | 75% | 92% | +17 (13 to 22) |

So the way down could be a slope: keep the newest conversations, say how many older notes are only found by search. eval/whole found half a list worse than a search, but with 320 notes and without the search beside it. The danger named there, that a part looks like all, is not measured. The tasks here ask about old and new conversations alike.
Simpler, and only putting it off: once on, stay on up to 6,000, and let `doctor` say it beforehand.

## 4: harm, from our records

- [applies](../applies/README.md): stores of 7 to 14 notes, nearly all in view: a note used where it does not fit in 2 of 40 sessions (1 to 17%).
- [needless](../needless/README.md): 42 needless notes among useful ones: 92 of 96 right with and without. A loss under 3 points would not show.
- [sdebench/whole](../sdebench/whole/README.md), 320 notes: against the default, all notes seven bugs better, none worse.

No sign of harm, but no record of near misses with 20 to 75 notes in view, nor of tasks that need no note. The test has to have both.

## A test that could decide it (not run)

Small runnable repositories as in applies, installs blocked and proved so first; Haiku 5.5; conversations read by `capture`; material written by somebody who has not seen these results. 20 projects, five each of about 15, 30, 45 and 60 notes, all under 4,000 tokens.
**Arms:** the default that holds by then, and the same with all notes up to 4,000 tokens.

| tasks | sessions per task and arm | sessions |
|---|---:|---:|
| 60 that need a decision (3 a project, from old and new conversations; a third as a second message), checked by hidden tests | 2 | 240 |
| 20 near misses: a note looks as if it fitted | 2 | 80 |
| 20 that need no note | 1 | 40 |

**360 sessions, about $2 at list price** ($0.005 each, as in our like sessions), and about 90 calls of `capture`, some $0.30.

**Bars:** (1) right at least 8 points more often, and the 95% range by task above 0; (2) misapplied at most 5 points more often, and at most 15%; (3) at most one task more that needs no note goes wrong; (4) sessions at most 10% dearer on average. All four, or it stays off.
Simulated with bugs as uneven as sde-bench's: a true gain of 16 points passes the range of bar 1 in 86% of such tests, one of 11 points in 54%. If the default by then has the server's choice, the gain is likely to be the smaller one; 72 tasks with three sessions (432 instead of 240) would give 73%.

## Limits

Invented projects of at most 79 notes; everything above is sde-bench, one library, and cut down rather than grown. Notes in view are not notes followed. Neither `recall` nor the second look is in it, so today is shown somewhat too low. The server ran on a busy machine and sometimes answered too late, so its figures from 25 notes on are a little low.
Two mistakes on the way, both made good before the results were used: a trial shared a folder with the run (the 12 stores measured meanwhile were measured again), and sde-bench's marks belong to the first reading of its conversations, not to the stores kept (rebuilt with those notes, all 165 measured again).
