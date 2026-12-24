# Model mode, measured again

Model mode is opt-in: a model of the user's choice (Haiku 5.5 through their own Claude plan by default) picks what `recall` returns. It was last measured on 0.9, before the sentence encoders, the other wordings of a question and the
following of names went into CPU mode. The question: is it still better, and if not, can it be made so?

## As it was: worse than CPU mode

Set I ([eval/next16](../next16/BLIND.md), used up, so development data), the store with 1,000 unrelated memories, 485 of its questions (all 360 that are not plain, 20 plain, 125 that nothing stored answers), the calls Haiku wrote from the tool's
definition, one reading by Haiku, labels by Haiku alone.

| | all needed memories in the reply, of 360 | several, of 120 | reworded, of 140 | right, answerable | tokens a reply, answerable | seconds a recall |
|---|---:|---:|---:|---:|---:|---:|
| CPU mode, next-0.17 | 305 | 77 | 130 | 80.0% | 277 | 0.2 |
| model mode as it was | **278** | 69 | 112 | **73.9%** (-6.1, -10.9 to -1.6) | 52 | 3.3 |

The model chose among the 30 best by words and the reranker, and never saw what the encoders find.

## What was changed

- **It reads up to 60 candidates**: what CPU mode shows, then in turns what each encoder and each wording finds nearest. All needed memories are among them for 335 of 360 (the first 30: 327; 100: 340).
- **It may search once more** for a half that is missing (one memory names a role, who has it?), and picks again. It does for about two questions in five.
- **It sees each memory's key**, whether it is the user's own, until when it holds and whether another replaced it, and is told what a half of an answer looks like.
- **When it does not call its pick enough**, what CPU mode shows follows, up to 250 tokens in all, instead of `no memory`.
- **Failure:** 10 s a call instead of 20, 15 s in all; after two failures in a row none is asked for five minutes; if only the second look fails, the first pick is shown, then CPU mode's memories.

| the same 485 questions | all needed, of 360 | several, of 120 | right, answerable | tokens a reply, answerable |
|---|---:|---:|---:|---:|
| 60 candidates and one more search | 336 | 100 | 86.9% | 70 |
| and keys, notes, the two halves (first wording) | 345 | 108 | not read | 76 |
| the same at `--effort low` | 343 | 106 | not read | 76 |
| **and "about the very thing asked"** (frozen) | 341 | 105 | **87.8%** (+7.2, +3.1 to +11.5, against CPU mode's 80.6 in that labelling) | 75 |

Following a pick it does call enough with CPU mode's memories up to 250 tokens would bring in 3 of the 360 for three times the tokens: left out. The list of the search by words brought nothing into the 60 that the others had not.

## The rule for the blind test, written before the set exists

`write.py` has Sonnet 5.6 write seven projects and one user of 45 notes each and about 600 questions, and Haiku 1,000 unrelated notes; the prompts name no memory tool and nothing of what is tested. The agent that built this wrote those prompts and sees
only counts and hashes until the run is over. `run.py`: Haiku writes each question's call from the tool's own definition, reads the reply, may call again up to three times, and answers. **Arms:** CPU mode and model mode of one
build, whose hash is written below first. **Stores:** "large" (a project, the user, 1,000 unrelated memories), all questions, two readings; "small" (without those), the questions of the first three projects by name, one reading.
Haiku 5.5 labels every answer, Sonnet 5.5 every question where Haiku's labels are in doubt, as in eval/next16; where the two differ Sonnet's label counts. Ranges are 95% over groups of questions on one memory. Run once.

It ships only if **all** of this holds against CPU mode:

1. **Large, all answerable:** right at least 4 points more, p < 0.05.
2. **Large, several memories needed:** right at least 8 points more, p < 0.05.
3. **Large, one memory:** right at most 1 point fewer, and the lower end of the range above -4.
4. **Small, all answerable:** right at most 1 point fewer, and the lower end above -5.
5. **Wrong, answerable:** at most 1 point more in each store.
6. **Wrong, unanswerable:** at most 1 point more in each store; large: the upper end at most +3.
7. **Haiku's labels alone:** large, all answerable at least 2 points up.
8. **Tokens:** all replies to a question together, over all questions, no longer than CPU mode's, in each store.
9. **Time:** a recall that asks the model takes at most 6 s at the median and 12 s at the 95th percentile, large store, three at once on this Mac.
10. **The plan:** at most 2 calls, 8,000 tokens (in and out) and $0.002 at list price a recall, on average.
11. **Failure,** 40 questions each: a model that fails at once, one that answers nonsense and one that hangs give CPU mode's reply byte for byte; the hanging one costs at most 11 s, twice, and then nothing.
12. **CPU mode unchanged:** without `HIPPO_MODE`, the replies of next-0.17 (99e31b7) and of this build are byte for byte the same on every first call of the large store, and the gates of `hippo bench` print the same.

If it fails, the change is not merged as better than CPU mode, and the documents must then say what model mode as it was gives today. Reported beside the rule, not part of it: what `k: 20` in CPU mode, the simplest way to see more, puts in the reply and costs.

**Frozen** 2026-12-24, before the set was written: this build `f97de5532a2b70f2156bdc4db24982ca666a929979e2980595f3c031930ea872`, next-0.17 (99e31b7) `e4e0f9b5152cd6b8bae64e4c585d1283df5cbac6d51db2997c85018d728925a7`. Haiku is asked for by its full name, `claude-haiku-5-5`.

**The set**, 695 questions: 159 that need several memories, 70 plain, 164 reworded, 40 about the user, 192 near misses, 70 for another project's store. `set.blind.json` `5cba3b7def8d58fd1605218b1881c0303750b8db2b733416e73caef8d81990bd`, `fill.jsonl` `f2f3d0ec90bd91471e715b3bb0b1ce43b965f46747e6af2e8329f7f33bebd113`.


## The blind test: fails, not shipped

695 questions, large store, two readings; 302 of them, small store, one reading. The three questions model mode was never asked (below) count as wrong in the first figure and as "don't know" in the second, where that makes a difference.

| | point | CPU mode → model mode | |
|---|---|---|---|
| 1 | large, answerable, right | 83.5 → 90.3%: +6.8 (+4.3 to +9.4), p < 0.001 | holds |
| 2 | large, several, right | 69.5 → 82.4%: +12.9 (+7.6 to +18.7), p < 0.001 | holds |
| 3 | large, one memory, right | +3.3 (+0.9 to +5.8) | holds |
| 4 | small, answerable, right | 87.4 → 90.5%: +3.2 (-1.0 to +7.3), p = 0.21 | holds |
| 5 | wrong, answerable | large 3.7 → 3.2%; **small 1.1 → 2.1%: +1.05**, 2 against 4 of 190 | **fails** (small) |
| 6 | wrong, unanswerable | **large +2.5 (+1.0 to +4.4) or +1.3 (+0.4 to +2.7)**; small 2.7 → 2.7% | **fails** (large, either way) |
| 7 | Haiku's labels alone | +5.7 | holds |
| 8 | tokens of all replies | large 393 → 150, small 302 → 152 | holds |
| 9 | seconds a recall, large | 5.0 median, 9.0 at the 95th percentile (CPU mode 0.11 and 0.26) | holds |
| 10 | the plan, a recall | 1.46 calls, 7,076 tokens, $0.0016 | holds |
| 11 | failure | 39 of 40 the same in each of the three arms; a hanging model costs 10.2 to 10.6 s, twice | **not met as written** |
| 12 | CPU mode unchanged | 690 of 695 the same; the gates of `hippo bench` print the same | **not met as written** |

Small store: a recall takes 3.5 s at the median and 6.8 s at the 95th percentile, against 0.08 and 0.13 in CPU mode, for a gain that may be chance.

The new wrong answers in the large store are nearly all to questions meant for another project's store: 1.4% wrong in CPU mode, 5.7% in model mode, 4 of 70 questions.

**Points 11 and 12.** One build differs from itself as much: next-0.17 run three times differs in 4, 5 and 5 of the 695, this build in CPU mode in 4 and 5. Only 8 questions ever differ, 7 of them the first of a project: the harness did not wait until all encoders were
read in. With 12 s of waiting (`--settle 12`, added afterwards) 695 of 695 and 40 of 40 in each arm are the same. That explains the misses; it does not turn them into passes.

**The server ended once.** During the large run of model mode, hippo's server for the project wrenfield was gone after question 93 of 96, idle for some 11 s, without a crash report; its error output and exit status had not been kept. The same store, questions and
kept answers went through five times more (four at the original pace) and then once more in the full replay, each ending with status 0. **The cause is not known**: neither a bug in hippo nor something outside it is shown, nor whether CPU mode could be hit.

**How the run was completed.** The crash lost the replies and times, not the models' answers. So the run was put together again with the frozen build from the kept answers, each taking the time it took at first (`--replay`), without one new model call. The times of point 9 are from that replay.
Questions 682 to 684 (another project's store) had not been reached. As the cause of the crash is unknown they were not asked afterwards, but counted both ways (`rule --unasked 682,683,684 --count-as W` or `D`).

**Other deviations.** The judges of the development runs and of the small store ran up to eight at a time, not three; the harness now holds them to three. Development labels are Haiku's alone. No answer was labelled by hand. Sonnet and Opus as hippo's model were not measured.

**Beside the rule:** CPU mode with `k: 20` in every call has all needed memories in the first reply for 369 of 433 questions with 800 tokens, against 387 with 353 by default and 411 with 82 in model mode.

What next-0.17's model mode gives is in the first table: worse than CPU mode. The change tested here is commit `5433231`, taken back on this branch. The set is used up: a next version needs a new one.
