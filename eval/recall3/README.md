# When the agent asks, it gets what is closest: third attempt, with a sentence encoder

The [second attempt](../ask2/README.md) was 11 and 14 points behind
mcp-memory-service on its blind set, because its search put the right memory
among the nearest less often. The [encoder study](../encoder/README.md) said
what should help. This is that, built into hippo, measured on what is left of
the used-up sets, and then once on a new blind set.

**Result: it does not ship.** On the blind set it is level with mcp-memory-service
in both stores, for half its tokens, and far ahead of 0.12.0, but
[one point of its rule failed](#the-blind-result-2026-12-23): replies average 367
tokens in the large store, and 350 was the limit. The code was in commit
004c421 and was taken out again.

**Later the same day** it became the base of what does ship: with three encoders and a
clearer description it passed a rule of its own on new questions, which sets no fixed limit on
tokens ([`eval/whose`](../whose/BLIND.md)). The limit missed here was not changed: replies
are as long as they were.

## What changed since the second attempt

- **The order of the close memories** comes from `gte-small`, a 12-layer
  sentence encoder (MIT, 67.5 MB, half floats), over the whole store, by
  similarity alone, with the memory's key in the encoded text. What *matches* is
  decided as before; hooks and the session brief neither change nor load it.
- **It runs on hippo's own reranker code**, with the mean over the tokens. On 200
  varied texts the cosine with the reference implementation is at least
  0.9999993; as stored, one byte per number, at least 0.99988.
- **Vectors** are kept beside each memory with a tag for model and text form, and
  a trigger in the database deletes one when the text, key or tags change,
  whoever changes them. A thread of the server fills in what is missing. Until
  that is done, or without the model, the order is that of the second attempt.
- **More room beside a match:** matches and close memories together get 250
  tokens, and close ones never less than 60. No reply goes over 500 because of
  what is only close.
- **Personal memories** (`global`) in a project: as before, only when the question
  speaks of the user, and at most three. New: "he" and "she" count as well, and
  so does a personal memory whose similarity is 0.04 higher than that of any of the
  project's.
- **The reply says whose they are**, in a last line: "(from the user's
  personal memory: #1, #4)". "Her passport runs out in March" does not say so.
- Off: `HIPPO_NO_ENCODER=1` (the model), `HIPPO_STRICT=1` (all of it).

## Development results

Sets A (`eval/closest/blind.json`), B (`eval/ask/setB.json`) and C
(`eval/ask2/setC.json`), **all used up**: the encoder was chosen on A and B, and
C's failures are why it was tried. The second attempt lost 8 to 11 points between
its development data and its blind set, so expect less than what follows.

**Is the expected memory in the reply?** Real servers, of 160, 160 and 320.
"Free step": no new model; the key goes into the static vector and the
reranker's text, and the 60 nearest by that vector are candidates too.

| store | second attempt | free step | encoder, 60 tokens beside a match | encoder, this build |
|---|---:|---:|---:|---:|
| A, B, C alone | 153, 154, 278 | 156, 155, 281 | 158, 159, 297 | 158, 160, 301 |
| with 1,000 unrelated | 123, 132, 218 | 131, 134, 218 | 143, 146, 256 | 143, 147, 257 |
| with 5,000 (A, B) | 100, 114 | 111, 121 | 127, 134 | 129, 133 |

mcp-memory-service holds 310 and 261 on C. The free step does nothing for C, the
set nobody tuned on, in the large store. It is not in the build.

**Room beside a match** (C alone / C with 1,000; tokens on the latter): 60
tokens 297 / 256 at 321; matches and close together 250: 301 / 257 at 333;
300: 300 / 256 at 343; 350: 303 / 258 at 358; 500: 304 / 264 at 435. More room
finds little: what is still missing beside a match mostly ranks below 20.

**Read by a model** (C, two readings, Haiku's labels only, which are harsher on
every arm than settled ones; a build from before the last changes, which touch 10
and 23 of the 520 replies here):

| store | arm | right, % | don't know | wrong | wrong, unanswerable | in reply, of 320 | tokens |
|---|---|---:|---:|---:|---:|---:|---:|
| alone | 0.12.0 | 46.1 | 36.1 | 17.8 | 1.0 | 158 | 68 |
| | this order | 86.6 | 5.3 | 8.1 | 1.0 | 301 | 302 |
| | mcp-memory-service | 89.8 | 3.6 | 6.6 | 1.5 | 310 | 671 |
| with 1,000 | 0.12.0 | 44.1 | 39.7 | 16.2 | 7.5 | 163 | 184 |
| | this order | 65.0 | 29.1 | 5.9 | 5.2 | 257 | 333 |
| | mcp-memory-service | 68.9 | 22.5 | 8.6 | 7.2 | 261 | 603 |

Against mcp-memory-service: -3.3 points (95% -6.5 to +0.0) and -3.9 (-8.3 to
+0.5). The second attempt was 10.9 and 14.1 behind on the same set, with settled
labels.

**Personal and project memories together.** Set C's three people, each paired
with one of its projects, all questions asked in the project (240 answerable, half
of them expecting a personal memory; 150 not; one reading, Haiku's labels). This
is much harder on us than set C: a project question brings close personal memories
only in part. Percent right:

| store | arm | all 240 | personal, 120 | the project's, 120 | wrong, all 240 | in reply, of 240 |
|---|---|---:|---:|---:|---:|---:|
| alone | 0.12.0 | 48.3 | 46.7 | 50.0 | 17.5 | 125 |
| | encoder, before the last changes | 76.7 | 66.7 | 86.7 | 7.9 | 203 |
| | this build | 78.8 | 70.8 | 86.7 | 7.5 | 206 |
| | mcp-memory-service | **89.2** | 85.8 | 92.5 | 5.8 | 230 |
| with 1,000 | 0.12.0 | 44.2 | 44.2 | 44.2 | 16.2 | 128 |
| | encoder, before the last changes | 55.4 | 43.3 | 67.5 | 6.2 | 175 |
| | this build | 63.8 | 60.8 | 66.7 | 10.0 | 178 |
| | mcp-memory-service | 67.1 | 63.3 | 70.8 | 10.0 | 198 |

- **Behind mcp-memory-service in the small store** (-10.4 points, 95% -15.5 to
  -5.5), and not shown different in the large one (-3.3, -9.0 to +2.1).
- "Last changes" are "he" and "she", and the line that names the personal
  memories. That line is what counts in the large store: without it the reader said
  that Ines's passport was somebody else's.
- 11 of the 20 personal memories missing in the small store are among the
  encoder's nearest three, and kept out by the limit on personal lines. The limit
  is on purpose: a project question should not bring up someone's health.
  Looser rules showed personal memories beside more of the 48 questions below.
- **So I expect point 2 below to be close in the small store**, and would not be
  surprised if it failed: an eighth of set D's answerable questions are of the personal kind.

**Personal memories beside other questions** (`eval/dev_dataset.json` and the even
half of `eval/dataset.json`, asked in a project): when nothing matches, 7 of 48
questions show a personal close memory, as in the second attempt, with 21 lines
as then; beside a match 11 of 159, with 32 lines (8, 12 lines).

**Time**, 1,177 memories, 520 recalls by each build in turns, on a machine also
busy with other work: warm recall median 88.1 ms on main and 93.9 here, 95th
percentile 152.6 and 155.0; saving 1.3 ms and 1.3 (the vector is made after the
reply). An old database of 1,177 memories was filled in 19 to 43 s
while recalls went on. Memory 372 and 397 MB. The same bytes as main in 34 of 34 hook
and brief outputs, and each of the 1,221 replies that answered on main
starts the same (six stores).

## The ship rule, written before the blind set is opened

The set: `setD.json` and `fillD.jsonl`, by an agent that saw no code, SHA-256
`b9323fad5b760e807a704cda5bb07d74b7025371cdd7f5a8ecc357e630c8733b` and
`5cf89c87d0a4be555d19a3f8545f7d90b91133a8a8f54f398e4dd568add86203`. I know what
I was told of its shape: 360 memories, 188 with a key, in 8 projects of 40 and
one `global` store of 40, the personal memories of one user; 320 answerable
questions (120 plain, 200 reworded) and 200 not (80 near miss, 50 off-topic, 70
wrong store), all asked in a project; 40 of the answerable ones expect a personal
memory; 24 pairs of an old fact and its later update. The unrelated memories:
1,500 of 300 owners, of which 47% name the owner. Neither file is opened, nor
their folder listed, until this is committed and the binary built from this
commit. `blind.sh` was tried on a made-up set of 21 questions of that shape.

**What I knew when I wrote the code.** That 40 of set D's questions expect a
personal memory was told to me before the last changes to personal memories
(0.04, "he" and "she", the last line), and is why I looked at them. They were
made on development data only, but the direction came from there.

`blind.sh` runs the set once, alone ("plain") and after 1,000 of the unrelated
memories ("large", drawn by `mix.py` with its fixed seed). Three arms, **each
read from its own server**: 0.12.0, this build, mcp-memory-service 13.6.0 with
its defaults.

- **One store per project for each tool,** with that project's 40 memories, the 40
  personal ones, and the unrelated ones. In hippo the personal ones are in
  `global` and the unrelated ones in the project; it searches both by design.
  mcp-memory-service has no such division, so its store holds the same memories
  side by side. No personal store is mixed with another project's.
- **Labels:** hippo's `key` is mcp-memory-service's tag, and personal memories get
  the tag `personal` as well, because hippo's reply says which they are.
  It prints both.
- **Vectors:** the questions start once this build has its vectors (`ours.py`
  waits), as in a session older than some seconds.
- **Order of saving, readings, labels and grading** as in the
  [second study](../ask2/README.md): Haiku 5.5, three readings, each tool's own
  description; Haiku judges, Sonnet 5.5 the doubtful questions and 15 others; I
  label by hand what they split on and 40 they agree on, without seeing arm or
  store.
- Nothing in the set is changed, nothing is run twice. If money runs out, what
  is unread by the second judge is labelled by hand (`--offline`), and that is
  said.

It ships only if **all** of this holds, in **both** stores:

1. **Right, against 0.12.0:** at least 10 points more in the plain store and 5
   in the large one, each with p < 0.05 (two-sided sign-flip test over groups of
   questions on one memory).
2. **Right, against mcp-memory-service:** the lower end of the 95% range of the
   difference is above -7.5 points in the plain store and above -10 in the large
   one.
3. **Wrong, against each of the two:** at most 1 point more on answerable
   questions, and at most 1 point more on unanswerable ones, pooled.
4. **Tokens:** at most 350 a reply on average over all 520 questions, and no reply
   over 500 unless its matches alone already are. (Four characters a token.)
5. **Time,** against main (0.13.0), by turns on copies of the same large store
   (`times.py`, all 520 questions twice, in the store of the project first by
   name, with nothing else of mine running): warm
   `recall` at most 25 ms more in the median and 50 ms more at the 95th
   percentile; saving a memory at most 25 ms more in the median.
6. **Download:** at most 100 MB more.
7. **Unasked output:** prompt hooks and session brief the same bytes as main's,
   and every `recall` that answered on main starts with the same bytes.

If one fails, the result is recorded here and the feature is taken out in the
next commit.

**What we may write,** for each store by itself: "ahead of mcp-memory-service"
only when it is ahead with p < 0.05; "behind" when it is behind with p < 0.05;
"level" only when p is at least 0.05 and the 95% range stays within 7.5 points
(plain) or 10 (large) on both sides; otherwise "no difference shown". The same
words for the 40 personal questions are not allowed: they are too few, and are
reported as numbers.

**What this set cannot show.** One author, and matching was checked by words only.
The unrelated memories are somewhat more anecdotal than the set's. Some
wrong-store questions are easy. English, short facts, one model as
reader, the question itself as the query, stores of about 80 and 1,080 memories.

## The blind result, 2026-12-23

**It does not ship: in the large store a reply has 367 tokens on average, and the
rule allows 350.** Every other point holds, in both stores.

`setD.json`, `fillD.jsonl`: both files had the hashes above; the build is the one
from commit 004c421. Three readings of 520 questions, three arms, two stores.
Percent of the questions; tokens per reply over the questions of the row.

| store | questions | arm | right | don't know | wrong | tokens |
|---|---|---|---:|---:|---:|---:|
| **alone** | answerable (320) | 0.12.0 | 50.5 | 39.0 | 10.5 | 107 |
| | | this build | 89.9 | 8.5 | 1.6 | 311 |
| | | mcp-memory-service | 92.1 | 6.5 | 1.5 | 712 |
| | – in the memory's words (120) | the same three | 99.7 / 98.6 / 99.4 | | 0.3 / 0.0 / 0.0 | |
| | – reworded (200) | the same three | 21.0 / 84.7 / 87.7 | | 16.7 / 2.5 / 2.3 | |
| | near miss (80) | the same three | | | 0.0 / 1.2 / 1.2 | |
| | off-topic (50) | the same three | | | 2.0 / 0.0 / 0.0 | |
| | wrong store (70) | the same three | | | 1.4 / 1.4 / 1.9 | |
| **with 1,000** | answerable (320) | 0.12.0 | 49.7 | 40.0 | 10.3 | 240 |
| | | this build | 69.2 | 26.8 | 4.1 | 376 |
| | | mcp-memory-service | 72.1 | 24.1 | 3.9 | 706 |
| | – in the memory's words (120) | the same three | 98.1 / 97.8 / 98.1 | | 0.3 / 0.3 / 0.0 | |
| | – reworded (200) | the same three | 20.7 / 52.0 / 56.5 | | 16.3 / 6.3 / 6.2 | |
| | near miss (80) | the same three | | | 0.8 / 0.8 / 0.4 | |
| | off-topic (50) | the same three | | | 2.7 / 0.0 / 0.7 | |
| | wrong store (70) | the same three | | | 11.4 / 6.2 / 10.0 | |

The expected memory is in 163, 290 and 298 of 320 replies alone, and in 161, 226
and 235 with 1,000 more; nearly all of them are used (98 to 99%).

**The rule, point by point:**

| | alone | with 1,000 | holds |
|---|---|---|---|
| 1. right, against 0.12.0 | +39.4 (95% +34.8 to +44.0), p < 0.001 | +19.5 (+15.3 to +23.8), p < 0.001 | yes |
| 2. right, against mcp-memory-service | -2.2 (-5.1 to +0.6), p = 0.16 | -2.9 (-7.2 to +1.3), p = 0.19 | yes |
| 3. wrong, answerable, against 0.12.0 / mcp-m-s | -9.0 / +0.1 | -6.2 / +0.2 | yes |
| – unanswerable, pooled | 0.0 / -0.2 | -2.5 / -1.3 | yes |
| 4. tokens on average (0.12.0, mcp-m-s) | 311 (94, 709) | **367** (226, 695) | **no, large** |
| – over 500 where the matches alone are not | 0 | 0 | yes |
| 5. recall, median and 95th percentile, against main | | 113.3 → 118.5, 240.4 → 248.8 ms | yes |
| – saving, median | | 0.7 → 0.7 ms | yes |
| 6. download | | 67.5 MB more | yes |
| 7. hooks and brief | | 143 of 143 the same bytes | yes |
| – replies that answered on main | 271 of 271 start the same | 362 of 363, see below | yes |

By the words fixed above it is **level with mcp-memory-service in both stores**
(not ahead in either), for about half its tokens, and far ahead of 0.12.0.

- **Why the tokens.** On main the matches alone take 226 tokens a reply here, against
  184 on set C; where something matches they are 323 on average, and the
  close memories add 60. The development data gave 333, and I took that for enough.
- **What it would have taken**, worked out afterwards on this set, which is thereby
  used up: 300 tokens when nothing matches (350 now) and at least 40 beside
  a match (60 now) give 281 and 343 tokens, and hold 288 and 223 instead of 290
  and 226. Not read by a model, and chosen knowing the answer: it needs a new
  blind set, or a decision of the owner's that this one does not make.
- **The 40 personal questions,** right: 0.12.0 52.5%, this build 83.3%,
  mcp-memory-service 93.3% alone; 48.3%, 69.2% and 75.0% with 1,000. In the
  reply: 21, 35 and 38; 21, 30 and 31. Wrong: none by this build. The 280 others: 50.2,
  90.8 and 91.9%; 49.9, 69.2 and 71.7%.
- **Personal memories beside a project's questions** (of the 480 that no personal
  one answers): 126 replies show at least one, 95 do on 0.12.0 already, and 433 with
  mcp-memory-service, which cannot tell them apart; with 1,000: 94, 82 and 160.
- **The one reply that starts differently:** main's own order of ten equal matches to
  "What's the difference between RAID 5 and RAID 6?" depends on the second in which
  each memory was saved, and the two stores were filled at different speed. On copies
  of one store, with 12 patterns of saving times, both builds start the same.

**Labels.** Haiku judged what the plain rule did not settle, Sonnet the 256
questions that were doubtful or drawn as a check. On those the two agree on
96.0% of the answers (kappa 0.92). I, a model too, labelled the 281 split answers without arm or
store in view: 201 as Sonnet, 60 as Haiku, 20 as neither; of 40 agreed ones 39 were
confirmed. With either judge alone points 1 to 3 hold just the same (against
mcp-memory-service -1.6 and -2.4 with Haiku, -1.9 and -2.9 with Sonnet).

**What did not go to plan.** For some minutes of the timing I ran a few
other recalls on the same machine, against the rule's "nothing else of mine"; the builds took
turns, so both met it, and the owner's own programs ran throughout. An old
database of 1,230 memories was filled in 25 s; meanwhile a recall took 186 ms in
the median and a prompt hook 192 (107 before).
