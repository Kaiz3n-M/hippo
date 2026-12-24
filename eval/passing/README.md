# Lasting things said in passing

**Neither way ships.** A fell to real prompts, B missed two points of its second blind test (at the end). Neither is in the tree: commit
fc41228 has the code of both, 88daab4 that of B as last tested; `live.py`, `closing.py` and `reread.py` need a build of it.

`eval/needless` found that of 72 lasting things a developer lets drop while asking for something else, 0.16.0 stores 27
or 28; of 24 the developer asks to remember, all. Two ways to store more of them:

- **A, on by default, CPU only** (`src/passing.rs`). A linear classifier over the first stage's embedding of each clause
  and about 100 words marks what sounds lasting. The agent has its chance to save it with that message. What no memory
  holds by the next message, or by the next session's start, is quoted to the agent once, in the prompt hook's or the
  brief's text. No question, no extra turn. The clauses (secrets masked, two a message) lie in the session's state file until the next
  message, and go with that file.
- **B, opt-in** (`src/model/passing.rs`, model mode's stage `passing`, to be named in `HIPPO_LLM_STAGES`; A is then off).
  When a session ends, a small model reads the user's messages since the last reading and the closest memories, and
  names what will last and is not stored. A fact whose quote is not in its message word for word is dropped. Saved with
  source `passing` and the tag `in-passing`.

How A differs from what was dropped before: `eval/tell` added the same general line to messages matched by fixed patterns, at
the moment the agent starts on them; `eval/hear` stopped the agent with orders found by patterns, which heard 4 of
45. A quotes what is still missing after the agent had its chance, facts as well as orders, found by a fitted classifier.

## Development

Classifier: 384 messages written by Sonnet 5.6 (`messages.py`), 207 with a lasting thing; fourfold cross-validation: at the
threshold used it hears 82% of the lasting things and marks 14% of the other messages. Live, on the 12 projects of
`eval/needless` once each, Haiku 5.5 as the only judge, lasting things stored of 36: a question at the end of the turn 30,
the next message 27, the model 32; 0.16.0 had 27 of 72. The question came on 45% of the prompts and took 16% more
steps, so it was dropped for the next message.

## The rule, written before the test set exists

Test set: 24 new projects (`gen.py`, Sonnet 5.6, which is told nothing of hippo, memory tools or this code), three sessions of three
messages, 72 lasting things, 24 asked for. Live Claude Code with Haiku 5.5 (`live.py`), once per arm: 0.16.0, A, B. One frozen
build for A and B. Judges: Haiku 5.5 and Sonnet 5.6, not told the arm (`judge.py`); a point holds only if it holds by both. A and
B are each compared with 0.16.0 and each ships or not on its own.

1. **More stored.** At least 15 more of the 72, exact two-sided McNemar test over the things p < 0.05, and more projects
   gain than lose.
2. **Rubbish.** Needless memories kept for good (letters D, S, M, X): at most 4 more per 100 prompts than 0.16.0, and at most
   25% of all kept for good. One-off orders kept as if they lasted (X): at most one more.
3. **The task.** Requests met (`tasks.py`, D): at most 4 points below 0.16.0, of 216.
4. **Asked for**: 24 of 24, or no fewer than 0.16.0.
5. **Cost.** A: a session costs at most 10% more and takes at most 10% more seconds; the added text is at most 120 tokens in the median case.
   B: at most 3,000 tokens in and out per session, and nothing waits for it.
6. **Recall unchanged.** `hippo bench` on eval/dataset.json and eval/dev_dataset.json gives the same figures as 0.16.0; the
   prompt hook takes at most 10 ms more (median).

All six: ship. Point 1 missed: drop. Another missed: hold. Run once; the figures are reported whatever they are.

Before the freeze the reminder was narrowed to the quoted things ("nothing about the work itself") and clauses that say
themselves that they hold only now were left out: 12 of 12 on four development projects. Frozen build of A and B, SHA-256
`1f94cfd7cb286ac319cb21f915c0592166015cd67493dafc33c662b4012a3b94`; 0.16.0: `afbd5eab534141573eb315330cce7a8629e9ecc56f3918873f7fbcf88bc7e7d6`.
Test set written after that, SHA-256 `055bc86232a4af40db7e09456c47ae66ab93e95c4cc95855e509261d49d2c9af`. Its writer, unprompted, chose bell-ringing
and birds of prey again for most projects, as in development.

## Result: both hold, each for one point missed

216 prompts an arm, run once, no errors. Haiku judged all 24 projects. **Sonnet judged only the first 17 (51 things)**: the money
was gone. That cannot turn either verdict, since a point must hold by both judges and each miss below stands without Sonnet.

| | 0.16.0 | A, reminder | B, model |
|---|---:|---:|---:|
| lasting things stored, Haiku, of 72 | 19 | 50 (+31 -0, p < 1e-9) | 69 (+50 -0, p < 1e-14) |
| the same, Sonnet, of 51 | 13 | 39 (+26 -0) | 50 (+37 -0) |
| projects that gain / lose, Haiku | | 19 / 0 | 24 / 0 |
| asked for and stored, Haiku of 24, Sonnet of 17 | 24, 17 | 24, 17 | 24, 17 |
| kept for good, Haiku | 69 | 111 | 138 |
| needless per 100 prompts, Haiku / Sonnet | 5.1 / 9.2 | 7.9 / 10.5 | **10.2** / 11.8 |
| needless share, Haiku / Sonnet | 16% / 28% | 15% / 20% | 16% / 18% |
| one-off orders kept (X), Haiku / Sonnet | 1 / 4 | 2 / 4 | 1 / 5 |
| requests met, of 216 | 179 | 186 | 191 |
| cost of a session | $0.0178 | **$0.0200 (+12%)** | $0.0181, and $0.0005 for the reading |
| seconds a project, mean / median | 140 / 142 | **161 / 146** | 141 / 141 |

| point | A | B |
|---|---|---|
| 1 more stored | met | met |
| 2 rubbish | met: +2.8 and +1.3 per 100 | **missed**: +5.1 by Haiku, the bar is 4 (+2.6 by Sonnet) |
| 3 the task | met | met |
| 4 asked for | met | met |
| 5 cost | **missed**: +12% cost and +15% seconds in the mean (+3% in the median), the bar is 10% | met: 1,887 tokens a session, 4 s in the background |
| 6 recall unchanged | met: same figures, hook +0.6 ms | met |

The reminder is about 100 tokens (126 at most) and came with 60 of 160 written messages in a row.

## What this does not say

- **No real user's prompt was tried.** The classifier is fitted on messages Sonnet wrote and tested on messages Sonnet wrote.
  `eval/hear` saw patterns go from 26 of 40 in development to 4 of 45 on real developers. On `eval/capture.jsonl` an early
  threshold marked 54 of 175 prompts that hold nothing lasting. B does not depend on the classifier.
- The test's subjects (bell-ringing, birds of prey) are those of the development projects. Each message set holds one lasting thing in
  three messages, more than real work does, so rubbish per useful memory will be higher there.
- One run an arm, Haiku 5.5 as the agent only. Seconds were taken on a loaded machine.
- `live.py` calls the SessionEnd hook itself, once a session; that Claude Code fires it so was not tested. Agents without that hook
  are read at the start of a later session, tested with a unit test only.
- In development two test agents searched the whole disk for a missing file (names only); `live.py` now refuses that, in every arm.
- The 0.16.0 build is of the commit before ec65580, which only takes out two needless borrows.

# Second round

## A is dropped: it does not survive real prompts

`mark.py` ran the classifier over the openly licensed prompts that `eval/hear` and `eval/tell` used (their READMEs say how to fetch them): 23
sets, 20 developers, 1,726 prompts, at most 250 each. It marked 367 (21%). Of 100 marked ones drawn at random and read by hand (one reader), 6 held a
clearly lasting thing and 3 perhaps; of 150 unmarked ones hardly any did. The code is out of the tree (commit fc41228 has it).

## B, changed on development data

- **What was needless.** Of the 15 needless memories (Haiku's labels) the reading itself had saved, nearly all were values or
  behaviour the developer wanted put into the project's files, or already there ("status should read DONT FLY", "add.py
  stamps each entry with the date"). The prompt now says to leave those out, and asks whether an assistant on an unrelated
  task next month would do something wrong without the fact. Re-read offline (`reread.py`), the first blind set, now used up, gave by Haiku
  66 of 72 things (69 before) and 5.6 needless per 100 prompts (10.2 before; 0.16.0 had 5.1). The prompt was changed on this set: that is no test.
- **Real sessions.** 90 of the same developers' sessions (734 prompts) gave 54 facts, with 2,600 tokens a session. No labels; read by hand, most would
  help later, some are the project's own documents again.
- **Only what is typed after the stage was turned on** is read; before, the past week's sessions would have been.
- **Closing** (`closing.py`, real Claude Code 2.1.358, own config, a model that takes 6 s): the SessionEnd hook ran and the fact was saved after `-p`,
  `/exit`, ctrl-d, a closed terminal and SIGTERM. The hook took 0.06 to 0.1 s and the program was gone within 0.8 s, 6 s before the model answered. After
  SIGKILL nothing was saved until the next session started, which read the killed one (its 15 idle minutes were simulated).
- `live.py` now runs every command of the test agents in a macOS sandbox without network and without the user's files, and refuses the file tools
  any path outside the project; probed with `cat`, `find`, Read, Glob, Grep, `curl` and writes to temporary folders before the first run.

## The second rule, written before the second test set exists

The same six points and bars as above, for B only. Test set: 24 new projects of three sessions (`gen.py … fields`), each in a field of its own named
beforehand, with no bells, birds, kilns or crafts, and no lasting thing about an old Python, a printer or a small screen. Three arms, once each:
0.16.0 (`afbd5eab…`), this build with the stage off, this build with `HIPPO_LLM_STAGES=passing`. Every point that compares must hold
**against 0.16.0 and against the stage off**, by both judges, Haiku 5.5 and Sonnet 5.6, on all 24 projects. If a judge's answer is missing for a project, it is asked again. Any
point missed: B is dropped, with no third try. Frozen build, SHA-256 `f56c65b5dfbc80c4e4f0a3235799cbe13de34fa0684e1305698833497f45a895`.
Test set written after that, SHA-256 `a4ac37f77435fee5833e0cde9bc798ce9b72ec47ebddebb5af03a54c66a122d2`.

## Result of the second test: B is dropped

216 prompts an arm, run once, no errors; both judges on all 24 projects.

| | 0.16.0 | stage off | B |
|---|---:|---:|---:|
| lasting things stored, of 72, Haiku / Sonnet | 14 / 13 | 19 / 18 | 67 / 69 |
| B's gains and losses, Haiku; Sonnet | +54 -1; +56 -0 | | |
| projects that gain / lose against 0.16.0, Haiku; Sonnet | | 7 / 5; 7 / 5 | 23 / 1; 24 / 0 |
| asked for and stored, of 24, both judges | 24 | 23 | 24 |
| kept for good | 68 | 81 | 133 |
| needless per 100 prompts, Haiku / Sonnet | 6.9 / 9.3 | 12.0 / 11.6 | 8.8 / 11.1 |
| needless share, Haiku / Sonnet | 22% / 29% | 32% / 31% | 14% / 18% |
| one-off orders kept (X), Haiku / Sonnet | 0 / 2 | 0 / 1 | 0 / **3** |
| requests met, of 216 | 196 | 187 | **183** |
| the same by session, of 72 each | 66, 66, 64 | 62, 65, 60 | 58, 62, 63 |
| cost of a session | $0.0194 | $0.0196 | $0.0196, and $0.0005 for the reading |

| point | B |
|---|---|
| 1 more stored | met, p < 1e-14 by both judges |
| 2 rubbish | needless: met, +1.9 and +1.8 per 100 against 0.16.0, fewer than with the stage off. One-off orders: **missed** against the stage off by Sonnet, +2 where +1 was allowed |
| 3 the task | **missed** against 0.16.0: 6.0 points lower where 4 was allowed (+10 -23, p = 0.035). Met against the stage off: 1.9 lower (+20 -24, p = 0.65) |
| 4 asked for | met |
| 5 cost | met: 2,034 tokens a session, about 4 s in the background |
| 6 recall unchanged | met: same figures; prompt hook 126 ms against 130 |

Seen afterwards, which changes nothing in the verdict:

- B lost most requests in the first session of a project (58 against 66), before any reading had saved anything, and the build with
  the stage off lost 9 against 0.16.0 as well (+11 -20, p = 0.15). So the loss may be chance or lie in what else changed since 0.16.0, and is unlikely to come from the
  reading. One run an arm with one judge of the task cannot tell these apart.
- The three one-off orders were saved by the agent itself, not by the reading; three things are too few for that bar to mean much.
- The build with the stage off kept more needless memories than 0.16.0 (12.0 against 6.9 per 100 by Haiku, 11.6 against 9.3 by Sonnet).

## Is the loss with the stage off in what else changed since 0.16.0?

Checked afterwards, without a model (`same.py`): the messages, memory calls and logs of all 72 runs were played again through 0.16.0
(with its stack fix) and through next-0.17, which has none of this stage's code, and everything hippo gave back was compared: the text of
the hooks, the tool list, the replies and the stores. 3,681 of 3,682 are the same byte for byte. The other is the question at the end of a turn in one session; ten
repeats with each build gave it 1 time in 10 with 0.16.0 and 3 in 10 with next-0.17: it depends on whether two events fall in the same second, and the replay
squeezes a session into seconds.

So in these sessions the changes in next-0.17 gave the agents nothing different to read, and chance is the likeliest reason for the 187 against
196. Two limits: the build tested with the stage off was not kept, so it was not itself replayed, and sessions of another kind
("let's carry on", a mistake put right) do see the new notes.
