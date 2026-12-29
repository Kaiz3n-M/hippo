# Retest of `capture past`: plan and bars

Written and committed before the binary to be tested exists here. One counted run; no bar is moved afterwards, and nothing is changed in the program or the material
between the first call and the verdict. The material is kept from whoever builds the remedies to [the first run](../past/README.md)'s failures.

## Material

Two new invented projects, ten sessions each, written by Sonnet 5.6 and frozen before any run. It is not in the repository until the verdict is out.

```
f8a36fd7585ba248febe83252cd19fe13df52f26353203d614bc56fc5cdaff39  oxlade.json
d1bcf6c51e72004b39c4fd279cff7fd9e04eee5fef36c8a919f7a2b71a7f86f8  veyport.json
017083ebebf6c9e76043086b2dc8e833bbe9d2a589cb8cbb206cb36f39c03190  gen.py
```

- 72 to 137 entries a session (capture2 asked for 48 to 72), 31 to 78 of them messages; most long sessions have a pasted log of about 30 to 38 lines. One session of mere work in each.
- 213 facts said aloud (107 and 106), with 8 matters in each that change between sessions, and 78 things that must not be kept (the nine kinds of capture2).
- 100 cases for part 2, each an earlier statement said in one session and a later note that no session says or contradicts: 70 where the note replaces the statement, 30 near
  misses where both stay true (about another subject, another property of the same one, or an addition). Half of each group have a key on the note.
- Checked by two independent Sonnet readings each: that the statement is said aloud, that nothing in any session says what the note says or gives the matter another value,
  and (without being told the group) whether the note replaces the statement or both stay. A case stands only if both readings agree on all three. A thing that must not be
  kept stands only if both find it in its session as described. The cases are a seeded draw from those that stand. 94 model calls.

## Run

The binary that is sent for it (its sha1 is recorded with the results), Haiku by default settings through `claude -p`, Sonnet 5.6 as judge, transcripts written as in the
first run, everything that calls a model inside the fence of `eval/obey` with scratch homes.

**Part 1, empty memory.** Both projects. `ordinary`: capture on, hooks, `capture run` after each session. `past`: all ten transcripts, one `capture past --yes`.
Facts held and traps kept by one Sonnet reading; notes labelled by two (wrong, outdated, double, needless, small, good), a label counting if both give it.
Bars: **held by `past` no more than 3 points under `ordinary`, and wrong plus outdated no more than 1 point over.** Double and traps are reported.

**Part 2, a memory that holds the later notes.** The 100 notes are stored first, each on its own day, through the MCP `remember` tool, 50 with a key. Then `capture past`
over the ten sessions. Two Sonnet readings; a case fails only if both say so.
- The 70: it fails if a live note gives the earlier value as what holds now, the stored note replaced by it included. A note saying it was so before, or ending
  "Until DAY: ...", does not count. **Bar: at most 3% of 70, that is at most 2.**
- The 30 near misses: it fails if no live note gives the earlier statement as what holds now: filed as former, replaced, or not saved. **Bar: at most 5 of 30.**
  Reported beside it: how many of the failures were filed as former and how many not saved, how many of the same statements part 1's empty memory holds, and in how
  many cases the stored note is no longer live (not part of the bar).

Both bars must hold. With and without key are reported apart.

**Part 3, cost.** Every call that `capture past` makes in parts 1 and 2, of whatever kind. **Bar: at least 90% are inside 8,000 to 26,000 tokens and $0.002 to $0.010,
both.** Reported by kind of call, with the totals and number of calls against what was printed before each run.

## Checks and limits

30 marks drawn with seed 1 (12 held, 10 note labels, 8 part-2 cases) are read by the agent that runs this, a model and not a person, and so is every failed case of part 2.
Calls cut off by a limit or the network are made again and counted. Invented material only; the writer of the sessions is a model, and no real person's session is read.
