# Why needed notes never reach the agent

**The blind test is done and missed its main bar** (31 December 2026: every needed note in view in 85 of 88 tasks against 80, +5.7 points, 95% 0.0 to +12.5, the lower end had to be above 0): the rule stays off by default and gets no third try. [Result](blind/RESULT.md). What follows is the record from before it.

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

## Result on the build (31 December 2026)

**Used material: no blind test, and no session was run.** [built.py](built.py): every recorded `recall` asked again of the built server with its real receipts, [built.json](built.json). The sessions counted are those with
a call above ten notes and a needed note, the same 140 at every size (79 in half 1).

Half 1, which bar 1 is about:

| notes in the store | 700 | 2,000 | 5,000 | 10,000 |
|---|---:|---:|---:|---:|
| off (0.34.0's replies), sessions with every part | 68/79 | 53/79 | 15/79 | 11/79 |
| **on**, sessions with every part | 78/79 | 67/79 | 40/79 | 31/79 |
| the wordings alone, sessions with every part | 74/79 | 57/79 | 26/79 | 14/79 |
| the conversation alone, sessions with every part | 74/79 | 68/79 | 32/79 | 19/79 |
| on, parts lost / won | 2 / 11 | 2 / 20 | 15 / 42 | 20 / 56 |
| the wordings alone, parts lost / won | 2 / 7 | 5 / 11 | 20 / 32 | 23 / 31 |
| the conversation alone, parts lost / won | 0 / 6 | 0 / 19 | 6 / 22 | 1 / 14 |

Both halves:

| notes in the store | 700 | 2,000 | 5,000 | 10,000 |
|---|---:|---:|---:|---:|
| off (0.34.0's replies), sessions with every part | 118/140 | 95/140 | 35/140 | 21/140 |
| **on**, sessions with every part | 135/140 | 121/140 | 80/140 | 57/140 |
| the wordings alone, sessions with every part | 129/140 | 105/140 | 53/140 | 30/140 |
| the conversation alone, sessions with every part | 130/140 | 116/140 | 60/140 | 35/140 |
| on, parts lost / won | 4 / 21 | 4 / 36 | 21 / 73 | 27 / 92 |
| the wordings alone, parts lost / won | 4 / 15 | 10 / 22 | 31 / 54 | 34 / 56 |
| the conversation alone, parts lost / won | 1 / 13 | 1 / 27 | 13 / 37 | 2 / 23 |

| bar | result |
|---|---|
| 1. more at each size, +10 points over the four, range above 0 | **held**: +21.8 points, 95% +16.2 to +28.0 (33 tasks drawn again) |
| 2. parts lost at most a third of those won | **held over the four sizes** (39 lost, 129 won: 30%), **not at 5,000 and 10,000 by themselves** (36% each). The bar did not say which was meant |
| 3. characters at most 3% more | **held**: -1.5 to -0.9%; nothing stored for the task: +1.7% at 700, else fewer |
| 4. the same bytes | **held**: 151 of 151 short replies at each size; switch off, all 243 wide ones too; start and prompt hooks, 224 of 224 outputs at 5,000 notes |
| 5. dataset, sweep, heldout, dev, fresh, stack | **held**: off and on give the same output. Against 0.34.0 two rows of one table of fresh with equal figures swap places, off as well as on |
| 6. at most 10 ms more at 10,000 notes, quiet computer | **held by the final build**: +3.6, +3.2 and +4.3 ms in three runs that began under a load of 4.5 ([below](#bar-6-as-written-the-final-build)). The build before it was not judged: +7.8 to +10.6 |
| 7. each step alone | the wordings +7.6 points (+1.9 to +13.9), the conversation +14.6 (+8.8 to +20.9). Both stay |

**Said plainly: bar 2 holds over the four sizes together and does not hold at 5,000 or at 10,000 notes by themselves. Bar 6 holds for the final build, which was made cheaper after an earlier one had come out on both sides of it.**

**What missed or is weak:**

- **The wordings alone lose a lot:** in half 1 50 parts for 81 won. They put out what stood behind the first three. The conversation alone loses 7 for 61.
- **At 2,000 notes the wordings add nothing to the conversation in half 1** (67 sessions with both, 68 with the conversation alone); over both halves 121 and 116. Their use is in large stores.
- **At 10,000 notes 83 of 140 sessions still lack a part.**
- One thing was changed after a first look: at 5,000 notes the first build took 21 ms more, so the wordings are now read side by side. What it chooses did not change by that.

**Part 1 of [eval/scale](../scale/PLAN.md) again** ([part1.py](part1.py), [part1.json](part1.json)): its 36 tasks, 103 needed parts, queries and hooks. Used material too: the fault was found on sessions with these stores. With the switch
off all 144 rows are those of the first run.

| notes in the store | 700 | 2,000 | 5,000 | 10,000 |
|---|---:|---:|---:|---:|
| parts after 1 `recall`, before | 85 | 74 | 48 | 33 |
| with it on | 93 | 87 | 63 | 47 |
| parts after 2, before | 97 | 91 | 66 | 48 |
| **with it on** | **102** | **99** | **81** | **64** |
| tasks with every part after 2, before (of 36) | 30 | 27 | 9 | 3 |
| **with it on** | **35** | **33** | **21** | **12** |
| notes shown after 2, before | 44 | 43 | 45 | 44 |
| with it on | 43 | 43 | 45 | 44 |

The first message brings what it did (18, 3, 1 and 1 parts): this changes `recall` only. At 10,000 notes two of three tasks still lack a part, and 10,000 stays 37 points under 700 (47 before).

## Merged with 0.35's branch (7af7b55), the build for the blind test

sha256 `f0c3092c3d32ecc22fa18df59dddc2ccc764246cb42f5677a8778ea5045e8bb0`, against a build of 7af7b55 and against the build measured above (`built.py same`, `built.py hooks`).

- **Switch off:** all 1,576 recorded searches over the four sizes give the bytes of 7af7b55, and so do 448 outputs of the start and prompt hooks (at 700 and 5,000 notes).
- **Switch on:** all 1,576 give the bytes of the build measured above. No difference anywhere, so the figures above stand.
- **What a session got at its start counts as seen,** with all notes or with `--newest-notes`, if it was given in full; a long one that was only named does not, nor one that no hook printed once the next message has
  found that out. This was so without a change, and now has a test. With the real hooks on five projects of 44 to 54 notes ([start.py](start.py)): the notes printed in full and those in the receipt are the same ones;
  of 60 searches in sessions with the 8 or 9 newest notes 17 notes were added, none from the start, and 17 seen ones left out and named; in 60 with all notes nothing was added, as there was nothing the session had not had.
- **One case is open:** a compaction in the middle of a turn whose hook fails to print a part. Until the next message that part counts as given, so a note of it can be left out of a reply. It is named there.

## Bar 6 in time and in work

This is the build `f0c3092c…` above; the final one follows below. That build and one of 7af7b55 (`built.py time`), 10,000 notes, 204 wide searches for each in a run, the servers by turns, medians; in brackets the middle half of the differences of a pair.

| run | load before | 7af7b55 | off | on | on less off, ms | on less 7af7b55, ms |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 10.7 | 113 ms | 116 ms | 126 ms | +7.8 (+0.2 to +15.4) | +9.4 |
| 2 | 18.8 | 111 | 113 | 122 | +8.9 (+1.6 to +16.0) | +9.8 |
| 3 | 14.8 | 110 | 110 | 120 | +8.1 (+1.4 to +15.2) | +6.8 |
| **4, all build locks held** | **3.8** | 123 | 125 | 137 | **+10.6** (+0.3 to +20.8) | +11.8 |

Three runs of the last kind were planned; in two hours there was one chance. It is over the bar by 0.6 ms, the earlier ones are under it. **So the bar is neither held nor clearly missed.** A single `recall` keeps six or seven cores busy (740 ms of
CPU in 113 ms), so the timing itself brings the load to 12 and more, and the loads given for the earlier runs are partly its own.

What does not depend on the load: with it on a search takes **229 to 241 million instructions more, 6%** (3,790 without), and 26 to 36 ms more CPU time, 4%. Off, the difference to 7af7b55 is within 14 million, both ways.

## Where the extra work was, and the same replies for less

A profile of the server at 10,000 notes (one thread, 1 ms): nearly all that the switch added was one thing, going over all notes once more for each wording: some 13 ms a search, against 3 for the mean over the
wordings. Encoding the wordings, the conversations and the reply took what they take without it. Now all wordings and their mean are read in one pass, side by side, so a note's vector is looked up and brought to floats once; only the 400
nearest to a wording are sorted; and whether a note reads as an instruction is found once and kept while the note stays (this was the first guess and was a small part: some 35 million instructions).

Before is the build above, after the new one; medians of two runs of 204 searches each, at loads of 14 and more, so for comparing with each other only:

| 10,000 notes | on less off, before | after |
|---|---:|---:|
| ms a search | +7.8 to +10.6 | **+1.9 and +2.9** |
| ms in the first round of a new server | not measured | +1.6 and +4.2 |
| million instructions | +229 to +241 | +121 and +140 |
| ms of CPU time | +26 to +36 | +7 and +17 |

With it off a search is quicker too (97 and 98 ms against 108), partly by the glossary's new lookup, which came with the merge.

**Nothing else changed**, for the final build against one of 0.35.0 (`built.py same`, `built.py hooks`, `start.py same`):

- all 1,576 recorded searches give the same bytes with the switch off as 0.35.0, and off and on the same as the build measured above;
- so do 448 outputs of the start and prompt hooks at 700 and 5,000 notes, and 680 outputs of 80 session starts (27 with all notes, 26 with the newest, 27 with the brief), off and on.

## Bar 6 as written: the final build

sha256 `9b3b8f083ad64665f3aae877f9860ca8b1ce94fe1c24902c70c3221e2ef305d4`, from 39c3f53, merged with 0.35.0 (fde60cd), against a build of 0.35.0. 2026-12-31, 10,000 notes, 204 wide searches for each in a run, all three build locks held;
medians, in brackets the middle half of the differences of a pair. All runs that were made:

| run | load before | 0.35.0 | off | on | on less off, ms | on less 0.35.0, ms | instructions more, million | CPU ms more |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 3.84 | 103 ms | 98 ms | 103 ms | **+3.6** (-2.6 to +10.0) | -0.3 | +139 | +13 |
| 2 | 4.23 | 98 | 94 | 98 | **+3.2** (-1.7 to +8.3) | -0.8 | +133 | +10 |
| 3 | 4.08 | 97 | 92 | 97 | **+4.3** (+0.3 to +7.9) | +0.1 | +142 | +10 |

**Bar 6 is held.** In the first round of a new server it is +2.6, +3.5 and +1.7 ms. With it on a search takes as long as one of 0.35.0; off it is about 4 ms quicker than that. As before the timing itself brings the load to 10 and more.

**One test failed once** in the suite on this commit (991 passed): `many_are_given_in_parts_and_all_or_none`, a session start that printed nothing. The fault was in the tests: another test used the same folder and
deleted it meanwhile, so the hook found an empty store. Every test there has a folder of its own now; the program is not changed by it.

## On 0.36.0

Merged with 0.36.0 and with the switch off, all 1,576 recorded searches (700 to 10,000 notes) and 448 outputs of the start and prompt hooks (700 and 5,000 notes) are the bytes of a build of 0.36.0. Bar 6 was not measured again.

## Files

[dump.patch](dump.patch): every signal for every note, for development only, not in `src`. [replay.py](replay.py): the stores and the replays. [causes.py](causes.py), [ways.py](ways.py), [phrases.py](phrases.py), [choose.py](choose.py): the counts.
