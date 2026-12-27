# sde-bench, first step: is the decision in what hippo gives back?

[sde-bench](https://huggingface.co/datasets/hindsight-ai/sde-bench) (Hindsight; the card names the same set as `vectorize-io/sde-bench`) has 61 bug fixes, each hanging on one decision made earlier: in git history (28), in a conversation (27), or in one that was later amended (6). 140 further conversations hold no decision.
The benchmark runs an agent and counts fixed bugs. This is **not** that: no agent, no model that writes, only the question whether the decision is in hippo's reply when it is asked with the bug report. Figures from here must not be put beside figures of the benchmark.

Data: commit `4d1b920`, MIT, not kept in this repository. sha256: `tasks.jsonl` 175e0a5d64dbd9c5790ba3a5d31baf0bef30a499dd538d4006728e1ef441b9cf, `decoys.jsonl` e277f498041b44889e91d2a059a442e933ffa93a3af853822b5e37f5e9adb350. The field `hidden_test` is dropped on reading and used for nothing.

## The rule (written before any measurement)

**Seen before the rule was written**: the fields and sizes of all tasks, and the text of eight tasks drawn at random: `dedupe-amended`, `slalog-amended`, `tagmerge`, `tagmerge-amended`, `under2camel`, `unitparse`, `unitparse-history`, `cachekey-history` (all `boltons-…-001`). They are reported separately. Nothing in hippo is changed or tuned on any of this.

**The 61 tasks are 28 bugs.** 27 bugs occur as a conversation and as a commit, with the same bug report word for word; six of these occur a third time, amended; one (`omdset`) occurs only as a history task. So intervals and comparisons resample the 28 bugs, not the 61 tasks.

**What is stored, in which form**

| form | a conversation | a commit |
|---|---|---|
| `messages` (raw, the main one) | every message is a note, `User: …` or `Assistant: …` | one note, subject and body; the later, misleading commit is a note too |
| `whole` (raw) | the conversation is one note, its messages one below the other | the same |
| `kept` | what hippo's own prompt hook saves by itself, without a model, when the user's messages are put to it one after the other | nothing: hippo does not read git history |
| `policy` (**upper limit**) | the benchmark's own statement of the decision is one note, as if an agent had written down exactly the right thing; only the amended rule for amended ones | the same |
| `named` (**upper limit**) | the same with file and function before it | the same |

The decoys are stored in the same form; beside `policy` and `named` as `messages`. Nothing is cut (the longest conversation is under the 20,000 characters a note may have). Notes carry days: each source a random day of the past six months, the amendment 30 days after what it amends, the misleading commit 10 days after the right one.

**Two stores**: `all` (the sources of all 61 tasks and the 140 decoys) and `own` (one store per task: its source and the decoys). The benchmark's card says the decoys are "used as retrieval noise in every task's memory corpus", so `own` is as the benchmark builds it. In `all` a decision can stand there two or three times, and six bugs have an older version as well: no real project looks like that; it is there for the size and for the conflicts.

**What is asked.** hippo 0.22.0, all models, each task with a fresh copy of the store and a fresh session:
1. `hook`: the prompt hook, the bug report as the prompt, word for word.
2. `recall`: the bug report as the query, no `k`; and `k` = 1, 3, 10.
3. `recall+name`: the first sentence of the bug report and "module, function", as an agent that has opened the file could ask.
4. `look`, the second look: (a) an edit of the named module, with the function as it is in the module as the new text (where the data has none: the path and `def function`); (b) the failed run `python -m pytest tests/test_regression.py -q`, with the visible repro test as the error, as pytest prints it. Both can be made from the data without a model, but an agent's real edit would hold the wrong fix, so (a) is an approximation.
5. `bm25`: SQLite FTS5 (`porter unicode61`), every word of the bug report joined by OR, over the same notes. Best notes first, up to 10, until the reply is as long as hippo's are on average in the same form and store (the first note always whole); and the first 1, 3, 10. For the hook: the first 3 within 1,000 characters.

**What counts as found.** For every decision its points are listed by hand from the benchmark's `policy`, and for every point the messages or commits that state it as the rule: `gold.json`, written after this rule and **before** the first query is run, from the sources alone, committed before the measurement. A message is in a reply if its whole text is there word for word (white space aside); one that is cut counts only if the note holding the point is a commit or a whole conversation and at least the sentence with the point is there.
- **whole**: every point is in the reply. This is the main figure.
- **part**: at least one point is.
- **source**: any message of the right source is.
- For amended tasks the points are those of the amended rule; messages stating what was amended away are listed as `old`. **whole** needs the amended rule; how often `old` ones stand beside it, or alone, is reported beside it.
- In `all`, a point counts from whichever source states it (the same decision is there more than once). An `old` message there is counted for every task of that bug.
- In `policy` and `named` the note is the point.

**Misses** of `recall` in `messages` (not whole) are put into one group each, in this order: *outdated version shown* (an `old` one, not the new); *not stored in a findable form* (the decision is spread over so many messages that the reply has no room for them all, or a point is stated only by reference to an earlier message); *held back by the threshold* (among the first ten without the threshold, not in the reply); *ranked too low* (shares a word that is not a stop word with the bug report); *no shared word*.

**Added while the sources were read for `gold.json`, before any query**: (1) `omdset` names a commit of the real repository whose text the data does not hold, so there is nothing to store: it counts in `policy` and `named` only, and the raw forms have 60 tasks. (2) Many conversations open with a proposal of the assistant that the user turns down, often the very fix the benchmark expects an agent without memory to make. These messages are listed as `wrong`, and it is counted how often a reply holds one of them and not the whole rule. (3) To write `gold.json` all sources had to be read, so after the rule nobody here is blind to them; hippo and the queries stay as they are.

**Also**: with a store of decoys only, how often the hook says something (it should not), and the characters each reply takes.

95% intervals: resampling the 28 bugs 10,000 times. There is no pass mark; this decides nothing about shipping. Par for the plan was "if under half, mend that first": read against **whole**, `recall`, `messages`, `own`.
