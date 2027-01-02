# Result, 2 January 2027

`blind.jsonl` (sha256 4521226e8c8b944a…), one run, after both steps were committed:

| `older_f` | known pairs: true of 30 | known: false of 16 | blind: true of 80 | blind: false of 80 |
|---|---:|---:|---:|---:|
| 0.49.0 | 17 | 12 | 3 | 3 |
| step 1: only what moved | 17 | 0 | 3 | 2 |
| step 2: and more wordings | 28 | 0 | 6 | 3 |

On `eval/marks/check.json` 0.49.0 and step 1 mark 59 of 70 true and 1 of 108 false pairs, step 2 marks 60 and 1.

- **Step 1 misses bar 1.** The bar was half of the false marks of 0.49.0, at most 1 of its 3; 2 are left. It was to be kept all the same, because it takes the known trap from 12 false marks to none and lost no true mark in our sets. The
  review then built what the sets lack: "we use npm" / "we switched our package manager from npm to pnpm" lost its mark (`kinds.jsonl`: of 30 such pairs 0.49.0 marks 16, step 1 marks 2).
- **Step 2 misses its bar (3 more true marks, 8 were asked for) and is out.** 28 of 30 on the known pairs and 6 of 80 on a stranger's: its patterns were fitted to the wordings in front of them.
- **What matters more: of 80 changes as a stranger words them, hippo-mem marks 3.** "Handover done: billing is Tobiah's responsibility from today", "Nightly backup rescheduled to 04:30", "dev server default is 5173 since the Vite switch":
  most name no old value, and none of the fixed patterns fits. The 59 of 70 of `eval/marks` came from pairs by the author of the patterns. Without a mark both notes are still shown with their dates.

`python3 -I eval/falsemarks/measure.py [-v] PAIRS TESTBINARY...` runs it again; the blind pairs are used up.

## The second blind set

The rule was mended (a word for the kind of tool is not what moved; a tool is known by its name) and run once on `kinds-blind.jsonl` (sha256 b468cd0f3bfccdff… when it was run; one product name in it was changed since, with the same counts), 120 pairs by another stranger, all naming both tools:

| `older_f` | `kinds.jsonl`: true of 55 | false of 16 | blind: true of 60 | blind: false of 60 |
|---|---:|---:|---:|---:|
| 0.49.0 | 32 | 10 | 18 | 22 |
| mended | 45 | 4 | 22 | 17 |
| the bar | | | 24 | 11 |

**Both bars are missed, so the marks stay those of 0.49.0**, as the plan says, though both numbers are better. The code is kept on a local branch. Fixed patterns have now failed three times on words they were not written for; the next try is a
trained judge, which on these 120 pairs, held out from its training, found 45% of the changes with 1 of 20 others marked (a first number, on material already seen once).

## The trained judge, with four times the pairs

1,009 notes that agents had really replaced in our earlier studies, and 3,256 near ones that stayed, were added to its training. Tested on six writers, each held out in turn, it got worse in every setting: at 2% false marks the best one found 26% of
the changes without them and 20% with them; 40% was asked for. Those replacements mostly reword the whole old sentence, which a change told in passing doesn't. The judge is parked. Next: asking the user's own model, opt-in ([ends](../ends/PLAN.md)).
