# Long prompts by length of the notes and size of the store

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
