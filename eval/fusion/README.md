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

## Result: not built

2026-12-22, offline: `hippo bench` candidate dumps (`HIPPO_BENCH_CANDS`, 60
reranked), with each candidate's cosine added by ONNX Runtime. The replay gives
`hippo bench`'s outcome on all 451 development questions. No Rust was written,
nothing was frozen, and the old held-out sets were not run.

Encoders: all-MiniLM-L6-v2, multi-qa-MiniLM-L6, arctic-embed-xs and -s,
mdbr-leaf-ir, mdbr-leaf-mt, granite-embedding-30m (Apache-2.0),
bge-small-en-v1.5, e5-small-v2, gte-small (MIT; multi-qa-MiniLM's card states no
licence). Each read the memory with and without glossary hints. Hints helped
most of them.

Delivered of 323 / off-topic silent of 46 / near misses silent of 82:

| | delivered | off-topic | near miss | gained, lost |
|---|---:|---:|---:|---:|
| hippo 0.12.0 | 282 | 44 | 50 | |
| cosine added to the score, best encoder (e5-small), tuned on all | 287 | 44 | 50 | |
| the same, cross-validated | 285.1 | 43.8 | 47.4 | 3.8, 0.7 |
| second way in, `mdbr-leaf-mt`, no margin, tuned on all | 293 | 44 | 50 | 11, 0 |
| the same, cross-validated | 292.0 | 43.8 | 49.0 | 10.0, 0 |
| the same, encoder and form of the signal chosen inside the folds | 289.5 | 43.7 | 47.5 | 7.9, 0.4 |
| second way in with a margin of 0.015, cross-validated, encoder chosen inside | 292.0 | 44.0 | 50.0 | 10.0, 0 |

"Second way in": when only the threshold silences a question, answer with the
encoder's best three if the best cosine is at least *c*.

The last row meets rules 1 and 2 to the letter, with nothing to spare, but its
margin was picked by looking at these very figures (0.01 and 0.02 give 9.1
more), after the simpler forms had failed. And 128 unanswerable questions are
few to set a threshold on. So the silence was checked on more: every
development question asked of the *other* development sets' memories (`cross.py`,
902 questions, all expecting silence; not in the rule above, added after it).

| | delivered of 323 | silent of 902 |
|---|---:|---:|
| hippo 0.12.0 | 282 | 681 |
| `mdbr-leaf-mt`, c = 0.635 (the last row above) | 292 | **643** |
| c = 0.65 | 289 | 665 |
| c = 0.67 | 285 | 676 |
| no encoder, threshold -6.0 instead of -5.6 | 285 | 666 |

The 38 new replies are wrong ("what's my Monzo account number?" gets the mum's
phone number, "what license is dotsync under?" the dotfiles repository). A
near miss is about as close to its memory, for these encoders, as an answer
in other words is.

Tuned again with this silence kept as well, over every encoder and form: at
best 288 (9 gained, 3 lost; granite), cross-validated 285.5 for
`mdbr-leaf-mt` and 283.0 with everything chosen inside the folds. Rule 1 asks
for 292.

**What it does do.** It orders better: `mdbr-leaf-mt` alone puts the answer
first for 295 of 323, hippo for 287. But the difference is in questions hippo
is silent on; among those it answers, 4 more have the right memory first, and
on LoCoMo the order gets no better (first place 793 of 1,532 before, 777 to 793
after). LoCoMo delivery is the same, 1,235 of 1,536 and 5 of 446.
LongMemEval was not run.

**Costs**, ONNX Runtime, 4 threads, load average 12 to 25, so rough: 90 MB
download, 3.4 ms to encode a question, 4.3 ms to save a memory, about 190
memories a second to fill an old database, 4 KB a vector (1,024 numbers; over
the rule's 2 KB unless stored as half floats). Loading took 60 ms, over the 40 ms the
rule allows the hook, though hippo's own loader is faster than ONNX Runtime's.
