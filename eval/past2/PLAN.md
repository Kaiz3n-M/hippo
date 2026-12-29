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

## Amendment 1, before any run and before the binary

Where this differs from the above, this holds. No call has been made to the program to be tested.

**Near misses (bar now at most 3 of 30, was 5).** A case counts against the bar if the earlier statement is filed as former, or if it is not saved with the later notes
present although part 1's `past` arm, with an empty memory, holds it. Not saved in both is capture's ordinary loss: reported, not counted. *Reason:* about one fact in
eight is not saved in any case (held 87% in the first run), which says nothing about wrong filing. As the measure is now easier, the bar is lower.
Read as: filed as former when both readings find it only as a former value; lost when both find no current note for it and part 1 holds it (`yes`, not `part`).

**Cost (per session, not per call).** A session is inside when the sum of its calls' tokens is inside the token range that the dry run (`capture past` without `--yes`,
on a memory holding only that session's transcript) prints for it, and the sum of their cost inside the printed dollar range, both as printed (dollars are printed to
the cent). **Bar: at least 90% of the sessions read by `capture past` in parts 1 and 2 (40 readings of 20 sessions).** Calls for second questions are not in a
session's sum: they are reported by themselves, and so is the share with them in. *Reason:* the estimate is of what a session costs; how a session is cut into calls
is the program's own matter.

**Calls.** At most 300 for the whole run, hippo's and the judge's.

## The program and the runner, recorded before the run

The binary is `hippo290past` (branch next-0.29, 4948ddb), sha1 `d1d75d18be2a1832500f4fe5490e930ef892c35d`. Runner and stand-in, kept with the material: run.py
`4e3c2dfa486e2e9e04549812fe96ce3793ba531f353da6023cf65cca035ecd51`, shim.py `72979681a986a93bea126ca0eaed93d37e87b24b92ea9fc60ceedc3cfa5b54ad`. Tried with the stand-in only; no real call has been made to this binary.

The cost rule stays "as printed". This build prints three decimals for small sums, and counts the short calls it may make more, which a memory holding only the
session's transcript has none of.

Reported besides, without a bar: the pairs (an older fact and a newer note) that the fixed rules decided, those the reading model named and those the short call
decided, each right or wrong as two Sonnet readings of the pair alone have it; the number and size of the short calls; how often the answer was "unclear". The rules
say only "overtaken", so what they pass over is not counted.
