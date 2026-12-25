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
