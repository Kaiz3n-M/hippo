# Languages other than English

Does hippo work for somebody who writes to their agent in Chinese, Japanese, Korean, Russian, German, Spanish, Italian, Portuguese or French, with
the models it already has, and with nothing changed for English?

All material here is written by a model (Sonnet 5.6). **No native speaker has checked it.** The word lists and phrases in `src/lang.rs` and
`src/heard.rs` were not checked by one either.

## What was wrong (development worlds, 48 notes per language, build next-0.18 at c8f897a)

| | en | zh | ja | ko | de | es | it | pt | fr | ru |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `recall` by the server finds the note, of 48 | 48 | 30 | 31 | 20 | 36 | 41 | 36 | 40 | 39 | 18 |
| prompt hook, question, of 48 | 29 | 2 | 0 | 7 | 25 | 25 | 17 | 18 | 24 | 6 |
| prompt hook speaks on an unrelated prompt, of 32 | 4 | 6 | 0 | 32 | 30 | 28 | 26 | 30 | 27 | 32 |
| `extract` keeps a lasting statement, of 16 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

- The hook wants three words, and counted them by spaces: a Chinese or Japanese prompt is one word.
- Words were split at spaces and stemmed as English, so Chinese and Japanese had no words to match, and "der" or "для" counted as rare ones.
- The reranker reads English. To it, any two texts in another language are about each other, so the hook spoke on nearly every prompt.
- "My" and "I" were known in English only, so personal notes were held back; the capture rules were English only.

## What changed

- `src/lang.rs` tells the language by its script or function words. An English text gets `None`, and everything as before.
- Chinese, Japanese and Korean runs become pairs of characters; other languages get their own stemmer and stop words.
- Chinese, Japanese, Korean, Russian: the share of a question's words in a note decides, not the reranker.
- German, Spanish, Italian, Portuguese, French: ranked as before; the prompt hook stays silent unless a note it would show shares enough words.
- `src/heard.rs`: capture by fixed phrases, kept in the user's own words.
- The index snapshot names the version of these rules, so older ones are rebuilt.

## The rule, fixed before the blind set exists

Old = next-0.18 at c8f897a. New = the frozen build, SHA-256 `522abdeecae5595c347083c430d7a255e8601309e15a13aeeaea3d06803ef03d` (macOS arm64, `cargo build --release`).

**Blind set.** `blind-fields.json`: 3 fields unlike the development ones, 20 notes each, so 60 questions, 60 requests, 120 unrelated prompts, 30
lasting and 30 passing messages per language, in 10 languages. Written by Sonnet 5.6, told nothing of a memory tool, by `gen.py`. Run once by
`run.py`, judged by `score.py`. If a run dies for a reason outside hippo it is started again and that is recorded; nothing is changed in between.

**Families.** CJK (zh, ja, ko: 180 questions, 360 unrelated prompts), Russian (60, 120), Latin (de, es, it, pt, fr: 300, 600). Tests are the exact
McNemar test, one-sided at 0.05, paired by question. Questions of one language share a world, so p-values are somewhat too small.

1. **Recall.** The server's `recall`, same language. CJK and Russian: more right notes, p < 0.05, and at least 8 points more. Latin: no gain is
   claimed; it must not lose more than 5 points, nor significantly.
2. **Prompt hook, questions.** CJK and Russian: more right notes, p < 0.05. Latin: the hook speaks less by design. Of the times it speaks (questions,
   requests and unrelated prompts together) the share with the right note must be at least 1.3 times the old one, and it must keep at least half
   of the old right notes on questions. On requests it is expected to lose most of them (development: 72 to 16 of 240); this has no bar and must be
   reported beside the gain.
3. **Silence.** The rate of unrelated prompts at which the hook speaks, less that of English today: the upper end of the one-sided 95% interval
   (Newcombe) under 10 points, per family. The plain rates are reported too.
4. **Capture.** Per family: at least 25% of lasting messages kept, more than before with p < 0.05, and at most 10% of passing ones.
5. **English is the same.** Every byte: server replies, tool list, hooks, brief, `extract` and `hippo bench` on the development sets (`same.py`), and
   every row of the blind English world. One difference fails the rule.
6. **Cost.** `cost.py`, medians, builds by turns: prompt hook and `recall` at most 10% or 10 ms slower, whichever is more, in every language; index
   snapshot the same size for English and at most 1.5 times for any other.
7. **Upgrade and back.** `upgrade.py`: a store of 0.17.0 gives the new build's own answers after the upgrade, and 0.17.0 opens it again with its
   answers from before. No server ends with a non-zero status or writes to stderr in any run.

**If only some pass.** 5, 6 and 7 fail the whole change. 1 to 4 are judged per family: a family that misses any of 1 to 3 is switched off (`lang::of`
returns `None` for it, which is the old behaviour) and named as not supported; one that misses only 4 keeps the rest and loses its capture rules.
Inside a family that passes, a single language is still named as weak when its recall falls, or it speaks on more than 25% of unrelated prompts.
Questions in one language about notes in another are measured and reported; nothing is claimed for them. No bar moves after the set is seen.
