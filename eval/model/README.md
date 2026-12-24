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

