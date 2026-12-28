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

## Result (hippo 0.22.0, 27 December 2026)

Tasks with the **whole** decision in the reply; in brackets the 95% interval from the 28 bugs. Raw forms: 60 tasks. `policy`, `named`: 61.

| store `own` (as the benchmark builds it) | `messages`, raw | `whole`, raw | `policy` | `named` |
|---|---:|---:|---:|---:|
| prompt hook | 27 (34-58%) | 22 (27-47%) | 10 (3-31%) | 26 (25-61%) |
| `recall`, bug report as the query | **47** (67-90%) | 58 (92-100%) | 14 (10-39%) | 41 (50-83%) |
| the first 1 / the first 3 | 28 / 38 | 52 / 55 | 8 / 8 | 32 / 35 |
| the first 10 | 47 | 58 | 14 | 41 |
| `recall+name` | 50 (73-93%) | 58 (92-100%) | 24 (22-58%) | **60** (95-100%) |
| second look: after an edit / after the failed test | 12 / 10 | 25 / 25 | 7 / 2 | 33 / 38 |
| text search, as long as `recall` | 52 (79-94%) | 60 | 35 (40-75%) | 57 (85-100%) |
| text search, the first 1 / 3 | 28 / 38 | 55 / 60 | 18 / 25 | 45 / 52 |
| text search in the hook's room | 35 (49-68%) | 55 (its first note is never too long) | 31 (33-69%) | 53 (75-97%) |

| store `all` | `messages` | `whole` | `policy` | `named` |
|---|---:|---:|---:|---:|
| prompt hook | 33 | 10 | 11 | 28 |
| `recall` | 58 | 60 | 15 | 45 |
| `recall+name` | 60 | 60 | 24 | 61 |
| second look: edit / failed test | 4 / 8 | 30 / 44 | 7 / 3 | 30 / 42 |
| text search, as long as `recall` | 60 | 58 | 33 | 57 |
| text search in the hook's room | 38 | 58 | 31 | 55 |

By source, `own`, `messages`: `recall` commits 27 of 27 (each time as the first note), conversations 18 of 27, amended 2 of 6; the hook 21, 6 and 0. The eight tasks seen before the rule: `recall` 4, hook 1.

**Against plain text search** hippo is not ahead anywhere in store `own`, and behind where the difference is clear. `recall`: `messages` -8 points (-18 to +2), `whole` -3 (-8 to 0), `policy` -34 (-52 to -18), `named` -26 (-42 to -11). Hook: `messages` -13 (-24 to -3), `policy` -34 (-53 to -17), `named` -44 (-65 to -23). The material suits text search: the decoys are about other modules, and the bug reports use words of the sources. Text search is never silent, but with a store of decoys only hippo's hook also showed something for 57 of 61 bug reports (`messages`; 0 of 61 in `whole`).

**`policy` was no upper limit.** The bare rule ("round half-cents DOWN") is found far less often than the raw sources, because it says neither what it is about nor what went wrong. A commit with symptom, names and rule was always first.

**`kept`**: from 858 user messages the hook saved 9 notes by itself. Fragments of six decisions are among them ("Never drop silently."), no whole decision. So without an agent that writes notes, hippo has nothing of these conversations.

**Amended**: in `own` `recall` gave the new rule whole in 2 of 6, both times with the old one beside it; in 2 more the old one without the new. Nothing marks the old one as outdated: without a key, or `replaces`, hippo does not know. In `all` an old one was shown in 9 of 18 tasks of these bugs.

**A turned-down proposal without the whole rule** was in 7 of 60 replies of `recall` (`own`, `messages`), in 2 of the hook's.

Length: `recall` some 4,000 characters in `messages`, more than its usual reply, as these notes are long; the hook 900.

### What was missed, and why

| `own` | `recall`, `messages` | hook, `messages` | `recall`, `policy` |
|---|---:|---:|---:|
| ranked too low | 9 | 12 | 34 |
| no shared word | 0 | 1 | 13 |
| found, but longer than the hook's 1,000 characters | - | 9 | - |
| in the first ten, no room | 1 | 7 | 0 |
| in the first ten, under the threshold | 1 | 2 | 0 |
| outdated version shown | 2 | 2 | - |
| *missed* | *13* | *33* | *47* |

No decision was missed for want of a findable form: nearly every conversation ends with a message that states the whole rule.

- **A best note that is too long silences the hook.** It stops at the first note that does not fit its 1,000 characters. For six commits hippo had the right note in first place and said nothing. In `whole` that is 32 of 38 misses.
- **The right note is often not even rated.** In 11 of 13 misses of `recall` in `messages`, and all 47 in `policy`, it was not among the 20 that `--explain` lists; text search had it in its first ten in 7 and 17 of them. The summary at the end of a conversation is long, the bug report is a paragraph, and chatty notes come first.
- **The start of the conversation is found, its end not.** In every one of the 13 misses a message of the right conversation was in the reply.

### General changes that would help (none built)

1. Hook: shorten a note that does not fit, or go on to the next, instead of stopping.
2. Keep a few of the 20 rated places for the best matches by words alone.
3. Split a long query into sentences, each with a few places. Tried from outside, after the rule, so only a hint ([sentences.py](sentences.py)): the first three for each sentence, in `all`, found 27 instead of 15 in `policy` and 47 instead of 45 in `named`, with shorter replies.
4. What an agent is told to save: the symptom, file and function, and the rule, not the rule alone (`policy` to `named`: 14 to 41; with the name in the question 24 to 60).
5. Notes of one conversation: when one is found, the last one too.

Each has to be proved on other material; these tasks stay an outside test.

### What this says about real use

- Raw messages show whether hippo finds a decision **if** somebody stored everything. hippo does not. In use an agent writes the notes, and how good those are is not measured here.
- `named` with `recall+name` (60 of 61) is what is possible with a good note and a good question, and there hippo misses nearly nothing. The gap is in the hook, which has only the prompt.
- An agent with a bug report would mostly open the file first and ask in its own words; a report pasted as the query is the harder case.
- That a decision is in the reply does not mean that an agent uses it.

### Not checked, and slips

- `omdset` has no source in the data. The benchmark's memory of the history tasks would also hold the real history of `boltons`; here it is only the two commits.
- `gold.json` was read by one reader, the same who wrote the runner.
- The second look's edit is the function as it stands, not an agent's edit; its error text is the test's source, not real output.
- The first run asked the second look after `recall` on the same server in `all`, and a note already given is not told again. It was run again, with the looks first; all 427 other replies compared came out the same. `own` was not affected.
- The rule called `policy` an upper limit; that was wrong. The group "found, but longer than the hook's 1,000 characters" was added after the first results, split off from "no room".
- Whether the order of the questions matters was checked on 12 tasks: the same replies from a fresh server.
