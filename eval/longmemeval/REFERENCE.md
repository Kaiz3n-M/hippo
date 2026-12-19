# LongMemEval reference retrieval numbers

Source: Di Wu, Hongwei Wang, Wenhao Yu, Yuwei Zhang, Kai-Wei Chang, Dong Yu. *LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory.* ICLR 2025. arXiv:2410.10813, read from the v2 HTML (https://arxiv.org/html/2410.10813v2). The v1 HTML has the same Table 3 values. Code: https://github.com/xiaowu0162/LongMemEval (`src/retrieval/run_retrieval.py`, `src/retrieval/eval_utils.py`, `src/evaluation/print_retrieval_metrics.py`).

## Read this first

1. **The paper has no retrieval numbers for LongMemEval_S.** Tables 3, 4 and 10 are explicitly on **LongMemEval_M** (500 sessions, ~1.5M tokens per question). Table 9 (the retriever comparison) does not name its dataset. Several of its Stella rows match Table 3 exactly (K = V + fact round, K = V + summary session, K = V + keyphrase both), so it is almost certainly LongMemEval_M too. On LongMemEval_S the paper reports only QA accuracy (Figure 3b, Table 8). M haystacks are about 10x larger than S, so hippo on `_s` should beat these numbers easily. To compare like with like, either convert `longmemeval_m_cleaned.json` (about 2.7 GB, not downloaded) or run the official script's BM25 baseline on `_s` yourself.
2. **GTE is not in any table.** The code supports `flat-gte` (gte-Qwen2-7B-instruct), but the paper reports only BM25, Contriever and Stella V5 1.5B (Table 9), and Stella alone in Tables 3, 4 and 10.
3. **The paper does not define Recall@k exactly.** Section 3.3 only says: "We report Recall@k and NDCG@k, where k is the number of top items retrieved by the system." The code computes both variants:
   - `recall_any@k` = 1 if **any** gold unit is in the top k, else 0.
   - `recall_all@k` = 1 if **all** gold units are in the top k, else 0.
   - `ndcg_any@k` = binary-relevance NDCG@k. The ideal DCG is built from all gold units in the corpus. DCG = rel_1 + sum_{i>=2} rel_i / log2(i).

   The repo's `print_retrieval_metrics.py`, which prints the paper-style summary, reports `recall_all@5/@10` and `ndcg_any@5/@10`. So the paper's "Recall" is most likely **recall_all**, the stricter one. This is an inference from the code; the paper never says it. `hippo bench` hit@k equals `recall_any@k`. For multi-evidence questions (multi-session, knowledge-update, temporal), recall_any@k >= recall_all@k.

## Exact protocol of the official script

From `run_retrieval.py`:

- **Corpus.** Each question has its own haystack. "Session" granularity means one document per session: the user turns joined with a space. "Turn" granularity (the paper calls it "round") means one document per **user** turn; assistant turns are never indexed. Paper section 5.1 says the same: "When sessions or rounds are used as the key, we only keep the user-side utterances."
- **Gold units.** Turn level: user turns with `has_answer: true`. Session level: answer sessions that contain at least one user turn with `has_answer: true`. Answer sessions with evidence only on the assistant side are relabelled as non-gold.
- **Excluded from the averages:** all abstention questions (`question_id` ends with `_abs`), plus any question with no user-side `has_answer` turn (on `_s_cleaned` that is 51 of the 56 single-session-assistant questions). On LongMemEval_S that leaves 419 of 500 questions. `convert.py --paper` reproduces this filter and these labels.
- **k values computed:** 1, 3, 5, 10, 30, 50. The paper reports @5 and @10.
- **Session metrics from a turn index** (`evaluate_retrieval_turn2session`): map each turn to its session, then grow k until k distinct sessions are covered.

## Table 3: key designs, Stella V5 1.5B, LongMemEval_M (section 5.3)

Columns: Recall@5, NDCG@5, Recall@10, NDCG@10. The QA columns are omitted here.

| Value | Key | R@5 | NDCG@5 | R@10 | NDCG@10 |
|---|---|---|---|---|---|
| Round | K = V | 0.582 | 0.481 | 0.692 | 0.512 |
| Round | K = fact | 0.530 | 0.411 | 0.654 | 0.449 |
| Round | K = keyphrase | 0.282 | 0.159 | 0.392 | 0.303 |
| Round | K = V + fact | 0.644 | 0.498 | 0.784 | 0.536 |
| Round | K = V + keyphrase | 0.478 | 0.359 | 0.636 | 0.410 |
| Session | K = V | 0.706 | 0.617 | 0.783 | 0.638 |
| Session | K = summary | 0.572 | 0.448 | 0.648 | 0.468 |
| Session | K = fact | 0.642 | 0.524 | 0.814 | 0.571 |
| Session | K = keyphrase | 0.482 | 0.375 | 0.576 | 0.401 |
| Session | K = V + summary | 0.689 | 0.608 | 0.749 | 0.624 |
| Session | K = V + fact | 0.732 | 0.620 | 0.862 | 0.652 |
| Session | K = V + keyphrase | 0.710 | 0.587 | 0.768 | 0.602 |

The expansions (fact, summary, keyphrase) were extracted with Llama 3.1 8B Instruct. "K = V + x" means the extracted text is concatenated onto the value to form the key.

## Table 9: retriever comparison, appendix E.2 (dataset not stated, almost certainly LongMemEval_M)

| Key | Retriever | Session R@5 | Session NDCG@5 | Session R@10 | Session NDCG@10 | Round R@5 | Round NDCG@5 | Round R@10 | Round NDCG@10 |
|---|---|---|---|---|---|---|---|---|---|
| K = V | BM25 | 0.634 | 0.516 | 0.710 | 0.540 | 0.472 | 0.352 | 0.538 | 0.372 |
| K = V | Contriever | 0.723 | 0.634 | 0.823 | 0.663 | 0.589 | 0.454 | 0.747 | 0.495 |
| K = V | Stella V5 1.5B | 0.720 | 0.594 | 0.794 | 0.615 | 0.660 | 0.498 | 0.784 | 0.528 |
| K = V + summary | BM25 | 0.626 | 0.544 | 0.694 | 0.565 | - | - | - | - |
| K = V + summary | Contriever | 0.732 | 0.632 | 0.823 | 0.657 | - | - | - | - |
| K = V + summary | Stella V5 1.5B | 0.689 | 0.608 | 0.749 | 0.624 | - | - | - | - |
| K = V + fact | BM25 | 0.683 | 0.560 | 0.757 | 0.582 | 0.554 | 0.454 | 0.608 | 0.473 |
| K = V + fact | Contriever | 0.762 | 0.632 | 0.862 | 0.658 | 0.612 | 0.489 | 0.756 | 0.530 |
| K = V + fact | Stella V5 1.5B | 0.732 | 0.520 | 0.862 | 0.552 | 0.644 | 0.498 | 0.784 | 0.536 |
| K = V + keyphrases | BM25 | 0.632 | 0.546 | 0.711 | 0.569 | 0.453 | 0.391 | 0.538 | 0.416 |
| K = V + keyphrases | Contriever | 0.740 | 0.638 | 0.849 | 0.668 | 0.546 | 0.450 | 0.672 | 0.489 |
| K = V + keyphrases | Stella V5 1.5B | 0.710 | 0.587 | 0.768 | 0.602 | 0.478 | 0.359 | 0.636 | 0.410 |

The paper has some inconsistencies: the Stella K = V rows here (session 0.720/0.594/0.794/0.615, round 0.660/0.498/0.784/0.528) do not match Table 3's K = V rows, and the Stella K = V + fact session NDCG differs too (0.520/0.552 here, 0.620/0.652 in Table 3). The numbers above are copied as printed.

## Table 4: temporal-reasoning subset of LongMemEval_M, Stella V5 (section 5.4)

| Key setting | Session R@5 | Session NDCG@5 | Session R@10 | Session NDCG@10 | Round R@5 | Round NDCG@5 | Round R@10 | Round NDCG@10 |
|---|---|---|---|---|---|---|---|---|
| (1) K = V | 0.639 | 0.630 | 0.651 | 0.707 | 0.421 | 0.462 | 0.499 | 0.511 |
| (1) + query expansion (GPT-4o) | 0.654 | 0.660 | 0.707 | 0.679 | 0.451 | 0.565 | 0.495 | 0.538 |
| (1) + query expansion (Llama 3.1 8B) | 0.624 | 0.627 | 0.647 | 0.692 | 0.384 | 0.448 | 0.489 | 0.488 |
| (2) K = V + fact | 0.684 | 0.688 | 0.721 | 0.782 | 0.489 | 0.500 | 0.550 | 0.598 |
| (2) + query expansion (GPT-4o) | 0.722 | 0.732 | 0.797 | 0.758 | 0.526 | 0.548 | 0.722 | 0.669 |
| (2) + query expansion (Llama 3.1 8B) | 0.677 | 0.688 | 0.711 | 0.744 | 0.481 | 0.532 | 0.570 | 0.647 |

(Some NDCG values are above recall at the same k. That is the table as printed.)

## Table 10: rank merging vs key merging, LongMemEval_M, round value, Stella (appendix E.3)

| Key | R@5 | NDCG@5 | R@10 | NDCG@10 |
|---|---|---|---|---|
| K = V | 0.582 | 0.481 | 0.692 | 0.512 |
| K = V + fact (rank merging) | 0.478 | 0.372 | 0.568 | 0.403 |
| K = V + keyphrase (rank merging) | 0.386 | 0.376 | 0.536 | 0.329 |
| K = V + fact (key merging) | 0.644 | 0.498 | 0.784 | 0.536 |
| K = V + keyphrase (key merging) | 0.478 | 0.359 | 0.636 | 0.410 |

## Not available

- Any retrieval number on LongMemEval_S, or on the cleaned 2025-09 release. The paper predates the cleaned data.
- GTE (gte-Qwen2-7B-instruct) retrieval numbers.
- Recall@1/@3 in the paper. `hippo bench` reports final hit@1 and hit@3, plus first-stage recall@{1,3,5,10,20,50} in the any-hit sense. Only that first-stage line lines up with the paper's @5/@10, and only as recall_any. Comparing final ranking at @5/@10, or recall_all, needs extra output from the bench.
