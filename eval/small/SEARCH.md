# Making agents search: what was tried, and what was not

31 December 2026. Read from our own records; nothing was built and no model was called.

**The loss.** Just over the limit of all notes ([record](edgetest/README.md)) Haiku 5.5 called `recall` in 83 of 213 sessions with the brief and in 103 of 213 with the newest notes. Where a part of the decision was not in view, 2 of 151 sessions that did not search were right, and 45 of 112 that did.
That is no proof of cause: a session that searches may be the better one anyway. Every search found the decision's conversation. Sonnet 5.6 searched in 36 of 36 sessions ([models](../models/PLAN.md)) and in [all 144](edgetest/SONNET.md) just over the limit, so this is about models like Haiku.

**What tells the agent to search today.** The server's instructions ("Call recall before answering anything that may depend on the user, this project or earlier sessions") and the tool's description, in every session. Both were there in the sessions above, and `recall` was in the tool list from the start.

| tried | what it was for | did agents search more? |
|---|---|---|
| [ask](../ask/README.md), [ask2](../ask2/README.md) | what `recall` answers when nothing matches well | not measured: the search was given |
| [whose](../whose/README.md) | how to read the reply | not measured, the same |
| [askonce](../askonce/README.md) | look in the notes before the user is asked something | dropped: a note settled only 6 of 219 questions, 5 of 277 in the blind test |
| [tell](../tell/README.md) | a reminder with some messages to **save** | not about searching; missed four of its bars |
| [books](../books/README.md), [line](../line/README.md), [line2](../line2/README.md) | "When you change a value in this repository, recall every stored memory that states the old one" | **yes**: 13 of 53 sessions to 38 of 53. It ships with the notes that come with a message |
| the first line of the newest notes ([edgetest](edgetest/README.md)) | "N older ones are NOT here: only a search finds them" | 83 to 103 of 213, together with the notes themselves |
| [together](../together/PLAN.md) | a line with the numbers of related notes | not tried with agents; missed a bar before that |
| [unseen](../unseen/PLAN.md) | hippo-mem searches itself, once a source file was read | no search by the agent needed; missed three bars blind |
| [heading](../heading/PILOT.md) | a line above all notes | not about searching; no gain |

Two things follow. **The place counts:** the same line about values brought a search in 2 of 6 sessions from the server's instructions, in 3 from the session start and in 5 from the block with the message (six jobs, so a lead only). **And that line is not enough for a decision:** it was shown in 443 of the 568 sessions of the last test, and 177 of these searched (40%).
It speaks of values that change, not of decisions about the part being built.

## One way that was not tried

**A line about what is left out, with the user's message:** in the block that the prompt hook prints anyway, such as "61 notes of this project are not shown. Before you change a part of it, recall that part by name." Only while notes are left out and the session has not searched, so never in a project that starts with all notes.

- **Why it might work:** it stands where the line about values worked best, and names the act that comes next. The same count at the session start stands farther from the work.
- **Price:** about 25 tokens a message until the first search, and what the search itself brings. In the last test a session that lacked a part cost $0.0069 with a search and $0.0062 without (the brief), $0.0087 and $0.0075 (the newest); not the same sessions, so a hint.
- **What may go wrong:** searches where nothing was decided; the line about values pushed all tokens up by 9% (median). Agents may also learn to pass over a line that is always there. And it is one more sentence, and [the last two sentences](../heading/PILOT.md) we tried did nothing.
- **What would settle it:** on used projects, Haiku, the tasks with the decision left out, with and without the line. First bar: searched in at least 20 points more sessions; if not, stop. Then right, and the sessions that need no note must not get worse or cost over 10% more. A pass needs new projects before it ships.

A stronger form is to refuse the first edit once, with the reason, until the agent has searched. It was not tried for this either, but it costs a turn in every such session and holds up work that needs no note. Not before the line has failed.
