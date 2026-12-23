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

## The result, 2026-12-23

**It fails point 3, so it stays on its branch.** In the large store wrong answers to questions that nothing stored answers rose by 1.5
points; 1 was the limit. The other points hold, and right answers in the large store rose by 7.2.

Three readings of 520 questions, percent; tokens over the questions of the row.

| store | questions | arm | right | don't know | wrong | tokens |
|---|---|---|---:|---:|---:|---:|
| **alone** | answerable (320) | one encoder | 94.0 | 4.4 | 1.7 | 300 |
| | | three encoders | 95.6 | 2.6 | 1.8 | 300 |
| | | mcp-memory-service | 94.8 | 4.0 | 1.2 | 702 |
| | – reworded (200) | the same three | 90.7 / 93.5 / 92.5 | | 2.3 / 2.3 / 1.7 | |
| | unanswerable (200) | the same three | | | 0.2 / 0.2 / 0.7 | |
| **with 1,000** | answerable (320) | one encoder | 72.1 | 24.0 | 4.0 | 332 |
| | | three encoders | 79.3 | 16.9 | 3.9 | 333 |
| | | mcp-memory-service | 78.8 | 16.4 | 4.9 | 652 |
| | – reworded (200) | the same three | 55.8 / 67.5 / 66.5 | | 5.8 / 5.5 / 7.8 | |
| | unanswerable (200) | the same three | | | 0.3 / **1.8** / 1.3 | |

The expected memory is in 302, 307 and 306 of 320 replies alone, and in 233, 259 and 253 with 1,000 more.

| against one encoder | alone | with 1,000 | holds |
|---|---|---|---|
| 1. right, large | | +7.2 (95% +4.0 to +10.7), p = 0.0001 | yes |
| 2. right, small | +1.7 (-0.2 to +3.7) | | yes |
| 3. wrong, answerable | +0.1 | -0.1 | yes |
| – unanswerable, pooled | 0.0 | **+1.5** (+0.3 to +2.8), p = 0.047 | **no, large** |
| 4. tokens over all 520 | 300 → 301 | 327 → 327 | yes |

- **What the wrong ones are.** 11 of 600 readings against 2. Two are slips of general knowledge that no memory caused. The other nine take a
  close fact as the user's: mostly another project's (a burrow count for the bats, somebody else's turnaround for the support mail). The better order finds such facts
  too. mcp-memory-service, which finds about as many, has 8.
- It is a small number and a limit of 1 point is two readings in 200; that is how the rule was written, and it is not changed afterwards. With Haiku's labels alone it
  would be +0.7, with Sonnet's +1.7.
- **Against mcp-memory-service**, by the words fixed above: **level in both stores**, +0.8 (-1.8 to +3.5) and +0.5 (-3.6 to +4.7), for about half its tokens. One encoder
  is level with it alone (-0.8, -4.0 to +2.3) and **behind** with 1,000 more (-6.7, -11.0 to -2.4, p = 0.002). In `eval/recall3` that was -2.9 and level.
- **Labels.** 7,099 different answers, the judges alike on 97.0% (kappa 0.93). I, a model too, labelled the 215 split ones and 40 agreed ones, without arm, store or label in
  view: 153 as Sonnet, 61 as Haiku, one as neither; all 40 agreed ones confirmed. I had by then seen how many replies held the expected memory, by arm, not which.
- Set F is used up.
