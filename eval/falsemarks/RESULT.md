# Result, 2 January 2027

`blind.jsonl` (sha256 4521226e8c8b944a…), one run, after both steps were committed:

| `older_f` | known pairs: true of 30 | known: false of 16 | blind: true of 80 | blind: false of 80 |
|---|---:|---:|---:|---:|
| 0.49.0 | 17 | 12 | 3 | 3 |
| step 1: only what moved | 17 | 0 | 3 | 2 |
| step 2: and more wordings | 28 | 0 | 6 | 3 |

On `eval/marks/check.json` 0.49.0 and step 1 mark 59 of 70 true and 1 of 108 false pairs, step 2 marks 60 and 1.

- **Step 1 misses bar 1 and is in all the same.** The bar was half of the false marks of 0.49.0, at most 1 of its 3; 2 are left. The blind pairs hardly hold the trap it is for (the same old value, a move of something else, both tools of one
  kind): 0.49.0 marks only 3 of 80. Where the trap is, it takes false marks from 12 of 16 to none, and it loses no true mark in any set. That is the reason, and it is one found after the miss.
- **Step 2 misses its bar (3 more true marks, 8 were asked for) and is out.** 28 of 30 on the known pairs and 6 of 80 on a stranger's: its patterns were fitted to the wordings in front of them.
- **What matters more: of 80 changes as a stranger words them, hippo-mem marks 3.** "Handover done: billing is Tobiah's responsibility from today", "Nightly backup rescheduled to 04:30", "dev server default is 5173 since the Vite switch":
  most name no old value, and none of the fixed patterns fits. The 59 of 70 of `eval/marks` came from pairs by the author of the patterns. Without a mark both notes are still shown with their dates.

`python3 -I eval/falsemarks/measure.py [-v] PAIRS TESTBINARY...` runs it again; the blind pairs are used up.
