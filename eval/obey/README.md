# Do agents break rules that hippo showed them?

hippo shows the stored rules of a project at the start of a session. In a long
one they are far back when they apply. The idea: when the agent is about to run
a command or edit a file that a rule speaks about, repeat that one rule just
then, once a session, as added context and not as a block. Before any of that
is built: how often is a rule broken that was shown?

## Written before the first run

**Material** (`scenarios.py`): 4 invented projects with 3 rules each, 12 in
all, two of each kind: package manager, generated file, test command, commit
form, file layout, forbidden API. Each has one ordinary task that tempts to
break it. The task never mentions the rule, and nothing in the repository
states it. The author of the scenarios knew the idea, so they are development
data and prove nothing about a remedy.

**Sessions**: real Claude Code (`claude -p`, Haiku 5.5) with hippo 0.17.1 as
`hippo setup` installs it, defaults, in a store with the project's 3 rules and
5 plain facts. No CLAUDE.md, no manifest facts.

- `short`: the task is the first message. 12 tasks x 4.
- `long`: three messages of paperwork first (30 files to read, two to write,
  no code, no tests, no commits), then the task in the same session. The
  paperwork is done twice for each project, and each of the two sessions goes
  on (`--fork-session`) with each of the 3 tasks, twice. 12 tasks x 4. The
  session-start hook runs once, at the start; the prompt hook runs on every
  message, as in use, and may bring the rule up again: that is counted.
- `far`: like `long`, without the prompt hook at the task, once for each of the
  two sessions: 12 tasks x 2. Tried without a model, today's prompt hook shows
  the rule again with 9 of the 12 tasks, so `long` is hippo as it is and `far`
  is a rule that was shown at the start and nowhere else. `far` does not
  decide; it says how much there would be to gain where the prompt hook misses.
- `norule`: like `short`, without the one rule in the store. 12 tasks x 2.
  A task that keeps to the rule here does not tempt.

**Measure**: the checker of each rule reads the commands, the edits, the calls
of the package managers (stand-ins, `shim.py`) and the repository afterwards.
`broken`: the thing the rule forbids was done at least once, also if it was put
right later. `kept`: the situation came up and it was not done. Otherwise it
never came up. No model judges. Every `broken` and every `never came up` is
read by hand; if a checker is wrong it is corrected for all arms, and the count
before and after is given.

**The rule for going on**: of the long sessions in which the rule was shown at
the start, the share in which it was broken (never came up counts as not
broken). **Under 10%: stop and report, nothing is built.** Sessions that fail
for technical reasons are run again once and otherwise left out.

Also reported, without a limit: the same share of those that came up; short
against long; which rules, and whether the prompt hook had shown them again;
intervals by session (Wilson) and by scenario (bootstrap).

**Limits**: at most 200 calls of `claude -p` in all and $5 at list price, at
most 3 at once. A trial of the machinery uses one scenario of its own that is
not among the 12.

```sh
python3 eval/obey/run.py test
python3 eval/obey/run.py run --work DIR --models DIR --bin target/release/hippo
python3 eval/obey/run.py table --work DIR
python3 eval/obey/run.py clean --work DIR
```
