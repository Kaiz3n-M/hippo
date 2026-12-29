# Silence at long messages that nothing stored answers

[SIZES.md](SIZES.md) left one weakness: at a long message about something the project has no memory of, the prompt hook still adds notes for 58%. This file says what is to be reached and how it is measured. It was written before the first measurement.

## Aim and bars

The program of next-0.28 against the new one, on the same cells, all five sizes and four forms of the notes with the same weight as in SIZES.md.

1. **Nothing stored: the hook speaks at 40% at most**, short and long notes together.
2. **The needed note is shown no more than 1 point less often**, over all (the difference itself), with the lower end of its 95% range above -2.5; and no more than 3 points less often among short notes and among long ones by themselves.
3. **Another project's prompts: no more often** than now (upper end at or below +1).
4. **Time of the hook** at 10,000 notes, long prompts, median: at most 5% more. Short prompts: at most 2% more.
5. **Short prompts and `recall` give the same bytes.**

If the bars cannot be met on the development material, nothing is shipped and this file says what was tried. If they are met there, the rule and the program are frozen and one blind run on material that does not exist yet decides, by the same bars.

## Development material

No new text is needed for it. The blind sets of README.md and SIZES.md have been used and are development material from now on: with the first development set, places in 16 code bases that have notes in both lengths.

- **`nothing`, as before:** the one place in six whose sources were left out.
- **`gone`, new:** every other place too, asked about in the store without the notes that state its rule, the rest unchanged. So each question is put twice to the same store, once with its answer and once without. That gives as many cells without an answer as with one, and the difference is the needed note alone. Other notes about the same function stay, as in `nothing`.

Rules are chosen on the code bases of the first development set and five of the ten others, and looked at once on the remaining five before anything is frozen.

What "shown" and "speaks" mean is as in SIZES.md. A note shown at a prompt without an answer need not be useless: it is often about the same function. That is not judged here.

## Development

The reference is the released 0.28.0 (a note whole or only named; a named one is not shown). 8% of all cells, 6,751 prompts.

**The rule.** The eight notes that share the most words with the prompt are read by the reranker, each beside the three pieces of the prompt closest to it; of a note over 450 characters it reads the sentences that share the most with the prompt. Then one sum decides (`heard` in `src/engine.rs`): the plain words they share, what they share *beyond what this store gives this prompt anyway* (the notes in places 4 to 10), the reranker's score, less for a long note and for a large store. If the best note does not reach the line, nothing is shown, except a rule for one step of the prompt with a score of 1 or more.

**What added nothing**, each fitted across code bases: the reranker on all pieces instead of three, with the names of the code masked, or sentence by sentence; how far the best note is ahead of the others; how many pieces a note covers; the closeness of the encoders. At the same number of needed notes "nothing stored" stayed within 3 points of the simple sum.

**The held-out five were a warning.** On the eleven code bases that the rule was fitted on: needed +2.2 (-0.2 to +5.0), nothing stored 59 to 37%. On the five others, looked at once: needed **-2.1 (-5.5 to +1.0)**, nothing stored 53 to 40%. Beyond bar 2, so that version was not frozen. With a store of mostly long notes it also took 37% more time. From then on all sixteen are development material, and only the blind run can tell.

**The second version**, on all sixteen (each figure at 8% of the cells; its line was then moved a little further towards silence, 0.97 to 0.92, which should cost 0.9 points of needed notes and take 1.5 off "nothing stored"):

| | 0.28.0 | second version |
|---|---:|---:|
| needed note shown whole | 58.4% | 60.4%, +2.1 (+0.1 to +4.0) |
| ... short / long | 57.9 / 58.9% | 60.9 / 59.9% |
| ... on the five looked at before | 58.5% | 59.1% |
| speaks, nothing stored | 57.1% | 38.7% |
| speaks, the needed note taken out (`gone`) | 64.4% | 51.7% |
| speaks, other project | 20.7% | 10.3% |
| characters, prompts with an answer / all but `gone` | 1,205 / 803 | 1,267 / 770 |
| hook, long prompts, 10,000 mostly short notes | 163 ms | 138 ms |
| hook, long prompts, 4,560 notes, half of them long | 119 ms | 138 ms |

What changed from the first: the weights are fitted on all sixteen; the reranker reads two pieces and 250 characters of a long note instead of three and 450, which was as good and takes less time; a rule for one step alone needs a score of 3; and **up to four notes are shown instead of three**. The last is part of the gain: with three, the needed note would be shown about 1 point less often. In a store of mostly long notes the hook is slower, not faster; bar 4 speaks of 10,000 notes.

## The blind run, its rule

Fixed before the material is written. `gen.py WORK quiet --groups 12`, ten code bases named in gen.py and nowhere else, and `pair.py` on it; nobody reads it before the run. The development notes fill the stores of 1,000. Every cell of both programs (`cells.py`, `--share 1`, `--hook-only`), counted by `whole.py`; `gone` is not run. One run, 0.28.0 and the program of the commit with this text.

The five bars at the top hold as they are: nothing stored at most 40%; the needed note whole at least -1 point, lower end above -2.5, short and long by themselves at least -3; another project's prompts upper end at or below +1; hook time at 10,000 notes at most +5% long, +2% short; short prompts and `recall` the same bytes (`--ordinary --share 0.06`, and `recall` at `--share 0.03`).

All sixteen code bases were used to choose the rule, so somewhat less than the table must be expected. If a bar is missed, this rule is not shipped, and no number is moved.

The program, built from the commit with this text: SHA-256 258eec3e11eaa924f5947180bdd3acbd24a085148b31b4cae97e23bb90153b6f. The other one is 0.28.0 as built for the release, 7b67640de9674c18f6be97c2bc0ffa139661cf3d4c4a9c74b17a89d36c40fa3b.

### The material, before the run

2,223 notes and as many short ones as pair.py gives, 1,416 questions, 1,176 of them with an answer; 2 of 120 groups lost. SHA-256:

- `quiet.json` 7a9471cc0589c37f61cd6d4b75c65f6362ad45403169cccbb54315a209ab1afa
- `short.json` 27b4ba78bb02946de07047cbcf2a142b78d7c58febe6777213b14427887c4b8e

## Result of the blind run

35,400 long prompts, both programs at the same ones; 17,640 with an answer, 3,600 about something not stored, 14,160 of other projects. One run, nothing changed afterwards.

| | 0.28.0 | new | difference (95% range) | bar | |
|---|---:|---:|---:|---|---|
| **1. speaks, nothing about it stored** | 54.4% | **36.2%** | -18.1 (-21.0 to -15.2) | at most 40% | met |
| **2. needed note shown whole** | 53.7% | **54.9%** | +1.2 (+0.0 to +2.3) | at least -1, lower end above -2.5 | met |
| ... a short one | 55.2% | 57.0% | +1.7 (-0.1 to +3.6) | at least -3 | met |
| ... a long one | 52.1% | 52.8% | +0.7 (-0.6 to +1.9) | at least -3 | met |
| **3. speaks, another project's prompt** | 19.7% | **9.4%** | -10.3 (-10.9 to -9.8) | upper end at most +1 | met |
| characters, all prompts, mean | 787 | 745 | | | |
| ... with an answer | 1,214 | 1,242 | | | |

| **4. hook time, 10,000 notes**, two rounds | round 1 | round 2 | both | bar | |
|---|---:|---:|---:|---|---|
| long prompts | 209 to 169 ms | 159 to 129 ms | -19% | at most +5% | met |
| short prompts | 142 to 148 ms | 144 to 144 ms | **+2.1%** | at most +2% | **missed by 0.1 points** |

**5. The same bytes**: met. 1,272 short prompts, hook and `recall`: 0 differ. `recall` at 1,060 long ones: 0 differ.

**About the missed bar.** The load was 11 to 12, as other programs were compiling. Short prompts do not reach the new code. A follow-up, made after the miss was known and with its criterion written before it ran (upper end of the range at most +2%): 400 short prompts, each to the old program, a copy of it and the new one in random order, at a load of 3.6. New against old -0.5% (-1.4 to +0.2), the copy against the old +0.0% (-0.9 to +0.7). So the miss is most likely noise. It stays a miss of the counted run, and the rule above says that a version that misses a bar is not shipped. Shipping it all the same, because of the follow-up, would be an exception to that rule, for the maintainer to decide.

**Time where many notes are long** (4,560 notes, 2,160 of them long; no bar): long prompts 146 to 183 ms and 115 to 132 ms, 15 to 25% slower.

**Where it is worse.** In stores of long notes only, the needed one is shown less often: 55.4 to 51.9%, -3.4 (-4.9 to -2.2). In stores of 1,000 notes too: 41.9 to 39.9%, -2.0 (-3.5 to -0.5). The gain is in stores of 5 and 30 notes (+3.1 and +5.2) and in mixed ones with a long needed note (+4.8). When the hook speaks it says more, 1,705 characters instead of 1,452.

**The fourth note** is part of bar 2. With the first three of the same replies the difference would be -0.6 (-1.7 to +0.5), for short notes -1.5 (-3.2 to +0.3): still within the bar, but no gain.

**The level of 36.2%** has a range of its own, 31.4 to 41.3%, since only 60 of the 354 places have nothing stored. By kind of prompt: bug reports 47%, tasks 39%, logs 22%; stores of 30 notes 46%, of 1,000 25%. What the hook shows there is often about the same function; that was not judged.
