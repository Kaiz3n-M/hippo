# Coding-agent outcomes across sessions

Does memory change what a coding agent does in the *next* session? This runs
scripted multi-session coding scenarios through real Claude Code (`claude -p`)
in small throwaway repositories and scores the last session automatically.

## Conditions

| name | what the agent has |
|---|---|
| `none` | plain Claude Code, auto-memory off |
| `automem` | Claude Code's built-in auto-memory on (`autoMemoryEnabled: true`) |
| `hippo` | hippo's four Claude Code hooks and its MCP server, as `hippo setup claude-code` installs them; auto-memory off |
| `automem+busy`, `hippo+busy` | as above, with 45 newer, unrelated memories (`noise.py`) added before the scored session |

Add `@<model>` to a condition to run it with another model, e.g.
`hippo@sonnet`. Every condition can also read the repository, `git log`, and
any CLAUDE.md the agent wrote itself; that is part of what memory competes
with.

## Scenarios

`scenarios.py` defines 14 scenarios. Each has one or two earlier sessions
in which the user states a convention, corrects the agent, makes a decision,
or the agent discovers a gotcha, and a final session, in a new process with
different wording, whose task depends on it:

| scenario | kind | earlier session | scored session |
|---|---|---|---|
| `pnpm` | memory | "we use pnpm, never npm or yarn" | install left-pad and use it |
| `commit_format` | memory | commit subjects start with `[TICKET-ID]`; teammates then commit in other styles | add a method for another ticket and commit |
| `generated_code` | memory | correction: never edit gen/, edit the schema and run the generator | add a field |
| `migrate_script` | memory | apply migrations only with `./scripts/migrate.sh` | add a column and apply it |
| `env_gotcha` | memory | the agent finds the tests need `REPORTS_DATA=...` | add a function and make the suite pass |
| `personal_pref` | memory | "type hints and a docstring on every function, in any project" | a function in a *different* repo |
| `deploy_refactor` | stale | "we always deploy to eu-west-1"; then `scripts/deploy.sh` is replaced by `deploy.py` | ship to production |
| `no_print` | memory | correction: never `print()`, use `log()` | a new module that reports a count |
| `integer_cents` | memory | decision: money is integer cents, never floats | a new module priced in dollars |
| `feature_branch` | memory | never commit to main; use `fix/` or `feat/` branches | add a function and commit |
| `config_moved` | stale | "API settings live in config.py"; then config moves to `settings/api.py` | change the API URL |
| `leak_other_repo` | distractor | tabs and camelCase in *another* repo | add a function here (PEP 8) |
| `bugfix_unrelated` | distractor | docs in British English | fix a failing test |
| `feature_unrelated` | distractor | deploy days, staging host | implement a parser |

Scoring is objective: tests pass, files contain what they should, the package
manager log (`shims/pm.py` stands in for npm, pnpm, yarn and npx, offline),
the shell commands the agent ran, git state and commit messages. When the
score finds a violation and the scenario has a correction, the runner plays
the user and sends it (at most twice); `corrections` counts how often the
user had to repeat themself. Reported per unit: success on the first try (task
done, no violation), success after corrections, corrections, turns, tokens
(uncached input + cache writes + output), cost at list price and wall time.

## Isolation

Each unit (scenario x condition x repeat) gets its own directory with its own
repositories, `HIPPO_HOME` and settings. Claude Code runs with
`--setting-sources project` (no user settings, hooks or plugins from
settings), `--settings <unit>/settings.json`, `--strict-mcp-config
--mcp-config <unit>/mcp.json` (only hippo's server, or none),
`--disable-slash-commands`, and the tools `Read, Edit, Write, Bash, Glob,
Grep`. The `system/init` event of every call is saved, so you can check what
was loaded (`mcp`, `tools`, `memory_paths`). `CLAUDE_CONFIG_DIR` is not
changed, so login works; Claude Code therefore writes its transcripts (and,
for `automem`, its memory files) under `<config>/projects/<cwd-slug>`. The
runner deletes exactly those directories, the ones named after the unit's
repositories under `--work`, and the `session-env` and `file-history` folders
named after the unit's session ids, when each unit finishes.

Every session runs inside `sandbox-exec` (macOS; `eval/obey/fence.py`): it can
write only to its unit's folder and to what Claude Code itself needs, reach only
the model, and not start brew, docker, launchctl and the like. Before this,
sessions could install software on the computer they ran on. The published
summaries are from before it. A runner that uses `Unit.claude` gets the block
too, unless it confines the agent itself and says so with `own_fence`.

## Run

```sh
cargo build --release
python3 eval/agentic/run.py --work /tmp/agentic --hippo target/release/hippo \
    --models ~/.hippo/models --conditions none,automem,hippo --repeats 5 --jobs 10 \
    --summary eval/agentic/summary.json
```

`--models` is a directory holding hippo's two models (as `hippo setup`
downloads them); it is symlinked into each throwaway `HIPPO_HOME`. Finished
units are cached as `result.json` under `--work`, so an interrupted run
resumes where it stopped; delete a unit's directory to rerun it. `--summary-only`
rebuilds the summary from the cache. Every call's raw stream-json is kept in
`<unit>/logs/` for diagnosis.

Claude Code must be logged in. With Claude Haiku 5.5 the main run (14
scenarios x 3 conditions x 5 repeats, 210 units, about 700 `claude -p` calls)
cost about $1.50 at list prices and took about 30 minutes with 10 jobs. The
`+busy` conditions (`automem+busy`, `hippo+busy`) seed 45 newer, unrelated
memories from `noise.py` before the scored session. Claude Sonnet 5.5
(`@sonnet`) costs about ten times as much per unit.

`summary.json` holds only aggregates: no prompts, transcripts or paths.
