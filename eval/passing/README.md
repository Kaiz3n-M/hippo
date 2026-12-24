# Lasting things said in passing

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
