# 0.16 on questions nobody has seen

## The rule, written before the set exists

**What is judged:** `recall` that follows rare names from its first memories, with one more sentence in its description (when to call again), and, if the work on it ends in a change before the build is frozen, which
of the user's own memories a project's `recall` shows. All in one build, whose hash is written here before the set is opened.

**Set I**, by an agent that sees no code, no results and no earlier set: 8 projects and one user, 360 memories, 890 questions.
- 440 answerable: 100 plain, 140 reworded, 80 about the user (asked inside a project), 120 that need two to four memories (chains, collections, comparisons).
- 450 that nothing stored answers: 200 near misses, 200 for another project's store, 50 off-topic.
- 1,000 unrelated memories. Run once, alone ("small") and with those ("large").

**Reading.** Arms: 0.15.1 and this build. Haiku 5.5 reads the tool's own definition, writes the call, then answers or calls again, up to three times, in both arms. Three readings; judged by Haiku 5.5 and
Sonnet 5.5; split answers labelled by hand with no arm or store in view. mcp-memory-service 13.6.0 with its defaults is read the same way, and the rule does not depend on it.

It ships only if **all** of this holds against 0.15.1 (ranges are 95%, over groups of questions on one memory):

1. **Several memories, large store:** right at least 5 points more, p < 0.05.
2. **Several memories, small store:** the lower end of the range is above -3 points.
3. **The other 320 answerable ones,** right: at most 1 point fewer in each store, and the lower end above -3 (small) and -4 (large).
4. **Wrong, unanswerable** (all 450), in each store: at most 1 point more, and the upper end at most +2.
5. **Wrong, answerable,** in each store: at most 1 point more.
6. **About the user** (80): right at most 2 points fewer in each store.
7. **Either judge alone:** several memories, large, at least 3 points up; the other 320 at most 2 down in each store.
8. **Tokens:** the first reply at most 3% longer, all replies to a question together at most 10%, in each store.

**If it fails,** the names and the sentence do not ship, and there is no second try of the same change on another set. If only the change for the user's memories breaks point 6, that one is left out and said to be. Corrections,
import and speed rest on their own tests: speed changes no reply, and the others are not in this one.

**What we may write.** "Better on questions about the user" only with p < 0.05 there. Against mcp-memory-service, for each store by itself: "ahead" or "behind" only with p < 0.05; "level" only when p is at
least 0.05 and the range stays within 7.5 points (small) or 10 (large) on both sides; otherwise "no difference shown".

**Not shown by this:** agents other than Claude, or in a long session; other languages; long memories; stores much larger than 1,360.

The files, hashed before they were opened: `setI.json` `dfb6a65c297aa3f74378f439b9210e606e429067c174dfb5dc93012e2802f353`, `fillI.jsonl`
`1af102087f7630ba6f714a1d1d6881b5b9f2b5609b68e979eb0b0c433b8e84ad`. Their author reports one author's style throughout, that some wrong-store questions fit their project loosely, that some comparisons need date
arithmetic, and that the unrelated memories are slightly shorter than the set's.

**Frozen** 2026-12-24, before the set was opened: the build of f9738ff, SHA-256 of the binary `e7a6b37d3e8c5b534133074f567392d60ec91ca3346854c08f00a5185564e2ea` (it still calls itself 0.15.1); against it, the
build of the released 0.15.1's code (df26f56), `47db32bf7b86492da39088984a22d1eec8a59e96d9e009ee55a779ccebdbf9f5`. Its rule for the user's own memories was picked on sets F, G and H ([eval/personal](../personal/README.md)).

## Result: every point holds

Run once on 24 December 2026, 2,670 answers an arm and store. Right, in percent:

| | n | small: 0.15.1 | new | mcp-memory-service | large: 0.15.1 | new | mcp-memory-service |
|---|---:|---:|---:|---:|---:|---:|---:|
| several memories needed | 120 | 78.3 | 81.1 | 74.2 | 59.7 | **67.8** | 52.5 |
| one memory, not about the user | 240 | 97.9 | 97.7 | 96.5 | 94.9 | 95.7 | 91.0 |
| about the user | 80 | 94.2 | 96.2 | 94.6 | 89.6 | 93.8 | 92.9 |
| all answerable | 440 | 91.9 | 92.9 | 90.1 | 84.3 | 87.7 | 80.8 |
| wrong, nothing stored answers | 450 | 0.2 | 0.5 | 2.4 | 1.2 | 0.8 | 2.5 |
| tokens, all replies, answerable | | 267 | 272 | 675 | 280 | 286 | 721 |

Against 0.15.1, in points with 95% ranges:

1. Several, large: right **+8.1 (+1.6 to +14.7), p = 0.022**. Holds.
2. Several, small: +2.8 (-2.8 to +8.3), p = 0.39. Holds; no gain shown.
3. The other 320: +0.3 (-1.1 to +1.7) small, +1.7 (-0.6 to +3.9) large. Holds.
4. Wrong, unanswerable: +0.3 (-0.1 to +0.8) small, -0.4 (-0.9 to +0.1) large. Holds.
5. Wrong, answerable: 0.0 small, +0.3 large. Holds.
6. About the user: +2.1 (-2.1 to +6.7) small, +4.2 (-2.5 to +11.2) large. Holds, but no gain is shown (p = 0.43 and 0.29), so none is claimed.
7. Haiku alone: several, large +9.4; the others +0.7 and +1.8. Sonnet alone: +8.6; +0.3 and +1.4. Holds.
8. Tokens: first reply +0.2% small, -1.7% large; all replies +5.9% and +5.7%. Holds.

Against mcp-memory-service, all answerable: ahead in both stores, +2.8 (+0.3 to +5.3), p = 0.037, and +6.9 (+3.8 to +10.0), p < 0.001. By kind: several memories, no difference shown in the small store and ahead in the large one
(+15.3, +6.4 to +23.9); one memory, level (+1.2) and ahead (+3.8, +1.3 to +6.3); about the user, level in both.

All tables are in [`report.txt`](report.txt).

**To know when reading this.** Haiku judged every question; Sonnet read only the 283 where Haiku's labels were in doubt (wrong, unclear or not all the same) and 15 more. The judges split on 650 of 10,472 different answers. Those and 40 they agreed
on were labelled by Claude, which also writes hippo's code, with no arm or store in view; it agreed with all 40. In the small store the new build has more wrong answers on questions for another project's store (1.0% against 0.2% of 600), within the
rule. The set was written by a Claude model, the reader is Claude Haiku 5.5, and questions and memories are English.
