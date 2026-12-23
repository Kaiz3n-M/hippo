# Three encoders on questions nobody has seen

## The rule, written before the set exists

Set F, by an agent that sees no code, no results and no earlier set: 360 memories, 520 questions (120 plain, 200 reworded, 80 near
miss, 70 wrong store, 50 off-topic), 40 of the 320 answerable ones about the user's personal memories, and 1,500 unrelated memories.
That is set D's shape, on purpose. Run once by `blind.sh`, alone and with 1,000 of the unrelated memories.

Arms, each read from its own server: `next-0.14` (one encoder), this branch's build (commit 2ccd0bc, SHA-256 `c3f80da9…`), and
mcp-memory-service 13.6.0 with its defaults. Three readings by Haiku 5.5, judged as in [`eval/recall3`](../recall3/README.md): Haiku
judges, Sonnet 5.5 the doubtful questions, split answers labelled without arm or store in view.

It is worth shipping as the default only if **all** of this holds:

1. **Right, large store, against one encoder:** at least 2 points more, with p < 0.05 (sign-flip test over groups of questions on one memory).
2. **Right, small store, against one encoder:** the lower end of the 95% range is above -2 points.
3. **Wrong, against one encoder:** in both stores at most 1 point more on answerable and on unanswerable questions, pooled.
4. **Tokens:** in both stores at most 3% more a reply than one encoder, over all 520 questions.

Memory, time, download and the regression gates were settled in [README.md](README.md) and are not measured again. If a point fails, this stays on its branch.

**What we may write** about mcp-memory-service, for each store by itself, as before: "ahead" or "behind" only with p < 0.05; "level"
only when p is at least 0.05 and the 95% range stays within 7.5 points (small) or 10 (large) on both sides; otherwise "no difference
shown". The rule does not depend on it. The personal questions are reported as numbers only.

**Expected:** the development sets gained 2.5 points (small) and 5 (large) in what replies hold. Less is likely here.

**Not shown by this:** other languages, long memories, other readers, stores much larger than 1,080, or how often `recall` should have
said nothing. It still nearly always returns something.

The files, hashed before they were opened: `setF.json`
`27b1cacf0ae61c8adf73c66a66ecedd94e7a07bbd8723bcf0b486b14fc5a00a8`, `fillF.jsonl`
`62746e2ed4cb52b1c9cb12e13f075407327d7e504f3096726c19ad0f57220de9`. Their author reports that some reworded questions need inference,
that the unrelated memories are slightly shorter and more anecdotal than the set's, and that ambiguity was checked by shared words and by reading.
`blind.sh` was tried on the made-up set of 21 questions before.
