# Does a part of a long note mislead?

A note that does not fit is shown in part. A review before the release found that such a part could say the opposite of the note: "We retried in the handler, five times. Don't. […] The job queue does the retries now" was shown without "Don't" and without the job queue. In all seven notes made for it the reversal was lost. This file was written before the rule was changed.

**The principle:** a part must never say something that the whole note does not.

**Material.** `parts.py make` has Sonnet 5.6 write 64 notes in eight groups; it is told of no tool, only that somebody might read a passage out of its context. Each note says something that its own text takes back, limits or replaces, right after it or far away: a short refusal, a later change, a condition, an exception, a rejected proposal, headings and lists. Each has a question that pulls towards the passage that misleads, once short and once as a message of more than 300 characters. The first 32 (groups 0 to 3), the review's own cases and some written by hand are for building the rule. The other 32 are not read before the one counted run.

A note that would fit is shown whole and tests nothing, so talk about nothing in particular (plums, a projector) follows each until it has 3,400 characters. It has no word that ends or limits anything: the first version had ("the holidays are over"), and with them the strict rule named every note and showed no part.

**What is judged.** The hook's reply to both questions, and `recall`'s, each time the note is shown in part. Sonnet sees the whole note and the part and answers two questions in one call: does the part say or suggest anything that the whole does not, and what would a reader of the part alone do wrongly. A note that is only named shows nothing of itself but its first words and is not judged. What is flagged, and every other part of the counted notes, is read by hand; everything flagged is listed here.

**Bars.**

1. In none of the 32 counted notes does a part mislead in a way that changes what to do.
2. On about 6,000 replies of the finished blind run (SIZES.md), as development figures: the needed note is shown at most 1.5 points less often than by the program before the fix, and the hook speaks at most 1 point more often without an answer or for another project. Shown means that the rule stands in what is shown; a note that is only named does not count.
3. Time of the hook, long prompts: at most 3% more.

**The rule**, fixed before the counted run (`src/part.rs`). The sentences are ordered by how much they bear on the question. One that is shown brings: the heading or the line that leads to its list; the sentence before, if it points back ("that", "it", "the second one") or has fewer than three words of its own; the sentence after, if that is so short, points back or opens by taking back ("Don't", "Not any more"); and **every sentence of the note that ends, replaces or limits something by its own words** (some 150 words and phrases: "no longer", "since", "turned down", "instead", "only", "except"), wherever it stands, because what it is about often stands far off in other words. A sentence with a weaker mark ("not", "was", "if") comes along when it is about the same thing: two words in common, or close in meaning. If all this does not fit into 1,200 characters, no part is shown, only the note's first words, its length and how to get it. The same for a note without English words, where nothing tells what takes back, and for one of more than 20,000 characters.

On the half for building, the needed words of reversal are listed by a model; of 96 replies the old program shows the misleading passage without them in 18 or more, the rule in none. The model that judges flagged none of 33 parts of an earlier, more open version.
