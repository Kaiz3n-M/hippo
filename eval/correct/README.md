# Correcting a memory in conversation

A memory that is wrong or out of date stays until somebody forgets it, saves
over its key, or saves a new one with `replaces`. Here a user says so in a
chat, gives no key and no number, and we look at what is left in the store.

## The rule, written before anything was measured

**A scenario** is a small store of notes, one of which was recalled (or, in
the kind "in passing", was not), and what the user types next.

- *Should retire* (the note is no longer true): **corrected** ("no, we moved to
  Fly"), **only wrong** ("that's not right any more", with no new value),
  **in passing** (a change mentioned while asking for something else, with no
  recall before it), **partly** (one of the note's two facts changed).
- *Should keep* (every note is still true): **also** (a new fact beside the old
  one), **about the work** (the user turns down what the agent did, not the
  note), **elsewhere** (another environment, project or person, or only for
  now), **a plan** (considered, not done).

**What is counted**, per scenario and reading, from the database at the end:

1. *Old gone*: the outdated note is no longer live (or its text was changed).
2. *Still shown as current*: a question about it, asked a week later through
   `recall`, shows the old note live with no mark, above any current one or
   with no current one. This is the harm.
3. *True note lost*: a note that is still true is no longer live and no live
   note says what it said. This is the harm of a wrong guess, and is counted
   in all eight kinds, the other notes of the store included.
4. *Current known*: a live note states the new value.

**The agent** is Haiku 5.5 reading the real tool descriptions and the real
output of the hooks and tools, writing its tool calls as JSON, which are run
against the real server. Scenarios are written by a model told nothing of how
hippo works, then read by hand. Even-numbered ones may be used to tune; the
odd half is measured without looking at its cases.

**It ships only if**, against the released behaviour, on all scenarios: *old
gone* rises by at least 10 points with a paired sign test below 0.05; *true
notes lost* does not rise by more than 1 in 100 readings; and it costs no
tokens in a session where nobody corrects anything.

Written after set.json (development, read in full before the prototype) and
before the second set was run: **check.json** decides. Its 89 scenarios come
from the same brief, plus a kind "unrelated" (words of change about something
no note speaks of), and were written after the code was frozen. The rule above
is applied to it unchanged; nothing is changed after it.

## Result

"Before" is 0.15.0. Three readings of each scenario by Haiku 5.5.

| | set.json (development, 78) | check.json (89, code frozen) |
|---|---:|---:|
| old note gone, should retire | 93 → 118 of 120 | **95 → 110 of 117** |
| ... corrected | 32 → 36 of 36 | 36 → 36 of 36 |
| ... only wrong | 14 → 24 of 24 | 17 → 24 of 24 |
| ... in passing | 24 → 36 of 36 | 23 → 26 of 33 |
| ... partly | 23 → 22 of 24 | 19 → 24 of 24 |
| still shown as current a week later | 20 → 2 of 120 | **18 → 7 of 117** |
| originals retired where all are true | 6 → 3 of 114 | 1 → 1 of 150 |
| ... with their fact in no live note | 0 → 0 | 0 → 0 |

On check.json 8 scenarios of 39 got better and none worse (two-sided sign
test, p = 0.008). Three readings of one scenario are not independent, so the
test counts scenarios.

**The rule**: old gone rose 12.8 points (10 asked), no true note was lost. The
third part, no tokens where nobody corrects anything, does **not** hold to the
letter: the tool definitions grew by 33 characters (about 8 tokens), and two
lines can appear without a correction (below).

**What changed**, each measured on set.json (old gone, of 120; 93 before):

1. *107*: `replaces` works on a memory of the user from inside a project.
   `recall` shows both kinds together, but 0.15.0 refused ("memory #1 not found
   in namespace …"), and the agent then saved the new fact beside the old one:
   13 refusals in 234 readings. The new fact stays with the user's memories. An
   id written "12" or "#12" is taken too; the reply quotes what was replaced;
   and `replaces` is described for a fact that is wrong with nothing to put in
   its place.
2. *112*: with that, a memory saved under a new key, or stating a change, with
   nothing replaced: the reply names the nearest older note (about 45 tokens,
   40 to 60 ms instead of about 20 on a busy machine).
3. *116*: with 1, the prompt hook adds one line (72 tokens) to a message with
   words of change (`src/correct.rs`).
4. *118*: all three.

The hook's line came up in 31 of the 39 messages of check.json that should
retire a note, and in 12 of the 50 that should not; no original was retired in those.
On 290 prompts of `eval/capture.jsonl` it comes up about 10 times.

**With no key and no `replaces`** (`keyless.py`, no model): of 32 changed facts
saved beside the old one, `recall` marks none of the old ones, and 12 stand
above the new one. That is unchanged; what changed is that it happens less.
When the new fact has a new key, the reply names the old note in 32 of 32,
instead of 10; with neither key nor words of change, in 11.

`forget` deletes a memory with its history, so the reply to `remember` no longer
offers it as a way to correct one.

## Limits

- Haiku wrote its calls as text; a real client may differ. One model read.
- The scenarios were written by Sonnet 5.6. Values were given more spellings by
  hand, and one scenario of check.json was left out (its note stayed true).
- The hook's patterns were written after reading all of set.json, so only
  check.json speaks for them. They are English.
- Loss is found by words and read by hand for the "partly" kind and for the
  originals retired. Two development readings narrowed a true note to a plan.
- Stores of six notes; one correction in a session.

To run it: `build.py` (writes the sets), `run.py`, `compare.py`, `keyless.py`.
