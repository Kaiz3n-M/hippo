# When the right memory is not in the reply

If the right memory is in `recall`'s reply the answer is nearly always right ([eval/order](../order/README.md)). So: where are the missing ones lost, and what brings them in?

**In short:** a third of the losses are places taken by false matches, a third stand 11th to 20th, a third are further away. A reply whose length goes by how sure the encoders are looked good on development data (893 to 914 of 960) and **failed its blind test**: a gain, but
too small and not shown. It is not in hippo; the code is [`lead.patch`](lead.patch).

## Where they are lost

Sets F, G and H (used up before, development only), 320 answerable questions each, the calls Haiku 5.5 wrote from the tool's definition, answered by next-0.16's engine. Ranks come from the encoders' stored vectors and a dump of the
first stage and the reranker; a replay in Python from these agrees with the server on whether the right memory is shown in 317 to 320 of every 320.

| | alone (360 memories, 80 in reach) | with 1,000 more |
|---|---:|---:|
| missing, F / G / H | 4 / 3 / 6 | 22 / 17 / 28 |
| **missing, of 960** | **13** | **67** |
| 1. among the encoders' first 10, but its place went to memories the reranker took for matches | 3 | **21** |
| 2. among the first 10, too long for what was left | 2 | 2 |
| 3. a personal memory held back in a project | 0 | 2 |
| 4. the encoders' 11th to 20th | 4 | **21** |
| 5. 21st to 50th | 3 | 8 |
| 6. further down | 1 | 13 |

- **All 67 are reworded questions**, 6 of them about the user. No plain question is lost.
- **By words they are not to be found**: 62 of the 67 are not among the 50 best by BM25, 40 are no candidate of the first stage at all. The reranker read 24 and gave 20 of those the score of unrelated text.
- **By meaning they are near**: within the first 10 for `gte-small` 21, `mdbr-leaf-mt` 27, `all-mpnet-base-v2` 23, for the mean of the three 24, and for at least one encoder with at least one wording 56. All three put it past 50 in 9.
- **What is shown instead**, in the 67 replies: 496 of the unrelated memories, 100 of the project's, 18 personal ones. Not a real rival: noise.
- **The encoders know when they do not know.** Their lead (how far the nearest memory is ahead of the fifth, in units of the cosine's spread over a large store) says where the losses are:

| lead, with 1,000 more | questions | missing |
|---|---:|---:|
| under 0.8 | 144 | 40 |
| 0.8 to 1.3 | 156 | 19 |
| 1.3 to 2 | 183 | 6 |
| over 2 | 477 | 2 |

**What a perfect remedy could bring in**, of the 67: the encoders' first ten always shown, 24 (rows 1 to 3 as far as they are in the first 10); the first twenty, 45; a perfect choice among the encoders' and wordings' own first tens, 56; the
words, next to nothing.

**A slip in 0.16's code** is part of row 1. Matches past the third are to give way to what the encoders find closer, but only if one of them was also among the encoders' 20 nearest: when none was, so when the two disagree most, all the
reranker's matches stayed.

## What was tried: a length that goes by the encoders' lead

**The length of a reply goes by how sure the encoders are.** In 0.16 350 tokens when nothing matched and about 250 beside matches, for every question. With the patch from 220, when the nearest memory leads by 1.8 spreads or more, to 500, when it leads
by 0.7 or less, in a straight line between. Matches keep their first three places; behind them the encoders' order fills the length. Replies whose matches alone take over 500 tokens, a timeline, `k` above 10, a caller's own smaller `budget` and
a store without the encoders' vectors are as they were. The patch also mends the slip above. No model, no file, no word in a tool definition.

## On development data

**Real servers** (sets F, G, H: these chose the numbers, so an upper guess), right memory in the reply, 0.16 and then this:

| | F | G | H | all 960 |
|---|---:|---:|---:|---:|
| with 1,000 more | 298, 307 | 303, 307 | 292, 300 | **893, 914** |
| alone | 316, 317 | 317, 318 | 314, 314 | 947, 949 |

Tokens a reply on H, the only set with calls for unanswerable questions: 301, 332 with 1,000 more and 288, 300 alone. Answerable questions get shorter replies (G: 302, 279 and 287, 236), unanswerable ones longer, since nothing leads there. Questions that need several
memories ([eval/several](../several/README.md), 120): all of them in one reply 93, 99 with 900 more; 107, 105 alone. Haiku read 140 unanswerable questions of H whose replies got longer: wrong 2, then 1.

**Tried and left** (replayed; the replay has 895 of 960 for 0.16 with 1,000 more, and 317 tokens):

| | with 1,000 more | |
|---|---:|---|
| the slip mended, nothing else | 900 | same length |
| 350 instead of about 300 tokens for every question | 910 | 340 tokens, alone too |
| 600 for every question | 926 | about 500 tokens |
| 200 to 600 by the lead | 921 | replies to unanswerable questions a third longer |
| the encoders' nearest one to five always shown | 902 to 906 | nothing on top of a length by the lead |
| other fusions: the best wording or encoder, other weights, ranks, a penalty for memories near everything, the question counted double | 859 to 910, where the mean has 905 | no better than chance |
| no matches first, only the encoders' order | 928 against 921 | questions that need several memories: 87 against 100 |

**What would come next: cues that the encoders read.** Agents write `cues` when they save, but the encoders, which order what is close, do not read them. Haiku wrote cues for 1,053 of set H's 1,360 memories (ten at a time, from `remember`'s definition). Replayed with
1,000 more, of 320: no cues 293; cues as 0.16 uses them 295; read in one vector with the text 300; with this change 302 without and 305 with them. One set and small numbers; it costs no token and no file, but every vector is made once more. Not built.

## The rule for the blind test, written before the worlds exist

`blind.py`. **Worlds:** Sonnet 5.6 writes seven projects of 55 notes, one user of 40, and about 100 questions a project (60 with one memory, 10 with several, 30 near misses) and 60 for the user, told nothing of a memory tool; Haiku 5.5 writes 1,000
unrelated notes. Twelve plain questions of each project are also asked in another's store. Stores: "small" (a project and the user) and "large" (1,000 more). Haiku writes each call from recall's own definition, once, the same for both builds. Reader: Haiku with
the real definition, the call and the reply, one reading, without further calls; answers labelled by eval/closest's judges, none by hand. The right memory in the reply is counted over all questions, and all are read. "Old" is this branch's parent built the same way. Run once; ranges are
95% over groups of questions on one memory.

It ships only if all of this holds:

1. **Large, one memory:** the right memory in the reply more often, at least +2 points, sign test p < 0.05.
2. **Large, right answers,** all answerable: at least +1 point, and the lower end of the range above -1.
3. **Small:** the right memory (one memory) at most 1 point less often; right answers at most 1 point fewer, lower end above -4.
4. **Several memories:** all of them in the reply at most 3 points less often in either store.
5. **Wrong, unanswerable:** in each store at most 1 point more, upper end at most +3. **Wrong, answerable:** at most 1 point more in each.
6. **Tokens:** the mean reply over both stores at most 5% longer. **Time:** the median at most 20 ms more.

If it fails, it stays out; the mended slip alone would then need a test of its own.

**Frozen** 2026-12-24, before a call was written or a question looked at (only the counts were seen: 527 questions with one or more memories, 314 that nothing stored answers): old `160b22e2626ae832ab0345c17335fc8793695caf191a684bbd8cfcf5c055536d`, new `9d637148b97bffabf4805559109579662d75403af93421b305e687ad28ea2fa5`, worlds as written
`e61d714cd024178e02f2a11ff257146d0ae8f77b8b0c375618cb9aee6f3dca04`. Two changes to the plan came after the rule's first commit and before this one: 220 to 500 tokens instead of 200 to 600, which on set H made replies to unanswerable questions a third longer; and all questions are read, not a part.

## Result: it fails on points 1 and 2, and is not in hippo

Run once on 24 December 2026. 457 questions with one memory, 70 with several, 314 that nothing stored answers. Points with 95% ranges, sign tests.

| | large (1,000 more) | small |
|---|---|---|
| 1, 3. right memory in the reply, one memory | 435 → 441, **+1.3 (+0.2 to +2.6), +7 -1, p = 0.07**: asked +2 and p < 0.05, **fails** | 455 → 455, holds |
| 2, 3. right answers, of 527 | 422 → 431, **+1.7 (-1.1 to +4.6)**, p = 0.31: asked a lower end above -1, **fails** | 482 → 486, +0.8 (-1.3 to +2.8), holds |
| 4. several memories, all in the reply, of 70 | 55 → 56, holds | 64 → 62, -2.9, holds barely |
| 5. wrong, unanswerable, of 314 | 3 → 2, holds | 2 → 2, holds |
| 5. wrong, answerable, of 527 | 13 → 9, holds | 4 → 3, holds |
| 6. tokens a reply | 334 → 294 | 276 → 256: together **10% fewer**, holds |

Time: the same calls by turns to both builds, 200 pairs: 136.1 and 131.6 ms, paired difference -0.6. Holds.

**Why less than on F, G and H.** There was less to bring in: 22 of 457 missing (4.8%) where the development sets had 7.0%. Of these it brought in 7 and lost 1, near the third it brought in there. On set I, which chose nothing here
([eval/next16](../next16/BLIND.md), its first calls), it is the same: one memory 308 → 311 of 320 with 1,000 more and 315 → 317 alone; several 76 → 75 and 93 → 94 of 120.

**What stands.** No loss was shown anywhere, and replies are a tenth shorter on the blind worlds (on H, with more unanswerable questions, they were longer). Whoever wants it for the tokens needs a rule that says so and new worlds. The slip alone was not tested:
in the replay it is worth 5 of 960.

**Not checked:** other readers than Haiku; labels by hand; further calls by the reader; stores far above 1,000; long memories, as in chat histories, beside a sure lead (LongMemEval, LoCoMo).
