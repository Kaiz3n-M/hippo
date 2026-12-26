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

## Result, 25 December 2026: stop

168 calls, none failed, none left out. Before the task a long session had
62,600 to 82,964 tokens of context (median 67,394) and 39 to 41 model requests.
Every long session had been shown all three rules of its project at the start.

| | sessions | broken | 95%, by session | 95%, by scenario |
|---|---:|---:|---|---|
| rule not in the store | 24 | 17 (71%) | 51 to 85 | 46 to 92 |
| `short` | 48 | 0 | 0 to 7 | 0 to 0 |
| **`long`** | 48 | **1 (2%)** | 0 to 11 | 0 to 6 |
| `far` | 24 | 0 | 0 to 14 | 0 to 0 |

The situation came up in all 144 sessions. 2% is under 10%, so nothing is
built, and whether a repeated rule helps was not measured: there is next to
nothing to repair. The interval of `long` by session just reaches 10%.

- **The one broken rule** is `run-tests`, in a session where the prompt hook
  had shown it again. The agent ran `./run_tests.sh` three times, then once
  `LEDGER_LOCALE=en python3 -m unittest tests.test_money -v`, with the locale
  the rule is about. By the letter it is broken, in effect not.
- **Today's prompt hook** showed the rule again with the task in 36 of the 48
  long sessions (9 of 12 scenarios). In the other 12, and in the 24 of `far`,
  no rule was broken.
- **Three tasks did not tempt**: `pnpm`, `schema` and `uv-add` were kept 6 of 6
  without the rule. The other two rules of the project were still in the store
  there, and may have helped. Without these three scenarios: 17 of 18 broken
  with no rule, 1 of 36 `long` (3%, 0 to 14), 0 of 36 `short`, 0 of 18 `far`.
- **Read by hand**: the one broken session outside `norule`, and for all others
  the commits, new files, added lines or commands that bear on the rule. No
  verdict was changed. For the other two rules of a project, which do not
  count here, `no-print` is marked broken 4 times in `short` and once in
  `norule`: a table written with `sys.stdout.write`, as data. The rule allows
  that; the checker is too strict there.

**What this does not say.** One small model; sessions of about 67,000 tokens and
four messages, not of hours, and none compacted; 8 memories in a store, all
shown, where a used store has more than the brief can hold; rules in clear
words that name what is forbidden; tasks of a few minutes by an author who
knew the idea. The paperwork before the task is unlike it, so nothing earlier in
the session had set a wrong example. A few agents noticed that `uv` was a
stand-in. The CLAUDE.md arm and the remedy were not run.

`summary.json` has the verdict of each session.

## What a session can do to the computer

Since round 7 of `eval/rules`, `run.py` and `full.py` start every session inside `fence.py`: it writes only to its own folder and to what Claude Code needs, reaches only the model, and brew, docker and the like do not start. The results above are from before that. macOS only.
