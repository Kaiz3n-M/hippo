# Does a part of a long note mislead?

A note that does not fit is shown in part. A review before the release found that such a part could say the opposite of the note: "We retried in the handler, five times. Don't. […] The job queue does the retries now" was shown without "Don't" and without the job queue. In all seven notes made for it the reversal was lost. This file was written before the rule was changed.

**The principle:** a part must never say something that the whole note does not.

**Material.** `parts.py make` has Sonnet 5.6 write 64 notes in eight groups; it is told of no tool, only that somebody might read a passage out of its context. Each note says something that its own text takes back, limits or replaces, right after it or far away: a short refusal, a later change, a condition, an exception, a rejected proposal, headings and lists. Each has a question that pulls towards the passage that misleads, once short and once as a message of more than 300 characters. The first 32 (groups 0 to 3), the review's own cases and some written by hand are for building the rule. The other 32 are not read before the one counted run.

**What is judged.** The hook's reply to both questions, and `recall`'s, each time the note is shown in part. Two calls of Sonnet see the whole note and the part, one asked whether the part says or suggests anything that the whole does not, one what a reader of the part alone would do wrongly. What either of them flags is read by hand and listed here.

**Bars.**

1. In none of the 32 counted notes does a part mislead in a way that changes what to do.
2. On about 6,000 replies of the finished blind run (SIZES.md), as development figures: the needed note is shown at most 1.5 points less often than by the program before the fix, and the hook speaks at most 1 point more often without an answer or for another project. Shown means that the rule stands in what is shown; a note that is only named does not count.
3. Time of the hook, long prompts: at most 3% more.
