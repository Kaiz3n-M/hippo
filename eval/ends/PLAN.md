# Does a new note end an older one? Asking the user's own model

Written before any model call. Fixed patterns and a small trained judge can't tell well enough that a new note ends an older one
([falsemarks](../falsemarks/RESULT.md)). `capture past` already asks the model that question. This trial asks whether the same question is good enough for
every save: in the background, opt-in only, on the model the user chose. CPU mode stays as it is.

**Step 1, development.** Haiku, the prompt of `src/model/backfill.rs` (`OVERTAKEN`) as it is, 40 pairs a call, on the two sets that are used up
(`blind.jsonl`, 160 pairs, and `kinds-blind.jsonl`, 120). The wording may be changed after this step, and only then.

**Step 2, blind.** At least 120 new pairs by a writer who sees no code, no prompt and no other pairs, half of them true. In the false half both notes are about
neighbouring things, or the later note adds to, repeats or only plans something. The prompt is committed first. One run. All must hold:

1. at least 70% of the true changes get "yes";
2. at most 3% of the false ones do;
3. at most 2% of the pairs get no readable answer.

**Step 3, whole stores.** Pairs made one by one don't show what a store does, where almost every neighbour of a new note still holds. So only if step 2 holds:
stores of at least 100 notes, the 3 nearest older notes of each new one, and a reader who doesn't know what the model said. Of the notes marked as ended, at
least 90% must be. The cost for each save is told.

One bar missed: not shipped, and the result is written down here. "Yes" would mark the older note; it would never delete it.
