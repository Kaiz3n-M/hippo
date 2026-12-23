# Saying "no memory" again when the question is about something else

With the sentence encoder ([`eval/recall3`](../recall3/README.md)) `recall` always
returns the closest memories. On that study's blind set it was never silent: 0 of 520.
Can the encoder also tell when nothing stored is near?

**Exploration only, 2026-12-23. Nothing is built, no blind set was used.** Data: sets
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
