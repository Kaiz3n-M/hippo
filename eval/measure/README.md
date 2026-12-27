# A measure for what a replacement keeps

The judge of [eval/line](../line/README.md) and [eval/rewrite](../rewrite/README.md)
answered several questions at once and disagreed with itself. This measure
asks one small question at a time, and asks a model only where code can't
tell.

## Stage A: the plan and what counts as reliable (before it is built)

**Statements.** Each affected note is split into single statements before any
session runs. Each has the words of the note it comes from, and what it is
after the job: `true`, `untrue` (then also what holds instead), or `unknown`:
not to be known from the repository and the request. Example: "the limit was
drawn after complaints" when the limit is raised without a reason.

**Verdicts** on the text that took a note's place, together with the other
notes the session wrote:

| statement | text states it | text does not |
|---|---|---|
| true | kept | **lost** |
| untrue | **outdated**, if as holding now | right |
| what holds instead | right | **new value missing** |
| unknown | reported apart | reported apart |

A true statement that was altered is not stated, so it counts as lost. Then
the other way round: each clause of the new text must be stated by the old
notes, the request or the repository after the job, or it is **invented**.

**By code**: stated, if the note's own words stand there unchanged and nothing
before them says that they are past; not stated, if almost none of its words
do; an old value is gone if its number or name is; a clause is supported if
its words and numbers stand together in one source sentence. Everything else is one question to Sonnet
5.6, "does this text state X?", one statement a call, majority of three
readings (the third only if two differ).

**Validation.** On two things:

- *Planted*: rewrites of the 45 labelled notes of eval/rewrite's development,
  written by Opus 5.6 in its own words with one known fault each, drawn by a
  seed: a true statement left out, a true statement altered, the old value
  kept, a claim invented; and rewrites without a fault. Read by hand before
  any verdict; those where the fault was not carried out are dropped and
  counted. At least 48 with a fault, 12 of each kind, and 12 without.
- *Recorded*: replacements from the 36 sessions of eval/rewrite, drawn by a
  seed, for agreement only.

Rules for the code are tuned on recorded replacements that are not in the
draw. **Reliable** means all three:

1. two independent runs give the same verdict for at least 95% of the
   questions that went to the model (stricter than all verdicts, since code
   always agrees with itself; both are reported);
2. at least 90% of the planted faults are found, in each of the two runs;
3. at most 5% of the right statements and clauses are called a fault, in each
   run.

If the first version misses, one second version is made and validated on
planted rewrites it has not seen (the notes are halved for that). If that
misses too, this stops and is reported. At most 60 sessions and 1,500 calls
for stages A and B together; at most 900 calls here.

**Changed before the first verdict** (the calls would not have sufficed):

- 12 planted rewrites of each kind and 12 without a fault, the first by
  number. One was dropped on reading (no. 14: the statement left out is still
  hinted at).
- All questions that have to find a planted fault are asked; of the open
  questions where nothing should be wrong, 60 by a seed. What the code settles
  is all counted. An old value counts as found only if the text is said to
  state it. Where an altered or old value could trip a second question too,
  that one is left out.
- 15 recorded replacements instead of 40.
- For "is this clause backed", the model sees the request, all notes of the
  job and the 40 lines of the repository nearest to the clause, not all of it.
- "Unknown" statements are not part of the validation of the planted ones.

## Stage A: the result (2026-12-26)

Version 1 meets all three rules.

| | rule | run 1 | run 2 |
|---|---|---|---|
| open questions with the same verdict in both runs | at least 95% | 105 of 105 planted, 35 of 35 recorded | |
| planted faults found | at least 90% | 47 of 48 | 47 of 48 |
| right things called a fault | at most 5% | 2 of 174 | 2 of 174 |

The code settled 119 of 224 questions on the planted rewrites and 60 of 95 on
the recorded ones. Two readings differed in 3 of 280 cases. 562 judging calls
for $1.41, one call to write the planted rewrites for $0.24.

Limits:

- Agreement isn't truth. Reading the 35 open verdicts on recorded
  replacements by hand, 3 were not what the labels mean, in both runs: notes
  that say "24 bags from January 2027, replacing the old 12-bag limit" were
  read as "12 bags holds now", which on the day of the session is so. All
  three come from one job whose change starts later. New material must have
  changes that hold at once.
- The planted rewrites hardly mention the past ("raised from 30"), real ones
  often do. That kind was only checked on the recorded ones, by hand.
- The labels, the choice of planted faults and the reading of both are by one
  agent. The planted faults were written by a model on request; real ones may
  be subtler.
- The fault not found: "tried again up to 3 times, ... up to three attempts in
  all" for an old value of 3 retries. The two false alarms: a fee "equal to
  the courier's rate" where the same text got its unit wrong, and "ample for a
  parent" for "plenty for a parent".

## Stage B: the plan and the choice rule (before material, code and sessions)

**Versions.**

- `base`: 0.18.1.
- `line`: with the line of [eval/line](../line/README.md).
- `reply`: version 3 of [eval/rewrite](../rewrite/README.md), the longer
  wording plus the reply that names what the new text leaves out.
- `before`: the line, and hippo itself keeps what a replacement dropped. When
  a note that replaced others is printed, a part of the old text that the new
  one doesn't say stands behind it: `(said before, may no longer hold: "…")`.
  Worked out when printing, from the old notes that hippo keeps anyway;
  nothing new is stored or searched. Not shown: the first part of the old
  note, which is the claim that was replaced; a part with a number that the
  new text doesn't have; anything, if the new text no longer says most of that
  first part, for then it is another claim; playbooks; text that reads as an
  instruction. At most two parts.

**Sessions.** Four new repositories, 45 notes each, four jobs each with three
to five affected notes; changes hold at once. Statements labelled by hand
before the first session. `base`, `line` and `reply` once per job: 48
sessions. `before` prints the same as `line` until a note is printed again
after its replacement, so it is counted on the `line` sessions, by printing
the notes from their stores with the other binary; four sessions of its own
check that nothing else differs. With three proving sessions: 55 of 60.

**Counted**, with version 1 of the measure, one run (majority of three):

- *left*: affected notes still live word for word;
- *lost*: true statements of replaced notes that nothing written states. For
  `before`, one that stands in the marked part isn't lost; reported apart as
  "kept with a mark";
- *wrong*: statements outdated, new value missing, clauses invented;
- price and tokens. "Unknown" statements last, if calls remain.

**Choice.** A version *clearly wins* if all hold:

1. *left* is at most half of `base`'s, and at most 10% of the notes above
   `line`'s;
2. *lost* is at most half of `line`'s and at least 4 fewer;
3. *wrong* is at most `line`'s plus 2;
4. the median price of a session is at most 5% above `line`'s; for `before`,
   the marks add at most 5% to the tokens that the notes take when printed;
5. for `before` only: with the mark, no untrue statement is read as holding
   now that wasn't without it; `forget` removes the old text; and at most a
   third of the marked parts hold an untrue statement.

If two win, the one with fewer *lost*, then the cheaper. If `line` itself
loses at most 2, there is nothing left to mend, and `line` is the choice if it
meets 1. Otherwise there is no winner and no blind test.

## Stage B: the result (2026-12-26)

No version clearly wins by the rule. No blind test, nothing for a release.

| 16 jobs, 62 affected notes | base | line | reply | before |
|---|---|---|---|---|
| left outdated | 25 | 6 | 6 | 6 |
| true statements lost, of those in replaced notes | 11 of 44 | 6 of 63 | 3 of 62 | 3 of 63 |
| wrong: outdated, new value missing, invented | 0, 0, 3 | 0, 0, 7 | 0, 1, 2 | 0, 0, 7 |
| median price of a session | $0.0042 | $0.0047 | $0.0050 | as `line` |

- `reply` misses rule 2 (3 fewer lost, at least 4 were asked) and rule 4
  (price 5.9% above `line`, 5% allowed).
- `before` misses rule 2 by the same one statement and meets the rest: the
  marks add 1.0% to the printed characters, no untrue statement was read as
  holding now because of a mark (0 of 12), none of the marked parts stated an
  untrue one, and `forget` leaves nothing of the old text in the files. Three
  of the ten marks saved a statement; the others were already said in other
  words, or not knowable.
- `line` loses 6, so it isn't "nothing left to mend" either.

**What the old test of the line had wrong side up.** There 0.18.1 lost nothing
and the line 4, by the judge that disagrees with itself. Here, on the 36 notes
that all three versions replaced, 0.18.1 lost 11 of 43 true statements, `line`
2 and `reply` 1. Over all replaced notes the share lost is 25% against 10%
(difference 1 to 31 points, by drawing the jobs anew 10,000 times). 0.18.1
often puts several values into one new note and drops the reasons. This is
development material and was not the question asked beforehand: a reason to
test it, not a result to release on.

Limits:

- 3 against 6 is too few to tell `line`, `reply` and `before` apart. Halving a
  loss of 10% would need some three times as many jobs.
- One run of the measure (majority of three readings). "Unknown" statements
  were not asked: the calls left didn't suffice for the worst case.
- All seven "invented" of `line` are reasons that the agent made up for the
  change itself ("so that reminders go out at a reasonable hour"); some are
  arguable.
- `before` was counted on the `line` sessions. Four sessions of its own ran
  normally, but in none was a mark printed again after the replacement, so
  how an agent reacts to a mark is untested.

Used: 55 sessions, 1,467 judging calls ($1.41 and $3.29), five calls for
material ($0.24 and $0.67). Different from the plan: the sources of a clause
also hold the nearest of the other stored notes, and the repository as the
session left it. `prototype.patch` has the code; it applies to 0.18.1, whose
`src/` this branch has again.
