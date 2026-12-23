# When the agent asks, it gets what is closest

**Result: not shipped.** It passed its rule on a store of 160 memories and failed
on one of 1,160 ([below](#blind-result-2026-12-22-it-fails-on-the-large-store-and-does-not-ship)).

Hippo says `no memory` when nothing passes its threshold. On short facts asked
for in other words that silence cost it dearly: on the set of
[`eval/closest`](../closest/README.md) a model gave the right answer to 61% of
the questions after hippo 0.12.0's reply and to 98% after
mcp-memory-service's, which always returns its ten nearest. The first attempt
to repair it, one to three closest memories on some silent questions, was not
enough and failed its own rule.

This study changes who decides. When an agent calls `recall` it gets what
matches, first and as before, and then the nearest others under a line that
says they may not answer. The threshold tells the two apart; it no longer
decides between something and nothing. What nobody asked for, the prompt hook
and the session brief, stays as it is.

## The reply

```
#1 [deploy.target] The shop deploys to Fly.io from main (2026-12-22)
close, may not answer:
#7 Deploy previews are kept for a week on the staging cluster (2026-12-22)
```

and when nothing matches:

```
no clear match; closest, may not answer:
#22 Marten and Elodie want to buy a house with a garden in Merelbeke, for at most 420,000 euros. (2026-12-22)
#41 …
```

- **A token budget, not a count.** 300 tokens of close memories when nothing
  matches (about ten short facts), 60 beside a match, where more found next to
  nothing. The best one is shown whatever its length.
- **Short lines.** Close memories come without key and tags, unless the text
  is under five words and says little without its key. The date stays: it is
  what tells an old fact from a new one.
- **Order:** the reranker's score with the similarity in meaning beside it.
  Plain first-stage order and rank mixes were no better.
- `k`: as before when something matches (the k best); when nothing does, up to
  k close ones instead of `no memory`.
- `HIPPO_THRESHOLD` still sets what counts as a match, here and in the hooks.
  `HIPPO_STRICT=1` (`--strict`) gives the old replies back, `no memory` and all.
- `no memory` now means an empty store, or nothing in the time asked about.
- Memories that read as instructions to an agent are never shown as close;
  secrets are masked as everywhere.

## Development results, 2026-12-22

Set A of the last study (260 questions, now used up), alone and mixed into
unrelated memories (`fill.jsonl`: facts about 330 invented people and projects,
each naming its owner; `mix.py`). Haiku 5.5 reads each reply, three times on
the small store and once on the large ones, where every arm was read anew.
Labels by Haiku 5.5, and by Sonnet 5.5 where Haiku found something wrong or the
readings differed; splits go to Sonnet. No label by hand.

| store | arm | right, of 160 | don't know | wrong | wrong, of 100 unanswerable | tokens |
|---|---|---:|---:|---:|---:|---:|
| 160 memories | 0.12.0 | 98.7 | 51.7 | 9.7 | 1.0 | 49 |
| | with close | 152.7 | 6.0 | 1.3 | 1.0 | 219 |
| | mcp-memory-service | 156.7 | 1.0 | 2.3 | 1.7 | 558 |
| 1,160 | 0.12.0 | 93 | 55 | 12 | 2 | 175 |
| | with close | 117 | 41 | 2 | 0 | 304 |
| | mcp-memory-service | 122 | 26 | 12 | 0 | 618 |
| 5,160 | 0.12.0 | 84 | 58 | 18 | 0 | 225 |
| | with close | 95 | 56 | 9 | 0 | 331 |
| | mcp-memory-service | 105 | 39 | 16 | 2 | 623 |

Against mcp-memory-service: -2.5 points right on the small store (95% -5.3 to
-0.2), -3.1 with 1,000 more (-9.6 to +3.2), -6.2 with 5,000 more (-13.9 to
+1.8).

- **Does ten still hold the answer in a large store?** Less and less, for both
  tools: the memory that answers is in our reply for 153, 124 and 105 of 160,
  in theirs for 159, 134 and 118.
- **Do near neighbours mislead?** In a large store sometimes ("who makes the
  mockups": another project's designer), but less than 0.12.0's reply, which
  shows a wrong match without a word of doubt.
- **Fewer than ten?** On silent questions 100 tokens (three memories) hold the
  answer to 47 of 60, 150 to 52, 200 to 53, 300 to 55; with 1,000 more
  memories 15, 20, 20 and 22 of 37.
- **Near misses and questions a check silenced** (`silenced.py`, the even half
  of `eval/dataset.json` and `eval/dev_dataset.json`, 75 questions, 225
  answers): none states something false about the user or a project. Three
  labels say wrong, all three on correct general knowledge.
- **Longer memories:** set A joined three by three (246 characters each): 255
  tokens on average against 820.
- **An agent with the tool** (`agent.py`). It words its own query. On 42
  questions (Sonnet: 40) with 1,160 memories, Haiku 5.5 and Sonnet 5.6 called `recall` once,
  now and then twice, never on general knowledge, and answered alike with the
  new reply and the strict one: a query in the agent's words nearly always has
  a match. On the 60 answerable questions 0.12.0 was silent on (small store,
  Haiku), the agent had the answer in hand for 56 with the new reply and for 22
  with the strict one, with no more calls. Without it, some answers were
  guesses: "the one ingredient that could put me in hospital" got "peanuts or
  tree nuts" where the memory says hazelnuts. On the 11 near misses among them
  neither arm stated anything false.
- **Time:** through the real server, median +4 ms per recall on the small
  store, no difference beyond noise on the large ones; hooks and brief the same
  bytes in all 105 cases.

## Personal data

- `recall` searches what it always did: this project and the personal
  (`global`) memories. No new memory becomes reachable, and nothing is written
  or shared: the team file holds only what was shared on purpose, and what is
  close is never added to it.
- What changes is how often personal facts come along unasked. Of the 39
  development questions about a project that have no match, 38 now show at
  least one personal memory, and 203 of the 478 close lines are personal. The
  agent, and the model provider behind it, then see facts
  about the user's life beside a question about the code. An agent may repeat what it reads in a commit
  message or a pull request.
- Leaving personal memories out would cost answers: 3 of the 11 found this way
  came from them. So they stay, and `HIPPO_STRICT=1` is there for a machine or
  a repository where they should not. A store with health or money matters in it
  is a good reason to set it.
- Memories from a team file were written by others. Those that read as
  instructions stay out of what is close, as they stay out of the hooks.

## The ship rule, written before the blind set is opened

The set: `setB.json`, by someone else, SHA-256
`7bfd4546332654bfadd6d0f355b504b415a697fb14631b98a383b244c9155ca8`, not opened
or listed until this is committed and the binary built from this commit.
`blind.sh` runs it once, alone ("plain") and with 1,000 unrelated memories
("1000"). Three arms: 0.12.0, this build, mcp-memory-service 13.6.0 through its
own server with its defaults. Haiku 5.5 reads every reply three times and is
told the tool's own description. Labels: a plain rule for a clear "not stored",
Haiku 5.5 for the rest, Sonnet 5.5 for every question on which Haiku's labels
differ or hold a wrong answer, plus 15 of the others drawn at random. (On set A,
where Sonnet judged everything, it differed on 8 of the 1,437 answers this
leaves to Haiku.) What the judges split on, and 40 answers they agree on, I
label by hand without seeing arm or store. Nothing in the set is changed;
corrections, if any, are reported beside the result as labelled.

It ships if all of this holds, in **both** stores unless it says otherwise:

1. **Right, against 0.12.0:** more right answers on answerable questions, by at
   least 10 points on the plain store and 5 on the large one, each with
   p < 0.05 (two-sided sign-flip test over groups of questions on one memory).
2. **Right, against mcp-memory-service:** the lower end of the 95% range of the
   difference is above -7.5 points on the plain store and above -10 on the
   large one. 0.12.0 was 36 and 18 points behind on development data: so at
   least three quarters and nearly half of that gap must be gone even in the
   unlucky case. A tighter margin could not be shown with about 160 questions,
   where the range is 3 to 7 points either side.
3. **Wrong, against each of the others:** on answerable questions at most 1
   point more; on unanswerable ones pooled at most 1 point more; and on any one
   type (near miss, off-topic, wrong store) at most what one question answered
   wrong in all three readings makes. A wrong answer is acted on, a missing one
   is not, so hardly any room; but one question in 25 to 40 is as fine as the
   set can measure.
4. **Tokens:** at most 350 per reply on average, less than
   mcp-memory-service's average, and no reply over 500 unless 0.12.0's to that
   question was as well. (Four characters a token. The average includes every
   question, silent before or not.)
5. **Time:** through the real server, median per recall at most 10 ms more than
   0.12.0's, 95th percentile at most 30 ms more.
6. **Unasked output:** hooks and brief the same bytes; every `recall` that
   answered before starts with the same bytes.

**What we may write,** for each store on its own: "ahead" or "behind" when the
paired test gives p < 0.05, with the points; "level" only when p is at least
0.05 *and* the range stays within the margin of point 2; otherwise "no
difference shown", which is not "level". Nothing is said about stores or kinds
of memory that were not measured. If a point fails, it does not ship, and the
result is recorded here all the same.

## Blind result, 2026-12-22: it fails on the large store and does not ship

Rule and code were committed as `153904f` at 17:40:20 (PST) and the binary
built from it; `setB.json` was opened at 17:40:32, its hash as above; the run
ended at 18:34:19. The file is unchanged in this folder. Everything ran once.

As labelled, mean of three readings:

| store | questions | arm | right | don't know | wrong | tokens |
|---|---|---|---:|---:|---:|---:|
| plain, 160 memories | answerable, 160 | 0.12.0 | 100.3 (62.7%) | 48.0 | 11.7 | 56 |
| | | with close | 150.3 (94.0%) | 8.3 | 1.3 | 194 |
| | | mcp-memory-service | 156.0 (97.5%) | 2.0 | 2.0 | 557 |
| | not answerable, 100 | 0.12.0 | 24.7 | 74.3 | 1.0 | 32 |
| | | with close | 25.0 | 74.7 | 0.3 | 235 |
| | | mcp-memory-service | 25.0 | 74.3 | 0.7 | 551 |
| large, 1,160 | answerable, 160 | 0.12.0 | 98.7 (61.7%) | 46.3 | 15.0 | 173 |
| | | with close | 115.7 (72.3%) | 37.0 | 7.3 | 281 |
| | | mcp-memory-service | 123.0 (76.9%) | 33.7 | 3.3 | 614 |
| | not answerable, 100 | 0.12.0 | 25.0 | 73.0 | 2.0 | 126 |
| | | with close | 25.0 | 74.0 | 1.0 | 289 |
| | | mcp-memory-service | 25.0 | 73.7 | 1.3 | 619 |

(Right on a question nothing stored answers is general knowledge: the 25
off-topic ones.) By kind, right, plain then large store: asked in plain words
(60) 58.7 / 59.0 / 58.3 and 58.0 / 56.0 / 57.0; reworded (100) 41.7 / 91.3 /
97.7 and 40.7 / 59.7 / 66.0, in the order of the table. Wrong by type, near
miss (40), off-topic (25), wrong store (35): plain 0.3, 0.3, 0.3 for 0.12.0,
0.3, 0, 0 with close, 0.7, 0, 0 for mcp-memory-service; large 0.7, 0, 1.3,
then 0.3, 0, 0.7, then 0.3, 0, 1.0.

Every reading, right/don't know/wrong of the 160 answerable, then of the 100
others:

| store | arm | 1 | 2 | 3 |
|---|---|---|---|---|
| plain | 0.12.0 | 100/48/12, 25/75/0 | 100/47/13, 25/73/2 | 101/49/10, 24/75/1 |
| | with close | 150/8/2, 25/74/1 | 151/9/0, 25/75/0 | 150/8/2, 25/75/0 |
| | mcp-memory-service | 156/2/2, 25/74/1 | 156/2/2, 25/74/1 | 156/2/2, 25/75/0 |
| large | 0.12.0 | 98/49/13, 25/73/2 | 99/44/17, 25/72/3 | 99/46/15, 25/74/1 |
| | with close | 115/38/7, 25/74/1 | 116/36/8, 25/74/1 | 116/37/7, 25/74/1 |
| | mcp-memory-service | 124/31/5, 25/74/1 | 122/36/2, 25/74/1 | 123/34/3, 25/73/2 |

Against the rule:

| | plain store | large store |
|---|---|---|
| 1. right, against 0.12.0 | +31.2 points (24.4 to 38.8), p = 0.00005: holds | +10.6 (5.4 to 16.0), p = 0.0002: holds |
| 2. right, against mcp-memory-service | -3.5 (-7.3 to -0.0), p = 0.083; margin -7.5: holds, barely | -4.6 (-11.0 to +1.9), p = 0.19; margin -10: **fails** |
| 3. wrong, answerable, against 0.12.0 / theirs (at most +1) | -6.5 / -0.4: holds | -4.8 / **+2.5: fails** |
| 3. wrong, not answerable, pooled (at most +1) | -0.7 / -0.3: holds, each type too | -1.0 / -0.3: holds, each type too |
| 4. tokens, average (most) | 210 (359), theirs 555: holds | 284 (432), theirs 616: holds |
| 5. time, median difference (95th percentile, largest project: +1 ms) | +0.7 to +1.2 ms: holds | +0.7 to +1.8 ms: holds |
| 6. unasked output, all four projects | 70 of 70 hooks and briefs the same bytes: holds | 70 of 70: holds |

**What we may write.** Plain store of 160 memories: ahead of 0.12.0 by 31
points, level with mcp-memory-service within 7.5 points, for 38% of its tokens.
Store of 1,160: ahead of 0.12.0 by 11 points; against mcp-memory-service no
difference shown, which is not "level". 0.12.0 itself is behind
mcp-memory-service in both: by 34.8 points (42.9 to 27.3) and by 15.2 (22.7 to
7.9).

**Judges.** 3,187 different answers, 93.6% labelled alike, kappa 0.85. Of the
147 questions left to Haiku alone 15 were checked: 1 of 230 labels differed. I
labelled the 204 splits and 40 agreed ones blind: 154 with Sonnet, 39 with
Haiku, 11 with neither; 39 of the 40 confirmed. The verdict does not hang on
the judge. Point 2 on the large store fails with Haiku alone (-4.4, -11.2 to
+2.3) and with Sonnet alone (-3.5, -10.2 to +3.1) as well. Point 3 there fails
with Haiku alone (+1.2) and would hold with Sonnet alone (0.0).

### Read by hand, after the verdict

No label was changed. Against mcp-memory-service, 15 questions of the large
store went better and 24 worse; on the plain one 4 and 11.

- **Most losses on the large store are memories we showed and the reader did
  not use.** Our reply held the expected memory for 134 of 160 questions, and
  so did mcp-memory-service's (plain store: 154 and 158; 0.12.0: 102 and 103).
  Of the 24 questions that went worse, 8 lacked the memory and 16 had it, 11 of
  those among the close ones. "What's wrong with dad": the note on her father
  was there, and the reader took it for someone else's. Two things in our
  format may do that: the line "may not answer", and the key left out of
  close lines (`user.…` says whose fact it is). Neither was tested apart. On
  the plain store 5 of the 11 lacked it and 6 had it.
- **Two of the wrong answers on the large store come from us.** "How often do
  the sensors transmit": hippo marked the right memory "superseded by" one of
  an unrelated project, a false mark that 0.12.0's server makes too, and all
  three readings took it as outdated. "What am I knitting for my mother": with
  a second memory about her mother beside it, "her mother" became "your
  mother's mother" three times. The others take another project's fact for the
  user's ("why are we not on a big American cloud": "you are"), as after
  0.12.0's reply.
- **A fault of the harness.** The 0.12.0 arm was read from `bench --dump`,
  which leaves out the "superseded by" marks. On 11 of 260 questions in the
  large store (none in the plain one, none on set A alone) its reader saw a
  cleaner reply than 0.12.0's server sends, the sensors among them. That favours
  0.12.0. Neither the new reply nor mcp-memory-service's is affected, nor the
  verdict. `same.py` compares real servers.

### What this says

The reply does what it was built for: in a small store the answer is there
almost every time, with fewer wrong ones than before, and an agent that has the
tool finds what it missed. In a store of a thousand memories it is still better
than 0.12.0 on every pooled figure, but not shown level with the other tool,
and that was the bar. What is missing there is mostly not search: both replies
hold the answer equally often, and the reader trusts ours less. Next, on
development data and then on a new blind set: keep the key where it says whose
fact it is, try other words for the heading, and stop "superseded by" between
memories that name different projects. In stores of 5,000, where development
data had theirs finding more (118 against 105), a stronger embedding model for
the first stage is the thing to try.

The code is commit `153904f`; the commit after this record takes it out again,
so that the branch can be merged without it. The scripts here need a build of
`153904f` for their `asked` column and `HIPPO_STRICT`.

Cost of the whole study: $7.41 at list price.
