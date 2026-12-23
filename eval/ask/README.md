# When the agent asks, it gets what is closest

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
  in theirs for 159, 134 and 118. Theirs finds more by meaning; that gap is the
  embedding model's, not the reply's.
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
