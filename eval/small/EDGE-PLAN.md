# Just over the limit: a check without a model. Its rule

30 December 2026, committed before anything was measured. It is check (a) of [EDGE.md](EDGE.md), section 1. [edge.py](edge.py) runs it.

**Question.** From 0.34.0 on a new setup gives a session all notes while they take at most 4,000 tokens; one note more, and it starts with the brief. Would the newest whole conversations, up to the same 4,000 tokens, leave more in view of what a task needs?

## Projects of 60 to 110 notes

There are none: the 20 repositories of [the test](test/README.md) have 16 to 54. So each of them is put together with others: all its conversations, and those of other repositories, drawn by lot, until there are about 60, 80 or 100 notes. Every repository's conversations stay in their order and are mixed by lot, spread over 1 October to 20 December. That is 60 stores. The notes are those of the test, made by `capture`; the tasks are the repository's own whose decision stands in a note, with the same marks. Such a store is like a project with several areas; the other areas are easier to tell from the task than another area of the same project would be. That helps the search of both ways.
A store whose notes fit 4,000 tokens is left out.
No figure of the edge was ever reckoned on these repositories; that of [README.md](README.md) (limits up to 2,500) was on others.

## The two ways

- **today:** what the hooks print with `--all-notes 4000` over the limit: the brief at the start, and what the prompt hook brings with the task's message. The program is this build.
- **newest:** the newest conversations, whole, while they fit 4,000 tokens; the first that does not fit ends it; and what the same prompt hook brings. Reckoned, not built. The brief's notes do not count for it, though a session would still have some of them.

For each task: the share of the decision's parts of which a note is in view, in full.

## Bars

1. **All tasks:** newest at least 5 points more than today, and the 95% range of the difference above 0.
2. **Tasks with a part in a conversation that is left out:** newest at most 5 points less than today.
3. At none of the three sizes less than today.

Ranges: 10,000 draws of the 20 repositories, seed 1. One run. All three held: the newest conversations are worth a small test with sessions. Any missed: they are not built, and above the limit it stays with the brief.
Notes in view are not work done right: [the test](test/README.md) found half of the sessions wrong with everything in view.
