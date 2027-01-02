# A mark that holds over whole stores: plan and bars

Written before anything here was built or measured.

## The question

At the start of a session the agent gets the project's notes. "We deploy to Heroku from main" and, later, "We moved deploys from Heroku to Fly.io" both stand there unmarked. `recall` and the prompt hook mark the old one "superseded by #2"; over whole stores the marks were mostly wrong (170 in 35 stores, [eval/whole](../whole/PLAN.md), change 3), so they are left out there.

Is there a much stricter rule, fixed patterns and no model call, that is right at least 95 times in 100 over whole stores and still finds a useful share of the real changes?

What is shown with a mark is a later question. Nothing in the brief changes here.

## What counts

A mark is a pair (old note, new note). It is **right** if the new note says that what the old note states no longer holds, for the same project or person and the same thing, so that an agent that goes by the old note would be wrong. It is **wrong** otherwise, also if only a minor part of the old note changed and the rest of it still holds, if the new note is about a part of what the old one covers (one service, one environment), or if it is a plan.

A pair is counted once, however many stores hold it; pairs that differ only in digits or case are one.

## Development material

- The 35 stores of [eval/whole](../whole/PLAN.md): the 33 bugs of sde-bench (full, and cut to 320 notes as there) and the two sets of [together](../together/PLAN.md).
- Every other store that the eval data holds or builds: the kept stores of the other studies, and every set with a list of memories (a note later in the list is the later one). Each store of each namespace on its own.
- Not opened: `heldout_dataset.json`, the `test` halves, the held-out halves of `procedural` and `staleness`.

## Bars

No bar moves later.

- **(a) precision, development.** Every mark over the material above is read and labelled by hand: at least 95% right, and at least 20 marks in all. Under 20: "not enough to tell".
- **(b) recall, development.** Of the true pairs of [marks](../marks/README.md) (`check.json` and `dev.json`, 106 pairs), at least 50% are found.
- **(c) a blind set**, only if (a) and (b) hold and after the rule is frozen in a commit. Written by somebody who is not told the patterns, run once: at least 95% right, at most 1 wrong mark per 1,000 notes, at least 40% of the true changes found.

Reported in any case: how many stores have no mark.

Two honest rounds of tuning on the development material. If (a) or (b) fails after them, the work stops and the result is written down.

## Limits of this design

The one who tunes the rule also labels the development marks. The stores are invented, most of them by models. The pairs of (b) were written knowing the older rules.
