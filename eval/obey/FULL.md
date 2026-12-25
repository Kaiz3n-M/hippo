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
