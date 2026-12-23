# Three encoders with `check`, on questions nobody has seen

## The rule, written before the set exists

**This is a second try.** Three encoders failed their [first blind test](../encoders3/BLIND.md) on one point: wrong answers to questions that nothing stored answers rose by 1.5 points in the
large store, with 1 as the limit. Since then only the end of `recall`'s description has changed (`check`, [README.md](README.md)). A second try has a second chance to pass by luck, so this
rule is stricter where the first failed, and there is no third try of this pair: if it fails, it stays on its branch.

Set G, by an agent that sees no code, no results and no earlier set: 360 memories and 770 questions (120 plain, 200 reworded, 200 near miss, 200 wrong store, 50 off-topic), 40 of the 320
answerable ones about the user's personal memories, and 1,500 unrelated memories. Set F's shape with 450 unanswerable questions in place of 200. Run once by
[`eval/encoders3/blind.sh`](../encoders3/blind.sh), alone and with 1,000 of the unrelated memories.

Arms, each read from its own server with its own description: `next-0.14` (one encoder, the old description), this branch's build (commit 26d9e04, SHA-256 `14ccef06…`), and mcp-memory-service
13.6.0 with its defaults. So this compares two whole builds; it cannot say what the encoders and the sentence each add. Three readings by Haiku 5.5, judged by Haiku 5.5 and Sonnet 5.5, split
answers labelled by hand without arm or store in view.

It is worth shipping as the default only if **all** of this holds, against one encoder:

1. **Right, large store:** at least 2 points more, p < 0.05 (sign-flip test over groups of questions on one memory).
2. **Right, small store:** the lower end of the 95% range is above -2 points.
3. **Wrong, unanswerable** (all 450, pooled), in each store: at most 1 point more, **and** the upper end of the 95% range at most +2.
4. **Wrong, answerable,** in each store: at most 1 point more.
5. **Either judge alone:** with Haiku's labels only, and with Sonnet's only, right answers are at least 2 points up in the large store and at most 2 down in the small one.
6. **Tokens:** in each store at most 3% more a reply, over all 770 questions.

**What we may write** about mcp-memory-service is as before, for each store by itself: "ahead" or "behind" only with p < 0.05; "level" only when p is at least 0.05 and the 95% range stays within
7.5 points (small) or 10 (large) on both sides; otherwise "no difference shown". The rule does not depend on it. Personal questions are reported as numbers only.

**Not shown by this:** other languages, long memories, other readers, clients that shorten descriptions, stores much larger than 1,080.

The files, hashed before they were opened: `setG.json` `5a49b12a1506db08ac18216ffc79bda80ece4c037afabe5ff9be9d4de94ff1f1`, `fillG.jsonl`
`25f2721cc13aa3ca490aa70b8f468e07a1b4017a71e34b7704aafbc6293cc1e7`. Their author reports that some wrong-store questions are plainly from another field and so easier to turn down than the near misses, that the
unrelated memories are more anecdotal than the set's, and that a second reading covered 80 of the unanswerable questions, so a debatable one may remain.
