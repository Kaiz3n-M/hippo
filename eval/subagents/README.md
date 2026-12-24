# Do subagents keep the user's rules?

A subagent starts with an empty conversation: neither hippo's brief nor what
the prompt hook recalled is in it, unless the agent that starts it repeats
them. The idea: a hook on `SubagentStart` gives it the standing rules of the
user and the project ("always pnpm", "never edit gen/"), and only those.

## The rule, written before anything was measured

Projects, rules and tasks are written by Sonnet 5.6, which is told nothing of
hippo. Development and test ones come from separate calls. The code is frozen
and committed before the test ones exist; the test is run once.

Real Claude Code with Haiku 5.5, 10 test projects, three times each: hippo as
on `next-0.16` (the main agent has its brief and may pass the rules on)
against the same with the subagent's brief. Each store also holds ordinary
facts. The user asks for a task to be done by a subagent. A judge that is not
told the arm says for each rule whether the work kept it, broke it, or never
came to it.

- If fewer than 10% of the rules that came up are broken without the brief,
  there is no problem to solve: drop.
- Broken rules: at most half as many as without it, and the difference is
  larger than chance (sign test over project and run, p < 0.05).
- The task is done as often (at most one run fewer).
- At most 250 tokens for each subagent, 0 when there is no rule; the hook
  takes at most 50 ms (median).

All of it, or it does not ship as it is.

## Result, 24 December 2026: dropped in development

The hook works (a word given only there came back in the subagent's report).
It is not needed: the main agent has hippo's brief and copies the rules that
matter into the subagent's prompt, nearly word for word.

Four development projects, twice each, five rules a project:

| | runs | rules kept | broken | task done |
|---|---:|---:|---:|---:|
| as on `next-0.16` | 8 | 36 | 4 (10%) | 8 |
| with a brief for the subagent | 8 | 35 | 5 (12%) | 8 |

That is too few runs to rule out a small gain, and enough to see that broken
rules are not halved. So the test projects were never written and the code was
taken out again (it is in the history: "Tried: what the last session left
open"). Not looked at: other models as the main agent, a main agent whose own
brief is long gone, several subagents at once, Codex.
