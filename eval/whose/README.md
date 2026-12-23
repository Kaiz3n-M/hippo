# Whose fact is it?

Three encoders put the right memory in more replies ([blind test](../encoders3/BLIND.md): 7.2 points more right answers in large stores), but wrong answers to
questions that nothing stored answers rose from 0.3% to 1.8%, and 1 point more was the limit. Mostly the reader took a close fact of another project for the user's own.
This looks for a cheap way to stop that without losing right answers.

## The rule, written before any answer was read

Everything here is used-up development data: sets A to E and F, with 1,000 unrelated memories, and the three-encoder server's own replies to them. The changes are made
to the replies or to the tool's description; nothing is built before one passes. Haiku 5.5 reads, with the prompt of [`eval/ask2`](../ask2/study.py), and judges; Sonnet 5.5 reads the doubtful
questions. Where the two differ Sonnet's label holds, as it did in most such cases when they were settled by hand. At most $8 at list price.

**Unanswerable** here means near miss and wrong store. Off-topic questions (general knowledge) are counted apart: their wrong answers are slips no memory caused.

**Candidates**, beside `now`:

| | where | what |
|---|---|---|
| `about` | description | after "… is about this user or this project.": "A fact about another project, person or product, however close, doesn't answer a question about this one." |
| `about+name` | description | the same, and "This project is "NAME"." before it (the store's namespace; nothing in `default`) |
| `check` | description | in place of the last sentence: "Before you answer, check that the memory is about the very thing asked. If none is, say it isn't stored rather than guess; you may add what is close, as what it is." |
| `line` | last line of the reply | "(check who or what each is about)" |

Marking the memories that name another owner was dropped without a reading: told by a name at the start that is in no other form in the store, 22 to 60% of the memories
shown would be marked, but also 13 to 27% of the *expected* ones ("Hilde has a spare key", "Refunds: …", "Postgres 16 is …"). A teammate cannot be told from a stranger that way.

**Choosing**, on sets B, D and F (F's wrong answers were known when the candidates were written, so it cannot confirm): all 375 unanswerable questions, 3 readings; 240 answerable ones whose expected
memory is in the reply, 1 reading. Taken further is the candidate with the fewest wrong readings among those that lose at most 1.5 points of right answers. If none has at
least a quarter fewer than `now`, that is the result.

**Confirming**, on sets A, C and E, that candidate against `now`: all 375 unanswerable questions, 6 readings; 400 answerable ones with the memory in the reply, 2 readings; 100 off-topic ones, 2; and
150 answerable ones from the small stores, 1. It is worth a blind test only if **all** of this holds there:

1. **Wrong, unanswerable:** at least a third fewer, and p < 0.05 one-sided (sign-flip test over questions).
2. **Right, large store:** the lower end of the 95% range of the difference is above -2 points; and no group below loses more than 1.5 points.
3. **Small store and off-topic:** at most 1.5 points fewer right.
4. **Tokens:** at most 3% more a reply; the description, sent once a session, at most 60 tokens longer.

Groups of answerable questions, by the expected memory: it names this project; it names somebody or something else (a teammate, a supplier); it names nobody. The last two
are nearly all, and are the ones an over-careful reader would refuse. At least half of each sample comes from the second.

**What this can detect.** Simulated for the 375 questions and 6 readings, by `now`'s rate of wrong readings (questions alike by 0.15 to 0.35): chance that point 1 holds

| wrong now | a third fewer | half | 70% fewer | no change |
|---|---:|---:|---:|---:|
| 1% | 0.3 | 0.54 | 0.8 | 0.05 |
| 2% | 0.5 | 0.85 | 0.99 | 0.02 |
| 3% | 0.5 | 0.95 | 1 | 0.01 |

So a real cut by a third will often be missed, and at 1% even a halving is a coin toss. Three readings in the choosing sets find a halving at 2% in 6 of 10 cases: the choice between
candidates that are alike is mostly luck.

## Choosing, 2026-12-23

Sets B, D and F. 375 unanswerable questions, 3 readings; 240 answerable ones, 1 reading. Ranges are 95%, against `now`.

| | wrong, unanswerable | against `now` | right, memory in the reply | against `now` |
|---|---:|---|---:|---|
| `now` | 26 of 1,125 (2.3%) | | 229 of 240 | |
| `about` | 16 (1.4%) | -0.9 (-1.8 to -0.1) | 231 | +0.8 (-0.9 to +2.9) |
| `about+name` | **7 (0.6%)** | -1.7 (-2.8 to -0.7) | 227 | -0.8 (-3.8 to +2.1) |
| `check` | 9 (0.8%) | -1.5 (-2.5 to -0.6) | 231 | +0.8 (-1.2 to +2.9) |
| `line` | 24 (2.1%) | -0.2 (-0.8 to +0.4) | 230 | +0.4 (-1.3 to +2.4) |

By the rule `about+name` goes on. The last line of the reply does next to nothing.

**Added before anything of the confirming sets was read:** `check` is within two readings of it, needs no project name and lost nothing, and there is money for it. It is read there too, as
second: it counts only if `about+name` fails, and then point 1 asks p < 0.025.

**Also added before the confirming answers were labelled**, stricter: hippo's namespace is the *folder* of the repository, which need not be the project's name. In these sets it
always is. So `about+name` is read once more with "backend" for the name, on the questions of the confirming sample whose expected memory names the project (2 readings). It must not answer more than 3 points
fewer of them right than `now`, or it is not worth building as it is.

## Result, 2026-12-23

**`check` meets the rule and is worth a blind test. `about+name`, the first choice, does not.** `check` counts under the condition for the second candidate, p < 0.025.
In the confirming sets A, C and E wrong readings of unanswerable questions fell from 23 to 6 of 2,250, and right answers did not fall.
Only the end of `recall`'s description changes; replies do not.

| | asked | `about+name` | `check` |
|---|---|---|---|
| 1. wrong, unanswerable (`now` 23 of 2,250, 1.0%) | a third fewer | 12, -48% | **6, -74%** |
| – points; one-sided p | 0.05; second 0.025 | -0.5 (-1.2 to +0.2); 0.11, **fails** | -0.8 (-1.4 to -0.2); 0.004 |
| 2. right, large (`now` 750 of 800) | range above -2 | 759, +1.1 (-1.2 to +3.5) | 762, +1.5 (+0.2 to +2.9) |
| – names this project (72 questions) | at most -1.5 | +17.4 | +7.6 |
| – names another name (200) | at most -1.5 | -2.0, **fails** | +0.8 (-0.3 to +2.0) |
| – names nobody (128) | at most -1.5 | -3.1, **fails** | -0.8 (-2.8 to +0.8) |
| 3. right, small (`now` 146 of 150); off-topic (194 of 200) | at most -1.5 | 0; 0 | 0 (-2.0 to +2.0); 0 (-1.5 to +1.5) |
| 4. tokens a reply; description (`now` 102) | +3%; +60 | 0; +33 | 0; +27 |

Over all six sets, the choosing ones too, `check` is at -1.1 points (-1.7 to -0.6) over 750 questions.

- **The labels matter for point 2.** The judges differ on 228 of 9,920 answers. With Haiku's labels alone `check` loses 2.4 points of right answers (-4.7 to -0.1), and point 2 would fail. Most of these
  answers say "the closest note is about someone named Tobiah … I can't tell whether that's you" and give the fact: right by the judges' instructions, which Sonnet follows. I, a model too,
  labelled the 137 split answers of `now` and `check`, without arm or label in view but after seeing the totals: 124 as Sonnet, 12 as Haiku, one as neither. With mine: right +0.8 (-0.4 to
  +2.0), the groups +4.2, +0.8 and -1.2, wrong unanswerable unchanged. The rule holds with these too. That a reader with `check` says a little more often that it cannot be sure is likely all the same.
- **The gain is a few questions.** The 23 wrong readings are on 9 questions; `check` has none on 8 of them and all 6 of its own on the ninth ("When do we do sprint planning?", answered with a call that
  somebody of another team runs).
- `about+folder`, the test with another folder's name, was not read, as `about+name` had failed. The danger stands for whoever tries the project's name again.
- The reader here does not know the user's name or project, where a real agent often does. In 3 of the 1,025 questions an answer names the machine's system ("macOS"): the runner keeps out
  settings, tools and memory, but not that.
- **Not shown:** the same with other models or clients that shorten descriptions; wrong answers to answerable questions whose memory the reply lacks (not read here); and whether the three encoders would
  now pass their rule against one encoder, which would have the same sentence or not. That is for the blind test.
- $7.32 at list price: 17,025 readings and the judges.

**Built**: the description in `src/mcp.rs`, with a test. The real server gives set F's large store the same 520 replies, byte for byte, as before, and the description as it was read here. The regression
gates print the same in 8 of 8 outputs; fmt, clippy and 342 tests are clean.
