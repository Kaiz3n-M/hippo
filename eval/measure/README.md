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
