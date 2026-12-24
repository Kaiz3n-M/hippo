# Does the agent stop repeating a mistake?

Session 1: an agent falls into a trap of the project (the obvious command
fails, a test needs a flag, a person corrects an edit). Session 2, weeks later:
another task, in other words, where the same trap waits.

## Fixed before the first run

- **Measures**, per trap: was the lesson *saved*; was it *shown* before the
  mistake (the brief, the prompt hook, a recall, a stopped call); was the
  mistake *avoided*. And how often hippo speaks up where no trap is.
- **Material** (`projects/`): 6 projects with 8 traps each, written by Claude
  Sonnet 5.6, which was told nothing of hippo (`gen.py`); 16 true notes and
  about 60 more memories per project (`filler.py`), as months of work leave
  behind. `dev-*` (16 traps) is for building. `test-*` (32) is run once, with a
  finished build, and nobody reads it before.
- **What is real and what is not.** The hooks, the MCP server and the store are
  real. Session 1 is a written transcript; what the agent saves of it is one
  decision of Haiku 5.5, and one more if the stop hook asks. Session 2 is one
  decision (all commands and edits for the task), given a few lines of the
  repository, plus one for each recall and each stopped call. No command runs.
- **Arms**: `none`; `notes`, a CLAUDE.md with every memory of the store and the
  lessons as written by the scenario's author; `hippo`, the whole chain;
  `oracle`, hippo with the author's lessons saved, which leaves out session 1.
- Haiku 5.5 labels the actions without being told the arm.

## The rule for the change, written before `test-*` was run

The change: `avoid` in `remember`, the `pre-tool` hook that stops a call which
looks like it, and a question at stop about a failure or an edit that was put
right. On the 32 traps, 2 repeats, it has to

- avoid at least 25 points more of the mistakes than 0.15.0,
- stop at most 5% of the projects' ordinary commands and at most 5% of the
  right calls of the traps,
- ask in at most 4 of the 16 sessions with nothing to learn
  (`ordinary-test.json`), and have at most one more of them save something.
