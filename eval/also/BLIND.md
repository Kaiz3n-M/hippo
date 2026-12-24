# `also`, on questions nobody has seen

## The rule, written before the set exists

Set H, by an agent that sees no code, no results and no earlier set, in set G's shape: 360 memories, 770 questions (120 plain, 200 reworded, 200 near miss, 200 wrong store, 50 off-topic), 40 of
the 320 answerable ones personal, and 1,500 unrelated memories. Run once, alone and with 1,000 of those.

Unlike before, **each tool is asked by the agent**: Haiku 5.5 reads the tool's own definition and writes the whole call ([calls.py](calls.py)), once a question and tool and the same call for both stores. Arms: the
released 0.14.0, this build (SHA-256 `32e1ee9c63d73411…`) and mcp-memory-service 13.6.0 with its defaults. Three readings by Haiku 5.5, judged by Haiku 5.5 and Sonnet 5.5; split answers labelled by hand without arm or
store in view. It compares whole builds, and cannot say what `also`, `k` and the names each add.

It ships as the default only if **all** of this holds, against 0.14.0:

1. **Right, large store:** at least 2 points more, p < 0.05 (sign-flip test over groups of questions on one memory).
2. **Right, small store:** the lower end of the 95% range is above -2 points.
3. **Wrong, unanswerable** (all 450), in each store: at most 1 point more, and the upper end of the 95% range at most +2.
4. **Wrong, answerable,** in each store: at most 1 point more.
5. **Either judge alone:** right answers at least 2 points up in the large store and at most 2 down in the small one.
6. **Tokens:** in each store at most 3% more a reply. The definition grows by about 100 tokens; reported.
7. **A stronger agent is not worse off:** with calls by Sonnet 5.6 to both hippo builds, the 320 answerable questions, large store: the expected memory is in at most 2 points (6) fewer replies.

If it fails there is no second try of the same change on another set.

**What we may write** about mcp-memory-service, for each store by itself: "ahead" or "behind" only with p < 0.05; "level" only when p is at least 0.05 and the 95% range stays within 7.5 points (small)
or 10 (large) on both sides; otherwise "no difference shown". The rule does not depend on it. Personal questions are reported as numbers only.

**Not shown by this:** agents other than Claude, or in a long session; other languages; long memories; stores much larger than 1,080.

The files, hashed before they were opened: `setH.json` `742ace3ad8ed45c5b2001204f8af94cb32fdcee274a5b6fa080bf0f876b9a615`, `fillH.jsonl`
`bf1b2b8266cf1d7608359300594e672418d09520b1a521fc5a9ef6cded308669`. Their author reports that whether a question is ambiguous or unanswerable rests on reading, that some wrong-store questions are plainly
from another field, that a few reworded ones are oblique, and that the unrelated memories are more anecdotal than the set's.

## The result, 2026-12-23: all seven points hold

Run once. The judges gave 94.9% of 8,425 different answers the same label; the 427 others were labelled by hand with no arm, store or total in view, as were 40 they agreed on (all 40 confirmed). The labeller
is the model that helped build hippo. Each judge alone gives the same verdicts. Computed by [rule.py](rule.py).

| store | | 0.14.0 | this build | mcp-memory-service |
|---|---|---:|---:|---:|
| 80 memories | right, of 320 | 93.4% | **95.5%** | 89.7% |
| | wrong | **0.7%** | 0.9% | 1.8% |
| | wrong, of 450 that nothing stored answers | 0.3% | **0.1%** | 1.3% |
| | tokens a reply | 294 | **285** | 644 |
| with 1,000 unrelated ones | right, of 320 | 80.7% | **85.4%** | 73.6% |
| | wrong | 0.9% | **0.6%** | 3.0% |
| | wrong, of 450 that nothing stored answers | **0.5%** | 0.7% | 2.1% |
| | tokens a reply | 307 | **303** | 643 |

| point | against 0.14.0, 95% range | |
|---|---|---|
| 1. right, large | +4.7 points (0.9 to 8.5), p = 0.018 | holds |
| 2. right, small | +2.1 (-0.6 to 5.0), p = 0.17 | holds; no gain shown |
| 3. wrong, unanswerable | small -0.2 (-0.7 to 0.1), large +0.1 (-0.3 to 0.7) | holds |
| 4. wrong, answerable | small +0.2, large -0.3 | holds |
| 5. each judge alone, right | Haiku +5.1 large, +4.0 small; Sonnet +4.8, +2.5 | holds |
| 6. tokens a reply | small -2.9%, large -1.3% | holds |
| 7. Sonnet's calls, large | the memory in 292 replies, then 294, of 320 (+14 -12) | holds; no gain shown |

**Against mcp-memory-service**, right answers: ahead in both stores, by 5.8 points (2.6 to 9.2, p = 0.001) and 11.8 (6.7 to 16.9, p < 0.001).

**What it costs.** A `recall` took 128 and 140 ms (median, M3 Pro) where 0.14.0 took 87 and 98 and mcp-memory-service 21, and the tool's definition is about 100 tokens longer.

**Where hippo is not ahead.** On the 40 questions about the user, right in the small and large store: 0.14.0 31.3 and 26.7, this build 32.0 and 25.7, mcp-memory-service 34.0 and 28.0. Too few to judge, but no sign of a
gain. Haiku sent `also` in all 770 calls, `k` in 4 (138 before) and a namespace in none (89 before): the gain is of the three changes together.
