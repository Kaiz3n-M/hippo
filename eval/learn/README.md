# Learning the user's own words from use

**The question.** People ask for one note in words it does not have. When a question turns out to have been about a memory, would keeping that
wording with it, with no model call, make hippo find it better the next time it is asked for in **other** words?

**What is tried** (`sim.py`, arm `learn`). The answer the agent gives after `recall` tells which memory it used: the one whose own words, not the
question's, it repeats (at least two that no other memory shown has, and half as much again as the next); none when it opens by saying that
nothing is stored. The question is kept with that memory, at most eight a memory. Later a memory's score rises by how much closer than 0.38 the
nearest of its wordings is to the question (the encoders' vectors, which `recall` has at hand). A question nobody could answer is kept for two
weeks and goes with a note saved in that time that is close to it. When a memory is replaced, its wordings go with the new one.

**Against**
- `now`: 0.16 as it is. `mix`: the same change to the order without any learning (the first three matches compete with what is close).
- `count`: **the simplest thing that could do it.** No wordings: a memory rises with the number of times it was used.
- `shuffled`: `learn` with the memories dealt out to the questions at random.

Every arm has the same room for its reply. The searches are hippo's; the order each arm makes of them is worked out in the script, so
nothing is built before it has earned it.

**The worlds** (`write.py`): a person, 70 notes, and 232 questions over eight weeks, by Sonnet 5.6, told nothing of hippo or of learning. 30 notes are
asked for six times, 16 once, 36 questions have no answer; four notes change half-way, six are written down only after they were first asked for. In a
world with `--own-names` the person has private names for things. With 1,000 unrelated memories in the store. Haiku 5.5 writes the
calls and the answers.
- `agree`: for a client without hooks, which never shows hippo an answer. The question is kept with the best match where the encoders put
  the same memory first. No model reads its replies.

## On the development worlds (three, 696 questions), 2026-12-24

The rule that says which memory was used was right 441 of 460 times it named one, and named one for 441 of 561 answerable questions whose memory
was shown. In new words, 450 questions: the right memory is in the reply for 96.0% (`now`), 96.2 (`mix`), 97.3 (`count`), 96.0 (`shuffled`), 98.2 (`learn`),
98.7 if every use were known; in first place 76.2, 83.3, 88.2, 82.9, 89.8, 91.8. For a note asked for the first time, 120 questions: 99.2 in every arm; first 85.0, 87.5,
85.0, 87.5, 85.0. Kept as cues instead, the same wordings changed nothing (one world: 86 of 90 in the reply, 85 without; the prompt hook
65, 64 without). The numbers in `sim.py` were picked on these worlds, so they prove nothing.

## The rule, written before the test worlds exist

Four new worlds, two of them with `--own-names`, other jobs and seeds, written after this file is committed and run once, read by Haiku 5.5, judged by the labels of
eval/closest without the arm. Ranges are 95%, over notes. It is **built only if all** of this holds:

1. Asked for again in new words, the right memory is in the reply at least 2 points more often than `now`, and the range is above 0.
2. There, right answers at least 1.5 points more than `now`, and the range is above 0.
3. It is the learning: point 1's measure is above `mix` and above `shuffled`, both ranges above 0.
4. It is the words: at least 1 point above `count` in point 1's measure or in right answers, and that range above 0. If only this fails, `count` is what
   remains to be looked at.
5. A note asked for the first time: in the reply and right at most 1 point less than `now`, in first place at most 2 points less.
6. Wrong answers where nothing stored answers: at most 1 point more than `now`.
7. Replies at most 3% longer than `now`'s.

Reported besides: the first, middle and last third of the weeks; the same questions once more word for word; `agree`. If it fails there is no second try on
other worlds.

## The result: it fails, and is not built (2026-12-24)

Four worlds (`worlds/t1` to `t4`; t3 and t4 with private names), 928 questions, one run, one reading of each reply. 600 came back in new words, 160 were asked for the first
time, 168 had nothing stored at that point.

| | now | mix | count | shuffled | **learn** |
|---|---:|---:|---:|---:|---:|
| came back: right memory in the reply | 94.8 | 94.5 | 96.8 | 94.8 | **96.7** |
| in first place | 73.8 | 80.8 | 86.0 | 81.3 | **86.8** |
| right answers | 82.8 | 85.7 | 87.5 | 86.5 | **86.3** |
| wrong answers | 1.2 | 1.3 | 0.5 | 0.8 | **0.8** |
| first time: in the reply / first / right | 98.8 / 86.9 / 93.1 | 98.8 / 93.8 / 93.8 | 98.1 / 88.8 / 95.0 | 98.8 / 91.9 / 93.1 | **98.1 / 88.8 / 90.0** |
| nothing stored: wrong | 1.2 | 0.6 | 0.0 | 0.6 | **0.0** |
| came back, days 1-19 / 20-38 / 39-56: in the reply | 94.0 / 95.4 / 94.8 | 94.7 / 94.4 / 94.4 | 96.0 / 97.2 / 97.0 | 95.4 / 94.4 / 94.8 | **95.4 / 96.8 / 97.4** |
| the same: right answers | 82.1 / 84.3 / 82.0 | 85.4 / 87.0 / 84.5 | 87.4 / 88.0 / 87.1 | 88.1 / 86.1 / 85.8 | **84.8 / 87.5 / 86.3** |
| the same question once more, word for word: in the reply / first | 95.4 / 75.7 | 95.1 / 83.1 | 97.4 / 89.5 | 95.3 / 74.1 | **97.1 / 93.4** |
| tokens (text of the memories) | 260 | 260 | 261 | 260 | **260** |

In points, `learn` minus the other, with 95% ranges:

1. **Fails**, narrowly: in the reply +1.8 (+0.8 to +3.0), and 2 were asked for.
2. Holds: right answers +3.5 (+0.3 to +6.7). But memories dealt out at random give as much (`learn` against `shuffled` -0.2, -3.0 to +2.5): no gain in answers from the
   learning itself is shown.
3. Holds: in the reply +2.2 (+1.0 to +3.5) against `mix`, +1.8 (+0.7 to +3.2) against `shuffled`.
4. **Fails**: against `count` -0.2 (-1.2 to +0.8) in the reply and -1.2 (-3.5 to +1.2) in right answers. No advantage is shown over counting uses, which keeps no word the user said.
5. **Fails**: first-time questions right -3.1 (-7.5 to +1.2); in the reply -0.6 and first +1.9 are within the rule.
6. Holds: -1.2. 7. Holds: no longer.

Which memory was used was named rightly 575 times of 591, and for 575 of the 737 answerable questions whose memory was shown. `agree`, without any answer to read: in new
words 95.7 in the reply, 85.0 first.

**Why so little.** 0.16 already has the right memory in 95 of 100 replies among 1,000 others, also for a person with names of their own for things (94.7). What is left to
learn is a few questions in a hundred, for which hippo would have to keep what the user asked.

**Corrected afterwards.** The right-answer figures above come from a reader with a short prompt of its own, not `recall`'s definition. Read again with the real one, over all 760 answerable questions, the two
leads first seen here do not hold: `mix` against `now` is -0.9 points (-2.9 to +1.0), where the short prompt gave +2.4, and `count` +2.2 (-0.3 to +4.6), where it gave +4.1. What is in the reply does not
depend on the reader ([eval/order](../order/README.md)).

**Not shown.** The arms' replies are worked out from hippo's searches, without dates, keys, the note on personal memories, the bonus for shared names or playbooks; hippo's own replies share 82 to 86% of
their memories with `now`. The reader was not told, as `recall`'s definition says, that a note naming nobody else is about the user, and it doubted some right notes for that. No second `recall` in other
words, no `forget`, no fading, no latency: none of that was built. Everything here is by Claude models, in English.
