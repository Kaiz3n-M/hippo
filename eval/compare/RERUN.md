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

## Result

The setup check held: 0.18.0 gave the published ranking on `eval/dataset.json`
(any@1 0.834, any@5 0.932, NDCG@10 0.898), and the same on the held-out set and
the LongMemEval subset (0.596 / 0.851 / 0.726).

| figure | published (0.11.0) | 0.28.1 | 0.29.0 candidate |
|---|---:|---:|---:|
| ours: any@1 / any@5 / NDCG@10 | 0.834 / 0.932 / 0.898 | the same | the same |
| held-out: any@1 / any@5 / NDCG@10 | 0.719 / 0.837 / 0.798 | the same | the same |
| ours, shipped threshold: answered / off-topic silent / near-miss silent | 83 / 93 / 51% | the same | the same |
| held-out, shipped threshold | 65 / 100 / 47% | the same | the same |
| ours, tuned on the even half | 83 / 93 / 51% | the same | the same |
| held-out, tuned on the even half | 77 / 100 / 32% | the same | the same |
| LoCoMo: any@1 / @5 / @10 / all@10 / NDCG@10 | 0.518 / 0.742 / 0.784 / 0.652 / 0.613 | the same | the same |
| LoCoMo, adversarial questions silent | 1% | the same | the same |
| LoCoMo, first two chats, any@5 | 0.740 | the same | the same |
| LongMemEval, 50: any@1 / @5 / @10 / all@10 / NDCG@10 | 0.596 / 0.851 / 0.936 / 0.809 / 0.726 | the same | the same |

| QA context, mean tokens (50 questions) | published (0.8.0) | 0.28.1 | 0.29.0 candidate |
|---|---:|---:|---:|
| `recall(k: 20)` | 6,644 | 3,200 | 3,200 |
| `recall(k: 10)` | 2,778 | 1,477 | 1,477 |
| default `recall` | 547 | 1,071 | 1,071 |

Of the 47 questions with evidence, the new replies hold some evidence turn for
43 by default, 44 at k = 10 and 47 at k = 20. The same count was not taken for
0.8.0, and this is not QA accuracy.

`bench` scores the ranking and the reply of `recall`'s engine. It does not show
the closest memories that the server adds since 0.14.0.

## Newer versions of the other tools

Public registries and release pages, read on 29 December 2026. None was
downloaded or run.

| tool | recorded | latest | released |
|---|---|---|---|
| claude-mem | 17.13.0 | 18.1.2 | 29 December |
| agentmemory | 0.9.34 | 0.9.40 | 23 December |
| ai-memory | 3.7.8 | 3.8.4 | 27 December |
| hippo-memory | 3.31.0 | 3.42.0 | 29 December |
| mcp-memory-service | 13.6.0 | 14.2.0 | 29 December |
| basic-memory | 1.1.0 | 1.1.0 | no newer one |
| MCP reference server | 2026.8.31 | 2.2.4 (npm's `latest` tag, another numbering) | 18 December |
