# Long messages: found, and shown

[eval/sdebench](../sdebench/README.md) put bug reports to hippo 0.22.0, with commit messages and chat messages as its notes. Plain text search (BM25) found as many of the needed ones or more, and the prompt hook said nothing where it had the right note in first place, because that note was longer than the hook's 1,000 characters. This is about both. Those tasks are an outside test and nothing was chosen by them.

## The material

[gen.py](gen.py): invented code bases, written by Sonnet 5.6, which is told of no tool. For each of a number of places in the code one call writes a source (a commit message, a chat of 6 to 10 messages, or a long note) that states a rule nobody could guess, and three other messages about the same module with the same words that do not state it. Another call, which sees **no source**, only what somebody without the rule notices, writes four questions: a bug report, a pasted log, a long task and an ordinary short question. Of one place in eight nothing is stored.
Every message is a note. `own`: a store for each project; `all`: all projects in one. A question is answered if the sentence that states the rule stands word for word in what hippo gives. For a rule that was changed later (one chat in two) it is the new one.

## What was wrong

Development material: 6 code bases, 1,160 notes, 864 questions.

1. **The hook stopped at the first note that did not fit.**
2. **Nobody read the long texts.** The reranker reads question and note together up to 128 tokens and the sentence encoders each up to 128: of a report of 1,000 characters and a note of 1,000, about the first quarter of both. The rule stands further down. BM25 reads everything.
3. **The threshold does not hold for long prompts.** Of reports, logs and tasks about another project 65% passed it. The silence of 1. hid that: when the hook was only mended, it spoke on 68% of the prompts that nothing answers, instead of 44%.

## What changed

- **A note that does not fit is shown in part**: the sentences that bear on the prompt most, whole and in their order, `[…]` for what is left out, and `(shortened; recall "#12" gives all of it)` at the end. `recall` with such a number now gives any memory whole. The hook goes on to the next note instead of stopping. Its limit of 1,000 characters is the same. For a short prompt a page is only cut when it is a clear match; otherwise the hook stays silent as before.
- **A long question (over 300 characters, English) in `recall`** is ordered by the words of all of it (BM25) and by what the three encoders make of all its pieces, both together (reciprocal rank fusion), without the reranker. The reply has 1,350 tokens at most instead of 1,500.
- **A long prompt in the hook** is ordered by BM25 and the first stage together, also without the reranker, and whether to speak at all is decided by how many of its words the best note shares, for the size of the store.
- **A sentence of a long prompt** brings in a rule of its own only if that note is no longer than 300 characters.
- The second look tells a note of over 2,000 characters in part, too.

### On development material

180 places, 720 questions with an answer; each cell is own store / all projects in one. Things were chosen by this material, so it proves nothing.

| | 0.22.0 | new | BM25, as many characters | BM25, same limit |
|---|---:|---:|---:|---:|
| rule in the `recall` reply, % | 73 / 70 | 89 / 87 | 82 / 82 | |
| rule in what the hook shows, % | 20 / 18 | 51 / 49 | 54 / 54 | 27 / 28 |
| hook speaks, nothing about it stored, % | 65 / 52 | 62 / 58 | 100 | 100 |
| hook speaks, other project's prompt, % | 44 | 27 | 100 | 100 |

Tried and left out: rating every passage of a long note with the reranker (better than its beginning, no better than the fusion, five times the pairs); the reranker as a further voice in the fusion (nothing gained, half a second); a hook limit of 1,500 characters (4 points for half as many characters again); putting the later of two contradicting rules first (each line has its date and number already, and which note amends which could not be told reliably).

## The rule, written before the blind material

[gen.py](gen.py) `blind`: ten other code bases, none of them read before the run. One run with the program of this commit, 0.22.0 beside it, and SQLite FTS5 (BM25, porter) with the same number of characters; ranges are 95%, with the places in the code drawn again.

1. `recall`, both stores: more of the rules than 0.22.0, lower end above 0.
2. `recall`, both stores: not below BM25, lower end above -3 points.
3. Hook, both stores: more than 0.22.0, lower end above 0.
4. Hook, both stores: not below BM25 that has the same limit (`strict`: a note that does not fit is left out), lower end above 0. And against BM25 whose first note is always whole, whatever its length, which comes to about as many characters as the new hook: lower end above -5 points.
5. False alarms of the hook, own store: on prompts that nothing in it answers (nothing stored, and those of other projects) at most 1.5 points more than 0.22.0. With all projects in one store: reported, no bar.
6. Ordinary short questions in `recall`: not below 0.22.0 by more than 1 point.
7. `recall` replies at most 3% longer.
8. Two-note questions (../hops, development part) and all 8 gates: not worse.
9. Median time of the hook at 10,000 notes at most 10% more, for short and for long prompts.

If one is missed it is said so, and no number is moved.
