# Checking the notes files agents read: the plan

Written and committed before anything was measured.

## What is checked

`CLAUDE.md`, `AGENTS.md`, rules folders and Claude Code's auto memory, where
they are: lines naming files, scripts, tools or versions that are gone or have
changed, and a `MEMORY.md` longer than Claude Code loads (first 200 lines or
25 KB, code.claude.com/docs/en/memory, read 2026-12-31). Nothing is written.
Other tools do such checks (ctxlint, agentslint); this is not new.

## Bars

1. At least 90% of warnings are right, judged by eye: at least 100 warnings,
   or all there are. A warning is right if what it names no longer holds and
   the line, read as a note to an agent today, is wrong because of it.
2. At most 1 false alarm per file on a healthy file (one with no right
   warning), and counted per file on every file.
3. Under 300 ms for an ordinary repository (release build, the whole command).

## Material

No instruction file of a public repository is under `eval/`, and the
repositories of `eval/anchors/history-*.json` are not on this computer
(nothing is downloaded), so those sets cannot be used. There is:

- `eval/staleness`: ten small repositories with labelled memories. Each
  repository's memories become the lines of a `CLAUDE.md`, committed with the
  first state; the refactor is committed on top. Synthetic, and already used
  to build the marks, so it says little about new repositories.
- This repository's own documents that describe the present (`README.md`,
  `docs/*.md`, `eval/*/README.md`), read as if they were instruction files,
  with their real history. Records of the past (CHANGELOG, plans, results) are
  left out. They are not instruction files: prose, not notes.

**Halves.** Development: `scenario.json`, and of the sorted list of documents
the 1st, 3rd, 5th, .... Held back: `heldout.json` and the 2nd, 4th, 6th, ....
The held half is run once, with the code committed before it. Both halves'
numbers are reported; bar 1 is judged on the held half, and on all warnings.

## Ways compared, on the development half only

The marks record only references that hold when a memory is saved. A line in a
file has no such moment, so:

- **now**: every reference on a line that does not hold today (the marks code's
  extraction and checks, nothing else);
- **written**: only references that held at the commit that wrote the line
  (`git blame`; for an untracked file, the last commit before the file's time);
- **ever**: references that do not hold today and did at some commit.

The one with the best share of right warnings that still finds something is
built. A kind of warning (file, renamed file, script, tool, identifier,
version) under 90% right on the development half is left out; so is one with
no warning to judge at all.

## Miss

If a bar is missed, it goes to "Tried, measured, not shipped" and nothing is
built. The length check of `MEMORY.md` is arithmetic and is judged by tests.

## Added after the review of the first version

The figures of the first try (all warnings right on both halves) did not hold.
An independent reviewer ran it on about 28 notes files of their own: 7 of 37
warnings were right and 26 wrong. The held-back half above is too much like
the sets the marks were built on to have shown it. Wrong warnings came from:
memory files written before the commit; lines that say themselves that
something was removed or replaced; bans that are obeyed ("never call x");
sparse checkouts, submodules and files untracked on purpose; commands meant
for a subfolder; tool names that are ordinary words. A `git grep` change made
for speed also made `tidy` report names as gone that 0.39.0 did not; it is
taken out. The review also found programs named by the repository's settings
being started, unsaid cases where nothing was checked, and a run of 359 s.

The second and last version is narrower: a tracked file or folder that went,
a script of the notes file's own folder that no manifest has, and the length
of `MEMORY.md`. Identifiers, tools, versions and files git does not track are
left out.

**The rule for the decision.** A fresh set of notes files, made by somebody
who has not seen this code, decides: at least 90% of warnings right and at
most 1 false alarm per healthy file. If either is missed, the command is
dropped and recorded under "Tried, measured, not shipped". Nothing measured on
the author's own material counts towards it.

## RESULT (2027-01-01): passed

Blind test of `hippo-mem lint` at 71c9495. The judge wrote 24 made-up
repositories and the labels before seeing the tool.

- Warnings right: 43 of 43 (the bar was 90%).
- False alarms on the 8 healthy repositories: none (the bar was at most one per
  healthy file).
- Outdated lines found: 43 of 67. Files 31 of 42, folders 8 of 13, scripts 4
  of 11.

Limits. The repositories are made up. One judge wrote the material and the
labels and gave the verdicts. Each notes file was written in one commit and
never edited, so real ones will likely show less. `MEMORY.md` length, timing and
shallow clones were not part of it.

It goes into 0.41.

### After the blind test

The figures above are those of 71c9495 and stand as they are. All three
outdated `make` targets had been missed, and the causes were looked at:

- `make mocks`: a plain bug. Another line of the same block was `make migrate`,
  and "migrate" is on the list of words that say something changed. The names of
  commands set as code no longer count as such words. Test added.
- `make docs`: the commands are in a block made by indenting, which is not read
  as code. Left as it is, and said in the docs.
- `make load`: `cd web && npm run e2e` stands in the same block, and a `cd`
  silences the scripts of its block. Intended caution, said in the docs.

With the first mended, all 24 repositories were run again. One warning is new,
`make mocks`, and it is right (labelled outdated); every other output is the
same. This was seen on the material it was mended from, so it is no blind
figure. Nothing else was tuned on this material.

### After the recheck

A review of the version above found commands that still work being called gone
(`bun test`, `yarn tsc`, `just build` behind an alias, `make lint` behind a
variable target), work that grew with the square of a block's length, a
`blame.ignoreRevsFile` of the user's that stopped all checks, and a comment in a
fenced block taken for a heading. All are mended, each with a test. For pnpm,
yarn and bun only `run` is checked now, and of npm without `run` only `test`.

The 24 repositories were run again. Against the blind run: the two `pnpm
db:seed` lines of one repository, both right, are no longer said, and `make
mocks` is (see above). 42 lines are said, all right; no warning is new beyond
that one. The blind figures remain those of 71c9495.
