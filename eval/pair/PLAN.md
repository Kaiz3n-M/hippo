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
