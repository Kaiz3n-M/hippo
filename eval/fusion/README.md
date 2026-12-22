# A sentence encoder as an extra signal in the score

The answer is nearly always among the reranked candidates, but the
cross-encoder scores some answers that share no words with the question as if
they were unrelated, and the threshold silences them. The idea: encode each
memory once, when it is saved, with a small contextual sentence encoder, encode
the question at recall, and add their similarity to the final score, so that it
counts both in the order and in the decision to stay silent.

## The rule, written before anything was measured

**What may be tuned.** At most five numbers for the whole formula, threshold
included. Only on the development sets: the even-numbered half of
`eval/dataset.json`, `eval/dev_dataset.json`, `eval/fresh/dev.json`. Every
development figure that decides something is cross-validated: the numbers are
chosen on some folds and counted on the one left out, with questions about the
same memory kept in the same fold. The choice of encoder is made inside the
folds as well when encoders are compared.

**Worth writing in Rust** only if, replayed offline and cross-validated,
against hippo as shipped:

1. At least 10 more answers delivered of the 323 answerable questions, and at
   least twice as many gained as lost.
2. No fewer off-topic questions silent, and no fewer near misses silent.

**Ship** only if all of these hold as well, run in hippo itself:

3. Blind set, written by someone else after the code is frozen, run once: at
   least 3 points more answers delivered, more gained than lost with a
   one-sided sign test under 0.05, off-topic silence no lower, near-miss
   silence no lower.
4. LoCoMo (1,536 answerable questions, 446 adversarial): no fewer answers
   delivered, no fewer adversarial questions silent. LongMemEval_S, turns: no
   fewer answers delivered. Each at the shipped settings.
5. Time, on the same machine, runs interleaved: a warm `recall` at most 15 ms
   more at the median, the prompt hook (a new process) at most 40 ms more,
   saving one memory at most 20 ms more.
6. At most 100 MB more to download, 80 MB more peak memory in the hook at 10k
   memories, and 2 KB more on disk per memory.
7. A database from before works at once, answers as it does today until its
   vectors are filled in, and is filled at 100 memories a second or better
   without holding up a hook.

The old held-out sets (the odd half of `eval/dataset.json`,
`eval/heldout_dataset.json`, `eval/fresh/test.json`) have been looked at too
often to decide anything. They are run once at the end, as a check.

If the replay fails, that is the result, and no Rust is written.
