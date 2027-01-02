# A change marks only what it is about

Written on 2 January 2027, before any change to the code.

**The fault.** "We moved the admin panel from Heroku to Fly.io" marks "The image resizer runs on Heroku" as superseded. `change::replaces` asks whether both notes name what moved, but lets that go when both values are tools of one kind
(`same_kind`). In the 16 stores of the review of 0.49.0 the hook marked the right note in 11, `recall` in 2. The other way round, 13 of 30 true changes in varied wordings get no mark.

**The material.** `dev.jsonl`: the pairs of those stores (16 false, 30 true). The code is tuned on it, and on `dev.json` and `check.json` of [eval/marks](../marks/README.md), all seen before. `blind.jsonl`: 80 false and 80 true pairs by a
writer who sees neither the code nor these files. It is run once, after the code is committed.

**What may change.** (1) Where a change says what moved, a note that doesn't name it is not marked, whatever the kind of the values. (2) More wordings of a change are read.

**The bars, on `blind.jsonl`, `older_f` against 0.49.0:**

1. False marks: at most half of those of 0.49.0, and at most 8 of 80.
2. True marks: not fewer than 0.49.0.
3. `eval/marks/check.json`: no more false marks, and at most 2 true ones fewer.
4. The six sets of the release check: no answer lost.

(1) and (2) are judged apart, each against the version without it: if one misses, it goes and the other may stay. For (2) alone: at least 8 more true marks, and at most 2 more false ones.
