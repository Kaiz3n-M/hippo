# At the edge: a proposal

**Since then:** step 1 of section 6 is built (0.34.0). Check (a) of section 1 was run at 4,000 tokens and [held all its bars](EDGE-PLAN.md#result). Check (b), with sessions (section 7), was run with Haiku 5.5 on 31 December 2026 and [held both its bars](edgetest/README.md); it is no blind test, and `--newest-notes` stays off.

What to build now that [the test](test/README.md) held all four bars. It was written before the result. The figures are those of [README.md](README.md): development figures, without a model.

## 1. Over the limit: the newest whole conversations

Up to 4,000 tokens a session starts with all notes. Above that, not straight back to the brief, but:

- the newest conversations, whole, as long as they fit; the first that does not fit ends it. Never half a conversation: a decision is often spread over two or three notes;
- a note saved by hand counts as a conversation of its own;
- a line at the top, in the place of "All N notes ...":
  `The 58 newest notes of this project, from 21 conversations. 17 older ones are NOT here: only a search finds them (recall).`
- the hook on each message goes on as today for the older notes, with their text; for those in view it gives the numbers.

Reckoned at limits of 1,500 to 2,500 tokens, with projects up to half as large again, this keeps 86 to 92% of what a task needs in view instead of 73 to 78%; at 1,000 it gains nothing. **At 4,000 it has not been reckoned**, and no agent has been tried with part of the notes. The danger is that a part is taken for all; the line is there for that. The 20 repositories of the test took at most 2,842 tokens, so the test says nothing about it either.

So it needs a check of its own before it is built in: (a) `measure.py edge` at 4,000 with projects of 60 to 110 notes, no model; (b) a small test with tasks whose decision is in an older, left out conversation, today's default against the newest conversations: at most 5 points worse.
How far up it goes on is open: at three times the limit the newest third is hardly worth its price. Proposal: up to twice the limit (8,000 tokens in all), then the brief as today.

*Simpler, if (b) fails:* once a project had all its notes, it keeps them up to 6,000 tokens (about 10% dearer with 20 requests, instead of 6%), and `doctor` and `last` say beforehand that it will end. That only puts the edge off.

## 2. What is said, and where

| where | when | text |
|---|---|---|
| `setup claude-code` | set up, few notes | `Sessions in this project start with all its notes (23, about 1,300 tokens). Off: hippo-mem setup claude-code --all-notes 0` |
| | an earlier setup is renewed | `New: while a project's notes fit 4,000 tokens, a session starts with all of them. Off: ...` |
| `doctor` | under the limit | `All 23 notes of this project are given at the start (about 1,300 of 4,000 tokens).` |
| | from 80% on | `... 3,300 of 4,000 tokens. Above that a session starts with the newest conversations, and older notes are found by search.` |
| | over it | `This project has 75 notes, about 4,900 tokens: a session starts with the newest 58. To have all: ... --all-notes 5000` |
| | hooks from before | `Your hooks are from an earlier version: sessions start with the brief only. Run hippo-mem setup claude-code` |
| `last` | | `At the start: all 23 notes`, or `the 58 newest of 75 notes, 17 left to the search`, or `the brief (all notes are off)` |

In a session nothing is said but the line of section 1: a hint about settings is of no use to the agent.

## 3. How people get it

- **New setups:** `setup` writes the further hooks. One hook holds about 8,800 characters, so 4,000 tokens take two beside the first.
- **Set up earlier:** the program is newer, the hooks are not. They have no `--all-notes`, so nothing changes until `setup` is run again, and nobody's sessions get dearer unasked. `doctor` says it. A number set earlier stays as it is. An earlier "off" has to stay off too, but today off and never set look the same in the settings: from then on `--all-notes 0` has to be written into the hook, and who had turned it off before is asked for nothing but told by `setup` how to do it again.
- **Without running it again** it could go as far as one hook reaches: the first hook gives all notes if brief and notes fit its 8,800 characters together, about 3,200 tokens. Not proposed for a start: it changes what a session costs without anybody having asked.
- **Plugin:** its `hooks.json` is fixed, so it can carry the two further hooks for everybody, `hook session-start --part 2` and `3`, which stay silent when there is nothing to say. With an older program they must be silent as well; that has to be tried with the oldest version people may have. An update of the plugin then brings it unasked, so its release notes have to say so, and how to turn it off.
- **Other agents** (Codex, Cursor, Zed and so on): no. Nothing was measured there.

## 4. How to turn it off

`hippo-mem setup claude-code --all-notes 0`, kept by later setups. For the plugin, and for a single project, `HIPPO_ALL_NOTES=0` in the `env` of the settings; it has to win over the default and over the hooks. No further switch.

## 5. What else changes with it

- **Teammates' notes** count as the project's. A pull can take a project over the limit overnight; `last` and `doctor` then say so. The newest conversations may then be the team's, not one's own: open whether one's own should come first.
- **Compaction and `/clear`:** the notes come again, paid for once more. **Resume:** they do not, they are still in the conversation.
- **The user's own notes for all projects** stay in the brief and count towards no limit.
- **The server's choice of notes** begins at about 25 notes: under the limit it has little to do, above it it is what finds the older notes.
- **A wrong or planted note** is in view in every session of a small project, not only where it matches. Notes that read like instructions stay out as today.
- **docs/configuration.md** says "off", why, and "never a part of the notes": that has to be written anew.

## 6. Order of work

1. The limit as default for new setups, an "off" that is kept, the texts; above the limit the brief as today.
2. The check of the edge (section 1), then the newest conversations.
3. The plugin.

Step 1 alone has the cliff in it: one note too many, and 72% are in view instead of 100%. `doctor` and `last` say so from the first day.

## 7. Check (b): the plan of the test with sessions

Not started. **Question:** does an agent that gets the newest conversations and the line "17 older ones are NOT here" do worse where the decision is an old one that is left out?

- **Stores:** for each of the 71 tasks of [the test](test/README.md) one of about 80 notes, as in [EDGE-PLAN.md](EDGE-PLAN.md), but with the conversation of the decision among the oldest, so that it is left out; for the second part the same with it in view.
- **Ways:** 0.34.0 as it is over the limit (brief and prompt hook), and the same with the newest conversations. The model, the fence, the checks and what makes a session count are those of the test.
- **Left out:** 71 tasks, two ways, three times: 426 sessions. **In view:** the same once: 142. Together 568, about $3.50 at list price and two hours, going by the 688 sessions of the test ($4.19, 2.2 hours).
- **Bars:** left out, at most 5 points less often right, and the lower end of the 95% range not under -15; in view, at least 5 points more often right. Counted without a bar: how often it searches (`recall`), and how often it says that nothing was settled.
- **What it can show:** with 213 pairs the difference has a standard error of about 4 to 5 points. If there is no harm, bar 1 is held in about 85% of such tests; a true loss of 10 points is noticed in about 85%. For a range of 5 points each way it would take some 700 sessions more, and more repositories.
- **Smaller:** the left out part twice and nothing in view, 284 sessions, about $1.75; no harm would then be found harmless in about 80%.
- The tasks were used once, for another question; nothing of the newest conversations was fitted to them. The code for the newest conversations has to be there first, off by default.
