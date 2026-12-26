# Close the books: correct a note in the session that made it wrong

A session changes a value in the code (a port, a limit, a schedule) and a
stored note keeps the old one. The idea: when the agent stops, hippo reads the
session's diff, finds the notes whose value stood in a removed line, and asks
the agent once whether they still hold. hippo changes nothing itself.

## Gate: is it needed at all? (written before any run)

**Question.** With hippo 0.18.1 as published, how many notes does an agent
leave outdated when its own work makes them wrong?

**Runs.** 12 sessions of real Claude Code with Haiku 5.5, one message each, in
12 repositories of `eval/settings` (sets that are used up), run once, one at a
time, isolated as in `eval/agentic`. The tasks are in `gate.json`. Each asks
for two values to change that two stored notes state; no task mentions notes
or memory. Six stores hold the repository's 22 notes, so that the start of the
session shows most of them; six hold 25 general rules of work besides, which
fill the start, so that a note is seen only if the prompt or a search brings
it up. Whether the text of a note was put before the agent is read from what
the hooks printed and what the tools replied, not assumed.

**Measure.** A note counts if the session did change its value in the files.
It is *left outdated* if it is still live, word for word, when the session is
over; whether a second note with the new value stands beside it is said
separately. It is *corrected* if it was replaced or forgotten.

**Rule.** Under 25% of the counted notes left outdated, all sessions together:
stop here and build nothing. Otherwise go on. Both groups, shown and not
shown, are reported with their numbers. A session that fails for a reason
outside hippo and the agent (network, limit) is repeated once.

## Result: stopped at the gate, nothing built

12 of 12 sessions ran, none was repeated; both values were changed in each.
`gate-result.json` has every note and every call to hippo.

| | notes | left outdated |
|---|---:|---:|
| all | 24 | **5 (21%; Wilson 95%: 9 to 40%)** |
| shown to the agent | 21 | 2 |
| not shown | 3 | 3 |
| small stores | 12 | 3 |
| large stores | 12 | 2 |

Under 25%, so by the rule this stops. In 11 of 12 sessions the agent
corrected at least one of the two notes unasked, 19 notes in all; no other
note of the store was lost. "Shown" is 19 notes that the prompt hook brought
up and 2 that the agent found with a `recall` of its own; the start of the
session showed none of the 24.

- The two shown and left are one session: the agent saved both new values in
  one new note and replaced neither old one.
- The three not shown were each the second value of a session whose first
  note was shown and corrected.

**What this does not say.** The interval holds 25% well inside it: the gate is
a decision, not a proof that the need is small. And the result hangs on how
often a note is shown. All three unseen notes were left, 2 of 21 seen ones; at
those rates the total passes 25% once about 17% of the notes are not shown,
and here it was 12.5%. That share comes from the tasks, which name the setting
in words close to the note's, and whose large stores hid only 2 of 12 notes
instead of the most of them that were intended. Values changed on the way in
a bigger job, which the user never names, are not covered, nor are other
models, longer sessions, and changes made outside a session.
