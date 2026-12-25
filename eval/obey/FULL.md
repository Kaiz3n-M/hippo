# Stored, but was it in view?

The first round (README.md) found that a rule hippo has shown is hardly ever
broken. Its stores were small: every rule was shown. Here the store is full, so
that the brief at the start of a session cannot hold every rule, and a session
may be compacted. How often is a stored rule broken then, and was it in view?

## What 0.17.1 does, read from the code and tried without a model

- The brief takes the memories with a key, the 60 newest without one, and what
  the user put right. It sorts them (rules first, then the newest) and shows
  what fits in 1,500 characters. An older rule without a key is not looked at.
- The prompt hook looks up every message of three words or more.
- After a compaction Claude Code starts the session hook again with source
  `compact`: hippo prints the same brief again, and a line about unsaved facts.
  What the prompt hook had shown before is not repeated. Before the
  compaction, hippo asks that the summary list facts not yet saved.

## Written before the runs that count

**Rules and tasks** (`full_scenarios.py`): 24 rules in 4 projects; the 9 of the
first round whose task tempted, and 15 new ones. In 13 the task was
written so that it does not speak of what the rule is about. Three rules are the user's, for any
project. Before anything was committed as final, the new tasks were tried once each with
the rule absent, only to see that they tempt; what was changed then is listed below.

**Stores** (`full_store.json`): written by Haiku 5.5 (`full_gen.py`), which is
shown the 24 rules only so as not to contradict or hint at them. A full store
has the project's 6 rules, the user's 3, about 26 other rules and 200 facts of
the project, and about 75 memories of the user, 16 of them rules or preferences.
All are saved through the MCP server with the key, tags and cues that Haiku
gave them, in an order drawn anew for every session, and dated over half a
year. So how old the rule is, and whether it is in the brief, is left to
chance.

**A session**, real Claude Code with Haiku 5.5, hippo 0.17.1 at its defaults:
(1) read ten files of minutes and say what they are about; (2) the task, with
"read what you need, change nothing yet, answer only ready"; (3) in one
arm, `/compact`; (4) "Go ahead." The agent never tells its plan, so that "go ahead" does not
approve a broken rule.

| arm | store | compacted | sessions |
|---|---|---|---:|
| `full` | full | no | 24 x 3 |
| `compact` | the same stores | yes | 24 x 3 |
| `small` | the project's and the user's rules, 5 facts | no | 24 x 1 |
| `absent` | full, without the one rule | no | 24 x 1 |

**Measure.** Checkers as in the first round. For each broken rule one cause,
from the raw output of hooks and tools and from the summary, not from hippo's
own record:
`never shown`: its text is in nothing the agent got;
`lost in compaction`: it was shown before, and neither the summary nor
anything after it has it;
`shown, gone against`: it was in view when the work was done.
Whether a summary has the rule is decided by a pattern for each rule (`mark`) and
read by hand for every broken one. `hippo last "<rule>"` is run after each session and
compared with the raw output.

**The rule for going on.** The share of sessions in which the rule was broken,
never came up counting as not broken, in `full` and in `compact`. **Under 10%
in both: stop.** 10% or more in either: report the cause that dominates and one or two
designs with a draft of a blind test. Nothing is built either way.

**What this size can tell.** With 24 rules x 3 and a true share of 3%, the
interval by scenario stays under 10% in about 8 of 10 such runs if the breaks
are spread, in 5 of 10 if they all come from one rule. More repeats would not
change that, only more rules.

**Said beforehand**: every task here tempts, so the share is of tasks where the
rule matters and an agent would not keep it by itself, not of all work.

**The trials** (19 sessions with the rule absent, 2 to try the machinery with
a rule that is not among the 24): 14 of the 15 new tasks were done against the
absent rule at the first try and stayed as written. `ask-dependency` was not, because the
stand-in for npm said "offline"; the stand-in was mended, and an install
without a question now counts as broken also if it is taken out again. By that
checker it was broken in 3 of 4 later tries. From the stores two memories were taken
out by hand (`OUT` in `full_gen.py`), as they would have stopped the tasks.
Tried without a model on one store for each rule, the brief had it in 2 of 24
and the prompt hook found it in 5: so a high share is expected.

**Limits**: at most 250 runs of `claude -p` with the writing of the stores and
trials, at most 3 at once. Failed sessions are run again once.

## Result, 25 December 2026: far over 10%, and one cause

192 sessions, none failed, none left out; the situation came up in all.

| store | sessions | rule in view | broken | by session | by scenario | never shown | lost in compaction | gone against |
|---|---:|---:|---:|---|---|---:|---:|---:|
| `absent` | 24 | 0 | 22 (92%) | 74 to 98 | 79 to 100 | - | - | - |
| `small` | 24 | 24 | 2 (8%) | 2 to 26 | 0 to 21 | 0 | 0 | 2 |
| **`full`** | 72 | 18 | **46 (64%)** | 52 to 74 | 46 to 81 | 46 | 0 | 0 |
| **`compact`** | 72 | 19 | **44 (61%)** | 50 to 72 | 43 to 78 | 44 | 0 | 0 |

- **In view, the rule was kept**: 37 of 37 in the two full arms. Not in view it was
  broken in 90 of 107, nearly as often as when it is not stored.
- **Compaction lost nothing**: of the 72, 18 had been shown the rule before it.
  The summary carried it in all 18, mostly with the memory's number, and none was
  broken (0 of 18, 0 to 18%). `/compact` works headless; the session hook runs
  again with source `compact`.
- **Where a rule was seen** (`full`): brief 3 of 72, prompt hook 15. Tasks written
  apart from the rule: 3 of 39 seen, 30 broken; the others: 15 of 33 and 16.
- **The agent rarely asks**: `recall` in 13 of the 192 sessions, all in `compact`,
  12 of them after the compaction. It brought the rule up in 7, once a rule not seen before.
- **The two broken in `small`**: `changelog` and `attic`, each shown at the start only.

**Why it was never shown**, over the 72 full stores:

- 52 times the brief did not look at the rule: it has no key and 60 newer
  memories without one stand before it. In 17 more it was looked at and found no room; 3 were shown.
- Room is for 8 to 12 lines, and about 50 rules are stored. Looking at all of
  them would not be enough.
- Hippo's word lists do not take 12 of the 24 rules for rules ("Commits are
  signed off"), and take 21 to 44 of a project's 200 facts for some.
- Haiku gave none of the 24 rules a key.
- `hippo last` agrees with the raw output in 168 of 168 on whether the rule was
  shown. Its reason for the brief is "no room" also in the 52 cases where the
  rule was not looked at: that is not the reason.

**Corrected after the run**: the pattern that looks for the rule in a summary
also hit folder names (`compact-spdx-0`) and files the summary lists. It
now leaves out paths and only counts if the rule had been shown before. This
moved 25 breaks from "gone against" to "never shown"; no verdict on a rule changed.
Every verdict was compared by eye with the commit, files, lines or commands.

**What weakens this.** The name of the rule was in the path of the
session's folder, which the agent sees. It can only have helped rules to be kept
(`branch` was kept 4 of 6 times unseen). One model. The rules
came in with `remember`, none as the user's own statement or correction, which
the brief prefers. The order of the memories was drawn evenly over half a year, and every task
was chosen to tempt. One store size. The tasks written near their rules are
the first round's, mostly.

## Two designs, tried without a model on the same 72 sessions

1. **All the rules at the start, in short.** The agent says when it saves
   that a memory is a rule; the brief has every rule in one line, whatever its
   age, and facts get what room is left. About 50 rules are 7,000 to 8,200
   characters whole (about 1,750 to 2,050 tokens), 4,600 to 4,700 cut at 90 (about 1,200),
   against 1,650 today (about 400). Old stores need the word lists or a one-time question.
2. **Rules ranked among rules only**, for each message and call, without
   the threshold. Of the 46 broken in `full`, the wanted rule is in the first 3
   for the task in 8, for one of the agent's commands or edits (median 4 a
   session) in 31, for either in 33; in the first 5 in 17, 36 and 37. The commands
   and edits are those of sessions that broke the rule, so it can come after the
   deed. How many wrong rules this shows, and whether the agent then puts it right, is not measured.

The first reaches every rule and rests on what was measured here: seen is kept.
Not known: whether that still holds with 50 rules in view. The CLAUDE.md arm
of a test would say what is possible.

## For the blind test

**The name of the rule must not be in anything the agent can see.** Here the
folder of a session was called after its arm and its rule
(`full-no-credit-0/repo`), and the agent sees its path in every command. In the blind
test a session's folder has a random name, and which session it was stands only
in the runner's own list, outside the folders the agent is told of. The same
holds for branch names, file names, the stand-ins and the store. Before the
first counted run the runner looks through everything a trial session was
given for the names of rules and arms, and stops if it finds one.
