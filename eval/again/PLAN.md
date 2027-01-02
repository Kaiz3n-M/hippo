# A correction said twice: plan

Written and committed before anything was measured. Marks are not moved; one run on the held-out part.

Seen before this was written: one smoke test of `recall --explain` (two invented notes, one prompt: cos 0.74, rr 3.16 for
"please stick to pnpm for installs" against "no, we use pnpm here, not npm"), and a glance at some correction-shaped
messages in `eval/unseen/blind/*/conversations.json`.

## Question

Can hippo-mem, with no model call, notice that a correction was already given in an earlier session, and offer to keep it,
with few enough false offers?

## Material

- `pairs.py`: 60 pairs of one correction in two wordings, and 60 near misses (20 same topic but another rule, 20 one-off
  requests made twice, 20 rules later reversed). Even positions are development, odd positions held out.
- `ordinary.py`: 200 everyday prompts, held out.
- Both were written by the agent that runs this, before any score: **not blind**, and the same hand wrote rules, rewordings
  and ordinary prompts.
- The conversations of `eval/unseen/blind` (used by eval/unseen, first and later studies): **development only**. Ordinary
  traffic for choosing the threshold, and corrections for stage 1.
- `eval/capture*.jsonl` are not used: the capture rules were fitted on them.

## Stage 1: room (release 0.45.0, scratch store, no model call)

For each of the 60 first messages in `SAME`, and for each correction-shaped user message of the conversations (starts with
"no," "no " "nope" "actually" "not quite" "don't " "dont " "stop " "never " "always "): does the prompt hook save it (for
good or for a while)? If not, does the session state keep it for the Stop hook's question?

**Stop mark:** if the prompt hook alone saves 80% or more of the 60, stop (DROP). The agent's own saving and the look back
cannot be measured without model calls; earlier measurements are quoted instead.

## Stage 2: matching

Scorers, all local and already in hippo-mem: potion cosine (`recall --explain`), the reranker's score with the new prompt as
query (same), hippo's fused score (same), and the gte-small sentence encoder's cosine (computed here in numpy from the same
weights; checked against nothing but its own sense, and said so).

Each scorer with and without a filter on what counts as a candidate, for the old and the new message: at most 300 characters,
not ending in "?", and matching
`\b(no|nope|don'?t|do not|never|always|stop|not|instead|we use|use|keep|only|again|actually|please)\b`.

**Development** picks one scorer, filter and threshold: for each scorer and filter, the lowest threshold with at most 1 of
the 30 development near misses offered and at most 0.5% of ordinary conversation prompts offered (every conversation prompt
against the candidates of the earlier conversations of its project; development uses the filter's candidates, or, without a
filter, the correction-shaped messages above, as the stored side). The choice with the most development pairs found wins;
a tie goes to the filter.

Offers on conversation prompts are read by the agent: one that really is the same rule said again is not counted false, and
each such judgment is listed.

**Held out, one run**, with that choice only. The store holds the first messages of all 60 held-out cases (the candidates
among them, if the choice has the filter). An offer is the best stored message at or above the threshold.

| mark | needed |
|---|---|
| M1 false offers on the 200 ordinary prompts | at most 1 |
| M2 held-out near misses offered anything | at most 1 of 30 |
| M3 held-out same pairs offered their own first message | at least 15 of 30 |

BUILD needs all three. Otherwise DROP.

## Stage 3: privacy

Written out, not measured: what would have to be kept, for how long, and how it fits `pause`, `<private>` and the never-save
list.
