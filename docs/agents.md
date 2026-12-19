# Connecting agents

[Back to the README](../README.md)

`hippo setup <agent>` registers hippo's MCP server with an agent and, where the
agent has hooks that can add context, installs those too. It keeps a backup of
every file it changes (next to the file) and leaves your other servers and
hooks alone.

```sh
hippo setup claude-code     # or codex, gemini, cursor, copilot, vscode, zed, claude-desktop
hippo setup codex --dry-run # show what would change
hippo setup codex --no-hooks  # MCP tools only
hippo setup codex --remove  # undo; a config file left empty is deleted (backup kept)
hippo doctor                # what is set up, for every agent on this machine
```

Setup also downloads the two models, so the first session doesn't wait for
them. After setup, restart the agent (or start a new session) so it loads
hippo.

| `hippo setup …` | MCP server | automatic memory (hooks) | after setup |
|---|---|---|---|
| `claude-code` | `claude mcp add` (user scope) | recall on every prompt, capture, session brief, save nudge at stop and before compaction (`~/.claude/settings.json`) | start a new session |
| `codex` | `[mcp_servers.hippo]` in `~/.codex/config.toml`, edited in place (comments and the rest kept) | recall on every prompt, capture, session brief, save nudge at stop (`~/.codex/hooks.json`) | restart Codex, then run `/hooks` once to review and trust hippo's hooks; Codex skips new hooks until you do |
| `gemini` | `~/.gemini/settings.json` | recall on every prompt (`BeforeAgent`), capture, session brief (same file) | restart Gemini CLI |
| `cursor` | `~/.cursor/mcp.json` | session brief and capture (`~/.cursor/hooks.json`) | restart Cursor |
| `copilot` | `~/.copilot/mcp-config.json` | session brief and capture (`~/.copilot/hooks/hippo.json`) | start a new Copilot CLI session |
| `vscode` | `servers` in the user `mcp.json` | none (MCP tools only) | restart VS Code, or run *MCP: List Servers*, and start hippo when asked |
| `zed` | `context_servers` in `~/.config/zed/settings.json` (Windows: `%APPDATA%\Zed\settings.json`) | none (MCP tools only) | Zed reloads settings on its own |
| `claude-desktop` | `claude_desktop_config.json` | none (no hooks) | restart Claude Desktop |

Cursor's and Copilot CLI's prompt hooks cannot add context, so there hippo
keeps what you state on each prompt and briefs at session start, and recall
during a session goes through the MCP tools.

`CODEX_HOME`, `COPILOT_HOME` and `XDG_CONFIG_HOME` (Zed) are honoured. On
Windows, `~` is `%USERPROFILE%`, and the VS Code, Zed and Claude Desktop
files are under `%APPDATA%` (`Code\User\mcp.json`, `Zed\settings.json`,
`Claude\claude_desktop_config.json`).

## Adding hippo by hand

hippo will not edit a JSON file that has comments (VS Code and Zed allow them);
it says so, and you can add the entry yourself. For most apps it is:

```json
{
  "mcpServers": {
    "hippo": { "command": "hippo", "args": ["serve"] }
  }
}
```

VS Code uses `"servers"` (with `"type": "stdio"`) and Zed `"context_servers"`
instead of `"mcpServers"`. Any other MCP client works the same way, over stdio,
or over HTTP with [`hippo serve --http`](cli.md#sharing-one-server-over-http).

## What the hooks do

MCP tools only help when the agent remembers to call them, and agents
under-save. The hooks make memory work without being asked, and hippo itself
never calls an LLM: the agent is already one, so the hooks get *it* to save
the right things at the right moments.

- **On every prompt** (Claude Code, Codex, Gemini CLI), hippo recalls from this
  project and your global memory, and adds anything relevant to the agent's
  context, under 1,000 characters. Because hippo abstains when nothing clears
  its threshold, most prompts add nothing. A memory layer that always returns
  its nearest matches would put noise into every turn.
- **From what you type** (all five), it keeps durable statements: preferences
  and facts about you (*"I prefer pnpm"*, *"my editor is Helix"*) go to your
  global memory, and project conventions (*"we deploy to Fly.io from main"*,
  *"never push to main"*) go to the project. Anything you ask it to keep
  (*"remember that the staging DB is on port 5433"*) is always kept.
- **At session start** (all five), it adds a short brief of the project's keyed
  and recent memories.
- **When the agent stops** (Claude Code, Codex), hippo checks whether the
  session taught something that nobody saved, and if so asks the agent, once,
  to save what is durable. See [Save nudges](#save-nudges).
- **Before compaction** (Claude Code), it asks the summary to list facts not
  yet saved, and after compaction the brief asks the agent to save them, so
  what was said in the dropped turns is not lost.

The hook command is `hippo hook <session-start|prompt|stop|pre-compact>`, with
`--format gemini|cursor|copilot` for agents that expect JSON back. Claude Code
and Codex read plain text.

### Telling the agent when to save

The MCP server's instructions and the `remember` tool's description tell the
agent to save, without being asked and as soon as it learns them: user
preferences and corrections, project conventions, decisions with their
reasons, fixes found after effort, and environment facts. Not task progress,
secrets, or what the repo's docs already say. Each memory is one
self-contained sentence with the why, `scope: "global"` for facts about the
user, and a `key` for facts that change. They also tell it to `recall` before
asking the user something they may have said in an earlier session. This adds
about 90 tokens to the agent's context, once per session (about 320 in all for
the instructions and the two descriptions, up from about 230).

### Save nudges

The Stop hook asks the agent to save only when there is a reason to:

- a prompt sounded like the user teaching something (*"no, in this repo tests
  use unittest"*, *"let's go with Postgres: we already operate it"*, *"from
  now on…"*) that capture did not keep, and the agent saved nothing since;
- or the session worked through at least 3 failed tool calls among 15 or more,
  with nothing saved;
- or it was long (12 prompts or 80 tool calls) with nothing saved.

The reason quotes what the user said and asks the agent to save what a future
session would need, in one sentence each, and to stop without comment if
nothing qualifies. It is rule-based (no model call): the prompt hook notes the
signals, the Stop hook reads the new part of the transcript (Claude Code's
format; other agents' transcripts count nothing) and checks the store for
memories the agent saved itself (capture's are tagged `#auto`).

It cannot loop: it never fires while the agent is already continuing because
of a stop hook (`stop_hook_active`), never on a session of fewer than 2 prompts
and 5 tool calls, never twice for the same signals, and at most twice per
session. Per-session state is a small file in `~/.hippo/sessions/`, removed
after a week.

The signal rules are broad on purpose, since the agent, which read the whole
exchange, makes the call. On the same 2,625 real prompts they fire on 18
(0.7%). Replaying all the rules over 1,787 real Claude Code transcripts (3,268
prompts, written without hippo's Stop hook) would have nudged 70 sessions (4%)
116 times, at 3.5% of the points where the agent stopped: 13 for something the
user said, 45 after debugging, 58 in long sessions. Each nudge costs the agent
one more short turn. Agents that save on their own are nudged less, since a
memory the agent saved suppresses the nudge.

### Measured with Claude Code

Ten short scripted sessions ran through `claude -p` with Claude Haiku 5.5, each
in a throwaway `HIPPO_HOME` with only hippo's hooks and MCP server loaded: a
preference stated mid-task, a debugging session, a decision with its reason, a
correction, an environment fact, a commit-message convention, a session with
only temporary instructions, one with a secret token, a stated answer-length
preference, and a deploy task the store already knew about. Then a new session
asked something that needed the fact.

| | 0.4.2 | now |
|---|---|---|
| durable fact saved (preference, decision, correction, environment fact, convention) | 1 of 5 | 5 of 5 (2 unprompted, 3 after a nudge) |
| junk saved (temporary instructions, secret token) | not run | none |
| nudges | (no Stop hook) | 3 in 10 sessions, each followed by one clean memory; no loops |

Every saved fact was one self-contained sentence, with the reason where
there was one, and a new session used them: type hints, unittest, Postgres,
`-J bastion`, the commit format, and the stored Fly app without asking. The
convention was missed in the first run (no signal fired); the cues
*"… here are …"* and *"in this repo"* were added after it, so that result is
not blind. Misses: the debugging session found that the app needs
`APP_ENV=dev`, but with 6 tool calls it was below the debugging threshold and
the agent did not save it; and the answer-length preference was saved (by
capture) but only partly followed. The whole run, both versions,
used about 140k uncached tokens (98k cache writes, 41k output) and 1.25M
cache reads.

Gemini CLI's AfterAgent hook can only make the agent retry its answer, and
Codex's PreCompact ignores what the hook prints, so those are not hooked.

### Capture rules

Capture uses rules, not a model, and leans hard toward precision: a missed fact
costs nothing, while a wrong one is noise in every later session. It skips
questions, requests, hedges ("I think"), feedback on the current output ("I like
the slides"), anything that only makes sense in context ("it", "this", "that")
and pasted text.

Besides first-person preferences and *"we always/never …"*, it keeps
corrections (*"no, we use pnpm, not npm"*, *"actually the API runs on port
8080"*), standing instructions (*"from now on, run ruff before committing"*,
*"never push to main"*, *"don't add emojis to commit messages, ever"*) and
decisions (*"we chose SQLite over Postgres because …"*). A correction about the
task at hand (*"no, the bug is in the parser"*, *"actually it's port 8080"*,
with "it" undefined) and temporary instructions (*"for now"*, *"for this PR"*,
*"this sprint"*) are skipped. A fact followed by a request (*"we use pnpm, so
run pnpm install"*) keeps only the fact.

Precision and recall on labelled prompts (`eval/capture.jsonl`, 290 synthetic
coding-agent prompts written before the new rules, with hard negatives such as
questions, task instructions, code, logs and temporary instructions; and
`eval/capture_heldout.jsonl`, 110 more written after them):

| | precision | recall |
|---|---|---|
| 0.4.2 rules, `capture.jsonl` | 0.912 | 0.452 |
| current rules, `capture.jsonl` | 0.989 | 0.809 |
| 0.4.2 rules, `capture_heldout.jsonl` | 0.889 | 0.480 |
| current rules, `capture_heldout.jsonl` (first run) | 0.938 | 0.900 |
| current rules, `capture_heldout.jsonl` | 0.978 | 0.900 |

The held-out set's first run found two kinds of false positive ("I prefer
your first suggestion", "our deadline is next week"); the rules were fixed
for both, so the last row is no longer blind. A test keeps precision at 95% or
more on both sets.

On 2,625 real Claude Code prompts, 0.4.2 saves one sentence, a genuine
project decision, and the current rules save the same one and nothing else:
real prompts rarely state facts in these forms. So in practice most memories
come from the agent calling `remember`, which the instructions and save nudges
above are for; capture is a safety net.

Auto-saved memories are tagged `#auto`, so `hippo list` shows them and
`hippo forget <id>` removes one.

### Latency

Measured with v0.4.0 on an Apple M3 Pro, on a project with about 100
memories. Each hook runs a fresh `hippo` process, so these include start-up and
model loading:

- session-start hook: about 30 ms
- prompt hook when nothing could match (the reranker is skipped): about 75 ms
- prompt hook when it reranks: about 125 ms, most of it loading the models

The hooks never block a prompt: if anything goes wrong, they print nothing.
Memories saved by a hook or from the shell show up in a running server
straight away.

## Platforms

Prebuilt binaries: macOS (Apple Silicon and Intel), Linux (x86_64 and ARM64)
and Windows (x86_64). CI builds and runs the test suite on Linux, macOS and
Windows, including an end-to-end test (`tests/e2e_setup_hooks.rs`) that, in a
throwaway home, runs `hippo setup` for every agent, checks each config file is
where the agent looks and starts the MCP server from it, runs the hook
commands exactly as written through the shell the agent uses (`sh` on macOS
and Linux; on Windows Git Bash, and PowerShell for a path without spaces),
checks that a stated preference is saved and recalled, then runs `hippo
doctor` and `--remove`. `hippo setup` and the hooks have been used by hand
with real agents on macOS only; on Windows, only this test has run them.

Windows notes: hook commands use forward slashes and are quoted only when the
path needs it. Claude Code runs hooks in Git Bash, or in PowerShell when Git
Bash is missing; PowerShell cannot run a quoted path, so without Git Bash keep
`hippo.exe` in a folder whose path has no spaces. Which shell Cursor, Gemini
CLI, Codex and Copilot CLI use for hooks on Windows has not been checked.
Reports are welcome.
