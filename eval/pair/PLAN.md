# Two small remedies: the second note, and an old file against a newer note

Written before any measurement. Both causes were seen in [eval/real](../real/PLAN.md) and again in eval/months (4 of 120 questions each).

## What is known

- `recall` has led from the best match to notes that share its rare words since 0.19.1 ([eval/hops](../hops/README.md)). **The prompt hook does not.** In the four questions lost in eval/months the hook had shown the first note, on top, each time.
- In `recall` the words asked with do not lead anywhere. An agent that has read the first note in the hook writes its name into `also` ("Ilka compaction", "Morwen Adair IT technician"), and so switches off the link that it is after.

## Remedy 1: the second note

**In the hook**: from the notes shown, a live note of the same project that shares a rare name or rare words with one of them (rare in this store) is shown too, if a line is passed. Nothing is added where nothing was shown. **In `recall`**: words that stand only in `also`, and not in the question itself, may lead.

Development: the two used-up sets of eval/hops (12 projects, 499 questions that take two notes, 278 with one fact, 95 near-duplicates, 261 that nothing answers; stores of 245 and of 1,245 notes), and the prompts of the 60 sessions of eval/months in its store of 620 notes, as ordinary messages. The rule is fitted on the first six projects and looked at on the other six; then rule and numbers are written here and **one run on a new small set** decides.

| bar, on the new set | |
|---|---|
| hook: both notes shown, two-note questions | at least 15 points more often |
| hook: characters over all messages | at most 10 % more |
| hook: speaks where nothing stored answers | exactly as often |
| hook: the needed note of single facts and near-duplicates | never lost where it was shown |
| hook: time, median, small store and 10,000 notes | at most 3 % more |
| `recall`: both notes in the first reply, two-note questions | not fewer |
| `recall`: the needed note of single facts | at most 1 fewer |

"All messages" is the mean over the new set's questions of all kinds with ordinary messages of sessions, each half of the weight; it is also given for ordinary messages alone. If `recall`'s part misses its bars, it is dropped alone.

### Fixed before the new set was written

Tried on the used-up sets (12 projects, small and large stores, 499 questions that take two notes; 595 messages of eval/months):

- **`recall`: words of `also` lead too.** Dropped: both notes in 126 instead of 127 of 240 replies (small stores) and 107 instead of 109 (large).
- **Taking the place of the hook's weakest note** instead of adding: loses needed notes (3 to 80 of 1,114, by threshold). Dropped.
- **The reranker reads the first note and a candidate as one text**: by far the best judge (+15 to +21 points with 5 to 9 % more text, up to four readings), but one reading takes 5 ms of a hook of 85 to 110, and four in the same pass as the others 5 to 10 % more. Fewer of the usual readings in exchange lose 15 needed notes. Dropped for the time bar.
- **What is known already**: a sum of six things (how much of their rare words the two share, nearness to the prompt, how rare the rarest shared word is, the weight of the shared words, the note's length, the reranker's score of the first note), fitted as a logistic regression; words in more than 15 notes lead nowhere. Each project judged by a fit on the other eleven: +13 to +19 points by group, 16 on average, for 8 to 9 % more text. **This is the rule** (`Engine::other_half`), one note at most, only for a prompt in English that is not long and does not ask for many, and only behind the reranker.

On these sets the build gives +14.2, +12.9, +18.5 and +17.8 points, loses no note, speaks exactly as often, and finds the second note for three of the four questions lost in eval/months. The gain is close to the bar, so the new set (two projects, some 70 questions that take two notes, each in two sizes of store) may well decide against it.

## Remedy 2: an old file against a newer note

First the cheapest: one sentence in the instructions that the server gives already. No file is looked at by hippo.

**Cases**, new: 24 matters of invented projects. Each in three forms, in a small repository with a git history in which every file has its date:

- *old file*: the note is right and newer; a file still gives the former value;
- *new file*: the file is right and changed after the note, which is now wrong;
- *silent file*: the note is right; the files a careful reader would open do not mention it.

Real sessions (Haiku, Read and Grep, and `git log` if it wants to), hooks and server as installed, the sentence being the only difference. 72 pairs, 144 sessions, one run. The answer is marked by the value it gives as holding.

| bar | |
|---|---|
| *old file* and *silent file* together (48): right | at least 10 points more, lower end of the 95 % range above 0 |
| *new file* (24): right | at most 1 fewer |
| the sentence | at most 60 tokens |
| price and turns | at most 10 % more |

If the base is right in 44 or more of the 48, there is nothing to win and the sentence is not shipped. Up to three wordings may be tried beforehand on six other matters; one is chosen before the run.

## Limits

At most 300 model calls for both. Nothing from sets that are still sealed. What misses a bar is not shipped, and no bar is moved.

# Result

## Remedy 1: the hook part holds, the `recall` part was dropped

New set: 391 notes of two projects, 147 questions, 80 ordinary messages; each in a store of its own notes (small) and with 1,000 unrelated ones (large). One run.

| | bar | small | large |
|---|---|---|---|
| both notes shown, of 70 two-note questions | 15 points more | 8 -> 23: **+21.4** (+12.9 to +31.4) | 5 -> 18: **+18.6** (+10.0 to +28.6) |
| characters | 10 % more | **+6.2 %** over both sizes, half questions and half messages; messages alone +2.5 % | +2.7 % |
| speaks where nothing stored answers, of 45 | the same | 40 -> 40 | 40 -> 40 |
| speaks at ordinary messages, of 80 | | 52 -> 52 | 69 -> 69 |
| a needed note no longer shown | none | none | none |
| time, median (two runs) | 3 % more | +3.8 %, +0.1 % | 10,000 notes: +2.3 %, -3.8 % |

The machine was busy: a build against its own copy came out between -1.6 % and +2.1 % in the same hour, so the time is within the bar on average (+2.0 % and -0.8 %) and not told apart from nothing. `recall` was not touched, so its two bars do not arise.

What this does not show:

- **Two in three second notes still do not come** (47 and 52 of 70 questions lack one of the two).
- **Nothing here says that answers get better.** What was counted is what is shown. The hook also adds a note at 18 of the 45 questions that nothing stored answers (13 in large stores), where it spoke already.
- On questions alone, small stores, the text grows by 11.2 %; the bar is over all messages.
- The weights are fitted on notes and questions by the same kind of writer as the new set. The check from elsewhere is small: three of the four questions lost in eval/months.
- Only English prompts; not long ones, and not those that ask for many things.

## Remedy 2: not shipped, and the fault is the other way round

`matters.py` wrote five projects with six matters each. The agent without any new sentence, on the 24 matters of the four projects that count (72 sessions; the wording's project gave the same picture before):

| the case | right | open | wrong |
|---|---|---|---|
| *old file*, newer note | 21 | 3 | 0 |
| *silent file* | 24 | 0 | 0 |
| *new file*, older note | 19 | 0 | **5** |

The plan ships nothing if 44 or more of the first 48 are right; 45 are. So the other arm was not run. Marks where an answer names both values are mine, by reading; two of the 45 give the newer value but ask to confirm it first. Counted as open they would leave 43, and a sentence would have to be right in every remaining case to gain its 10 points.

- Where the agent opened the old file and named the clash, it gave both dates and said that the note is the newer. It has `git log`; in eval/months it had not, and four of the files there did not match the story.
- **An outdated note is the greater danger**: in 5 of 24 cases (and 4 of 6 while trying) the agent read a note from May, opened no file and gave the former value as current, though the file had been changed in October. A sentence that asks for more trust in notes would make this worse.

Material, stores and answers are kept outside the repository; sha256 of the new set c9d4cdfc3419b8e8…, of the matters bbde28d0df053403….

Calls: 5 for the matters, 90 sessions, 105 for the new set: 200 of 300.
