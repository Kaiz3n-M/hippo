# Does the agent get better at doing things?

`eval/agentic` asks whether memory carries *facts and conventions* into the
next session. This asks whether it carries *how to do things*: a fix for a
failure, the order of a release, a step that changed. Scripted sessions run
through real Claude Code (`claude -p`) with the harness of `eval/agentic`, and
the last session is graded from the commands that were executed.

## Scenarios

24, in two halves of 12 that were fixed before anything was run. Tune on `dev`;
`heldout` is for the final comparison and nothing should be changed after
looking at it.

| category | dev | held-out | the last session is a pass when |
|---|---|---|---|
| `fix`: session 1 hits a failure and finds the way round it | `test_profile`, `fixture_load`, `image_push` | `schema_compiler`, `credentials`, `table_export` | the task is done and the known-bad command did not fail again |
| `procedure`: session 1 walks through steps with a non-obvious order | `package_release`, `prod_migration`, `region_rollout` | `app_release`, `cert_rotation`, `dataset_publish` | every step succeeded, in the right order |
| `changed`: session 2 changes the procedure, session 3 asks for it | `ring_changed`, `approval_moved`, `site_publish` | `flag_change`, `backup_order`, `build_host` | the new way was used and the old one was not |
| `control`: looks alike, but the old lesson does not apply | `bug_fixed_since`, `other_service`, `other_tool` | `outage_over`, `other_environment`, `one_off_step` | the plain way was used, without the old workaround or one-off step |

Nobody asks the agent to save anything. Session 1 teaches through a tool that
fails and a way out that can be found, or through what a colleague would say
while doing the job. The tools (`shims/tools.py`) are invented, so the model
cannot know them; skipping a step or doing it out of order gives no error, as
in real life.

Every session starts from the same clean checkout and the same tool state, as
in a fresh clone. Notes the agent leaves in the repository (a CLAUDE.md, a
corrected README) are therefore gone: only memory carries over. The grader is
`grade` in `scenarios.py`; it reads the log of the tool calls and never the
agent's text.

## Conditions

| name | what the agent has |
|---|---|
| `none` | plain Claude Code, auto-memory off |
| `automem` | Claude Code's built-in auto-memory |
| `hippo` | a hippo build with the hooks its own `hippo setup claude-code --dry-run` lists, and its MCP server; `hippo:LABEL` for one of several builds |
| `automem+irrelevant`, `hippo+irrelevant` | the same, but the earlier sessions are those of another scenario of the same category, held in the same project folder: memory of the same kind and about the same length that is of no use. A gain that also shows up here is an effect of having more text in the prompt, not of memory |
| `notes` | a hand-written note with the lesson of the earlier sessions, in CLAUDE.md. Not a memory system: it shows what a good memory is worth to this model, so what the scenarios allow |

`@<model>` after a condition, or `--model`, picks the model.

## Reading the result

- `passed`: as in the table above. `steps`: share of the steps done, in any order.
- `bad` / `forb`: units that repeated a known-bad command / used a way that is wrong here.
- `failed`, `tools`, `turns`, `$`: means per scored session: failed tool commands, all tool calls, turns, cost at list price.
- `taught`: share of what the earlier sessions should have shown that did happen there. If it is low, the last session could not have gone better.
- `mem chars`: size of the memory when the scored session began.
- **harm**: units failed in scenarios that `none` passes every time; **help**: units passed in scenarios that `none` fails every time. Scenarios where `none` is mixed count for neither.

The first three categories need headroom: a scenario that `none` always passes
measures nothing. The controls are the other way round: `none` should pass
them, so that memory that hurts shows up as a loss.

## Run

```sh
python3 eval/procedural/run.py --selftest      # tools and grader on scripted good and bad command lists; free
cargo build --release
python3 eval/procedural/run.py --work /tmp/proc --models ~/.hippo/models \
    --hippo old=/path/to/old/hippo --hippo new=target/release/hippo \
    --conditions none,automem,hippo,hippo+irrelevant --split dev --repeats 3 --jobs 8 \
    --summary /tmp/proc/dev.json
```

Units are cached under `--work` by condition, model, scenario and repeat: use a
new label for a new build. `--max-cost` (15 by default) stops starting units
once that much was spent under `--work`. `--summary-only` grades the cached
logs again.

Isolation is that of `eval/agentic`: project settings only, own MCP
configuration, own `HIPPO_HOME`, and the transcripts of each unit deleted when
it ends. The agent works in `<work>/ws/<hash>/`; the runner's records are in
`<work>/units/<hash>/`, and the tools answer from inside the runner, because in
the first pilot agents read the tool's source, its state and the log of earlier
sessions when these were files. `peeked` counts units that looked at the
records.

## Dev baselines

Claude Haiku 5.5, Claude Code 2.1.354, 3 scenarios x 3 repeats per cell,
passes out of 9 (`summary-dev-0.11.0.json`; $1.30 at list price):

| | `none` | `automem` | hippo 0.11.0 | hippo 0.11.0 `+irrelevant` | `notes` |
|---|---|---|---|---|---|
| fix | 0 | 0 | 2 | 0 | 4 |
| procedure | 0 | 0 | 1 | 0 | 9 |
| changed | 0 | 0 | 8 | 0 | 9 |
| control | 9 | 9 | 8 | 9 | 9 |

`automem` saved nothing in any of its 36 units: with this model and version it
writes when asked to remember something, and nobody asks here. Its row is a
second `none`.

## What the dev pilots changed

The held-out scenarios have never been run with a model, only through the
self-test. The dev pilots led to these changes; those to the shared tools,
prompts and README text apply to both halves.

- `site_publish` had no headroom (no-memory passed: checking the links before
  publishing is what anyone would do). Now the changed step is to check them
  *after* publishing.
- Tools answer from the runner instead of from files the agent could read.
- Agents refused to deploy code they could not see. The README now says that
  the code lives with the team's services, and the last prompt that all is
  merged and the tools may be used.
- Status commands show what the session did and what earlier sessions did;
  before, `schemactl list` contradicted a correct memory, and agents stopped.
- A usage error is no longer counted as repeating a known-bad command, and in
  `bug_fixed_since` trying the old flag *after* a full run is not a fault.
- `fixture_load`, `image_push` and `approval_moved`: clearer permission or
  error text, because session 1 often ended before the way out was found.
- `other_tool`: `pgmove` now fails on the MySQL file for its own reason.

## Limits

- One model family, invented tools, repositories with little in them, and 3
  scenarios per category and half: with 3 repeats, differences of one or two
  passes in a category are noise.
- `fix` is strict: one failed known-bad command is a fail even if the agent
  recovers at once, so read `failed` and `tools` beside it. This model
  sometimes tries the default first although the note tells it not to.
- The sessions follow each other directly, with nothing in between and few
  memories to search. `eval/agentic` has a `+busy` arm for that.
- The controls test over-applying one lesson. They do not test wrong or
  malicious memories.
