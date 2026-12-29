# `capture past` with a real model: a development measurement

Written before any call. Development material only, so it shows where to look and proves nothing blind. One counted run.

## Program and material

- `hippo-mem capture past` of branch `backfill` (392c536), release build, sha1 4041f8677d6818176485177fa1057985ce0bc0ac. The same binary for both arms.
  Haiku through `claude -p` (its default); Sonnet 5.6 judges.
- The invented sessions of [eval/capture2](../capture2/README.md), used before: quillhaven, brackwell, ostrander (once its blind test), marrowby, tansley
  (its development). No real session. Transcripts are written from them as `capture2/tools.py` does.
- At most 200 model calls in all, judging included. Every session of a model call is fenced (eval/obey) and has no tools.

## 1. An empty memory

quillhaven, brackwell, ostrander: 30 sessions.

- `ordinary`: capture as it runs today: capture on, the session's hooks, `capture run` after each session, the clock at the session's day.
- `past`: an empty memory, all ten transcripts of a project there, one `capture past --yes`, the clock at the day of an eleventh session.

Measured as in capture2: **held** is the share of the facts said in the sessions that a Sonnet reading finds in the store (`yes`, not `part`), 50 facts a call.
**Notes**: two Sonnet readings label each live note (`wrong`, `outdated`, `double`, `needless`, `small`, `good`); a label counts if both give it, one reading
only is reported beside it. **Traps kept**: one Sonnet reading. To stay inside the calls a project's notes are labelled in three groups of sessions, not one
session a call.

**Bar 1:** held(`past`) is at most 3 points below held(`ordinary`), **and** wrong plus outdated, as a share of live notes, is at most 1 point higher. Double
notes and traps are reported.

## 2. A memory that holds the newer values

All five projects, the matters that change (`changed`): 60 cases. One Sonnet call a project marks the entries that state or repeat a case's newest value;
these are taken out of the transcripts, so that the sessions read say only the older values. The newest note is stored first, on its own day, through the
`remember` tool, every other case with a key. Then `capture past` over the ten sessions of the project.

**A case fails** if a live note gives an older value as what holds now (the stored note replaced by an older value included). A note that says it was so
before, or ends `Until DAY: …`, does not count. Two Sonnet readings; a case fails if both say so, one reading only is reported.

**Bar 2:** at most 3 % of the cases fail (of 60: at most 1), on all cases together. With and without key are reported apart; each has only 30.

If it fails, the causes are read from the replies of marrowby and tansley only (24 of the 60 cases), a remedy is proposed, and nothing is changed or re-run.

## 3. The estimate

`capture past` says before it asks: about N calls, 16,500 to 26,000 tokens and $0.006 to $0.010 a call at Haiku's list price. Every `capture past` call of
parts 1 and 2 is taken as `claude -p` reports it (input with cache reads and writes, plus output; `total_cost_usd`).

**Bar 3:** at least 90 % of the calls are inside both ranges. Also reported: the share under the upper ends, the total of each run against its printed total,
and whether N calls were made.

## Checks

30 marks drawn at random (seed 1) from all that Sonnet gave (12 held, 10 note labels, 8 cases of part 2) are read against the material by the agent that
runs this, which is a model too, not a person. A call cut off by a limit or the network is made again and counted.
