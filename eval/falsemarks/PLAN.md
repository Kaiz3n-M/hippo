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

## Second blind set, written before its pairs were seen

The review of 0.50.0 found what step 1 broke: "we switched our package manager from npm to pnpm" no longer marked "we use npm", as the change names the kind of tool and not a thing (`kinds.jsonl`, 30 such pairs: 16 marked by 0.49.0, 2 by step
1). The rule now is: a note is spared where the change names a thing that is no word for the kind of the tools (`glossary`) and the note is about a thing of its own. And the kind of a tool is looked up by its name; it was by the stems of its
words, so that Jenkins, Sentry and Postgres had none.

`kinds-blind.jsonl`: 120 pairs by another writer who sees no code and no other pairs, 60 true and 60 false, all naming both tools. Run once, after the code is committed. **Both must hold, or 0.50.0 goes out with the marks of 0.49.0:**

1. true marks: at least 6 of 60 more than 0.49.0;
2. false marks: at most half of those of 0.49.0.
