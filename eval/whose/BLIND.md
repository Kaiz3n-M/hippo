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

## The result, 2026-12-23

**All six points hold.** Right answers in the large store rose by 8.6 points against one encoder, and wrong answers to questions that nothing stored answers did not rise.

Three readings of 770 questions, percent; tokens over the questions of the row.

| store | questions | arm | right | don't know | wrong | tokens |
|---|---|---|---:|---:|---:|---:|
| **alone** | answerable (320) | one encoder | 96.5 | 3.3 | 0.2 | 290 |
| | | three encoders, `check` | **98.4** | 1.6 | 0.0 | 290 |
| | | mcp-memory-service | 94.2 | 4.4 | 1.5 | 606 |
| | – reworded (200) | the same three | 94.5 / 97.5 / 90.8 | | 0.2 / 0.0 / 2.2 | |
| | unanswerable (450) | the same three | | | 0.5 / 0.4 / 0.5 | |
| **with 1,000** | answerable (320) | one encoder | 77.5 | 19.7 | 2.8 | 309 |
| | | three encoders, `check` | **86.1** | 12.8 | 1.0 | 310 |
| | | mcp-memory-service | 77.3 | 17.8 | 4.9 | 602 |
| | – reworded (200) | the same three | 64.5 / 77.8 / 64.3 | | 4.0 / 1.7 / 7.2 | |
| | unanswerable (450) | the same three | | | 2.2 / 1.6 / 3.1 | |

The expected memory is in 309, 315 and 304 of 320 replies alone, and in 255, 281 and 252 with 1,000 more. Personal questions (40), right: 95.0 / 100 / 99.2 alone, 86.7 / 98.3 / 84.2 with 1,000.

| against one encoder | alone | with 1,000 | holds |
|---|---|---|---|
| 1. right, large | | +8.6 (95% +5.3 to +12.0), p = 0.0001 | yes |
| 2. right, small | +2.0 (+0.6 to +3.6) | | yes |
| 3. wrong, unanswerable | -0.1 (-0.8 to +0.4) | -0.7 (-1.5 to +0.1) | yes |
| 4. wrong, answerable | -0.2 | -1.8 | yes |
| 5. right, Haiku's labels alone; Sonnet's | +1.8; +2.2 | +5.3; +9.2 | yes |
| 6. tokens over all 770 | 292 → 291 | 303 → 304 | yes |

- **Against mcp-memory-service**, by the words fixed above: **ahead in both stores**, +4.3 (+2.0 to +6.8, p = 0.0006) and +8.9 (+4.8 to +12.9, p = 0.0001), for about half its tokens. On set F the
  same encoders without `check` were level with it in both, so the size of the lead depends on the questions: both results belong together wherever this one is told.
- One encoder is level with it in both stores here, +2.3 (-0.2 to +4.9) and +0.2 (-4.0 to +4.2). On set F it was 6.7 points behind in the large one.
- Fewer wrong answers to unanswerable questions is *not* shown: 21 readings against 30, on 10 questions against 14, may be chance. Shown is that there are not many more.
- **What this does not separate:** the encoders put the memory in 26 more large-store replies; what the sentence adds beside them was not measured here.
- **Labels.** 8,289 different answers, the judges alike on 96.1% (kappa 0.92). I, a model too, labelled the 322 split ones and 40 agreed ones before any total was computed and without arm or store in view: 266
  as Sonnet, 48 as Haiku, 8 as neither; all 40 agreed ones confirmed. I counted an answer that tells the expected fact and doubts that it fits as right, as the judges' instructions say, and one
  that says it is about something else as "don't know". Haiku is stricter on the first kind; that is most of what they split on, and why point 5 is there.
- **Flaws of the set**, left as they were, the same for all arms: one reworded question names a wrong expected memory (q212); several unrelated memories speak in the first person and name no owner ("I don't eat
  pork", "nRF52 stays for this generation"), so that no reader could tell them from the user's own. Taking one as the user's counts as wrong.
- $8.79 at list price. Set G is used up.
