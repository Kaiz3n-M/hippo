# Why were changed values answered right in only 76 % of cases?

In the blind test of 0.25.0 ([eval/light](../light/BLIND.md)) nearly all changed values were stored, and 13 of 17 later questions about them were answered right in every arm.
First every wrong answer was read (no model call), then one cause was tried out on that used-up material.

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
