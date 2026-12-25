# Languages other than English

Does hippo work for somebody who writes to their agent in Chinese, Japanese, Korean, Russian, German, Spanish, Italian, Portuguese or French, with
the models it already has, and with nothing changed for English?

**Status: did not pass** (the prompt hook speaks on too many unrelated prompts). See the end.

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

## The result: not passed

One run on 2026-12-24 with the frozen build of commit 35fdc3d. The blind set (`blind.json`) was generated after that commit. 20 server logs, none
with a non-zero exit or stderr. Material: $2.45, after $1.56 for the development set.

| | CJK | Russian | Latin |
|---|---|---|---|
| 1 `recall` finds the note | 91 to 122 of 180, p < 0.0001: met | 20 to 35 of 60, p = 0.0007: met | 218 to 230 of 300, no loss: met |
| 2 hook, right notes on questions | 14 to 62 of 180, p < 0.0001: met | 9 to 20 of 60, p = 0.017: met | 133 to 79 of 300, 59% kept; right when it speaks 20% to 39%: met |
| 3 hook on unrelated prompts, English today 12 of 120 (10%) | 65 of 360 (18%), up to +13.2 points: **missed** | 27 of 120 (23%), up to +20.3: **missed** | 100 of 600 (17%), up to +11.2: **missed** |
| 4 `extract`, lasting kept; passing kept | 38 of 90; 0 of 90: met | 13 of 30; 0 of 30: met | 71 of 150; 0 of 150: met |

- 5 met. Six English sets: 2,619 saves, 414 `recall` replies (every eighth question), 414 hooks, 39 briefs, the tool list, 5,188 texts through
  `extract` and two `bench` runs, 0 different. Blind English world: every row the same.
- 6 met. 240 and 1,240 notes per language, 30 rounds, on a busy machine: medians of the prompt hook at most 2 ms slower, of `recall` at most 1 ms;
  Chinese, Japanese, Korean and Russian answer faster (`recall` 70 to 19 ms in Chinese), as the reranker is not asked. The index is the same size for
  English and smaller for all others (Chinese, 1,240 notes: 7.8 to 7.3 MB).
- 7 met. 600 questions in 10 languages: 0 different after the upgrade from 0.17.0, 0 different back on 0.17.0.

**Every family misses 3, so by the rule every one is switched off: nothing here ships, and the branch is not to be merged as it stands.** The old build
speaks on 129 of 360 (CJK, nearly all Korean), 120 of 120 (Russian) and 564 of 600 (Latin) unrelated prompts, so the new one is quieter except in
Chinese (8 to 14 of 120) and Japanese (1 to 31 of 120, 26%: weak by the rule's own measure). That is not the bar that was set.

On requests the hook found 20 to 41 of 180 (CJK), 8 to 15 of 60 (Russian) and 95 to 42 of 300 (Latin): the expected loss. Korean alone shows no
certain gain (`recall` 23 to 30 of 60, p = 0.07). Questions in one language about notes in another did not change (EL 75 to 76, 15 to 14, 208 to 207;
LE 122 to 122, 30 to 30, 233 to 235), but the hook now speaks on 13 of 120 unrelated Japanese prompts over English notes, where it spoke on none.

**Why, looked at afterwards.** The cut was picked on 32 unrelated prompts per language and two fields, too few: development gave 7 of 96, 2 of 32 and
22 of 160. In a store of 60 notes, words of asking or of coding in general ("example", "function", "difference") are rare and so count for much. The
same candidates cut elsewhere, on this set, which is now used up and proves nothing (questions right / unrelated prompts spoken on):

| cut | CJK | Russian | Latin |
|---|---|---|---|
| 0.14 | 28% / 12% | 28% / 15% | 26% / 17% |
| 0.155 | 25% / 9% | 20% / 12% | 22% / 13% |
| 0.17 | 21% / 8% | 18% / 9% | 17% / 11% |
| 0.20 | 14% / 4% | 13% / 5% | 13% / 7% |

A second attempt would need a new blind set. What passed without the hook, `recall` and `extract`, could be tried alone under a new rule.

`dev.json` and `blind.json` hold the worlds; both are development material from now on.
