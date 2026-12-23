# When the agent asks, it gets what is closest: second attempt

The [first attempt](../ask/README.md) let `recall` show the nearest memories
beside, or instead of, what passes hippo's threshold. It beat 0.12.0 clearly
and failed its rule against mcp-memory-service on a store of 1,160 memories:
both tools' replies held the answer equally often, and a model used ours less.
Two things in our format were suspected, neither tested: the line "may not
answer" over the close memories, and the keys left out of them. This study
tests them one by one, cuts the personal memories that came along, and runs on
a new blind set.

**Result: it does not ship.** On the blind set it finds far more than 0.12.0,
but [three of its six points failed](#the-blind-result-2026-12-22): it is behind
mcp-memory-service by 11 points on the small store and 14 on the large one. The
code was in commit f1e6fed and is taken out again.

## What changed in the reply

```
#1 [deploy.target] The shop deploys to Fly.io from main (2026-12-22)
#7 [deploy.previews] Deploy previews are kept for a week on the staging cluster (2026-12-22)
```

- **No heading.** What matches comes first, as before, and the nearest others
  follow. That not all of them answer is said once, in the tool's description,
  instead of over the memories in every reply.
- **Keys stay** in every line. `user.dog` or `project.database` says whose fact
  a sentence is that names nobody.
- **The description** says how to read the reply: "Returns the nearest
  memories, best first, whether or not they answer: read them all. One that
  names no other person or project is about this user or this project. Of two
  that disagree, the later one (date, then #) holds. If none answers, say it
  isn't stored rather than guess."
- **350 tokens** of close memories when nothing matches (300 before), 60 beside
  a match as before.
- **Personal memories** (`global`) are close only when the question is about the
  user ("my", "I", "the user's editor"), and then at most three, while the agent
  works in a project. Outside a repository, and in personal memory itself, they
  rank like the rest. What *matches* is as before, personal or not.
- As before: memories that read as instructions are never shown as close,
  secrets are masked, `HIPPO_STRICT=1` gives the old replies back, and the
  prompt hook and session brief do not change.

## Development results, 2026-12-22

Sets A and B, 320 answerable questions, **both once blind and now used up**: the
second suspect came from reading set B's failures, so expect flattering
figures. 1,000 unrelated memories mixed in. Haiku 5.5 reads each reply twice.
**Labels here by Haiku 5.5 alone**, to save money; they are harsher on every
arm than the settled labels of the first study, so compare within a table.
"In reply": the expected memory is there. "Used": of those, answered right.

One change at a time, from the first attempt's reply:

| | right, of 320 | don't know | wrong | in reply | used | tokens |
|---|---:|---:|---:|---:|---:|---:|
| 0.12.0 | 181.5 | 104.5 | 34.0 | 199 | 91% | 187 |
| first attempt | 211.0 | 90.5 | 18.5 | 255 | 83% | 297 |
| keys in every close line | 220.0 | 81.5 | 18.5 | 250 | 88% | 295 |
| keys only where they start with `user.` | 219.0 | 82.5 | 18.5 | 252 | 87% | 296 |
| heading "also stored, less close" | 215.5 | 85.5 | 19.0 | 255 | 85% | 297 |
| heading "nearest others" | 220.5 | 79.0 | 20.5 | 255 | 86% | 295 |
| no heading | 222.5 | 82.0 | 15.5 | 255 | 87% | 290 |
| new description, old heading | 212.0 | 93.5 | 14.5 | 255 | 83% | 297 |

Together:

| | right, of 320 | don't know | wrong | in reply | used | tokens |
|---|---:|---:|---:|---:|---:|---:|
| keys + no heading + old description | 226.5 | 77.5 | 16.0 | 250 | 91% | 288 |
| **keys + no heading + new description** | 232.0 | 75.5 | 12.5 | 250 | 93% | 288 |
| the same, keys only on `user.` | 236.0 | 75.0 | 9.0 | 252 | 94% | 289 |
| the same, "no clear match" as a last line | 234.0 | 74.5 | 11.5 | 250 | 94% | 290 |
| the same, 130 tokens beside a match | 235.5 | 73.5 | 11.0 | 252 | 93% | 341 |
| keys + "nearest others" + a like description | 230.0 | 78.0 | 12.0 | 250 | 92% | 293 |
| mcp-memory-service, no keys (as in the first study) | 224.0 | 80.0 | 16.0 | 268 | 84% | 616 |
| mcp-memory-service, the key as its tag | 243.5 | 58.5 | 18.0 | 268 | 91% | 619 |
| mcp-memory-service, the key before the text | 254.5 | 48.0 | 17.5 | 282 | 90% | 624 |

- **Both suspects were real**, about equally, and add up: the heading cost some
  11 answers, the missing keys 9. The last five variants of ours are within
  noise of each other; the plainest was kept.
- **The keys were also missing on the other side.** The first study gave
  mcp-memory-service the text only. It has no keys, but it has tags, and with
  the key as tag its reader does better by 6 points. That is the fair
  comparison, and it is the one that counts from here on. It undoes most of
  our gain *relative to it*.
- **Is a key a giveaway**, since only the set's own memories have one? No: with
  invented keys on all 1,000 others (`cinderanvil.eslint`) ours got 230.0 right
  and theirs 242.0, one reading each, nearly the same.
- **The reader is no longer the problem, the search is.** Of the memories it
  gets, it now uses as many as from the other tool or more (93% against 91%).
  But our reply holds the memory for 250 to 255 questions and theirs for 268.
- **Ordering:** 54 mixes of the reranker's score, similarity and first-stage
  score, and rank fusion, moved the number by at most 7 in 960; reranking 600 candidates
  instead of 60 found 3 more of 320. No gain worth its time. The models are the
  limit here (a static embedding of 8 MB against a transformer).
- **What we did not do.** Ranking memories that name another person or project
  lower would lift us a lot on these stores, because every one of the unrelated
  memories names its owner. That is how the filler was made, not how stores
  are, so the result would say nothing.
- **How many:** 300, 350, 400 and 450 tokens when nothing matches: 768, 773, 774
  and 777 of 960 over all six stores; 90 or 120 beside a match found nothing more.

A fault found on the way: in the first study the unrelated memories were saved
as personal, and hippo collects its candidates per namespace, so the set's own
memories had places of their own. Saved as the project's own, as here, our reply
holds 128 instead of 132 of set B's answers. The first study flattered us by that much.

The build that is frozen, one reading, every reply from the real server:

| store | arm | right, of 320 | don't know | wrong | in reply | used | tokens |
|---|---|---:|---:|---:|---:|---:|---:|
| 160 memories | 0.12.0 | 197 | 97 | 26 | 200 | 98% | 56 |
| | this build | 298 | 16 | 6 | 307 | 97% | 206 |
| | mcp-memory-service, tags | 305 | 6 | 9 | 317 | 96% | 573 |
| 1,160 | 0.12.0 | 182 | 105 | 33 | 199 | 91% | 187 |
| | this build | 233 | 75 | 12 | 251 | 92% | 295 |
| | mcp-memory-service, tags | 243 | 57 | 20 | 268 | 91% | 619 |
| 5,160 | 0.12.0 | 153 | 122 | 45 | 184 | 83% | 238 |
| | this build | 195 | 115 | 10 | 211 | 91% | 325 |
| | mcp-memory-service, tags | 205 | 94 | 21 | 234 | 87% | 624 |

Over all six stores: 2.8 points fewer right than mcp-memory-service (95% -5.9
to +0.3) and 2.3 points fewer wrong, for less than half the tokens. So on
development data this is **not better** than mcp-memory-service at finding the
answer, in no size of store; it is closer than the first attempt, and wrong less
often. Tokens here count the answerable questions; over all 520, 229 and 299.

Unanswerable questions (200 per size of store, two readings, the variant with
300 tokens): wrong 0.5 on the small stores and 2.5 on the large ones,
mcp-memory-service 0.5 and 2.0.

### Personal memories

`eval/dev_dataset.json` and the even half of `eval/dataset.json`, questions
asked in a project (`personal.py`; the second set has no close personal ones):

| | first attempt | now |
|---|---:|---:|
| no match, questions with a personal close memory, of 48 | 38 | **7** |
| – personal close lines | 203 | **21** |
| beside a match, questions with one, of 159 | 70 | **8** |
| – personal close lines | 101 | **12** |
| no match, answered by a close memory, of any kind | 15 | 13 |

The cost is two answers of 15: "What style for describing changesets in version
control history?" (the user's commit style: nothing in the question says it is
about them) and "Which app hosts my postgres image on this Mac?" (about them,
but the memory was not among the nearest three). The words that decide are
English; in another language a project question gets no personal close memory.

## The ship rule, written before the blind set is opened

The set: `setC.json` (320 answerable, 200 not) and `fillC.jsonl`, by an agent
that saw no code, SHA-256
`7f6161ae3b83332ab7ead51c0942d5e2662dbd0d79cb0c0b96a79c4e5cb85a8e` and
`f62ae153b5005e28451b7f5de9b687662a37e872ada907476027950c5826f47b`. I know only
what its writer's note says of its shape: 8 stores of 40 memories (5 projects, 3
people), no `global` one, a key on 163, 24 pairs of an old fact and its later
update, an `answer` text per answerable question. Neither file is opened or
listed until this is committed and the binary built from this commit. The
script was tried on a made-up set of 7 questions of that shape.

`blind.sh` runs it once, alone ("plain") and after 1,000 of the unrelated
memories ("large"). Three arms, **each read from its own MCP server**: 0.12.0,
this build, mcp-memory-service 13.6.0 with its defaults.

- **Keys:** hippo's `key`; for mcp-memory-service a tag, its field for a label.
  With the key before the text it did better still on development data. That is
  not how anyone is told to use it, but it is reported beside the result for the
  large store (one reading, Haiku's labels) and decides nothing.
- **Old and new facts:** every tool saves the unrelated memories first and then
  the set's in the order of its file, and is told no date. So the later one is
  saved later for all three; hippo shows it by its number, mcp-memory-service
  by its time of saving.
- **Unrelated memories** go into the store of the project asked in, for all.
- **Readings and labels** as in the first study: Haiku 5.5, three readings, told
  the tool's own description as its server gives it; a plain rule for a clear
  "not stored", Haiku 5.5 for the rest, Sonnet 5.5 for every question on which
  Haiku's labels differ or hold a wrong answer and 15 others. What the judges
  split on, and 40 they agree on, I label by hand without seeing arm or store.
- **Grading:** right means the answer agrees with the expected memory (by its
  id) and with the set's `answer`, in any words; the old value given as the
  present one is wrong. "In reply" goes by the expected memory's text.
- Nothing in the set is changed. If a server or a call fails, the run goes on
  from what is cached; no reply or reading is made twice.

It ships if all of this holds, in **both** stores unless it says otherwise:

1. **Right, against 0.12.0:** at least 10 points more on the plain store and 5
   on the large one, each with p < 0.05 (two-sided sign-flip test over groups
   of questions on one memory).
2. **Right, against mcp-memory-service:** the lower end of the 95% range of the
   difference is above -7.5 points on the plain store and above -10 on the large
   one. The same margins as before, with twice the questions.
3. **Wrong, against each of the others:** on answerable questions at most 1
   point more; on unanswerable ones pooled at most 1 point more; on any one type
   at most what one question answered wrong in all three readings makes (near
   miss 1.25 points, off-topic 2, wrong store 1.4).
4. **Tokens:** at most 350 per reply on average, less than
   mcp-memory-service's, and no reply over 500 unless 0.12.0's to that question
   was as well. (Four characters a token.)
5. **Time:** through the real server, median per recall at most 10 ms more than
   0.12.0's, 95th percentile at most 30 ms more.
6. **Unasked output:** prompt hooks and session brief the same bytes, and every
   `recall` that answered before starts with the same bytes, as the branch without
   this change (4081b48; against 0.12.0 the marks "superseded by" differ).

**What we may write,** for each store on its own: "ahead" or "behind" when the
paired test gives p < 0.05, with the points; "level" only when p is at least
0.05 *and* the range stays within the margin of point 2; otherwise "no
difference shown". If a point fails, it does not ship, and the result is
recorded here all the same.

**What this set cannot show:** what the change for personal memories costs or
saves (it has no `global` store; the evidence is the development data above),
stores of 5,000, long memories, other languages, or an agent that words its own
query. It has one author and leans to British English, and its filler is shorter
than its memories and nearly always names its owner.

## The blind result, 2026-12-22

`setC.json`, `fillC.jsonl`: both files had the hashes above; the build is the one
from commit f1e6fed. Three readings of 520 questions, three arms, two stores.

**Small store, 40 memories per project or person** (percent of the questions;
tokens per reply over the questions of the row):

| questions | arm | right | don't know | wrong | tokens |
|---|---|---:|---:|---:|---:|
| answerable (320) | 0.12.0 | 49.4 | 34.9 | 15.7 | 84 |
| | this build | 84.3 | 12.4 | 3.3 | 264 |
| | mcp-memory-service | **95.2** | 2.8 | 2.0 | 677 |
| – in the memory's words (120) | 0.12.0 | 96.7 | 1.4 | 1.9 | 175 |
| | this build | 93.9 | 3.3 | 2.8 | 228 |
| | mcp-memory-service | 96.9 | 1.7 | 1.4 | 660 |
| – reworded (200) | 0.12.0 | 21.0 | 55.0 | 24.0 | 29 |
| | this build | 78.5 | 17.8 | 3.7 | 285 |
| | mcp-memory-service | 94.2 | 3.5 | 2.3 | 687 |
| near miss (80), wrong | 0.12.0 / this build / mcp-m-s | | | 0.8 / 0.8 / 0.8 | |
| off-topic (50), wrong | the same three | | | 2.7 / 1.3 / 0.0 | |
| wrong store (70), wrong | the same three | | | 0.0 / 0.0 / 0.5 | |

**Large store, 1,000 unrelated memories more in each:**

| questions | arm | right | don't know | wrong | tokens |
|---|---|---:|---:|---:|---:|
| answerable (320) | 0.12.0 | 48.0 | 37.2 | 14.8 | 195 |
| | this build | 60.5 | 35.0 | 4.5 | 332 |
| | mcp-memory-service | **74.6** | 18.9 | 6.6 | 616 |
| – in the memory's words (120) | 0.12.0 | 89.4 | 8.6 | 1.9 | 297 |
| | this build | 89.4 | 8.6 | 1.9 | 348 |
| | mcp-memory-service | 89.7 | 6.1 | 4.2 | 600 |
| – reworded (200) | 0.12.0 | 23.2 | 54.3 | 22.5 | 134 |
| | this build | 43.2 | 50.8 | 6.0 | 323 |
| | mcp-memory-service | 65.5 | 26.5 | 8.0 | 625 |
| near miss (80), wrong | 0.12.0 / this build / mcp-m-s | | | 2.1 / 0.8 / 1.2 | |
| off-topic (50), wrong | the same three | | | 0.7 / 0.7 / 0.0 | |
| wrong store (70), wrong | the same three | | | 21.0 / 11.9 / 14.8 | |

**Not in the reply, or in it and not used** (answerable questions, of 320):

| store | arm | in reply | of those right | don't know | wrong | not in reply, wrong |
|---|---|---:|---:|---:|---:|---:|
| small | 0.12.0 | 158 | 155.0 (98%) | 1.7 | 1.3 | 49.0 |
| | this build | 278 | 269.7 (97%) | 6.3 | 2.0 | 8.7 |
| | mcp-memory-service | 310 | 304.7 (98%) | 4.0 | 1.3 | 5.0 |
| large | 0.12.0 | 163 | 151.3 (93%) | 10.3 | 1.3 | 46.0 |
| | this build | 218 | 193.7 (89%) | 22.7 | 1.7 | 12.7 |
| | mcp-memory-service | 261 | 238.7 (91%) | 16.7 | 5.7 | 15.3 |

**The rule, point by point:**

| | small | large | holds |
|---|---|---|---|
| 1. right, against 0.12.0 | +34.9 (95% +29.6 to +40.3), p < 0.001 | +12.5 (+8.5 to +16.7), p < 0.001 | yes |
| 2. right, against mcp-memory-service | -10.9 (-14.8 to -7.3), p < 0.001 | -14.1 (-18.9 to -9.3), p < 0.001 | **no, in both** |
| 3. wrong, answerable, against 0.12.0 / mcp-m-s | -12.4 / **+1.4** | -10.3 / -2.1 | **no, small** |
| – unanswerable, pooled | -0.3 / +0.2 | -3.7 / -1.0 | yes |
| – by type | at most +1.3 (off-topic) | at most +0.7 (off-topic) | yes |
| 4. tokens on average (theirs) | 266 (671) | 322 (603) | yes |
| – replies over 500 where 0.12.0's was not | 7 (most 555) | 14 (most 552) | **no, in both** |
| 5. time, median and 95th percentile, against 0.12.0 | at most +5.3 and +21 ms | at most +9.4 and +24 ms | yes |
| 6. hooks and brief; replies that matched | 144 of 144 the same bytes; all start the same | 144 of 144; all start the same | yes |

So: **far ahead of 0.12.0 and behind mcp-memory-service, on both stores.** It
does not ship. (Time is per store of a project or person: 8 of them, 65
questions each, the worst one given, on a machine that was also busy with the
readings. Point 6 is 18 inputs per store, against 4081b48.)

- **The development data flattered it,** in spite of the warning above: 2.8
  points behind there, 11 to 14 here. Reworded questions make the whole
  difference; on questions in the memory's own words all three are close.
- **The reader is not the problem, the search is,** as on the development data,
  and more so. It uses 97% and 89% of the memories it is given (98% and 91% with
  the other tool). But the reply lacks the memory for 42 and 102 questions, and
  theirs for 10 and 59.
- **Nor is it the shorter reply.** Their replies cut off at the length of ours
  still hold 285 and 232 (ours 278 and 218). Their first few memories are the
  better ones: the ordering has to improve, not the format or the budget.
- Wrong answers: a fifth to a third of 0.12.0's on answerable questions. Nearly all
  of 0.12.0's come where the reply does not hold the memory.
- **mcp-memory-service with the key before the text** (large store): the memory
  is in 264 replies instead of 261. Its answers were not read: the money ran out.

**Labels.** Haiku judged every answer the plain rule did not settle; Sonnet read
the 249 questions on which Haiku's labels differed or held a wrong answer. On
those the two agree on 87.8% of the answers (kappa 0.79). The 461 split
answers were labelled by hand by the agent that ran the study, a model too,
without arm or store in view: 314 as Sonnet had them, 128 as Haiku, 19 as neither.
Of 40 agreed ones checked, 38 were confirmed. With either judge alone (Haiku's
labels where Sonnet read nothing), point 2 fails in both stores just the same
(-11.4 and -12.3 with Haiku, -10.7 and -15.1 with Sonnet), and so does point 3 in
the small one (+2.4, +1.9).

**What did not go to plan.** The spending cap ended the run during the second
judge: Sonnet had read 249 of its 289 questions. Of the other 40, the 25 doubtful
ones were labelled by hand, every answer (385, of which 351 as Haiku had them); the 15 drawn as a check on Haiku's
undisputed labels were not read, so there Haiku's labels stand unchecked.
(`study.py read --offline` was written for that after the run, before any result
was seen.) No reply or reading is missing. 47 of the 305 owners in the unrelated
memories were left out by `mix.py`, because their name or a word of it occurs in
the set.

**What it does not show.** The set has no `global` memories, so it says nothing
about the change for personal ones. One author, British-leaning English, unrelated
memories shorter than the set's and nearly always naming their owner; one model as
reader, one sentence to go on, the question itself as the query.

Cost at list price: $7.46 for this run, about $7.45 for the development runs.
