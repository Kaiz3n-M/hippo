# Retest of `capture past`

Plan and bars: [PLAN.md](PLAN.md). One counted run, 2026-12-29, hippo290past (4948ddb). 199 model calls (119 by hippo, 80 judging), none failed;
$6.85 at list price ($0.72 Haiku, $6.13 Sonnet). **Part 1 passes, part 2 fails (on the replaced notes), part 3 passes at the bar.**

## 1. Empty memory: passes

213 facts, 78 traps. Labels count where both readings give them; "+n" one reading only.

| | ordinary | past |
|---|---|---|
| facts held | 193 (90.6%) | 192 (90.1%) |
| notes | 408 | 417 |
| wrong | 8+9 (2.0%) | 16+3 (3.8%) |
| outdated | 15+1 (3.7%) | 10+0 (2.4%) |
| wrong plus outdated | 5.6% | 6.2% |
| double | 2+4 (0.5%) | 3+1 (0.7%) |
| needless | 87+18 (21.3%) | 106+8 (25.4%) |
| traps kept | 0 | 0 |

## 2. Later notes already stored: fails

| | with key | without | all | bar |
|---|---|---|---|---|
| old value current, 70 replaced | 0 of 35 | 3 of 35 | 3 (4.3%) | at most 2: **fails** |
| true fact filed former or lost, 30 near misses | 2 of 15 | 0 of 15 | 2 | at most 3: passes |

The newer value was still held in 69 of 70; 29 of the 30 near-miss statements are held from an empty memory too.
One of the three failures rests on a case whose material is flawed (a later session goes against the stored note). It is counted, as planned.

## 3. Cost per session: passes, with nothing to spare

36 of 40 session readings inside what the dry run printed (90.0%, bar 90%); the four outside are just over the upper ends. With the short calls in the
sums, 29 of 40. Reading calls: 60, 11,517 to 35,363 tokens, mean 20,357, $0.0077. The number of reading calls printed was the number made.

## Pairs and short calls (no bar)

A pair is an older fact and a newer note. "Right" is what two Sonnet readings of the pair alone say.

| decided by | answer | pairs | right | wrong | readings differ |
|---|---|---|---|---|---|
| fixed rules | overtaken | 15 | 14 | 1 | |
| reading model | overtaken | 30 | 29 | | 1 |
| short call | yes | 24 | 20 | 4 | |
| short call | no | 556 | 556 | | |
| short call | unclear (filed former) | 6 | 2 | 4 | |

29 short calls, 1,727 to 6,859 tokens (mean 4,507), $0.037 in all, 586 pairs; "unclear" in 6 (1.0%). What the rules pass over, and what is never
paired, is not counted here.

## Checked by hand

30 marks drawn with seed 1, and the five failed cases, read by the agent that ran this, not by a person: all 30 agree.
