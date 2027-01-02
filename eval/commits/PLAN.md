# Commit messages as a source of notes: plan

Written and committed before any commit message of the material was read and
before any ranking was run. Marks are not moved.

## Question

Commit messages hold decisions and reasons that nobody saves as notes. Is it
worth building a part of hippo-mem that finds the few commit sentences that
matter, without a model, and shows them with hash and date?

Checked first: nothing in `docs/how-it-works.md`, `eval/`, `CHANGELOG.md` or
the branches measured this. [`eval/aftermath`](../aftermath/README.md) read git
history for silent corrections of agents' code, not for what messages say.

## Material

Only public repositories already on this disk. Nothing is downloaded.

- **boltons** (github.com/mahmoud/boltons, BSD), the full clone an earlier eval
  left. It is the only public clone of another project found. Judged as the
  typical case, which one repository can't show well.
- **hippo-mem** itself, up to `v0.45.0`. Its messages are unusually wordy.
  Reported apart, never as typical, and it decides nothing.

Seen before this plan: only how many commits have a body at all (boltons 226
of 1,716 with merges, 117 with ten words or more; hippo-mem 123 of 974 without
merges).

## Stage 1: supply

A commit **counts** when its message (subject or body) has a sentence that
(a) states a reason for a change or a decision between ways, not only what
changed, (b) could matter to somebody working on the code later, and (c) is not
already said by the code, comments, docs or changelog as they are after that
commit.

- boltons: every non-merge commit with a non-empty body is read (a census, not
  a sample), and 100 drawn at random (seed 1) from those with a subject only.
  The share is exact for the first and estimated for the second.
- hippo-mem: 60 non-merge commits drawn at random (seed 1).
- Two passes by one judge. The second is in another order without the first
  one's marks in view. A commit counts only if both passes count it.

**Mark 1** (boltons): at least **5%** of non-merge commits count. In a history
of 1,000 commits that is 50 facts. Below it: stop, drop.

## Stage 2: use (only if mark 1 is met)

- The store: every sentence of five words or more from every non-merge commit
  body, trailers, code blocks and bare links left out, each with hash and date.
  No hand picking: the rule has no model.
- boltons commits that count are split by the last hex digit of the hash: even
  for trying out the scripts, odd held out. One question per held-out commit,
  in a developer's words and not the message's, written and committed before any
  ranking is looked at. At least 20 questions, else the stage is recorded as
  "too little to measure" and the verdict is drop.
- One run of `hippo450own recall` (0.45.0), first 5.
- Compared with `git log --grep` on the question's two or three main words,
  chosen and committed with the question; its first 5 commits.

**Mark 2a**: the right sentence is in the first 5 for at least **60%**.
**Mark 2b**: a sentence that is outdated, reverted or wrong at `HEAD` is in the
first 5 for at most **10%** of questions.
**Mark 2c**: recall beats `git log --grep` by at least **15 points**.

## Stage 3: harm (only if stage 2 passes)

100 ordinary notes about boltons written from its code and docs, one question
each, in one store with and without the commit sentences.

**Mark 3**: the share of questions with their note in the first 5 falls by at
most **2 points**.

## Verdict

BUILD only if every mark is met. Otherwise DROP.
