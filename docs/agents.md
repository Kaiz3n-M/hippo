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
| `claude-code` | `claude mcp add` (user scope) | recall on every prompt, capture, session brief (`~/.claude/settings.json`) | start a new session |
| `codex` | `[mcp_servers.hippo]` in `~/.codex/config.toml`, edited in place (comments and the rest kept) | recall on every prompt, capture, session brief (`~/.codex/hooks.json`) | restart Codex, then run `/hooks` once to review and trust hippo's hooks; Codex skips new hooks until you do |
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
under-save. The hooks make memory work without being asked, and still without
an LLM.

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

The hook command is `hippo hook <session-start|prompt>`, with
`--format gemini|cursor|copilot` for agents that expect JSON back. Claude Code
and Codex read plain text.

### Capture rules

Capture uses rules, not a model, and leans hard toward precision: a missed fact
costs nothing, while a wrong one is noise in every later session. It skips
questions, requests, hedges ("I think"), feedback on the current output ("I like
the slides"), anything that only makes sense in context ("it", "this", "that")
and pasted text.

We checked the rules against 2,625 real Claude Code prompts. The first version
would have saved about 390 sentences, nearly all of them noise; the shipped
version saves one, a genuine project decision. So in practice most memories
come from the agent calling `remember`, or from you saying "remember that…";
capture of plain statements is a safety net, not the main source.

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
