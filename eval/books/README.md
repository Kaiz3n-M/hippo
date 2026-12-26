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
