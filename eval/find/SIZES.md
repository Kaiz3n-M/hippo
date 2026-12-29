# Long prompts by length of the notes and size of the store

(Written for a version that was to be 0.26.0. That number went to another release; this comes with 0.28.0, where the program is called `hippo-mem`.)

[README.md](README.md) measured long notes in stores of about 150. A replay of real runs then showed the other half: short notes, as agents save them, were lost, first in small stores and, once looked for, in stores of any size. 0.26.0 was held for that. This file has the new rule for the prompt hook, how it was chosen, and the bars of a second blind test, written before its material exists.

## The rule

For a prompt of more than 300 characters in English, whatever the number of memories:

- **A note of up to 300 bytes** is judged by the reranker, which can read it whole beside the first 400 characters of the prompt. To its score is added, times the share of the prompt that lies beyond these 400 characters, `4 * (shared - enough) + 2.9`, where `shared` is BM25 for the whole prompt over the root of its number of different words, and `enough` is `0.3 + 0.5 * ln(memories)`. The threshold is the one of short prompts. So a prompt just over the limit is treated as one just under it.
- **A longer note** is judged by `shared` and `enough` alone, and shown in part if it does not fit.
- **A rule for one clause of the prompt** has to be short, and has to score more the more of the prompt is unread (from the usual -5.6 up to -1 at one half).
- If any of these passes, the places left of the three go to the notes that share the most words. If none does, the hook is silent.

`recall` for long questions is ordered by words and meaning together, now in small stores too.

## Development

The 72 groups of places of `gen.py dev`, and [pair.py](pair.py), which writes each of their notes again as an agent would save it: 50 to 300 characters. [cells.py](cells.py) cuts stores of 5, 30, 100, 300 and up to 1,000 notes from them: only short notes, only long ones (400 characters and more), and half of the places in each length with the needed note short or long. A place is asked about by a bug report, a log and a task, and two prompts of other projects are put to the same store.

Three in ten of all cells, 1,605 long prompts with a short note as their answer and 1,506 with a long one; in %, 0.25.0 / now. Chosen by this material, so it proves nothing.

| memories | short note shown | long note shown | other project's prompt, short / long notes | rule in `recall`, short / long |
|---:|---:|---:|---:|---:|
| 5 | 74 / 80 | 37 / 65 | 16 / 14, 18 / 12 | 100 / 99, 97 / 98 |
| 30 | 59 / 67 | 25 / 53 | 38 / 22, 38 / 28 | 92 / 90, 87 / 96 |
| 100 | 38 / 48 | 22 / 61 | 56 / 29, 36 / 26 | 73 / 76, 78 / 90 |
| 300 | 28 / 37 | 15 / 49 | 56 / 26, 32 / 18 | 60 / 68, 75 / 88 |
| up to 1,000 | 32 / 45 | 12 / 55 | 63 / 31, 38 / 21 | 64 / 74, 72 / 88 |
| all | 47 / 56 | 23 / 57 | 45 / 24, 32 / 22 | 79 / 82, 82 / 92 |

Where the project does not have the answer the hook speaks as often as before: 60 / 57%; in stores of only long notes more often, 49 / 63%, since 0.25.0 was silent there for want of room. BM25, which always speaks, shows 61% of the short notes and 34% of the long ones within the same limit (69% if its first note may be of any length). The hook gives 903 characters on average instead of 641. (The program was made faster after this table; of 2,080 of these replies 4 changed, in none did the hook begin or cease to speak.)

Tried and left out: the test of 0.25.0 for short notes together with the test by words for long ones (finds 51% of the short notes, but false alarms stay at 40%); the test by words alone (19% of the short notes); one score for notes of all lengths without the second test (72% false alarms among long notes); the same weight of the shared words for prompts of any length (loses 5 to 8 of the 20 replay cases below); limits of 200 to 600 bytes instead of 300 (200 is worse, 250 to 450 are alike, 600 is worse).

The 20 long prompts of the replay for which 0.24.0 found something, in stores filled up with another project's short notes; how often its first note is shown. Nobody judged whether each was needed, and some are one prompt in several runs:

| memories | 5 | 20 | 50 | 100 | 190 | 1,000 |
|---|---:|---:|---:|---:|---:|---:|
| 0.24.0 and 0.25.0 | 18 | 17 | 17 | 17 | 18 | 15 |
| as in the first blind test | 11 | 11 | 13 | 12 | 11 | 11 |
| now | 17 | 15 | 15 | 17 | 17 | 14 |

## The blind test, its rule

Material: `gen.py WORK sizes --groups 12`, ten code bases that are named in gen.py and nowhere else, and `pair.py` on it. Written by Sonnet 5.6, which is told of no tool; the questions by a call that sees no source, the short notes by one that sees no question. Nobody reads it before the run; its hash is committed first. The development notes fill the stores of 1,000; no prompt is about them. Cells: every second one of all places, sizes and forms, by `--share 0.5`.

One run of each program: 0.25.0 as released, and the program of the commit with this file. BM25 with the limit of the hook beside them, once with a first note that does not fit left out, once with it shown whole. "Shown" is: the needed short note stands whole in what the hook gives, or the sentence with the rule of a long one. For a rule that was changed later it is the new one. Ranges are 95%, the places in the code drawn again.

1. **Short notes: the needed one is shown no less often than by 0.25.0.** Over all sizes, and in each of the five sizes, the lower end is above -5 points. (On development material the range was 2.3 points to each side over all, and 4 to 5 for one size, with half as many places.)
2. **Long notes: shown more often.** Lower end above 0, over all and in each size.
3. **False alarms on another project's prompts: no more.** Upper end at or below 0, among short and among long notes.
4. **False alarms where the project does not have the answer: no more.** The difference itself at most +1.5 points, short and long together. There are few such places, so the range is given too. In stores of only long notes it is expected to be higher (development: 49 to 63%) and is reported by itself.
5. **`recall`: not worse.** Lower end above -1 point for short notes, and for long ones.
6. **Ordinary short questions** (`--ordinary`, `--share 0.06`): in stores of short notes `recall` and the hook give the same bytes. Where long notes are stored that cannot be: the hook used to stop at a note without room, and now shows it in part when it is a clear match, or goes on to the next one that fits; `recall` used to cut a page after its beginning and now keeps the sentences that bear on the question. There no reply may lose a note that it had. (On development material: 0 of 177 replies differ in stores of short notes; in the others 79 of 576 of the hook and 3 of `recall`, none with a note lost.)
7. **Time of the hook** at 10,000 notes, median: at most 10% more than 0.25.0, for short and for long prompts. (Development: 151 to 161 ms for long ones, at a load of 11.)

Reported without a bar: BM25, every size and form by itself, the length of what is shown.

If one is missed it is said so, and no number is moved.

### The material, before the run

2,258 notes, 1,500 short notes, 1,440 questions, 1,200 of them with an answer; no group lost, 404 calls. SHA-256:

- `sizes.json` 95ea25b074d97fdcc972a8cf7002b36e8e28a0a5a4b49ee44d7f4fbdc8a77f65
- `short.json` be7d1e59e9b5e3d494aa6589cd50b3d329f75e0c727d6e218164d826eb92cc03
- the program, built from the commit with the rule: 6a468eeef2e6095e0a355c7a9cee8d069f556284d894a7f7e090dece08a88911

## Result of the blind test

**The program of this test showed long notes in part; the released one does not. Its figures stand [at the end](#after-two-reviews-a-note-is-shown-whole-or-only-named).**

8,931 long prompts with an answer, 7,152 of other projects and 1,797 about something not stored, in 3,576 stores cut from 360 places; 17,880 replies of each program, and 1,293 to ordinary short questions. In %, 0.25.0 / new; the difference with its 95% range.

| | short notes | long notes | all |
|---|---:|---:|---:|
| hook shows the needed note | 47 / 59, +11.3 (+9.7 to +12.9) | 16 / 55, +38.2 (+33.2 to +43.1) | 32 / 57, +24.6 (+21.9 to +27.3) |
| hook speaks, other project's prompt | 47 / 25, -21.9 (-23.5 to -20.2) | 37 / 17, -20.2 (-22.1 to -18.4) | 42 / 21, -21.0 (-22.3 to -19.7) |
| hook speaks, nothing about it stored | 75 / 60, -15.4 (-20.1 to -10.5) | 65 / 56, -9.2 (-16.7 to -1.8) | 70 / 58, -12.2 (-17.4 to -7.0) |
| rule in `recall` | 75 / 82, +7.4 (+5.7 to +9.2) | 77 / 91, +13.0 (+10.5 to +15.7) | 76 / 86, +10.2 (+8.6 to +11.8) |
| BM25 in the same room: hook, 1,000 characters | 66 | 26 | 46 |
| BM25 in the same room: `recall`, the mean length of the new replies | 79 | 86 | 82 |

By size of the store and length of the needed note:

| memories | note | hook shows it | other project's prompt | nothing stored | rule in `recall` |
|---:|---|---:|---:|---:|---:|
| 5 | short | 78 / 85, +6.8 (+4.5 to +9.4) | 16 / 14, -1.5 (-3.7 to +0.7) | 56 / 49 | 99 / 99, +0.0 (-0.6 to +0.6) |
| | long | 30 / 68, +38.7 (+31.4 to +46.1) | 18 / 14, -3.2 (-6.8 to +0.3) | 58 / 46 | 95 / 97, +2.0 (-0.1 to +4.1) |
| 30 | short | 57 / 67, +10.6 (+7.7 to +13.4) | 40 / 21, -18.6 (-22.1 to -15.3) | 82 / 75 | 90 / 87, **-3.4 (-5.9 to -0.9)** |
| | long | 16 / 53, +37.8 (+31.9 to +43.9) | 43 / 23, -20.1 (-24.4 to -15.9) | 82 / 68 | 86 / 94, +8.2 (+5.2 to +11.3) |
| 100 | short | 43 / 55, +12.4 (+9.6 to +15.2) | 53 / 29, -24.8 (-29.1 to -20.5) | 84 / 67 | 77 / 81, +4.1 (+0.9 to +7.3) |
| | long | 13 / 55, +41.6 (+35.9 to +47.2) | 46 / 18, -28.7 (-32.8 to -24.8) | 74 / 61 | 72 / 90, +17.9 (+14.1 to +22.0) |
| 300 | short | 34 / 47, +13.7 (+11.0 to +16.5) | 63 / 26, -36.9 (-40.5 to -33.3) | 76 / 56 | 61 / 76, +14.1 (+10.6 to +17.4) |
| | long | 12 / 51, +38.5 (+32.2 to +44.6) | 47 / 17, -30.7 (-35.7 to -25.5) | 64 / 60 | 69 / 87, +17.5 (+13.1 to +22.0) |
| 1,000 | short | 28 / 40, +12.7 (+10.1 to +15.5) | 62 / 35, -27.0 (-30.7 to -23.2) | 75 / 50 | 50 / 70, +20.4 (+16.6 to +24.2) |
| | long | 12 / 47, +34.6 (+29.1 to +40.1) | 31 / 13, -17.9 (-21.8 to -13.7) | 47 / 43 | 66 / 85, +18.9 (+15.1 to +22.8) |

| bar | | |
|---|---|---|
| 1. short notes in the hook | lowest lower end +4.5 (5 memories), allowed -5 | met |
| 2. long notes in the hook | lowest lower end +29.1 (1,000 memories) | met |
| 3. another project's prompts | upper ends -20.2 (short) and -18.4 (long) | met |
| 4. nothing stored | -12.2; in stores of only long notes -4.6 (-13.5 to +4.8), not the rise that was expected | met |
| 5. `recall` | lower ends +5.7 (short) and +10.5 (long), over all sizes | met |
| 6. short questions | stores of short notes: 0 of 309 differ. Others, 984: hook 131, `recall` 3, no note lost | met |
| 7. time of the hook, 10,000 notes, development questions, loads of 5 to 11 | short prompts -2, -1 and 0%, long ones +7, +8 and +8% (three rounds; 146 to 158 ms in the last) | met |

What is not good:

- **`recall` loses short notes in stores of 30**: -3.4 points, and the range does not reach 0. Bar 5 was set over all sizes, so it is met; one for each size would have been missed here.
- **Where the project does not have the answer the hook still speaks at 58% of the long prompts.** For long notes in stores of 300 and 1,000 that hardly changed (-3.6, -14.7 to +8.2, and -3.9, -14.0 to +6.5).
- **BM25 with the same limit shows more of the short notes**: 66%, against 59. It speaks at every prompt, whatever is stored. For long notes it has 26 against 55, or 60 if its first note may be of any length.
- **`recall` takes longer for long questions**: at 10,000 notes 79 to 117, 103 and 104 ms (+50, +32 and +31%); on development builds it had been +45 to +60%. Short questions take as long as before. There was no bar for it.
- The hook gives 890 characters on average instead of 668.

### How the run went

- It was paused for heat with 2,715 replies of 0.25.0 saved (the lid of the Mac was closed), and the Mac restarted before it went on. The saved replies were kept. From then on the models were read from a copy in another folder. Other programs were built on the Mac meanwhile.
- Before it went on, 70 of the saved replies were asked for again: the hook gave the same, 2 of `recall`, both in stores of 5, had their notes in another order.
- The cause is in the runner: it asks `recall` as soon as the server has started, when the encoders are not loaded yet, so the first question of a cell is probably answered without them, by both programs. That question is always the bug report. Looked at afterwards, without a bar: over the first questions `recall` changes by -2.9 (-5.8 to +0.0) for short notes and +3.4 (-0.3 to +7.2) for long ones; over the later two, a log and a task, by +12.6 (+10.5 to +14.7) and +17.8 (+15.0 to +20.9). In stores of 30, short notes: -7.9 (-12.3 to -3.9) and -1.1 (-4.1 to +1.9). Whether that is the missing encoders or the kind of question this run cannot tell. The hook does not use them.

### Beside the blind test: the 20 prompts of recorded runs

The table under "development" above holds for this program: at the 20 long prompts for which 0.24.0 found something, its first note is shown at 17 / 15 / 15 / 17 / 17 / 14 in stores of 5 / 20 / 50 / 100 / 190 / 1,000, and by 0.25.0 at 18 / 17 / 17 / 17 / 18 / 15: at one or two fewer in five of the six sizes. That points the other way than the blind test. But nobody judged whether that note was needed: it is only what 0.24.0 happened to show, some are one prompt in several runs, and 20 are few.

### Afterwards, on the same material

None of this was in the rule, and nothing was changed by it.

- **The stores of 30 again, with the encoders loaded** (`--ready --only 30-short 30-mixed-short`; the same 831 questions, 0.25.0 and 0.28.0): the needed short note is in `recall` for 90.1 / 89.9%, -0.2 (-2.4 to +2.0) instead of -3.4. So the loss came from first questions that were answered without the encoders. By kind of question: bug reports +1.4 (-1.5 to +5.0), logs -4.3 (-9.2 to +0.4), tasks +2.2 (-0.7 to +5.2). In the hook +10.6 (+7.8 to +13.4), as before. A user of 0.25.0 to 0.26.0 could meet such a first question; since 0.27.0 `recall` waits for models that are loading, up to five seconds.
- **The merged program (0.28.0, on top of 0.27.0) against the frozen one**, TZ=UTC. The first 1,435 questions of the run: the hook gives the same bytes at all of them; `recall` at 1,147 of the 1,148 that are not the first of their cell, and at 20 of the 287 that are, for the wait. The first 432 ordinary questions: the hook the same at all, `recall` at all 288 later ones and 116 of 144 first ones. With the encoders loaded in both, 720 questions: the hook the same at all, `recall` at 719. The one that differs is the same in both comparisons, another project's prompt whose last of six weak matches is another note. The scores are the same to the last bit; the frozen program wrongly called that note "superseded by" another one, and with these words it no longer fitted. 0.27.0 asks more closely what a change is about, and does not say it.

### After two reviews: a note is shown whole or only named

All figures above were measured with a program that showed a part of a note that did not fit. Two reviews found such parts misleading, the second also with a much stricter rule ([PARTS.md](PARTS.md)). So 0.28.0 shows no parts. The hook has room for 2,000 characters instead of 1,000; what does not fit is named, best first, and smaller notes after it are shown if they fit. How notes are found and ordered did not change. Of a message over 4,000 characters the first and the last 2,000 are read, which no message of this material has.

Four programs at the same 12,175 long messages of the run (the first 34% of all cells, chosen before; 6,087 with an answer, 4,870 of other projects, 1,218 about something not stored). The material was known by then, so **these are development figures, not a blind test**. Bars, set before the run: the needed note whole at least 15 points above 0.27.0; no more than 1 point more false alarms than the program with the strict parts; no more than 1% more time than it. `whole.py` counts.

| | 0.27.0 | parts, as in the blind test | parts, strict rule | **whole or named (0.28.0)** |
|---|---:|---:|---:|---:|
| **needed note shown whole** | 32.2% | 38.8% | 58.0% | **58.1%** |
| ... a short one | 47.7% | 59.2% | 59.7% | 59.7% |
| ... a long one | 16.6% | 18.3% | 56.3% | 56.4% |
| ... of 400 to 699 characters | 26.4% | 20.6% | 39.4% | 39.7% |
| ... of 700 to 1,199 | 25.7% | 35.4% | 67.0% | 67.0% |
| ... of 1,200 or more | 0.4% | 0.4% | 59.5% | 59.5% |
| shown whole or named | 32.2% | 38.8% | 63.0% | 63.6% |
| what is needed is in the text, also of a part | 32.2% | 57.3% | 58.7% | 58.1% |
| speaks, another project's message | 42.4% | 20.9% | 20.9% | 20.9% |
| speaks, nothing about it stored | 71.1% | 57.6% | 57.6% | 57.6% |
| characters where there is an answer, mean | 667 | 893 | 1,234 | 1,225 |

Against 0.27.0 the needed note is shown whole +25.9 points more often (+23.2 to +28.5). By size of the store, 5 / 30 / 100 / 300 / 1,000 notes: 76 / 60 / 58 / 51 / 46% instead of 54 / 36 / 27 / 24 / 20%. A needed note of 1,200 characters or more is only named in 27% of the replies; a named note does not count as shown. Of the 19,097 entries in these replies 16,339 are whole notes, 2,758 names, none a part.

Short questions (the first 2,148 ordinary ones of the run, development figures too), 0.27.0 and 0.28.0: the needed note whole at 48.8 / 62.2% of 588 (short notes 70.6 / 71.2, long ones 24.7 / 52.3); the hook speaks at another project's question 41.0 / 41.5%, with nothing about it stored 83.6 / 85.2% of 128; 936 / 1,100 characters when it speaks. In stores of short notes not a byte differs.

Time, 60 prompts of each length by turns, at loads of 4 to 7. The hook at long prompts against the program with strict parts, three rounds: 160 to 159, 160 to 159 and 160 to 161 ms at 10,000 mostly short notes; 115 to 115, 115 to 115 and 116 to 114 ms at 4,560 notes of which 2,160 have 400 characters or more. At short prompts -1 to +2%. Against 0.27.0, one round: 148 to 160 ms (+8%) and 161 to 115 ms (-29%), `recall` 79 to 103 ms (+31%) and 96 to 111 ms (+16%); short prompts 0 to +1%.

`recall` with the models loaded, the first 1,075 long messages, the program of the blind test and 0.28.0: 1,071 replies are the same, and in 4 the nearest note, of more than 2,000 characters, is named instead of shown in part.
