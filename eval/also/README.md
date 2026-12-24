# Other wordings, sent by whoever asks

With 1,000 unrelated memories 0.14.0 missed the expected memory of 39 of set G's 320 answerable questions, nearly all for want of a shared word: "taking plastic payments"
for *card reader*, "the flue" for *chimney*. The agent that calls `recall` is a language model and knows the synonyms. So `recall` takes `also`, two to four other wordings, and orders
what is close by the mean score over the question and all of them. No model is added, and no further call.

## On used-up data (sets F and G), 2026-12-23

**1. Wordings by Haiku 5.5 from the question and the project's name; the question as the user put it.** With 1,000 more, 639 answerable questions: the expected memory in 540 replies without, 578 with
(+41, -3). Eight ways to combine the scores (mean, maximum, halves, with or without scaling per wording) held 576 to 582: the plain mean was taken. The example then in the prompt was nearly one of set G's
questions, which is left out here; the example now in the tool is from neither set.

**2. As agents ask.** That overstates it, because an agent rewords the question anyway. Here a model reads the real definition and writes the whole call.

| calls by | store | answerable | 0.14.0 | with `also` | |
|---|---|---:|---:|---:|---|
| Haiku 5.5 | alone | 640 | 613 | 621 | +20 -12, p = 0.22 |
| | with 1,000 | 640 | 530 | **564** | +60 -26, p = 0.0003 |
| Sonnet 5.6 | alone | 217 | 215 | 216 | +2 -1 |
| | with 1,000 | 217 | 199 | 203 | +10 -6, p = 0.45: not shown |

**3. What else such calls showed.** Haiku sent `k: 10`, which is the default, in a quarter of its calls, and hippo then left out what is close by meaning. A `k` up to 10 is now only a limit. It named the
project it was in in 9% of calls (19% with an earlier wording of the definition), which left out the user's own memories; that name now searches as usual, and so does one that holds nothing, with a line
saying so. The table is from before the change to names. Our tests until now sent only the user's words, and could not see either.
