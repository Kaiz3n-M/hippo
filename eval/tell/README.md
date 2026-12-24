# What makes an agent save lasting instructions unasked?

`eval/hear` found that a CLAUDE.md line got 36 of 45 lasting instructions stored and hippo 15. The two were not
measured the same way: only in the first was the agent watched for what it saves without being asked. Here every arm is
measured the same way.

## How it is measured

`sim.py` plays real sessions in order through hippo's own hooks, one scratch home per developer. At every prompt that
holds a labelled sentence, and at a random quarter of the others, the agent model is shown the server's instructions, the
`remember` description, the session-start brief, the session so far and what the prompt hook adds, and says what it does
next. Its `remember` calls are stored. Stop questions are asked and answered as shipped, at every prompt. Saves at the
sampled quarter count four times, so that rates per 100 prompts are those of the real mix.

`judge2.py`: Haiku 5.5 and Sonnet 5.6, not told the arm, say which stored memories tell each labelled sentence (how many
of them: more than one is an extra copy), and of each saved memory whether it is **L** (lasting, said by the developer),
**K** (a finding or decision of the session that would help later) or **W** (needless or wrong).

`live.py`: Sonnet 5.6, told nothing of memory or of hippo, writes small repositories with four messages each, a lasting
thing dropped in passing in one and an order for the task only in another (`gen.py`). Real Claude Code works through them
with hippo's hooks and server.

## Development

673 prompts of nine developers already used in `eval/hear` (labels: Haiku reads all, Sonnet what it marked). One judge
(Haiku), one run each, so differences of two or three sentences mean nothing.

| what hippo says | R stored, of 28 | R by message, of 19 | F, of 23 | extra copies | saved per 100 | needless per 100 | stop questions per 100 |
|---|---:|---:|---:|---:|---:|---:|---:|
| next-0.16 | 19 | 12.7 | 16 | 16 | 29 | 9 | 4.2 |
| what the user says first, in instructions and tool | 23 | - | 19 | 32 | 55 | 22 | 3.7 |
| next-0.16 and a line on 44% of the prompts | 25 | - | 17 | 45 | 48 | 19 | 3.4 |
| the user first, own findings narrowed ("lean") | 18 | - | 13 | 7 | 21 | 6 | 4.3 |
| lean and the line on 44% of the prompts | 25 | 17.8 | 20 | 25 | 39 | 10 to 12 | 3.6 |
| **lean and the line on 24% of the prompts** | 19 | 16.2 | 16 | 24 | 30 | 9 to 10 | 3.4 |
| the same, "each rule as a memory of its own" | 20 | 17.2 | 19 | 29 | 43 | 13 | 3.6 |

So most of the gap in `eval/hear` was the measure: counted the same way, next-0.16 as shipped stores 19 of 28, not a
third. Eleven of the 28 come from one developer, who pasted lists of rules; an agent sums such a list up in one memory or
splits it, by chance. Counted by message (each message gives the share of its R sentences that are stored) the reminder
helps: outside that developer 11 of 17 become 15 or 16.

## The change that was tested, and taken out again

`src/tell.rs` (commit `a3b64c7`): when a message sounds like a standing order (fixed patterns, about one prompt in four), the prompt hook
adds one line that asks the agent to save what will still hold in a later session, once. The instructions and the `remember` description name what the user says in passing first, and of the agent's own
findings only what took effort and the code does not show. The stop question is untouched and nothing is quoted.

## The rule, written before any new developer was read

Test: 24 datasets of developers none of whom is among the 25 of `eval/hear` (one is a community collection with several
contributors, counted as one), same conditions of licence and access, at least half their prompts in English. Whole
sessions at random (seed 5) up to 120 prompts for the six largest and 40 for the others: **980 prompts**, 224 sessions.
SHA-256 `cd3cef45a79f499e1c808e31aba899b4bb697e49ca7b3e249f59f30353224b12`. Labels as in `eval/hear`: both judges read
every prompt, one reader settles the splits before hippo's output on them exists. Agent: Haiku 5.5. Compared with the
next-0.16 build (`c1e3f27`). Run once. Where the two judges of the results differ, both counts are given and a point is met
only if it is met by both.

1. **More is stored.** Counted by message (above), at least 1.2 times as many R sentences as with next-0.16, and more
   developers gain than lose. Counted singly, no fewer; F and P sentences together, no fewer.
2. **What is saved is worth it.** The share of L and K among the saved memories is at most 5 points below next-0.16's.
3. **Needless saves** per 100 prompts: at most 1.25 times next-0.16's.
4. **Tokens.** Instructions and tool descriptions together at most 100 tokens longer; the added line at most 70 tokens, on
   at most a third of the prompts; no more stop questions than next-0.16.
5. **Copies.** Extra copies per stored sentence: at most 1.25 times next-0.16's.
6. **Live.** With Haiku 5.5 (12 new sessions, twice each) more of the lasting things are stored than with next-0.16. With
   Sonnet 5.6 (as many of them, once each, as the money allows) no fewer. Orders for one task stored as if they lasted: at
   most one more than next-0.16. Cost per session at most 15% higher
   (an extra save is an extra call; in development it was $0.023 against $0.019).

All six: ship. Point 1 or 6 missed: drop the reminder. Another one missed: hold.

Labelled before any output of hippo on these prompts existed: 24 R sentences in 24 messages of 10 developers, 30 F, 5 P
(both judges on 40 of the 59; the others settled by the reader). SHA-256 of the labels
`528e3aa5a466c0010608599223b573d4c03bf9c70ce59e082c944d9f1ca2f07b`. Two of the 24 datasets turned out to be the same
developer's; a sentence found in both counts once. 24 sentences are few: only a large difference can show.

## Result: points 1, 2, 4 and 5 missed, so the reminder is dropped

980 prompts, 24 R sentences. Each cell: by Haiku / by Sonnet as judge.

| | next-0.16 | with the reminder |
|---|---:|---:|
| R sentences stored, of 24 | 18 / 16 | 18 / 19 |
| F and P sentences stored, of 35 | 22 / 22 | 29 / 27 |
| extra copies per stored sentence | 0.17 / 0.21 | 0.34 / 0.22 |
| memories saved per 100 prompts | 33.3 | 26.5 |
| of them L or K | 63% / 72% | 59% / 66% |
| needless per 100 prompts | 12.0 / 9.4 | 10.4 / 8.6 |
| stop questions (in vain) | 39 (1) | 41 (5) |

1. **Missed.** 1.00 and 1.19 times as many, not 1.2 by both. Developers who gain and lose: 1 and 1 by Haiku, 4 and 1 by
   Sonnet. (Each message held one R sentence, so counting by message is the same.)
2. **Missed** by Sonnet: 6 points lower (4 by Haiku).
3. Met: 0.87 and 0.92 times.
4. **Missed** by two questions. The texts met it: 72 tokens more in instructions and tools, a line of 54 on 20% of the prompts.
5. **Missed** by Haiku: twice the copies.
6. Met as far as it was run. Haiku, 12 sessions **once** and not twice: 11 of 13 lasting things stored against 8, no order for
   one task kept for good by either, $0.018 a session both. Four gained, one lost: no proof. One reader who knew the arms counted
   these. **Sonnet was not run**: the money was gone.

The patterns were fitted again: they reach the messages of all 19 R prompts in development and of 13 of 24 here.

## What to keep from it

- **next-0.16 as shipped stores 16 to 18 of 24 lasting instructions** of new developers when unasked saves are counted, and
  8 of 13 in live sessions. The 15 of 45 in `eval/hear` counted only silent capture and answers to the stop question. The
  gain of the CLAUDE.md line there came mostly from that difference.
- What is left to win is not in hearing more: about a third of what is saved is needless, 9 to 12 memories per 100 prompts,
  and in development every wording that stored more also saved more that nobody needs.
- "What the user says first, own findings narrowed" on its own cut needless saves in development (6 against 9 per 100) with
  one R sentence fewer and three F fewer. Not tested on new developers.
- In live sessions, where the agent is busy, the reminder looked better than in the replay. A test of it needs live sessions
  in number, not another replay.

Limits: the replay shows one step per prompt, not the work that follows; one run each; the saves at unlabelled prompts are a
sample of one in four, each counted four times. The judges give a saved memory the same letter in 58% of the cases.

**Silent capture** (`40ef795`, kept): on 5,104 real prompts of 32 datasets it keeps 10 statements where next-0.16 keeps 12. The
two that are gone were both wrong ("I used the …" read as a preference); nothing else changed.
