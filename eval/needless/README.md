# Do needless memories do harm, and can hippo save fewer?

`eval/tell` found about a third of what an agent saves unasked needless. Before anything is built: what does that cost?

## What would make a change worth a blind test

Written after a first look without a model (`harm.py`: does `recall` still return the right memory, how long are the
replies, what does the brief show) and after reading the saves of 13 live sessions, but before any answer was read or any
live save was judged. With a third of the store needless, at least one of:

- a model gives 3 points fewer right answers from `recall` than with the store of useful memories alone, and also fewer
  than with as many more *useful* memories (any growth costs something),
- replies of `recall` or the prompt hook are 10% longer than with as many more useful memories,
- in live sessions with 0.16.0 at least 10 memories per 100 prompts are needless by both judges, and saving them takes
  more than 5% of the cost of a session.

If none holds, no change is tested on new material and nothing is shipped.
