# A sentence encoder for the wider reply

When an agent calls `recall` it gets what matches and then what is close
([`eval/ask2`](../ask2/README.md)). In large stores the memory that answers is
often not among the close ones, and re-mixing the scores there are did not help.
Would a small contextual sentence encoder? An earlier
study used one to decide between an answer
and silence, and it answered questions it should not have. Here it decides
nothing of the kind: what matches is as it is, hooks and the session brief are as
they are, and the encoder may only choose and order the close lines.

## The rule, written before anything was measured

**Data.** Sets A (`eval/closest/blind.json`) and B (`eval/ask/setB.json`), 320
answerable questions and 200 others, both used up as blind sets. Stores of 160,
1,160 and 5,160 memories, made by `eval/ask2/mix.py` from `eval/ask/fill.jsonl`.
Baseline: the frozen second version, commit `f1e6fed`, through its real server.
"Held" means that the expected memory's text is in the reply.

**Replay.** Offline and in Python. It counts only if, with today's ordering, it
gives the held figures of the real server within 2 of 320 in every store.

**Tuning.** One setting for all store sizes. Five folds, with questions on one
memory in the same fold; encoder, text encoded, way of use and the at most two
numbers are all chosen on four folds (most held over the three stores) and
counted on the fifth; mean of 20 random divisions into folds.

**Worth building** only if all of these hold for that cross-validated figure:

1. At least 15 more of 320 held at 1,160 **and** at least 15 more at 5,160, each
   with at least twice as many gained as lost.
2. At 160 memories at most 2 fewer held.
3. The same token budgets (350 when nothing matches, 60 beside a match), and on
   average no more than 3% more tokens a reply, on answerable and on
   unanswerable questions alike.
4. The gain is not the filler's doing. The filler names its owner in every text,
   which the sets' memories often don't. So the chosen setting is also counted
   with sets A and B as each other's distractors, and with 1,000 and 5,000
   distractors that name nobody (LoCoMo turns without the speaker's name). It
   may lose nothing in the first, and must gain at least 8 in each of the others.
5. LoCoMo, run once with the setting chosen on everything: the share of
   answerable questions with evidence in the reply is no lower than today.
6. At most 100 MB more to download, a licence that is clearly permissive for the
   weights, and at most 15 ms more for a warm `recall` (median, 4 threads).

If one fails, the recommendation is not to build it. No Rust is written here
either way.
