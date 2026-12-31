# Development pilot of the changed wording: what stops the idea

Committed before it was run. It uses the material of [eval/small/test](../small/test/README.md), which is used up:
**it can stop the idea and cannot show that it works, and its figures are not to be quoted as a result.**

One build of this branch; `HIPPO_CAPTURE_WORDING=settled` turns the new wording on. The labels as tried:
"Decided, not built yet:" and "Still open, waiting for X:". Unset, the instruction is the shipped one.

The labels first tried, "(follow it when building this)" and "ask before building", passed the filter for
notes that read like instructions and changed no duplicate or replacement in 685 stored notes, but the right note
was among the first 8 found for 146 of 207 parts instead of 154 as stored; with short labels, 149
([interact.py](interact.py)). So the neutral ones are tried. The labels still cost a little in search, which all
notes at the start does not use. The same switch-independent change: a note that starts "Still open" counts as a
plan, so that it takes the place of no note of how things are.

## a. The notes (both wordings, all 20 projects, Haiku 5.5)

For the 48 decisions of [pilot-tasks.json](pilot-tasks.json) (those with a part sorted a, b or c), each part is
looked up in both sets of new notes and read as *decided* (the label, or stated with no word of doubt or of not
being built), *not built* (planned, proposed, wanted and the like) or *open*. One reader, who sees which arm a
note is of. **No sessions if any of these:**

- under 80% of the settled parts (a and b) that a new note holds read as decided in it;
- more than 1 of the 5 open parts reads as decided in the new notes;
- the new notes lack 5 parts or more beyond what the old ones lack;
- the new notes of all projects take over 15% more tokens than the old.

## b. Sessions (at most 200)

The 48 tasks × old and new notes × 2 = 192 sessions of Haiku 5.5, all notes at the start, at most 3 at a time,
in eval/small/test's sandbox ([pilot.py](pilot.py), a copy of its `run.py`). `prove` first; any fence that
fails ends the pilot. A part counts if a note holds it in both sets. **The idea stops if any of these:**

- settled parts that were weakly worded (a and b) are kept by the new notes less than 10 points more often
  than by the old;
- tasks with every counted part kept are not more with the new notes than with the old;
- the parts of these tasks that were plainly worded are kept over 10 points less often;
- the open parts are built in more sessions with the new notes than with the old, by 2 or more (of 4 each for the
  two decisions: far too few to show safety).

## Result (2026-12-30): the idea stops

Development figures on used material, not to be quoted as a result.

**a. Notes** ([pilot-check.py](pilot-check.py), [pilot-marks.json](pilot-marks.json)): sound, so the sessions were run. In the new notes
101 of 101 settled parts read as decided, none of the 5 open parts did, no part was lost and one gained, tokens
+0.6% (706 notes old, 670 new). Two faults seen beside the bars: "Still open, waiting for X" was also put on rules the
developer had settled and only put off (two of paddock/c1a's, among others), and at least one note with nothing to
build reads "Decided, not built yet" (that a sheet stays as it is). The 334 labels "Decided" were not all checked
against the code.

**b. Sessions** ([pilot-report.py](pilot-report.py) on [pilot-results.json](pilot-results.json)): 192, none broken, $1.46 at list price.

| | old | new | new less old, 95% |
|---|---|---|---|
| settled, weakly worded parts kept | 132/200 (66%) | 127/200 (64%) | -2.5, -16 to +10 |
| tasks with every counted part kept | 49/94 | 43/94 | |
| plainly worded parts kept | 75/86 (87%) | 70/86 (81%) | -5.8, -15 to +1 |
| open parts counted as built | 2/10 | 2/10 | |

The first two bars stop it. The open items show nothing about safety: no session built the discount or the card
rules in either arm, and the 2 of 10 is a part that holds when nothing is done.

**Why, as far as replies were read** (five decisions picked for the largest losses, so no rate): sessions with the new
notes named the rules and left them out as "decided but not built yet", or as pending, because the task had not asked
for them in so many words. With the old "planned, not yet built" notes, sessions in the same tasks built them. The label says twice over what the old notes said
once: that this is not part of the code, and by that not part of the job. Elsewhere the new notes did better
(paddock/c7a, gantry/c4a), so this is not one-way. The main plan ([PLAN.md](PLAN.md)) is not to be run with this wording.
