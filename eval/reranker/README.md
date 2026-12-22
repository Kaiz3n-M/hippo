# A reranker tuned for short facts: rule and recipe

Question: does `ms-marco-MiniLM-L6-v2`, fine-tuned on short facts about a user
or a project, answer more questions and stay silent more reliably than the
original? Same architecture, tokenizer and size, so hippo loads it with
`--reranker <folder>` and no new code.

## Ship rule (written before any training)

The scale and offset of the scores (which is what lambda and the threshold
do) are folded into the classifier's weights, so hippo's constants stay as
they are. Everything is chosen on the development questions only: the even
half of `eval/dataset.json`, `eval/dev_dataset.json`, `eval/fresh/dev.json`
(323 answerable, 46 off-topic, 82 near misses; the shipped model: 282
delivered, silent on 44 and 50).

All of these, or it is not proposed:

1. Development, mean over at least 5 seeds of the final recipe: delivered
   at least 288 (+6), off-topic silence at least 44, near-miss silence at
   least 58 (+8). No seed below the shipped model on any of the three.
2. The three used held-out sets (dataset odd half, `heldout_dataset`,
   `fresh/test`), run once at the end: at least 242 of 306 delivered, 55 of
   56 off-topic, 51 of 93 near misses. A sanity check, not evidence.
3. Wrong-store silence (`cross.py`, copied from `eval/fusion` at 0bbfd65: each
   development set's questions asked of another set's memories, 902
   questions) no lower than hippo 0.12.0's 681. Development data, so it may be
   used while choosing. No seed below it. (Added before any training and
   before any result on this test, after the first commit of this rule; by
   then only the shipped model and two public rerankers, mxbai-rerank-xsmall-v1
   and bge-reranker-v2-m3, had been scored, on the development sets.)
   And, added after the first trial model: no more than 5.6 memories per
   answered development question (the shipped model: 5.1). That model's five
   extra answers at a scale of 0.4 came with 10 memories in every reply,
   since the floor for runners-up then stopped nothing; with replies as
   short as today's, one was left.
4. LoCoMo and LongMemEval_S, run once at the end: delivered, and any@5
   without abstention, not lower by more than 0.5 points.
5. Recall time within noise of the shipped model's.
6. The model proposed is the seed with the median development result, not
   the best one.
7. Passing only earns a blind test on questions written by someone else after
   the weights are frozen. That decides.
