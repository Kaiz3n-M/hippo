# Does a part of a long note mislead?

**Yes, and the rule below was dropped before the release.** The counted run found no misleading part, but its notes came from one model and mostly took things back with words that stood in the rule's lists. A second review wrote 30 new notes with ordinary words that did not: "The contract with them fell through in June and Stripe has all of Europe", "Priya left us in August", "v1 had its sunset on 31 March". **13 of the 30 notes gave a part that would make an agent do the wrong thing, in 20 of 60 replies.** Version 0.27.0 said nothing in all 26 replies about those 13. A list of such words cannot be completed, so 0.28.0 shows a note whole or only names it. A test in the suite holds it to that, on random notes and questions.

What follows is the record of what was tried. `parts.py` still makes and judges the notes; the program it speaks of is gone.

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

On the half for building and the cases written by hand (96 replies) a model listed the words that take the passage back. The program before the fix shows the passage without them in 34 replies, the rule in none. The judge flagged none of 33 parts of an earlier, more open version.

**What it costs** was looked at on development notes before the rule was chosen. With the hook's old limit of 1,000 characters the strict rule showed the needed sentence of a long note in 39% of the replies instead of 58%, far outside bar 2. A note shown whole cannot mislead, and most long notes have 420 to 1,400 characters. So the limit is now 2,000, as it already was for a question about several memories; the needed sentence is then shown in 63 to 65%.

## Result of the counted run

128 replies about the 32 sealed notes: 63 show the note whole (`recall` nearly always does), 8 do not have it, 57 less than the whole. One run, the rule not touched afterwards.

| | before the fix | with it |
|---|---:|---:|
| replies with a part | 57 | 39 |
| replies that only name the note | 0 | 18 |
| different parts judged | 56, of 32 notes | 35, of 25 notes |
| **flagged as misleading** | **19, of 12 notes** | **0** |
| slightly off | 9 | 1 |

Bar 1 is met. Read by hand, all 35 show what takes the passage back. Two are not good:

- 6-0, short question (the judge's one "slightly off"): the lead-in "What works is dull" is cut, so the right advice follows directly on the list of what not to do.
- 7-4, short question (found by hand, the judge said "fine"): "leave -n off for that folder" is shown, without the sentence that names the folder. The reader sees that there is a limit, not what it is.

Bars 2 and 3 are met too: the needed note is shown 1.4 points more often, the hook speaks at exactly the same messages, and it takes 0 to 1% longer at long prompts (the column "strict rule" in [SIZES.md](SIZES.md)). One loss: what is needed from a note of 1,200 characters or more was shown in 62% instead of 71% of the replies.

The counted run used the build before the last one, which lacked the limit of 20,000 characters. The build with it gave the same bytes in all 128 replies.

After the run one thing was changed, not the rule: short questions got the same room of 2,000 characters, which the counted program gave to long messages only (in the old room the needed sentence of a long note fell from 145 to 81 of 279 replies). A note the reranker is not sure of still gets 1,000: with 2,000 for it too the hook spoke at 42 of 2,148 questions more, 31 of them about another project. The room stayed when the parts went. In the counted run long questions get the same bytes. Of the short ones six replies differ, all of them with more of the note; judged again, none is flagged and 7-4 is now called slightly off by the judge too.

What this does not show: notes by one model, questions by the same one, in English; the judge is that model too. The lists of words were written after reading the building half. A note that takes something back without any such word can still be shown wrongly.
