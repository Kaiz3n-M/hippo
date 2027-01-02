# A correction said twice: do not build it

[Plan](PLAN.md), committed before any figure. One held-out run, release 0.45.0, no model call. Pairs and ordinary
prompts are the agent's own: **not blind**.

## Stage 1: there is room

| corrections | prompt hook saved | not saved, kept for the Stop question | neither |
|---|---:|---:|---:|
| 60 written (first of each pair) | 8 | 17 | 35 |
| 22 correction-shaped messages of the written conversations | 2 | 13 | 7 |

The stop mark (80% saved by the hook) is not reached, so stage 2 ran. This leaves out what catches most in real use:
the agent saving by itself and the look back, which need a model. Earlier measurements with one: 19 of 28 lasting
instructions stored ([eval/tell](../tell/README.md), 0.16), and 86% of later questions right against 33%
([eval/save](../save/README.md)). The room for a second-time offer is therefore much smaller than the table shows.

## Stage 2: the models can't tell

Development chose the reranker with the word filter, threshold 4.11 (found 2 of 30). All scorers, with and without the
filter, found 0 to 2 of 30 at the limits ([choice.json](choice.json)).

Held out:

| mark | needed | found | |
|---|---|---|---|
| M1 false offers, 200 ordinary prompts | at most 1 | 0 | met |
| M2 near misses offered | at most 1 of 30 | 1 (a one-off) | met |
| M3 same rule found | at least 15 of 30 | **1** | **missed** |

- found (4.67): "actually we never squash, we rebase and merge", later "don't squash my commits, keep them and rebase"
- missed (-9.06): "don't reformat files you didn't change", later "your diff is full of whitespace changes in untouched
  files, only format what you edit"
- false offer (5.30, above the found one): "no, keep the old name", later "actually keep the previous name"

The filter drops one or both wordings of 26 of the 60 pairs; on the held-out half 12 of 30 second wordings never reach a
scorer. The filter is not the main cause: in development, without it the same rule was found 0 or 1 times of 30 at the limits. The plan says the gte-small figures are unchecked: they were checked, cosine 0.9999 against the vectors hippo-mem stores.

Not part of the plan, development only ([diag.py](diag.py)): to find 15 of 30 without the filter, the best scorer
(gte-small) offers something on 18 of 30 near misses and 4 of 399 ordinary prompts; the reranker on 22 and 11. A rule and
its reversal, or its neighbour, are about the same thing, which is what these models score.

## Stage 3: privacy

To notice the second time, something of the first must be kept across sessions: the sentence (needed to show "you said
this on 12 March"), or its vector, which is no less private (it is derived from the text and matches it) and cannot be
shown. Today the session state keeps at most three such sentences of 100 characters, removed once the question was sent
or after a week. This would keep them for months, from users who did not ask for anything to be kept, including what the
agent judged not worth saving. It would have to obey what saving obeys: nothing while paused, no `<private>` part, no
message naming a never-save word (also one added later, so a purge), secrets masked, `forget` reaching this store too, and
a limit on age and count. The other way is to keep nothing and read Claude Code's transcripts when a correction comes,
as `hippo-mem sessions` does only when asked to; that breaks "no hook reads or indexes a transcript". With 1 of 30 found,
neither has a reason.

## Judged by the agent, and not checked

- One ordinary development offer was read and counted false: the same "lint is red again, unused import in tower.py" sent
  twice, a one-off. No offer was counted as true, so there is no `judged.json`.
- The conversations are written material with few real repeats; the ordinary prompts are short and clean.
- Not tried: the two further encoders (mpnet, mdbr-leaf), a fitted classifier, a model reading the pair, languages other
  than English, real sessions, how often people really repeat a correction.
