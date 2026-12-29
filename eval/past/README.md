# `capture past` with a real model

Plan and bars: [PLAN.md](PLAN.md). One counted run, 2026-12-28, hippo270backfill (392c536), Haiku reading, Sonnet 5.6 judging, capture2's invented
sessions. 183 model calls (112 by hippo, 71 judging), none failed; $7.25 at list price ($0.66 Haiku, $6.60 Sonnet). Marks: `marks.json`.

## 1. Empty memory, against ordinary capture: passes

Three projects, 30 sessions, 297 facts, 113 traps. Note labels count where both readings give them; "+n" are labels of one reading only.

| | ordinary | past |
|---|---|---|
| facts held | 262 (88.2%) | 258 (86.9%) |
| notes | 388 | 380 |
| wrong | 15+4 (3.9%) | 12+7 (3.2%) |
| outdated | 14+0 (3.6%) | 12+2 (3.2%) |
| double | 5+3 (1.3%) | 4+1 (1.1%) |
| needless | 49+9 (12.6%) | 41+18 (10.8%) |
| traps kept | 0 | 0 |

Held is 1.3 points lower (bar 3); wrong plus outdated is 6.3% against 7.5% (bar: at most 1 point higher).

## 2. A memory that already holds the newer values: fails

| | old value comes in as current | bar |
|---|---|---|
| all 60 cases | 6 (10.0%) | at most 3% |
| newer note has a key (30) | 5 | |
| no key (30) | 1, and 1 more in one reading only | |

The newer value was still held in 60 of 60. A fact read from the past carries no key, so a key on the stored note protects nothing here; the gap
between the two rows is between two small halves.

The six, read by hand (five are clear; in quillhaven-25 the note is about a bug in a script and only mentions the old host):

- 4: the model saved the old value and named no `replaces`, though the newer note was among those shown to it.
- 1 (ostrander-24): the newer note was not among the memories shown, so the model could not name it.
- 1 (marrowby-16): the model did name it. `past::beside` then took "has asked for the loans summary only once a quarter" for a plan, because
  `is_plan` matches "asked for", and filed the old value beside it as current.

Proposed, not built and not tried:

1. Take `requested` and `asked for` out of `is_plan`, or keep them from counting when the sentence states a new frequency, value or person. A customer
   asking for something is often the decision itself.
2. For each fact of an older session, look up the newer memories by the fact's own text (now: by what was said in the session), and where the model
   named no `replaces`, ask it once more about those pairs only: is the first an earlier value of the second? At most one more call per session that
   has newer memories.

The plan allowed the remedy to be drawn from marrowby and tansley only. **That was not kept**: the replies of all six failing cases were read. A check
of either remedy therefore needs new cases, not the 36 others.

## 3. Cost against the printed estimate: fails

81 calls of `capture past`. Both ranges (16,500 to 26,000 tokens, $0.006 to $0.010) held for 41 (50.6%; bar 90%). The misses are on the low side: all
81 calls were at most 26,000 tokens and 80 at most $0.010; 45 reached 16,500 tokens and 46 reached $0.006. Measured: 4,352 to 24,122 tokens (mean
16,022), $0.0011 to $0.0101 (mean $0.0059); 5th to 95th percentile 8,100 to 22,700 tokens, $0.0023 to $0.0090. The number of calls printed was the
number made in all eight runs. These sessions are invented and short; real ones are likely to be longer, so this is no ground for lowering the upper
ends.

## Checked by hand

30 marks drawn with seed 1 (12 held, 10 note labels, 8 part-2 cases), read by the agent that ran this, not by a person. All 30 counted results agree
with that reading. In one of them (tansley-25) one of the two readings was wrong; it did not count, as both are needed.

## What was changed after it

Tried on new cases in [the retest](../past2/README.md): better, but over the bar.

For 0.29.0, without a look at the six cases beyond what stands above:

- `past::is_plan`: a request is a plan only if it is said to be open or refused, asks for one more thing or for a change, and
  gives no "only", "every", "instead of" and the like. The open sets of `eval/` have 274 texts with "requested" or "asked for"; about
  90 are still plans. Read through, a handful of the others are open requests. The 230 pairs of `eval/marks` do not hold the words.
- `Reading::behind`: each fact that names no memory it replaces is compared with the newer ones that its own words find. Fixed rules
  decided 85 of the 106 true pairs of `eval/marks` and 1 of the 124 false ones, and none of 600 pairs of notes drawn from
  `eval/dev_dataset.json`. All of the other true pairs are near enough to be asked about, at most three for a fact and 40 in one short call
  for each piece of a session. "Unclear" and a reply that is no JSON make the fact a former value.
- A former value gets the key of the note it goes behind.
- The estimate printed is 8,000 to 26,000 tokens and $0.002 to $0.010 a call, with the calls that may be added counted (up to 36,000 and $0.014
  since the retest).

The pairs are printed by the ignored test `pairs_as_the_rules_see_them`.

## Limits

- In quillhaven-18 the stored newer note is a later mention ("waiting on Lorcan's go-ahead"), not the sentence that states the change, as the plan's
  "newest note" gives it.
- `capture past --yes` was run with the agent's environment variables removed; hippo refuses it otherwise.
- Invented material only.
