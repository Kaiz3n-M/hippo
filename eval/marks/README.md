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

## What decides whose fact it is

Everything above is as committed before the first measurement; the rest was
written after. `src/owner.rs`, fixed patterns on the words of each memory:

- **A name where an owner stands**: with "'s" ("Flintdock's CI"), at the start
  of a sentence ("Flintdock moved …", "In March Flintdock moved …"), after
  "for", "of", "in" or "moved". Not a name: ordinary words (a list), tools,
  places, dates, acronyms, and the values that changed ("Opsgenie pages …"
  beside "we dropped Opsgenie"). An unknown word there counts as a name.
- **Two named memories** must share a name.
- **One names someone, the other nobody**: the name must be that of the other
  one's store, or occur in its text. So "Tidewater moved staging from Heroku to
  Fly.io" supersedes "Staging runs on Heroku" in the store `tidewater`, but not
  in `orbit` or `global`.
- **Neither names anyone**: they must be in one store, or both speak of the user.
- **Relatives**: "User's sister moved from Lyon" says nothing about the user.

Two smaller repairs came with it. A name no longer counts among the two words
that a memory about the past must share with another. And "a mole was removed
in 2024" no longer reads as a change away from "2024".

Keys are not used: they name topics (`deploy.target`), rarely owners. On the
5,443 texts of `eval/ask/fill.jsonl`, which come with their owner, the patterns
found it in 5,330 (98%); they were tuned on those texts.

## Development set

Every pair one recall could show together, before and after:

| | true | false, other owner | false, same owner |
|---|---:|---:|---:|
| the five sets' own memories | 19 → 19 | 0 → 0 | 2 → 0 |
| set B with 5,000 unrelated memories: marks | 0 | 4,382 → 0 | 31 → 9 |
| … moves only | 0 | 3,400 → 0 | 186 → 18 |

The first row and the same-owner marks of the second were labelled by hand;
"other owner" comes from the owner `fill.jsonl` gives each text. The unrelated memories hold no
true change we know of, so they say nothing about marks lost. The patterns were
tuned on these very texts: zero is not what to expect elsewhere.

In the replies to set B's 260 questions, false marks went from 28 to 0 with
1,000 memories mixed in and from 30 to 0 with 5,000, one of them on the memory
that answers. 8 and 12 replies changed; the right answer stands higher in one of
each and lower in none. The 12 marks in the replies of `eval/updates/dev.json`
are all still there.

`dev.json` holds 36 true and 16 false pairs written during development: true
ones marked 29 before and 29 after, false ones 14 before
(marked or moved) and 0 after.

## Check set

`check.json`: 70 true changes and 108 pairs about one topic with different
owners, written after the code was frozen, run once, nothing changed since. The
author of the code wrote them, knowing its rules.

| | before | after |
|---|---:|---:|
| true changes marked, of 70 | 63 | 59 |
| different owners marked or moved, of 108 | 94 | 1 |

- **Lost** (4 of 63): two in a store called `backend` whose project is called
  Pelican, where nothing says the two are the same; "a climbing wall in
  Hackney", where Hackney was read as an owner; "Ownership of the ledger module
  moved …", where "Ownership" was.
- **Still wrong**: "Marisol Vega lives in Lyon" beside "Marisol Prieto moved
  from Lyon": Vega is also a charting tool in our table, so only "Marisol" was
  read as the name.

All five parts of the rule hold. The retrieval gates print the same
figures as before on all eight sets (they compare totals, not each reply).

## Known limits

- A project whose repository has another name loses marks between a memory
  that names it and one that doesn't.
- A person named in one memory and "the user" or "she" in the other are two
  owners to these patterns.
- A project called by an ordinary word ("Checkout") is not seen as a name.
- The word lists are English.
- Two things of one owner can still be mixed up (the 9 marks above).

To run it again: `HIPPO_MARKS_IN=eval/marks/check.json HIPPO_MARKS_OUT=out.jsonl
cargo test --bin hippo every_mark -- --ignored`.
