# "Superseded by" only between memories of the same owner

In a reply, hippo marks a memory "superseded by #N" when another memory shown
beside it states a change away from a value the first one holds, and for a
question about the present it puts the change first (`src/change.rs`). It never
asked whose fact it is. "Sensors transmit over LoRaWAN every 15 minutes, and
the readings land on an MQTT broker" was marked as superseded by "Flintdock
moved from MQTT to CoAP …", about another project, and every model that read
the reply then took the right answer for an old one.

A false mark is worse than a missing one: without a mark the reader still has
both memories and their dates; with a false one it is told to distrust the
right answer.

## The rule, written before anything was measured

**What is counted.** A pair is (old, new, the store each is in). A *mark* is
`older_f`; a *move* is `past_beside` or `restates`, which only reorder. A mark
or move is **true** when `new` really says that what `old` states has changed,
for the same project, person or product. It is **false** otherwise, and false
marks are split in two: *other owner* (the bug) and *same owner, other thing*
("we use Redis for caching" beside "the job queue moved off Redis").

**Development set.** Every ordered pair of memories that one recall could show
together (a project's store plus `global`) in `eval/dataset.json`,
`eval/dev_dataset.json`, `eval/updates/dev.json`, `eval/closest/blind.json`,
`eval/ask/setB.json`, and the last one with unrelated memories mixed into
`global` (`eval/ask/mix.py`). Labelled by hand where they are few; the code may
be tuned on it freely.

**Check set.** At least 60 pairs with a true change and 100 about the same
topic with different owners, written after the code is frozen and run once.
They are written by the author of the code, so they are weaker evidence than a
set written by someone else.

**It ships only if all of these hold:**

1. Check set, different owners: at most 3 of 100 marked or moved, and at least
   nine in ten of the false ones from before are gone.
2. Check set, true changes: at least nine in ten of the pairs marked before are
   still marked.
3. Development set: no true mark lost among the sets' own memories, or each one
   named here with the reason; at least nineteen in twenty of the other-owner
   marks gone.
4. The retrieval gates (`hippo bench` on dataset, sweep, held-out, dev, fresh,
   stack, LoCoMo, LongMemEval_S) show no net loss, and any difference is
   explained question by question.
5. Fixed patterns only: no model call.

The held-out halves of `eval/procedural` and `eval/staleness` are not opened.
