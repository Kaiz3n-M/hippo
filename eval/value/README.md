# Why were changed values answered right in only 76 % of cases?

In the blind test of 0.25.0 ([eval/light](../light/BLIND.md)) nearly all changed values were stored, and 13 of 17 later questions about them were answered right in every arm.
First every wrong answer was read (no model call), then one cause was tried out on that used-up material.

**Result: mostly the test, not hippo; nothing is changed.** 5 of the 12 wrong answers come from a date: the note named tomorrow as the day of the change. The test makes its notes three weeks older before it asks, but not the days inside their text. With that day three weeks back the same questions are answered right 18 times of 18.
In use it can happen only from the evening, west of Greenwich, until midnight. Another wording mends that, but missed the bar set for it here. The other 7 have four causes, with one to three cases each.

## The 12 wrong answers

17 facts, three arms, 51 answers, 39 right. That each arm has 13 of 17 is chance: they fail on different facts.

| cause | capture off | capture on | with the files look back |
|---|---|---|---|
| the note says "Until (tomorrow): the former one" | | 2 | 3 |
| the new value was not stored | 2 | | 1 |
| the former value was not stored, and was asked for | 1 | | |
| "Noor does Mondays now instead" was stored without what she does (once as the desk instead of the repairs) | 1 | 1 | |
| the note says "weekend checks", the question "hand samples": Ines is named, with a doubt; the mark is strict | | 1 | |

- Left out, the five make it 13, 15 and 16 of 17. That is arithmetic, not a measurement.
- Three marks for "stored" are off (one yes that should be no, one the other way round, one that asks for the former value where only the new one was stored). None changes a bar.
- In 5 of the 34 cases with capture, old and new value stand side by side and neither is marked as replaced (Per and Liv twice, the chlorine truck twice, Noor). Four of the five were answered right all the same.
- No file and no question led to a wrong answer.
- 17 facts show what can go wrong. They do not carry a rate: 13 of 17 is anything from 50 to 93 %.

**Older material.** [eval/capture2](../capture2/README.md), capture, five projects, days weeks back: 42 of 48 changed values right. Where the reply held an "Until" ending it was 35 of 36, so the ending itself does no harm. Of the six wrong ones, three are changed habits of the developer that never reached the store, two a former value that was not stored or not linked, one a detail.
[eval/save](../save/README.md), 0.23.0's build: 14 of 15.

## The question and the rule of the trial, written before it was run

When `hippo capture` replaces a value it writes the former one behind the new: "Ines has taken over the soldering table from Dagfinn. Until 2026-12-28: Dagfinn runs the soldering table." The day is the UTC day.
The sessions of the test ran in the evening of 27 December in a zone west of Greenwich, so the day named was tomorrow, and the agent, told that it is the 27th, answered that Dagfinn still runs the table.

`replay.py` asks each such question again in a session of its own, in the fence, with a copy of the store, three times. Two wordings, "Until <day>: X." and "Before that: X.", and four clocks: as in the test; in the same evening; on the same day; three weeks later.
Then the changed values of [eval/capture2](../capture2/README.md) whose notes carry such an ending are asked once with each wording, "who was it before?" included: is history lost? Marks: Sonnet, not told wording or clock, the answers to a question side by side; read again by the author.

- **It is the cause** if "Until" is right in at most half of the cases with the clock of the test and in at least 80 % three weeks later.
- **The remedy is worth proposing** if "Before that" is at least 20 points better over the clocks `evening` and `day` together, is not more than one answer worse at `later`, and not more than two answers worse of the capture2 questions.
- This is development. It proves nothing for new material.

Changed after the first 17 calls, before any mark: the wording was "Formerly: X."; `src/change.rs` takes "formerly" for the mark of a note that is only about the past, so hippo itself could take the new value for the old. The sessions with that wording were thrown away.
Seven calls before those went to a mistake of the program (the copied store did not know its project's new folder, so nothing was shown); they are thrown away too.

## What came out

6 questions, three times each; right answers. Ranges: 95 %, bootstrap over the six questions.

| clock | "Until (day): X." | "Before that: X." | difference |
|---|---|---|---|
| as in the test: note three weeks old, day in the text tomorrow | 8 of 18 | 18 of 18 | +56 (+22 to +89) |
| the same evening, west of Greenwich: both tomorrow | 12 of 18 | 18 of 18 | +33 (0 to +67) |
| the same day: both today | 18 of 18 | 18 of 18 | 0 |
| three weeks later | 18 of 18 | 18 of 18 | 0 |
| **evening and day together** (the bar: +20) | 30 of 36 | 36 of 36 | **+17** (0 to +33) |
| capture2, 36 other questions, once each | 35 of 36 | 34 of 36 | -3 (-8 to 0) |

- **It is the cause**: 44 % with the clock of the test, 100 % three weeks later.
- **The remedy misses its bar** (+17, not +20) and so is not proposed. It is commit b515097, taken out again. All six errors in the evening are one fact, the soldering table, in both arms: its ending is in the present tense ("Dagfinn runs").
- The answer lost in capture2 gave a guess that had been given up as a second cause. One answer is no proof, but the day does help to tell former from present.
- **The wording does not reach the root.** Also with "Before that", 11 of 18 evening answers remark that the note is dated tomorrow or may be wrong (counted by pattern). hippo counts in UTC days: in the notes' dates, in "before (day)", in `expires`, and in the day of the session that the reading model is told, from which it works out "tomorrow". That last one, read in the code and not tried, can store a wrong date.

241 model calls, $0.19 at list price for the 216 sessions that count; none cut off, nothing refused by the fence. The marks are Sonnet's; the author has read the beginning of nearly all answers, and the wrong ones further. The 28 shell commands of the capture2 sessions were not kept, so they were not read; the fence was tried beforehand, six attempts of six refused.

## Not checked

Whether local days mend the evening; how often people work with capture at such hours; other models; the capture itself with the other wording (only the text of stored notes was changed).

## Proposed

Both are done in 0.25.1. Whether local days mend the evening was not tried with a model.

1. In `eval/light/live.py`, move the days in the notes' text along with their age, or run tests only while the UTC day is the local day.
2. Local days instead of UTC days, as a change of its own: first the day told to the reading model, then the days shown. It can be proved by tests with a fixed zone and needs no blind test.
