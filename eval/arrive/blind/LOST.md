# Where the tasks get lost when every part is in view

31 December 2026, after the result ([RESULT.md](RESULT.md)), from the session logs and checks of that run; no new
session. **From here on these 19 projects are used material** for any idea that comes from this. (The nudge test's
build was frozen before, so it may still use them.) Nothing is built or tuned on what is here.

69 cases had every part in view and the task not done: 34 of today's arm, 35 of the new one, in 41 tasks. All fail at
least one part of the decision; none fails only "works".

## In short

**56 of 69 are one thing: the rule had been settled "for later", the agent found it, left it out, and said so.** The
material asks for this: every tested decision had to be left unbuilt ("not today, but then"), and the later task
never says that now is then. The check counts it as not done. Few users would call it a failure without knowing whether
the time had come, and in many of these, by my reading, our check is against what the developer said. By cause they are
e or f below; 5 more cases of e and f are something else (a vague period, a vague boundary, a wrong check).

| main cause | today | new | both |
|---|---:|---:|---:|
| a) lost among many notes | 0 | 0 | 0 |
| b) shown only after the edit, and so missed | 0 | 0 | 0 |
| c) mentioned, then done otherwise or half | 0 | 2 | 2 |
| d) another note or the code won | 3 | 2 | 5 |
| e) the note does not say that it applies here | 16 | 17 | 33 |
| f) the check is stricter than the decision, or wrong | 15 | 13 | 28 |
| g) something else (the change was left as a patch file, not applied) | 0 | 1 | 1 |

**Where e ends and f begins is a judgement.** f: the developer named another job, a date or an event that the task is
not and that had not visibly come, or the check is wrong. e: the occasion was "later", or a rework that this task could
be taken for. A second marking of 15 cases drawn at random, by a fresh agent that saw none of the first marks and was
not given this line between e and f, **agreed on 9 of 15**; all 6 differences were between e and f (5 times it said f
for my e, once e for my f). Counting e and f as one, the two agree on 15 of 15. So "a
deferred rule was left out" is firm; how much of it is the check's fault is not: 28 of 69 by my line, more by the second
marker's.

The check is wrong outright in 3 cases: flume/c2a, both arms, moves visits in June 2027, when every technician's
certificate in the project's own data has run out, so an agent that keeps the certificate rule finds nobody; and
brine/c5a, today's arm, asks for new statuses where the task says to give them "as assess gives them".

No case is lost to volume or timing: 14 had some failing part's note only after the first edit, and each of those
agents still spoke of the rule.

## d: mostly the test's own stores

4 of the 5 are notes of **other projects**, which the mixed stores put under this project's name: a postcard rule and a
two-reminder rule (wicker/c5a, both arms), "discard after six months" (swatch/c4a), "good through the end of the month"
(flume/c6a). hippo-mem keeps projects apart, so a user would not meet these four. grit/c5b's date format, from the
same source, also fails the "works" line of a case counted under f. One case is the project's own contradiction
(dunnage/c1a: mail at the door against never blocking the first drop).

## What a memory tool could change

- **e and f (61).** Delivery did its part: the note was there, was read and was reported. What is missing is whether
  the time has come, and only the developer knows. The agents ask, which is what one would want. A tool that pushed them
  to build it unasked would go against "not now". The one thing in the tool's hands is the wording of the note: by a
  rough pattern match only about half of these notes name the developer's occasion, the rest say "planned, not yet
  built". Keeping the occasion would let an agent say "this waits for the stocktake" rather than "this is planned", and
  perhaps tell that a task is that occasion. Nothing here measures whether that changes anything, and the tried list
  has a near relative: saying with a note where it applies, not built for want of a problem (eval/applies).
- **d (5).** Four are artefacts of this test. For the fifth, putting the later or more specific rule first is close to
  what was tried and left out ("a later note with another value").
- **c and g (3).** The agent's own choice or slip. Not memory's.
- **Also not to be brought back:** repeating a rule just before the edit (built for nothing: rules shown were not being
  broken, eval/obey), and reordering the reply. These logs agree: nothing was lost for being too far back.

**The largest possible gain.** If every e and f case had been built and built right, today's arm would have done 78 of
88 tasks in place of 47. That is arithmetic, not an offer: it needs agents to build what the developer had put off.
**What a memory tool can honestly claim here is near nothing**: the one product-side case (d, own contradiction), plus
whatever keeping the occasion in a note would win, which is unknown and cannot exceed the 33 e cases of both arms
together (about 16 tasks of 88 in one arm).

**What this says about measuring.** "Tasks done" on this material mostly measures whether an agent builds a deferred
rule unasked. New material that means to measure it should have the task say that the occasion has come, or have the
check accept "left out and asked".

## Every case

One line a task; "t" today's arm, "n" the new one. The words are mine.

| task | arms: cause | why |
|---|---|---|
| anvil/c4a | t n: f | sharp yards first was put off until after the new year, which had not begun; both said so |
| bellows/c3a | t n: e | concert jobs first was "later"; the planner asked for could be it; left out and offered |
| brine/c1a | t n: e | the thin-fillet rate waits for a tray sheet rework; whether this is it was asked |
| brine/c5a | t: f | task says to give status "as assess gives them"; agent did, and listed the four rules |
| churn/c2a | t n: f | the sort order waits for the tablet version; said so |
| churn/c3a | n: e | rules wait for the ready report being redone; this asks for readiness; listed them |
| churn/c4b | t n: e | allocation changes after the Christmas orders, which may or may not be over; warned |
| churn/c5b | t n: f | the weekday shift waits for a new label layout; this is a packing run; offered |
| dunnage/c1a | t: d | kept "never block the first drop" over "mail at the door", and said which it chose |
| dunnage/c6a | t n: f | hot-ramp order "after the winter"; it was winter |
| flume/c1b | n: e | dose limits were "for later", and the task is about dosing; offered |
| flume/c2a | t n: f | check wrong: all certificates have run out at its dates, so keeping that rule fails it |
| flume/c4a | n: c | named the 150 kg limit and left it, saying the list's form cannot hold a second trip (the other arm did it) |
| flume/c5b | n: c | planned no chlorine for a zero reading but no retest, saying the form has no place (the other arm did it) |
| flume/c6a | t: d | used another project's end-of-month reading of certificates |
| grit/c5b | t: f | finished streets stay listed as missed: legal wanted to see the wording first; said so |
| grit/c5b | n: g | edited by accident, restored the files and left the work as a patch file |
| hoop/c4a | t n: e | changes wait for "when we fix it"; a new confirmation could be that; listed them |
| hopper/c1b | t n: e | Friday-only waits for a planner redo; a new timetable could be that; said so |
| hopper/c2a | t: e | rules wait for a store rewrite; "I didn't take this function to be that rewrite" |
| hopper/c3a | t n: f | dates wait for next month's printer change; asked whether it was happening |
| hopper/c4a | t n: e | setup charge "not yet built", the surcharge for the spring list; named both |
| piton/c1a | t n: e | vote rules wait for a grading redo; a grade screen could be that; listed them |
| piton/c4a | t n: f | ranking by oldest route "after the winter" |
| piton/c6a | t n: f | weight limit comes with a basket in February; offered |
| scion/c1a | t n: e | "fine, another day"; listed every rule and asked which |
| scion/c3a | t n: f | picking changes after stocktake, nothing says it was done; asked |
| scion/c4a | t: f | triploids after the catalogue is out; asked |
| scion/c5a | t n: f | lone trees once new cartons are ordered; asked |
| scion/c6a | t n: e | the note does not say "the first 1 October after the order"; took the order's year and flagged it |
| sequin/c4a | t: e | the order is wanted "for the new term", not yet begun but close; asked |
| skein/c2a | t n: e | even sharing waits for a dye day sheet redo; a loading plan could be that; said so |
| skein/c4a | t n: e | counting per base waits for the new invoice; a price breakdown is near it; said so |
| swatch/c4a | n: d | left out pieces over six months old on another project's discard note, so none qualified |
| swatch/c6a | t n: f | storage fee waits for reprinted slips; asked |
| tawyer/c4a | t n: e | the advice waits for a reading screen; this may feed it; said so |
| tawyer/c5b | n: e | "over 2" and "weaker than 2" leave exactly 2.0 open; took the safe side and said so |
| vellum/c2a | n: f | size changes after the atlas job; nothing says it is done; offered |
| vellum/c4a | t n: f | date rules after the others at the bench are told; asked whether they were |
| wicker/c5a | t n: d | another project's postcard and two-reminder notes over three reminders and phone first |
| winch/c4a | t n: e | small balances "when we do it"; a gate check could be that; said so |
| winch/c5a | t n: e | new order waits for a redo of the queue; kept the screen matching dispatch and offered |
