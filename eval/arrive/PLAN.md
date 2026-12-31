# Why needed notes never reach the agent

No model was called. The queries are those that agents sent to `recall` in finished sessions (eval/models, eval/heading, the pilot, eval/scale), asked again of
eval/scale's stores of 700 to 10,000 notes: 685 real ones and made fillers. **All of it is used material: it can choose a rule, not prove one.**

## The fault: a wide `recall` does not use `also`

eval/scale put 6 of its 8 missing parts down to the mean over `query` and `also`. The replies say otherwise. In all 24 calls of those 7 sessions, 23 of them wide, something cleared
the threshold, and then `recall` with `k` above 10 returns the notes in **the reranker's order for `query` alone** (`mcp::reply_and_ended`, the early return with
`k`). 64 of the 68 wide calls of the 20 sessions gave exactly that order, 2 nearly. The mean, which short replies use, had no part in it: by the mean
5 of the 8 parts would have been within the length asked for in at least one call (places 1, 4, 9, 22 and 24). Agents write two to four other wordings with nearly
every wide call, and they are thrown away.

**The second pattern: the rest of a conversation.** 685 notes, 44 missing parts in four sets of sessions: from the conversation of the missing note 3 or more
notes had reached the session at 35, 2 at 5, 1 at 4. In eval/scale's sessions 2 to 5 had, at all 8. Nothing brings the others along in `recall`; only the prompt hook does that.

## What was measured before

- [eval/also](../also/README.md): eight ways to combine the wordings (mean, best, halves, scaled or not) found 576 to 582 of 639 expected memories; the mean was taken as
  the plainest, not as the better. The store had 1,320 memories, the reply 10, the question one answer. No larger store, no wide reply, no round robin or rank fusion of the wordings.
- [eval/fusion](../fusion/README.md) is about the encoder in the score, not about wordings.
- [eval/unseen](../unseen/PLAN.md): the rest of the conversation once the code was read failed blind. There it was added to the text and hung on what the hook had shown. Here it takes
  the place of the last notes in a reply the agent asked for.

## Ways compared, at equal length ([phrases.py](phrases.py), [choose.py](choose.py))

Sessions in which every needed part came, by the replies with more than 10 notes; in brackets parts lost and won against today. `+ talk`: up to 3 unseen notes of the conversation
that has most notes in the reply, if it has 3 or more; they take the place of notes the session has seen, then of the last ones, never of the first 5.

| | 700 | 2,000 | 5,000 | 10,000 |
|---|---:|---:|---:|---:|
| today | 136 of 170 | 99 of 159 | 36 of 152 | 22 of 151 |
| mean, first 3 stay | 142 (-13 +18) | 99 (-31 +28) | 44 (-52 +59) | 22 (-61 +62) |
| best wording, first 3 stay | 142 (-14 +21) | 94 (-40 +31) | 33 (-70 +63) | 20 (-59 +60) |
| each wording in turn, first 3 stay | 137 (-20 +19) | 84 (-56 +32) | 39 (-68 +68) | 31 (-52 +87) |
| rank fusion of the wordings, first 3 stay | 146 (-12 +21) | 107 (-28 +33) | 54 (-42 +70) | 34 (-44 +85) |
| **today's order and each wording, rank fusion (1 / (10 + rank))** | **149 (-4 +18)** | **112 (-11 +28)** | **58 (-21 +59)** | **32 (-29 +66)** |
| today + talk | 154 (-7 +25) | 118 (-22 +45) | 62 (-26 +54) | 36 (-11 +37) |
| **that fusion, first 3 stay, + talk** | **165 (-4 +35)** | **134 (-9 +55)** | **85 (-20 +90)** | **64 (-27 +111)** |

- **Halves of the projects:** fusion with 10 is the best without the conversation on either half. With it, one half takes 10 and the other 5; the choice of one half
  gains on the other at every size.
- **The 20 sessions of eval/scale:** 51 of 59 parts, all in 13 sessions; fusion 54 and 15; the conversation's own 56 and 17; **both 58 and 19**.
- **Length:** within 2% a call, and within 4% at questions that nothing answers. A wide reply is always filled to `k`, so there the noise is as before: other notes, not more.
- **The best wording and round robin, the first candidates, lose about as many parts as they win.**
- **Short replies (`k` up to 10 or none) stay as they are.** Fusion there wins little at 700 (57 to 56 of 69), more at 5,000 (20 to 28 of 90); the conversation's own notes lose parts there,
  as there are only 5 places to give.
- **Longer replies:** 10 more notes by the encoders bring 87 instead of 72 of 103 parts (eval/models' third part at 5,000) for 43% more characters; the conversation's own, added, 81 for 6%.
- **Notes seen before** are 29% of what wide replies hold. Other notes in their place: 51 to 56 of 59 parts in eval/scale at 5,000, nothing at 700.

**Not to be read from this:** that a session goes better. The queries stay as they were, while an agent that gets other notes asks other things. Many sessions are repeats of a task. The queries of
the older sessions were written against small stores. At 2,000 and more, most notes are templates, 4.8 copies a fact; at 700 there are 15 of them, and the gain is there too. A conversation here has
one to three subjects, which flatters the second part. `today` and the ways are reckoned from dumps, not built; time was not measured.

## The rule

Only for `recall` with `k` above 10, with `also` or without, where the encoders are there and the reply is neither a timeline nor about a window of time.

1. The places: rank fusion, 1 / (10 + rank), of today's reply and of the encoders' order for `query` and for each wording by itself. The first 3 of today's stay first.
2. If 3 or more notes of the reply come from one conversation, up to 3 others of the one that has most, the nearest to the question first, take the places of notes the session has already been given, then of the last
   ones; never of the first 5. Not from the running conversation; hidden, personal, ended notes and instructions stay out as elsewhere.
3. As many notes and as much room as today. Whether anything matches at all is decided as today. Replies of up to 10 notes, the hooks, and stores without conversations (step 2) do not change by a byte.
4. Behind a switch, off.

## Bars for the build, on this used material; committed before it is built

| | bar |
|---|---|
| 1. half 1 of the projects, wide calls, 700 / 2,000 / 5,000 / 10,000 | sessions with every part: more at each size, and at least +10 points over the four; the lower end of the 95% range (tasks drawn again) above 0 |
| 2. parts lost there | at most a third of those won |
| 3. characters of a reply | at most 3% more at each size, also where nothing is stored |
| 4. short replies, hooks, switch off | the same bytes |
| 5. dataset, sweep, heldout, dev, fresh, stack | none worse |
| 6. time of a wide `recall` at 10,000 notes, quiet computer | at most 10 ms more at the median |
| 7. each step alone | reported; a step that adds nothing to the other goes |

Then a blind test with new conversations of several subjects, notes that are no templates, and agents: only that can make it the default. Near copies giving way to one are a study of their own (not begun);
values that differ must never be folded together.

## Fixed before the build is measured

- **The constant is 10.** Without the conversation step it was the best on either half. With it the halves differ: 5 won more on one, and lost more there too (45 parts against 39 over the four sizes; 17 and 17
  on the other). A smaller constant gives the first places of one wording more weight, so a single odd wording can push out what the others agree on. Of two that do as well, the one that loses less.
- **Where nothing clears the threshold a wide reply stays as it is.** Its order is already the mean over all wordings; 2 of the 68 calls were of this kind. The counts above changed these too, so the build may do a
  little less than they say.
- **What the session has seen** is read from hippo-mem's receipts (`hippo-mem last`): notes shown whole to this session since it started or was last compacted. Without the hooks, or with two sessions of the project
  at once, nothing counts as seen, and only the last notes give way. Those left out because they were seen are named in the reply, as the record can be wrong: a subagent's `recall` looks like the session's own.
- **Three things the build does otherwise than the counts above**, written before it is measured: the notes that the added ones belong to never give way to them, as they are read beside each other; an added note is at
  most 600 characters, as in the prompt hook; and nothing of a conversation is added where the caller sets a `budget`.
- **Each step can be turned on alone** (bar 7).

## Files

[dump.patch](dump.patch): every signal for every note, for development only, not in `src`. [replay.py](replay.py): the stores and the replays. [causes.py](causes.py), [ways.py](ways.py), [phrases.py](phrases.py), [choose.py](choose.py): the counts.
