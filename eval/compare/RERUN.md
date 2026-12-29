# hippo-mem's own rows again, 29 December 2026

Written before any run. Every result is reported, better or worse.

**Builds.** 0.28.1 (the released code, built locally) and the 0.29.0 candidate
(commit 7361758). No tuning; each is run once.

**What is run**, with a scratch home, the same data files and the shipped
defaults:

- `hippo-mem bench eval/dataset.json --sweep` and the same on
  `eval/heldout_dataset.json`: the two short-fact tables.
- `hippo-mem bench locomo.json`: the LoCoMo table, and its first two chats
  for the sentence about basic-memory.
- `hippo-mem bench lme_turn_qa50.json --dump`: the LongMemEval table on 50
  questions, and the length of the QA contexts.

**Setup check, first.** No 0.11 build is at hand. The oldest one that is
(0.18.0) is run on `eval/dataset.json`, which should give the published
ranking.

**Not run.** The other tools: their rows stay as recorded. Anything that calls
a model (QA accuracy, the reply tables). Latency and write time: the machine
is busy.
