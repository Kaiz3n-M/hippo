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
