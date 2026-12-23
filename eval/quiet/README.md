# Saying "no memory" again when the question is about something else

With the sentence encoder ([`eval/recall3`](../recall3/README.md)) `recall` always
returns the closest memories. On that study's blind set it was never silent: 0 of 520.
Can the encoder also tell when nothing stored is near?

## Exploration, 2026-12-23

No blind set was used. Data: sets
A, B, C and D, all used up, 1,560 questions, in their small stores and with 1,000
unrelated memories. A question is silenced when nothing passes the reranker's
threshold *and* the closest memory's cosine is below a floor.

Small stores: 960 answerable, 909 with the expected memory in the reply; 150 off-topic;
450 near misses and wrong-store questions. Large: 776 held of 960.

| floor | small: held lost | off-topic silent | other silent | tokens | large: held lost | off-topic silent | other silent | tokens |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none | 0 | 0 | 0 | 298 | 0 | 0 | 0 | 340 |
| 0.780 | 2 | 55 | 27 | 280 | 2 | 21 | 5 | 335 |
| 0.790 | 10 | 76 | 55 | 268 | 2 | 32 | 14 | 330 |
| 0.795 | 16 | 90 | 70 | 260 | 4 | 44 | 18 | 326 |
| 0.800 | 26 | 100 | 91 | 252 | 6 | 51 | 25 | 323 |
| 0.810 | 77 | 113 | 135 | 227 | 21 | 75 | 38 | 311 |

- **It separates off-topic from answerable:** among the questions nothing matches, AUC 0.88 to
  0.96 in all eight runs. The reranker's best score gets 0.62 to 0.81, the drop from the first to
  the tenth cosine 0.64 to 0.82.
- **It does not separate near misses:** AUC 0.48 to 0.84. Those stay with the reader.
- **A large store hides it:** something among 1,000 unrelated memories is always a little
  near, so the same floor silences 21% there and 51% in the small stores (at 0.790).
- **Not known:** whether a floor chosen here holds on new questions, or whether a model answers
  any better for the silence. Both need a rule written first and a new blind set.

`probe.py` runs `eval/recall3/ours.py` with a build that prints the scores of each `recall` on
stderr as a `PROBE` line (a debugging patch, not in the code); `an.py` makes the table.

## What is built

The floor at **0.790**, for the default encoder only (`FAR` in `src/sentence.rs`): when nothing
matches and the closest memory is below it, `recall` says `no memory`. Beside a match it has no
say, nor in hooks. The tool's description now says what `no memory` means. Nothing else changes;
reply budgets stay. On sets A and C in small stores and C in the large one the real server's 1,300
replies were the ones the table's replay predicts, byte for byte.

## The rule, written before the blind set is opened

`setE.json` and `fillE.jsonl`, by an agent that saw no code: 360 memories, 560 questions (120
plain, 200 reworded, 80 near miss, 70 wrong store, 90 off-topic). I know that shape because I
ordered it. Run once, as in [`eval/recall3`](../recall3/README.md): alone and with 1,000 of the
unrelated memories, three readings, blind labels. Arms: the build without the floor (branch
`next-0.14`) and this one. (Changed before the set was opened: mcp-memory-service was to be a
third arm, but no point of the rule uses it, so this run says nothing about it.)

It ships only if all of this holds, in both stores, against the build without the floor:

1. **Memories kept:** at most 2% of the 320 answerable questions lose the expected memory from
   the reply.
2. **Right:** the lower end of the 95% range of the difference is above -3 points.
3. **Wrong:** at most 1 point more, on answerable and on unanswerable questions.
4. **Silent on off-topic questions:** at least 35% alone and 12% with 1,000 more. (Used-up sets: 51% and
   21%.)
5. **Everything else the same bytes:** a reply that is not `no memory` equals the other build's,
   apart from dates; the regression gates give the same results.

What it cannot show: that silence helps. If right and wrong do not move, the gain is shorter
replies and a clear "nothing here", and that is all we may claim.

The files, hashed before they were opened: `setE.json`
`39ee57a0adf5cfc987ee61299b0ff494002bb98041b408ea22128f6e68955564`, `fillE.jsonl`
`7b65e65ae23790befa1fe582e11b671e6884538e24c3c5afbc0f64dfa62bbf90`. Their author reports that two
thirds of the off-topic questions share a word stem with some memory, more than I asked for.
