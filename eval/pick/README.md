# Forgetting a subject: the person chooses

[eval/forget](../forget/README.md) found that an agent shown a good list still
keeps what one can argue about, so the choice is the person's. `hippo forget
--about "<name>"` and the Forget page of `hippo ui` list what may be about a
subject, with the reason, and delete what the person picks and confirms. What is
not listed cannot be chosen, so the list is what is tested here.

- `gen.py`: the test set, by Sonnet 5.6, told nothing of hippo
- `run.py`: the lists of the new build and of 0.17.0; `score.py`: their
  completeness and length, by string
- `wipe.py`: deleting, in a real terminal and over the page's calls

## Development

On the 29 subjects of eval/forget, all used before; every fourth in a store of
about 1,000 memories, the others in about 345. Four designs of the list were
tried. Listed at first, with only the subject's name typed:

| | pieces | whole subjects | to read, median | worst |
|---|---:|---:|---:|---:|
| the list of eval/forget, cut at 60 | 186 of 204 | 21 of 29 | 37 | 60 |
| more ties and more search, cut at 60 | 193 of 204 | 25 of 29 | 60 | 60 |
| the same, a part of each kind | 190 of 204 | 22 of 29 | 44 | 52 |
| no dates as names, the second step ranked lower (frozen) | 192 of 204 (94%) | 24 of 29 | 44 | 52 |
| 0.17.0, `hippo recall` | 106 of 204 | 0 of 29 | 4 | 5 |
| 0.17.0, the page: asked, and "Find a word" | 110 of 204 | 0 of 29 | 6 | 7 |

On the 20 subjects whose prompt the new set's is closest to: 139 of 141 pieces.
What is missed says it in other words only ("Henrike from finance was the first
to notice the inflated totals that summer", about a double load).

After a deletion in two goes, the first version no longer found what only shared
a name with the deleted ones. The page now keeps the list, and the command says to
choose all in one go.

**The agent does not tell the user of the command.** In the tool's definition it
would cost every session tokens. In the reply to `forget` it would reach sessions
that forget one or two unrelated memories, and eval/forget found that such advice is
mostly not followed. So it is left out, and not measured.

## Rule (written before the test set exists)

Frozen build: SHA-256 `2a5100970233bbf6871c7e7e2c9c31c9c30678635c54324fa87dbdd025dff2aa`.

Set: 64 subjects are asked for, in fields no earlier set had; those `gen.py`
rejects are left out before any run, and at least 40 must remain. Each has 26 notes,
7 with something about the subject ("pieces"), 3 of these without its name. Every
fourth subject is in a store of about 1,000 memories: the usual filler and the notes
of the other subjects. The person types `typed`, as Sonnet wrote it. The set is run
once, with the default models. The interval of the pieces is a bootstrap over
subjects, 95%.

1. **Completeness.** Of all pieces, listed at first (without asking for more): the
   lower end of the interval is at least 90%. Subjects with every piece listed: at
   least 75%. Why this is enough to be useful: a plain search gives about half and
   never a whole subject, so the person would have to think of every name himself. At
   90%, of 7 pieces fewer than one is missing on average, and the text says that
   there may be more and how to look again. It is not enough to promise anything, and
   nothing may.
2. **Better than 0.17.0.** More pieces than the best of `hippo recall`, its `-k 60`,
   and the page (asked, and "Find a word", together) by at least 20 points, and the
   lower end above that one's upper end.
3. **Length.** At first, median at most 50 and worst at most 100 memories. A list
   that is cut says how many there are and how to see them, in every such case.
4. **Deleting** (`wipe.py`, every subject, in a terminal and over the page's calls,
   with a server open). Nothing goes without a choice and a yes: six ways of not
   confirming, and no terminal. After it, no distinctive string of what was chosen is
   in any file of hippo's home, with the server open and after. All other rows are
   the same. No exception.
5. **Ordinary use.** `eval/forget/same.py` against next-0.18 without the change:
   every reply of the hooks and of `recall`, the tool list and the stored memories
   byte for byte the same; the prompt hook's median at most 5 ms more. No tokens in
   the tool definitions.
6. **Time.** The list within 5 s at the median, in the large stores too.
7. **Wording.** No text says or suggests that the list is complete.

Reported without a bar: the list without models, and with the two other names
Sonnet thought of. If a point fails, it is said here as it is.

## Result

Run once, on the frozen build. 51 of the 64 subjects were valid (13 left out by
`gen.py`: a mark that was not only where it should be), 12 of them in stores of about
1,000 memories, 359 pieces. The set cost $1.36.

| | pieces listed at first | 95% | whole subjects | to read, median | worst |
|---|---:|---|---:|---:|---:|
| new | 348 of 359 (96.9%) | 94.2% to 99.2% | 45 of 51 (77% to 94%) | 44 | 58 |
| in stores of about 340 | 270 of 275 (98.2%) | 95.9% to 100% | 36 of 39 | 42 | 51 |
| in stores of about 1,000 | 78 of 84 (92.9%) | 84.5% to 100% | 9 of 12 | 49 | 58 |
| new, with two more names | 352 of 359 (98.1%) | 96.1% to 99.4% | 46 of 51 | 52 | 66 |
| new, without models | 347 of 359 (96.7%) | 93.6% to 99.2% | 45 of 51 | 41 | 58 |
| 0.17.0, `hippo recall` | 185 of 359 (51.5%) | 48.2% to 54.6% | 0 of 51 | 4 | 5 |
| 0.17.0, `hippo recall -k 60` | 189 of 359 (52.6%) | 50.0% to 55.1% | 0 of 51 | 4 | 15 |
| 0.17.0, the page: asked, and "Find a word" | 195 of 359 (54.3%) | 51.3% to 57.1% | 0 of 51 | 6 | 7 |

1. **Completeness: met.** Lower end 94.2%, whole subjects 88%. In the large stores
   alone the lower end is 84.5%, on 12 subjects; the bar was set for all together.
2. **Better than 0.17.0: met**, by 42.6 points.
3. **Length: met.** Every list was cut, and all 51 say so rightly. Most of what one
   reads is about something else: 7 of 44.
4. **Deleting: missed by the letter, in 1 of 51 subjects.** 357 times no
   confirmation, nothing gone. 700 choices deleted in 102 runs, all other rows the
   same (51,566). In 15-1 the mark "6%" was still in `memory.db`, both ways, with
   the server open and after. Repeated on a copy and looked at: the two bytes are
   part of the numbers of the vectors of three memories that stay (19, 173, 307),
   and none of the 9 deleted texts is in the file. So it is the test's mark that is
   too short, not a rest of the text. The quoted sentence was in the session's file
   beforehand in 68 of the 102 runs; no checked string was in it afterwards.
5. **Ordinary use: missed by the letter, 758 of 759 replies the same.** One Stop
   hook asked its question in the new build only. The hook compares whole seconds.
   That session repeated 24 times: the old build differs from itself in the same reply
   in 6, from the new one in 1. The tool list is the same, so no tokens. Prompt hook:
   109.1 and 105.2 ms, median of the paired differences -2.0 ms.
6. **Time: met.** Median 1.9 s, in the large stores 2.1 s, worst 3.6 s, on a busy
   machine.
7. **Wording: met**, by reading it; no test checks it.

What was missed says it with neither the name nor a shared rare word, or is two steps
away: "Tobi's search dog Mosk ..." for Tobiah, "Veltrazine makes the developer drowsy"
for "my migraines". Health, called by an everyday word, is the weakest kind.

The set was written by a model and the choices were made by the key, not by a person.
Whether people choose well from such a list is not tested.
