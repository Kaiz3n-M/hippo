# The user's own memories in a project

In a project, `recall` shows at most three of the user's own (`global`) memories among the close ones, and up to 0.15.1 only when the question speaks of the user ("my editor") or one of them is closer to it than
every memory of the project by 0.04 (cosine). Agents rewrite "what do I take in my coffee?" as "coffee order", so the right memory was often held back.

**Tried** on sets F, G and H, all used before (120 questions about the user, 840 about projects, 450 of H that nothing stored answers), with calls Haiku 5.5 had written: letting them in from 0.02 or 0 ahead, or up to
0.02 behind; always; a fixed place in the reply; one or two instead of three; and reading the other wordings for "my" too. In how many replies the expected memory is:

| | F small | G small | H small | F large | G large | H large | projects', H small / large | personal ones beside H's unanswerable, small / large |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.04 ahead (0.15.1) | 36 | 37 | 33 | 31 | 36 | 27 | 276 / 257 of 280 | 0.20 / 0.10 |
| 0 ahead | 40 | 40 | 37 | 35 | 40 | 32 | 276 / 257 | 0.70 / 0.14 |
| **0.02 behind** | 40 | 40 | 38 | 38 | 40 | 36 | 276 / 256 | 1.38 / 0.30 |
| always | 40 | 40 | 38 | 39 | 40 | 36 | 275 / 256 | 2.07 / 0.51 |

of 40 each. **Read** by Haiku 5.5, once, with further calls allowed, on set H where a reply differs, judged by Sonnet 5.5 without hand labels; 0.04 ahead, then 0.02 behind:

| | small: right | wrong | large: right | wrong |
|---|---|---|---|---|
| about the user | 14 → 20 of 21 | 1 → 0 | 4 → 13 of 15 | 2 → 0 |
| about the project | 26 → 24 of 31 | 0 → 1 | 13 → 13 of 16 | 0 → 0 |
| nothing stored answers | 230 → 232 of 233 | 3 → 1 | 70 → 70 of 71 | 1 → 1 |

Picked on these questions, so they are no proof; the test is [eval/next16](../next16/BLIND.md). It rests on the encoders' scale: other encoders need another margin.
