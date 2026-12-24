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
