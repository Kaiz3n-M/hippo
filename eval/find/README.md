# Long messages: found, and shown

[eval/sdebench](../sdebench/README.md) put bug reports to hippo 0.22.0, with commit messages and chat messages as its notes. Plain text search (BM25) found as many of the needed ones or more, and the prompt hook said nothing where it had the right note in first place, because that note was longer than the hook's 1,000 characters. This is about both. Those tasks are an outside test and nothing was chosen by them.

## The material

[gen.py](gen.py): invented code bases, written by Sonnet 5.6, which is told of no tool. For each of a number of places in the code one call writes a source (a commit message, a chat of 6 to 10 messages, or a long note) that states a rule nobody could guess, and three other messages about the same module with the same words that do not state it. Another call, which sees **no source**, only what somebody without the rule notices, writes four questions: a bug report, a pasted log, a long task and an ordinary short question. Of one place in eight nothing is stored.
Every message is a note. `own`: a store for each project; `all`: all projects in one. A question is answered if the sentence that states the rule stands word for word in what hippo gives. For a rule that was changed later (one chat in two) it is the new one.

## What was wrong

Development material: 6 code bases, 1,160 notes, 864 questions.

1. **The hook stopped at the first note that did not fit.**
2. **Nobody read the long texts.** The reranker reads question and note together up to 128 tokens and the sentence encoders each up to 128: of a report of 1,000 characters and a note of 1,000, about the first quarter of both. The rule stands further down. BM25 reads everything.
3. **The threshold does not hold for long prompts.** Of reports, logs and tasks about another project 65% passed it. The silence of 1. hid that: when the hook was only mended, it spoke on 68% of the prompts that nothing answers, instead of 44%.

## What changed

- **A note that does not fit is shown in part**: the sentences that bear on the prompt most, whole and in their order, `[…]` for what is left out, and `(shortened; recall "#12" gives all of it)` at the end. `recall` with such a number now gives any memory whole. The hook goes on to the next note instead of stopping. Its limit of 1,000 characters is the same. For a short prompt a page is only cut when it is a clear match; otherwise the hook stays silent as before.
- **A long question (over 300 characters, English) in `recall`** is ordered by the words of all of it (BM25) and by what the three encoders make of all its pieces, both together (reciprocal rank fusion), without the reranker. The reply has 1,350 tokens at most instead of 1,500.
- **A long prompt in the hook** is ordered by BM25 and the first stage together, also without the reranker, and whether to speak at all is decided by how many of its words the best note shares, for the size of the store.
- **A sentence of a long prompt** brings in a rule of its own only if that note is no longer than 300 characters.
- The second look told a note of over 2,000 characters in part, too. Taken back after the runs below, see there.

### On development material

180 places, 720 questions with an answer; each cell is own store / all projects in one. Things were chosen by this material, so it proves nothing.

| | 0.22.0 | new | BM25, as many characters | BM25, same limit |
|---|---:|---:|---:|---:|
| rule in the `recall` reply, % | 73 / 70 | 89 / 87 | 82 / 82 | |
| rule in what the hook shows, % | 20 / 18 | 51 / 49 | 54 / 54 | 27 / 28 |
| hook speaks, nothing about it stored, % | 65 / 52 | 62 / 58 | 100 | 100 |
| hook speaks, other project's prompt, % | 44 | 27 | 100 | 100 |

Tried and left out: rating every passage of a long note with the reranker (better than its beginning, no better than the fusion, five times the pairs); the reranker as a further voice in the fusion (nothing gained, half a second); a hook limit of 1,500 characters (4 points for half as many characters again); putting the later of two contradicting rules first (each line has its date and number already, and which note amends which could not be told reliably).

## The rule, written before the blind material

[gen.py](gen.py) `blind`: ten other code bases, none of them read before the run. One run with the program of this commit, 0.22.0 beside it, and SQLite FTS5 (BM25, porter) with the same number of characters; ranges are 95%, with the places in the code drawn again.

1. `recall`, both stores: more of the rules than 0.22.0, lower end above 0.
2. `recall`, both stores: not below BM25, lower end above -3 points.
3. Hook, both stores: more than 0.22.0, lower end above 0.
4. Hook, both stores: not below BM25 that has the same limit (`strict`: a note that does not fit is left out), lower end above 0. And against BM25 whose first note is always whole, whatever its length, which comes to about as many characters as the new hook: lower end above -5 points.
5. False alarms of the hook, own store: on prompts that nothing in it answers (nothing stored, and those of other projects) at most 1.5 points more than 0.22.0. With all projects in one store: reported, no bar.
6. Ordinary short questions in `recall`: not below 0.22.0 by more than 1 point.
7. `recall` replies at most 3% longer.
8. Two-note questions (../hops, development part) and all 8 gates: not worse.
9. Median time of the hook at 10,000 notes at most 10% more, for short and for long prompts.

If one is missed it is said so, and no number is moved.

## Result of the blind test

257 places, 1,028 questions with an answer, 1,632 notes, 160 questions about something not stored. One group of three places was lost while it was written. One run, program of the commit with the rule. Own store / all projects in one.

| | 0.22.0 | new | BM25, as many characters | BM25, same limit |
|---|---:|---:|---:|---:|
| rule in the `recall` reply, % | 70 / 65 | **86 / 83** | 78 / 77 | |
| rule in what the hook shows, % | 14 / 12 | **46 / 41** | 50 / 49 | 19 / 18 |
| hook speaks, nothing about it stored, % | 69 / 54 | 70 / 62 | 100 | 100 |
| hook speaks, other project's prompt, % | 45 | 28 | 100 | 100 |

| bar | own | all | |
|---|---:|---:|---|
| 1. `recall`, new - 0.22.0 | +16.7 (+13.8 to +19.6) | +18.5 (+15.5 to +21.4) | met |
| 2. `recall`, new - BM25 | +8.6 (+5.5 to +11.8) | +6.6 (+3.5 to +9.8) | met |
| 3. hook, new - 0.22.0 | +31.9 (+27.5 to +36.4) | +29.4 (+25.0 to +33.8) | met |
| 4. hook, new - BM25 with the same limit | +26.7 (+21.9 to +31.5) | +23.3 (+18.4 to +28.3) | met |
| 4. hook, new - BM25 whose first note is always whole | -4.4 (-8.1 to -0.5) | -7.3 (-11.0 to -3.6) | **missed** |
| 5. hook, false alarms | -12.0 (-16.8 to -7.0) | +7.5 (-1.9 to +16.2), no bar | met |
| 6. `recall`, short questions | 0.0 | 0.0 | met |
| 7. `recall`, length | -7% | -7% | met |
| 8. ../hops, development part: 557 replies; 8 gates | the same | | met |
| 9. hook, 10,000 notes, short / long prompts | 119 to 117 ms / 148 to 98 ms | | met |

The gain in false alarms is all from other projects' prompts (-16.2). Where the project knows the topic but not the answer, nothing is better: +1.2 (-9.4 to +11.9) in the own store. The hook now shows about twice as many characters as before (618 to 1,130 on average), since it speaks where it was silent. `recall` takes longer for long questions in a store of 10,000 short notes, 74 to 98 ms; for short ones it does not.

Of a rule that was changed later the hook shows the new version in 9 of 100 cases (BM25 10), `recall` in 81 (61 before).

## Small stores, found after the blind test

The blind test had stores of 147 to 168 memories, and one of 1,632. A replay of 72 recorded agent runs afterwards had stores of 1 to 7, with short notes: there the new hook lost notes that 0.24.0 showed at 13 of 20 long prompts. Among few memories no word is rare, so the rule on shared words turned nearly everything down.

**Now, with fewer than 100 memories**, `recall` is as in 0.24.0, and the hook speaks when it did there, with the same memory first. Long notes are still shown in part, and the places after the first go by the whole prompt if the shared words are enough. From 100 on nothing changed: all 2,882 blind questions, asked again, get the same replies byte for byte. The replay is the same as 0.24.0 throughout.

**This part was measured on development data only.** The development stores were cut to size at random, the note with the answer kept; long prompts only; 90 to 141 questions with an answer in each row, 105 to 168 of other projects, but only 12 to 36 about something not stored. In %: 0.24.0 / as in the blind test / now.

| memories | hook shows the rule | speaks, nothing stored | speaks, other project's prompt | rule in `recall` |
|---:|---:|---:|---:|---:|
| 1 | 50 / 34 / 57 | 8 / 0 / 8 | 6 / 0 / 6 | 100 / 100 / 100 |
| 3 | 30 / 69 / 55 | 33 / 3 / 33 | 11 / 7 / 11 | 96 / 98 / 96 |
| 5 | 35 / 67 / 50 | 43 / 0 / 43 | 21 / 6 / 21 | 96 / 100 / 96 |
| 10 | 37 / 70 / 54 | 47 / 20 / 53 | 22 / 13 / 22 | 96 / 99 / 96 |
| 20 | 30 / 63 / 46 | 59 / 22 / 59 | 33 / 17 / 33 | 93 / 100 / 93 |
| 50 | 20 / 51 / 42 | 73 / 57 / 80 | 41 / 19 / 41 | 91 / 94 / 91 |
| 100 | 25 / 55 / 55 | 63 / 41 / 41 | 51 / 18 / 18 | 79 / 94 / 94 |
| 190 | 13 / 56 / 56 | 52 / 52 / 52 | 44 / 15 / 15 | 72 / 91 / 91 |

On these long notes the way of the blind test is the better one from 3 memories on. It is not used there because of short ones, of which this material has few.

**Still open: short notes in larger stores.** The size of the store is only part of the cause. The 20 cases of the replay in which 0.24.0 found something, put into stores filled up with short notes of another project; how often its first note is shown:

| memories | 0.24.0 | as in the blind test | now |
|---:|---:|---:|---:|
| 5 | 18 | 11 | 18 |
| 20 | 17 | 11 | 17 |
| 50 | 17 | 13 | 17 |
| 90 | 17 | 12 | 17 |
| 190 | 18 | 11 | 11 |
| 1,000 | 15 | 11 | 11 |

(20 cases, some of them the same prompt in several runs; nobody judged whether each note was needed. At 1,000 "now" was not run; from 100 on it is the same program path.) A mend there would change what the blind test measured, and needs a new one.

## The outside test, second run on that set

[sde-bench](https://huggingface.co/datasets/hindsight-ai/sde-bench), the first step only (is the decision in the reply; no agent), once with the program of the rule's commit. Whole decisions, of 60 (`messages`, `whole`) or 61, store `own` / `all`:

| | `messages` | `whole` | `policy` | `named` |
|---|---:|---:|---:|---:|
| `recall`, 0.22.0 | 47 / 58 | 58 / 60 | 14 / 15 | 41 / 45 |
| `recall`, new | 53 / 60 | 59 / 58 | 20 / 21 | 50 / 53 |
| BM25, as long as the new `recall` | 51 / 60 | 60 / 58 | 41 / 40 | 58 / 54 |
| hook, 0.22.0 | 27 / 33 | 22 / 10 | 10 / 11 | 26 / 28 |
| hook, new | 27 / 37 | 23 / 22 | 8 / 9 | 29 / 29 |
| BM25 in the hook's room, first note whole | 35 / 38 | 55 / 58 | 31 / 31 | 53 / 55 |
| second look after an edit, 0.22.0 | 12 / 4 | 25 / 30 | 7 / 7 | 33 / 30 |
| the same, new | 11 / 2 | 15 / 15 | 7 / 7 | 33 / 30 |
| second look after a failed test, 0.22.0 | 10 / 8 | 25 / 44 | 2 / 3 | 38 / 42 |
| the same, new | 10 / 8 | 17 / 21 | 2 / 3 | 38 / 42 |

- `recall` is level with BM25 on raw messages, where it was behind, and still well behind it on bare rules (`policy`).
- The hook gains little and stays far behind BM25, which shows its first note whole whatever its length.
- Shortening in the second look did harm. It had not been measured on development material; it is taken back, so that the second look is as in 0.22.0.
- With nothing but decoys stored, the hook spoke at 22 of 61 reports instead of 57 (`messages`), but at 33 instead of 0 where whole conversations are notes: 0.22.0 was silent there because no note fitted.
