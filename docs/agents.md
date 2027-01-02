# Connecting agents

[Back to the README](../README.md)

`hippo-mem setup <agent>` registers hippo-mem's MCP server with an agent and, where the
agent has hooks that can add context, installs those too. It keeps a backup of
every file it changes (`<file>.hippo-backup`, next to it) and leaves your other
servers and hooks alone. In JSON files only the text of hippo-mem's own entries
changes: comments, the order, numbers as you wrote them and empty lists stay, and
so do fields you added to its entry (`env`, a timeout). A backup from before
hippo-mem was in a file is never overwritten with a later one.
`uninstall` writes that copy back, byte for byte, only when the file is exactly what setup makes of the copy
today; hippo-mem's program path and the options setup was given may differ. Otherwise, for instance after any
other change to the file, or after setup by a version that wrote something else, it takes only hippo-mem's own
entries out: a hook list that is empty without them goes too, and an empty file or a missing final newline may
not come back.

```sh
hippo-mem setup                 # finds the agents on this computer, shows the changes, asks once
hippo-mem setup claude-code     # one agent; or codex, gemini, factory, cline, cursor, copilot, vscode, zed, claude-desktop,
                            # opencode, windsurf (or devin), antigravity, kiro, amp, qwen
hippo-mem setup codex --dry-run # show what would change
hippo-mem setup codex --no-hooks  # MCP tools only
hippo-mem setup codex --remove  # undo; a config file left empty is deleted (backup kept)
hippo-mem doctor                # what is set up, for every agent on this machine
hippo-mem uninstall             # takes hippo-mem out of every agent; memories stay (--data deletes them)
```

Setup also downloads the three models, so the first session doesn't wait for
them. After setup, restart the agent (or start a new session) so it loads
hippo-mem. If you have hippo-memory too, whose command is `hippo`, see
[below](#beside-hippo-memory).

| `hippo-mem setup …` | MCP server | automatic memory (hooks) | after setup |
|---|---|---|---|
| `claude-code` | `claude mcp add` (user scope) | recall on every prompt, capture, session brief, save nudge at stop and before compaction (`~/.claude/settings.json`) | start a new session |
| `codex` | `[mcp_servers.hippo-mem]` in `~/.codex/config.toml`, edited in place (comments and the rest kept) | recall on every prompt, capture, session brief, save nudge at stop (`~/.codex/hooks.json`) | restart Codex, then run `/hooks` once to review and trust hippo-mem's hooks; Codex skips new hooks until you do |
| `gemini` | `~/.gemini/settings.json` | recall on every prompt (`BeforeAgent`), capture, session brief (same file) | restart Gemini CLI |
| `factory` | `~/.factory/mcp.json` | recall on every prompt, capture, session brief (`hooks` in `~/.factory/settings.json`) | start a new Droid session |
| `cline` | `~/.cline/data/settings/cline_mcp_settings.json` (Cline CLI) | recall on every prompt, capture, session brief at task start (`~/Documents/Cline/Hooks/UserPromptSubmit` and `TaskStart`; macOS and Linux) | restart Cline; in the VS Code extension add the server under *MCP Servers > Configure* |
| `cursor` | `~/.cursor/mcp.json` | session brief and capture (`~/.cursor/hooks.json`) | restart Cursor |
| `copilot` | `~/.copilot/mcp-config.json` | session brief and capture (`~/.copilot/hooks/hippo-mcp.json`), and an instructions file asking the agent to recall (`~/.copilot/instructions/hippo.instructions.md`) | start a new Copilot CLI session |
| `vscode` | `servers` in the user `mcp.json` | none (MCP tools only) | restart VS Code, or run *MCP: List Servers*, and start hippo-mem when asked |
| `zed` | `context_servers` in `~/.config/zed/settings.json` (Windows: `%APPDATA%\Zed\settings.json`) | none (no hooks); a block in Zed's personal rules file `AGENTS.md`, next to `settings.json`, asking the agent to recall | Zed reloads settings on its own |
| `claude-desktop` | `claude_desktop_config.json` | none (no hooks) | restart Claude Desktop |
| `opencode` | `mcp` (or `mcp.servers`) in `~/.config/opencode/opencode.json` or `.jsonc` | none; a block in `~/.config/opencode/AGENTS.md` asking the agent to recall | restart OpenCode |
| `windsurf` | `~/.config/devin/mcp_config.json` (Windows: `%APPDATA%\devin`), and `~/.codeium/windsurf/mcp_config.json` if that folder is there | none; a block in `AGENTS.md` next to the first | restart Windsurf / Devin |
| `antigravity` | `~/.gemini/config/mcp_config.json` | none; a block in `~/.gemini/config/AGENTS.md` | restart Antigravity |
| `kiro` | `~/.kiro/settings/mcp.json` | CLI V3 only: recall on every prompt, capture, session brief (`~/.kiro/hooks/hippo-mem.json`); a steering file asking the agent to recall (`~/.kiro/steering/hippo-mem.md`) | restart Kiro |
| `amp` | `amp.mcpServers` in `~/.config/amp/settings.json` or `.jsonc` | none; a block in `~/.config/amp/AGENTS.md` | restart Amp |
| `qwen` | `mcpServers` in `~/.qwen/settings.json` | recall on every prompt, capture, session brief (`hooks` in the same file) | restart Qwen Code |

**The last six were set up from each vendor's documentation and tested on the
files, not inside the agent itself** (none of them was run; checked
2026-12-28). If one does not pick hippo-mem up, please report it.

`--remove` gives the files of these six back as they were.

- **OpenCode.** Its global config is `~/.config/opencode` on every system
  (`XDG_CONFIG_HOME` and `OPENCODE_CONFIG_DIR` are honoured;
  `OPENCODE_CONFIG`, a file of your own choosing, is not). A project's
  `opencode.json` can override the global `hippo-mem` entry: setup and `hippo-mem
  doctor`, run in that project, say so. OpenCode reads `~/.claude/CLAUDE.md`
  only while it has no `AGENTS.md` of its own, so where you have the first and
  not the second, setup writes no `AGENTS.md`. hippo-mem installs no OpenCode
  plugin: the 1.x and 2.x plugin APIs do not run each other's plugins, and one
  that could not be run here would be likely to break.
- **Windsurf / Devin.** Devin Local also reads Claude Code's hooks
  (`~/.claude/settings.json`); whether it uses what hippo-mem's print there is not
  tested.
- **Kiro.** Global hooks are documented for the CLI (V3) only; the IDE has the
  MCP tools and the steering file.
- **Roo Code** is not supported: its extension has been shut down.

Cursor's and Copilot CLI's prompt hooks cannot add context, so there hippo-mem
keeps what you state on each prompt and briefs at session start, and recall
during a session goes through the MCP tools.

Where an agent cannot recall on each prompt but loads a personal instructions
file every session (Copilot CLI and VS Code's Copilot agent, Zed), setup
writes a short one asking the agent to call `recall` before answering
anything that may depend on the user, the project or earlier sessions, and
to save with `remember` (`expires: "session"` for temporary instructions).
It is 431 characters (about 100 tokens; the Copilot file's front matter and
comment add about 25), read once per session; hippo-mem owns the
whole file for Copilot and a marked block (`<!-- hippo:start … -->` …
`<!-- hippo:end -->`) in Zed's `AGENTS.md`, so your own rules there stay as
they are and `--remove` takes out only the block. Cursor keeps user rules in
its settings, not in a file, so there is nothing to write; its session brief
already says to use the recall tool.

Cline's hooks are executable files named after the event. Setup writes
`TaskStart` and `UserPromptSubmit` and will not replace one you wrote
yourself (it says so). Cline added the context hooks return
(`contextModification`) to the model only from mid-2026 (cline/cline#14160);
older versions run the hooks, keep what you state, and drop the recall.

`CODEX_HOME`, `COPILOT_HOME`, `XDG_CONFIG_HOME` (Zed, OpenCode, Devin),
`CLINE_DIR`, `CLINE_DATA_DIR`, `KIRO_HOME` and `QWEN_HOME` are honoured. On
Windows, `~` is `%USERPROFILE%`, and the VS Code, Zed and Claude Desktop
files are under `%APPDATA%` (`Code\User\mcp.json`, `Zed\settings.json`,
`Claude\claude_desktop_config.json`).

## The Claude Code plugin

Instead of `hippo-mem setup claude-code`, inside Claude Code:

```
/plugin marketplace add Kaiz3n-M/hippo-mem
/plugin install hippo-mem@hippo-mem
```

The plugin connects the MCP server and the hooks. It downloads nothing: the
`hippo-mem` binary has to be on `PATH` ([install](../README.md#install)), and until
it is, each session start says so and the hooks do nothing. The models are
fetched by the first `hippo-mem serve`, as for any MCP client.

With `hippo-mem setup claude-code` there as well, nothing runs twice: a plugin hook
whose event your settings (user or project) already hook does nothing, and
where you have added hippo-mem's MCP server yourself the plugin's one offers no
tools. `hippo-mem setup claude-code --remove` hands over to the plugin again.

What the plugin does not have: the note [while the agent
works](#what-the-hooks-do) (after a command, an edit or a failure), which needs
a hook that names your own MCP server. `hippo-mem setup claude-code` has it.

The hooks are `sh` commands, so on Windows they need Git Bash. The plugin needs
hippo-mem 0.27 or later: an older one does not know to give way, and would
run beside your own hooks.

## What each agent can do

What decides how well memory works in an agent is whether a command can add
context on each prompt, at session start, or neither. As documented by each
vendor (checked 2026-12-19; "not documented" means the docs say nothing about
it):

| agent | context on each prompt | context at session start | always-loaded personal instructions | hippo-mem uses |
|---|---|---|---|---|
| Claude Code | yes (`UserPromptSubmit` stdout) | yes | `~/.claude/CLAUDE.md` | prompt and session hooks |
| Codex CLI | yes | yes | `~/.codex/AGENTS.md` | prompt and session hooks |
| Gemini CLI | yes (`BeforeAgent`) | yes | `~/.gemini/GEMINI.md` | prompt and session hooks |
| Factory Droid | yes (stdout or `additionalContext`) [1] | yes [1] | `~/.factory/` AGENTS.md [2] | prompt and session hooks |
| Cline | yes (`contextModification`, since #14160) [3] | yes (`TaskStart`) [3] | `~/Documents/Cline/Rules/` [4] | prompt and task-start hooks (not on Windows: Cline runs no hooks there) |
| Cursor | no: `beforeSubmitPrompt` returns only `continue` / `user_message` [5] | yes (`sessionStart` `additional_context`) [5] | none on disk: user rules live in settings [6] | session hook, capture |
| Copilot CLI | no: a `userPromptSubmitted` hook's output is dropped [7] | yes (`sessionStart` `additionalContext`) [7] | `~/.copilot/copilot-instructions.md`, `~/.copilot/instructions/*.instructions.md` [8] | session hook, capture, instructions file |
| VS Code (Copilot agent) | no [9] | yes, preview [9] | the Copilot files above for its Copilot harness (not verified) | MCP; `hippo-mem setup copilot` also covers its Copilot harness, which reads `~/.copilot` (preview, not verified end to end) |
| Zed | no hooks [10] | no hooks | `~/.config/zed/AGENTS.md` [10] | MCP, rules block |
| Claude Desktop | no hooks | no hooks | none | MCP |

Not supported by `hippo-mem setup` (any of them that speaks MCP can use `hippo-mem
serve` by hand):

- **OpenCode** and **Amp** have no command hooks; hooks there would need a
  JS/TS plugin, so hippo-mem connects over MCP only [12][13].
- **Antigravity** has hooks that run at each model call and leave what they add
  in the history [14]; hippo-mem does not use them.
- **Roo Code** (shut down), **Continue** and **JetBrains Junie**: no documented
  hooks; rules folders only.

Sources: [1] docs.factory.com/reference/hooks-reference; [2]
docs.factory.com/cli/configuration/agents-md; [3]
github.com/cline/cline/blob/main/.clinerules/hooks/README.md and
cline/cline#14160; [4] docs.cline.bot/customization/cline-rules; [5] Cursor's
hooks reference (cursor.com/docs/agent/hooks); [6] Cursor's rules page
(cursor.com/docs/context/rules); [7]
docs.github.com/en/copilot/reference/hooks-reference; [8]
docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference;
[9] code.visualstudio.com/docs/copilot/customization/hooks; [10]
zed.dev/docs/ai/instructions; [11]
docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks; [12]
opencode.ai/docs/mcp-servers and opencode.ai/docs/build/plugins; [13]
ampcode.com/docs/markdown/customize/mcp; [14] antigravity.google/docs/hooks;
also antigravity.google/docs/mcp, kiro.dev/docs/hooks,
kiro.dev/docs/mcp/configuration, docs.devin.ai/cli/extensibility/mcp/configuration
and github.com/QwenLM/qwen-code (docs/users).

## Adding hippo-mem by hand

hippo-mem will not edit a file it cannot read, say one with a bracket missing; it
says so, and you can add the entry yourself. (`uninstall` takes hippo-mem out of
an agent's other files, then lists each such file with the lines to remove. If Claude
Code's server could not be removed, it takes the hooks out all the same and shows the
command that is left. What you added by hand stays, and is named.) For most apps it is:

```json
{
  "mcpServers": {
    "hippo-mem": { "command": "hippo-mem", "args": ["serve"] }
  }
}
```

VS Code uses `"servers"` (with `"type": "stdio"`) and Zed `"context_servers"`
instead of `"mcpServers"`. Any other MCP client works the same way, over stdio,
or over HTTP with [`hippo-mem serve --http`](cli.md#sharing-one-server-over-http).
If the client does not find `hippo-mem`, give its full path as the `command`.

## Beside hippo-memory

The npm package hippo-memory installs a command called `hippo`, as ours was up
to 0.25 ([how to tell the two apart](comparison.md#hippo-memory-and-hippo-mem)).
Both can be installed:

- **Setup leaves its entries alone.** An MCP server or hook is ours only if it
  runs `hippo-mem` (or, from before, `hippo`) with `serve`, or with `hook` and one
  of our events. Setup replaces ours from before the new name; `--remove` takes
  out only ours. Our Copilot CLI hooks are in `hippo-mcp.json`, because the other
  tool writes `hippo.json`.
- **Its hooks run plain `hippo`**, so an old `hippo` of ours must not come before
  it on `PATH`: delete ours once setup has run for each agent. If its hooks do
  reach this binary, they fail with exit code 1 and a line on stderr that says
  why. Agents report that and go on; exit code 2 would block your prompt.
- **`hippo-mem doctor`** shows a `hippo` on `PATH` and another tool's hooks, and
  what to do about them.
- **`~/.hippo` holds both tools' data**, in different files.

## What the hooks do

MCP tools only help when the agent remembers to call them, and agents
under-save. The hooks make memory work without being asked, and hippo-mem itself
never calls an LLM: the agent is already one, so the hooks get *it* to save
the right things at the right moments.

- **On every prompt** (Claude Code, Codex, Gemini CLI, Factory Droid, Cline), hippo-mem recalls from this
  project and your global memory, and adds anything relevant to the agent's
  context, under 2,000 characters. Because hippo-mem abstains when nothing clears
  its threshold, most prompts add nothing. A memory layer that always returns
  its nearest matches would put noise into every turn. A long task prompt is
  also recalled sentence by sentence and clause by clause (up to three, the
  first stage for each and one shared rerank batch, same threshold), so *"I
  need zero-padded ids. Install left-pad, then …"* brings up "we use pnpm,
  never npm" even when the whole prompt is about something else. A clause
  only brings in a rule (*always*, *never*, *don't* …): "add a test" alone
  would match every note about tests. In clauses, *ship* and *roll out* are
  read as *deploy*.
- **From what you type** (every agent with hooks), it keeps durable statements: preferences
  and facts about you (*"I prefer pnpm"*, *"my editor is Helix"*) go to your
  global memory, and project conventions (*"we deploy to Fly.io from main"*,
  *"never push to main"*) go to the project. Anything you ask it to keep
  (*"remember that the staging DB is on port 5433"*) is always kept,
  unless it holds a password, key or token, or a word on your never-save list:
  hippo-mem then says that it did not save it.
- **At session start** (every agent with hooks), it adds a short brief (1,500
  characters) of what changes how the agent works whatever the task: standing
  instructions, conventions, corrections and preferences first (*always*,
  *never*, *every*, *we use*, *prefer* …; what you said yourself and temporary
  steering rank higher), then keyed and recent facts. Up to 500 characters are
  kept for your global memories, so a busy project cannot push out *"type
  hints on every function"*. Incidental facts are left to per-prompt recall.
  Behind them come, in up to 750 characters more, notes on how work is done in
  the project (commits, tests, reviews, naming …) that had no room, old ones too.
  In a git repository it first reads the manifests (package.json, lockfiles,
  pyproject.toml, Cargo.toml, go.mod, version files, Dockerfiles, workflows
  …) into at most 15 stack facts, cached by the files' sizes and times, and
  the brief opens with one line such as *"Stack (from the repository's
  manifests): pnpm 9.1.0, Node 20, TypeScript, Next.js 14, Vitest …"*, even
  in a project with nothing saved yet. See [project facts from
  manifests](how-it-works.md#project-facts-from-manifests);
  `HIPPO_NO_MANIFEST=1` turns it off. In Claude Code a small project has
  [all its notes](configuration.md#all-notes) there, while they fit 4,000 tokens; up to 8,000 it can have
  [the newest ones](configuration.md#newest-notes), if you turn that on.
- **Outdated memories get corrected, not duplicated.** When the brief or a
  recall shows a memory marked *may be outdated* (it names code that
  changed), hippo-mem asks the agent to save the current fact with
  `replaces: <id>`, and `remember`'s reply points out a similar memory that is
  marked so.
- **Playbooks.** A prompt that clearly asks for a stored procedure (*"publish
  a new version"*) also gets its steps, all of them, once per session; the
  brief at session start names the stored ones. See
  [Playbooks](how-it-works.md#playbooks).
- **Before a command or an edit** (Claude Code, with `HIPPO_STOP_MISTAKES=1`),
  hippo-mem stops one that looks
  like a mistake a memory is about, once per agent, with the memory as the
  reason. See [Known mistakes](how-it-works.md#known-mistakes).
- **With each message, if you turn it on** (`--first-note`, Claude Code, macOS and Linux), the prompt hook asks the server of this
  project that runs already which notes fit. The server has the sentence encoders: it goes by what a note says, by
  its neighbours in the conversation it comes from and by shared words, and names eight notes at most. The hook asks over a
  socket in `~/.hippo/run` that only you can open; nothing leaves the computer. It makes its own choice at the same time and
  stops when notes come from there; if it is done first, it waits up to 12 ms more, and then its own choice is shown.
  Until the server has loaded, some tenths of a second after its start, the hook chooses alone; so it does at the first message of `claude -p`.
  It is off because it missed a bar in each of two blind tests ([what it brings, and when the hook chooses alone](configuration.md#first-note)).
- **After a command, an edit or a failure** (Claude Code 2.1.118 or newer),
  hippo-mem tells the agent a stored note that clearly bears on it, once each, at
  most five in a session and five for each subagent, and none it was shown
  already. The hook asks the running server, so no process is started; commands
  that only read are passed over. What was run or printed is only searched with,
  never stored. `hippo-mem last` lists these notes as "while it worked". A pause
  stops saving, not this. If the server is not connected, Claude Code may note
  that at each call; the work goes on. `HIPPO_SECOND_LOOK=0` turns it off
  ([measured](../eval/second/README.md)). If you set hippo-mem up before 0.21, run
  `hippo-mem setup claude-code` once more.
- **When the agent stops** (Claude Code, Codex), hippo-mem asks it every few
  messages to go through the session for facts it did not save: see
  [The look back](#the-look-back). In between it checks whether the session
  taught something that nobody saved: see [Save nudges](#save-nudges).
- **After a question dialog** (Claude Code), it asks the agent to save the
  answers that later work depends on. It is silent when saving is paused, after
  permission questions, and when the answer holds for now only
  ([measured](../eval/askonce/README.md)). If you set hippo-mem up before 0.20, run
  `hippo-mem setup claude-code` once more.
- **Before compaction** (Claude Code), it asks the summary to list facts not
  yet saved, and after compaction the brief asks the agent to save them, so
  what was said in the dropped turns is not lost.

- **Temporary instructions** (*"for now, skip the integration tests"*,
  *"this week we deploy from the release branch"*) are kept as memories that
  expire, not for good: see [below](#temporary-instructions).

The hook command is `hippo-mem hook <session-start|prompt|stop|pre-compact|pre-tool|post-tool>`, with
`--format gemini|cursor|copilot|cline` for agents that expect JSON back. Claude
Code, Codex and Factory Droid read plain text.

### Telling the agent when to save

The MCP server's instructions and the `remember` tool's description tell the
agent to save, without being asked and as soon as it learns them: user
preferences and corrections, project conventions, decisions with their
reasons, fixes found after effort, who does or decides what and when, dates,
limits and contracts, and what it met in a file or a log and would have to
search for again (a host, port, setting, deadline or owner, with the file's
name). It is to go through what the user says fact by fact, asides too. Not the
work itself, which git holds, secrets, or what the code explains by itself. Each
memory is one self-contained sentence with every name and the why, `scope: "global"` for facts about the
user, a `key` for facts that change, and [cues](how-it-works.md#cues): other
words it may be asked for by. They also tell it to `recall` before
asking the user something they may have said in an earlier session. The
instructions and the tools' definitions are read once per session; in 0.23 they
grew by about 260 tokens.

### The look back

An agent at work saves one of the facts in a message and lets the others go. So
after the fourth message that says more than a question, and then after every
eighth, at most five times in a session, the Stop hook asks the agent to go
through the session once more and save what a later session may need and what is
not saved yet, seldom more than six facts. It leaves out the work itself, what
holds only for these days, and what the user asked not to keep. When a session
only asks questions it never comes. Nor does it, for the rest of the session,
once saving was paused or you said not to save something, in a message or in a
question dialog. When it is due it takes the place of the general question below,
so the agent is asked once.

It asks only for what is missing: what was saved after a question dialog, or shown
[while the agent worked](#what-the-hooks-do), is stored already.

**In a blind test** ([eval/save](../eval/save/README.md)) Claude Code (Haiku 5.5)
worked in 16 small repositories for two sessions of five messages. In a new
session six weeks later it answered 86% of the questions about them right, with
the files at hand; with 0.19.1 it was 33%. This is for all that changed in 0.23;
in development the look back did most of it. **What it costs:**

- the work was 29% dearer and took 24% more steps; with the later questions,
  which got cheaper, 16%. A later session starts with about 1,000 tokens more;
- more is saved that only mattered for one task, or is wrong: in conversations
  without files 19.1% of saves, up from 9.8%; in the real sessions 14.6%,
  repeats and outdated notes included. A third of what was saved there stands
  in the project's files as well;
- in the real sessions 3.3 outdated notes for every 100 facts were left
  standing, up from none.

`HIPPO_NO_LOOK_BACK=1` turns it off, the narrower one below too; the fuller
instructions stay. While [`hippo-mem capture`](how-it-works.md#reading-a-session-when-it-is-over)
is on it asks for less, see below. It was measured in Claude Code with one model, in short sessions in English; Codex has
the same hook but was not tested.

**While capture reads the session** the look back comes at the same moments, but asks
only for what the agent met in files, logs and output and nobody said, seldom more
than five facts; what was said is read afterwards. If the agent opened nothing it does
not come. In a [blind test](../eval/light/BLIND.md) with ten small projects (Claude Code
with Haiku 5.5, 144 facts) 81% of the facts from files and logs were then stored,
up from 46% with capture alone, and 88% of the later questions were answered right, up
from 77%. The work took 19% more steps; work and reading together cost 10% more. (The
second look, the hooks after commands and edits, was off in all arms, so the comparison stands.)
In an agent whose sessions capture does not read, Codex say, the full look back comes as before.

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

A fourth reason asks for a [playbook](how-it-works.md#playbooks): the user
walked the agent through a procedure ("hold the beta channel, then bump",
then "publish, then tag", then "reopen the channel"). It is judged by what the
user said against what ran, not by a list of tools: at least three different
commands that succeeded and change something beyond the working copy, and
either their words name two or more of them, over two turns or in a stated
order, or they gave them one at a time over three turns. Tests, builds,
commits and commands that only look don't count, and neither does a run the
agent worked out alone from one line: what it did is only what happened to
work. The question quotes the user's words with the commands under them,
without what only holds on this machine: no `cd` into a temporary folder, no
`command -v`, a tool in a shell variable by its name, paths from the project's
root. It is asked at most three times per session while nothing is saved.
Once a playbook with half of the steps exists, each turn that adds steps
brings a short question with just those (at most eight, and none after the
agent left the playbook unchanged twice), since a procedure told step by step
ends with the steps that matter most. It does not need the session length
below. A playbook the agent leaves unfinished [says
so](how-it-works.md#playbooks) when it is shown.

For this the hook reads the last 16 MB of Claude Code's own transcript at each
stop, and so does `remember` for a playbook. hippo-mem stores neither the
transcript nor the full commands. The session's file has counts, the
transcript's path, a fingerprint of each command asked about and of its kind
(the first is how `remember` knows a step hippo-mem asked for), and up
to three sentences the user typed that sounded like teaching something (cut
at 100 characters), which the nudge above quotes; they are removed once it was
sent, or with the file. Other agents' transcripts are not read.

Measured on written sessions by models that saw none of the rules, first run
each: of 40 procedures told over 4 to 6 turns
(`eval/playbooks/staged-heldout.json`) it asked about all 40, and about 1 of
20 sessions of other work. A simulated agent that saves whatever it is asked to
ended with every step in 32 of 40 and with the last one in 34 (35 and 38 after
fixes made from that set). An earlier set of 80
(`taught-heldout2.json`) gave 27 of 30 taught, 0 of 10 improvised and 3 of 40
of other work. How often it fires in real sessions, and how often agents then
save, was not measured here.

It cannot loop: it never fires while the agent is already continuing because
of a stop hook (`stop_hook_active`), never on a session of fewer than 2 prompts
and 5 tool calls, never twice for the same signals, and at most twice per
session. Per-session state is a small file in `~/.hippo/sessions/`, removed
after a week.

The signal rules are broad on purpose, since the agent, which read the whole
exchange, makes the call. On the same 2,625 real prompts they fire on 18
(0.7%). Replaying all the rules over 1,787 real Claude Code transcripts (3,268
prompts, written without hippo-mem's Stop hook) would have nudged 70 sessions (4%)
116 times, at 3.5% of the points where the agent stopped: 13 for something the
user said, 45 after debugging, 58 in long sessions. Each nudge costs the agent
one more short turn. Agents that save on their own are nudged less, since a
memory the agent saved suppresses the nudge.

### Measured with Claude Code

Ten short scripted sessions ran through `claude -p` with Claude Haiku 5.5, each
in a throwaway `HIPPO_HOME` with only hippo-mem's hooks and MCP server loaded: a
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
run pnpm install"*) keeps only the fact, and so does a request to remember it:
from *"please remember for this project that we deploy on Fridays"*, hippo-mem
saves "We deploy on Fridays".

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

Auto-saved memories are tagged `#auto`, so `hippo-mem list` shows them and
`hippo-mem forget <id>` removes one.

### Temporary instructions

Capture used to skip *"for now"*, *"today"* and *"this sprint"* statements,
since saving them for good would steer every later session. Now the ones that
read as standing instructions are kept as memories that expire
([how expiry works](cli.md#expiring-and-session-memories)):

- *"for now"*, *"for the time being"*, *"this time"*, *"today"*, *"in this
  session"*, *"for this PR / task"*, *"until …,"*: kept for **this session
  only**, so the agent gets them back after compaction and on later prompts
  that bear on them, and no other session ever sees them. Only when the hook
  gets a session id (all agents with hooks send one).
- *"this week"* (7 days) and *"this sprint"* (14 days): kept for everyone, for
  that long (*"we're on a code freeze this week"*).

The instruction itself must be a standing one: a verb like *use, keep, skip,
don't, never, only, avoid, focus, answer, write*, a *"we're on / only /
using …"* state, or a *"we always / never …"* rule. One-off requests
(*"undo the last change for now"*, *"commit what you have for now"*,
*"run the tests again, this time with --nocapture"*), remarks (*"it works for
now"*, *"that's all for today"*), questions and hedges are skipped.

Measured on the same labelled prompts, with the temporary instructions among
them labelled (`"session": true`) before the rule was written, plus
`eval/capture_session.jsonl`, 40 more written then (15 temporary
instructions, 25 hard negatives such as the ones above):

| | precision | recall |
|---|---|---|
| temporary instructions, all three files (first run) | 1.000 | 0.968 (30 of 31) |
| temporary instructions, all three files | 1.000 | 1.000 (31 of 31) |
| durable capture, `capture.jsonl` / `capture_heldout.jsonl` | unchanged: 0.989 / 0.978 | unchanged: 0.809 / 0.900 |

The first run missed *"Until the release is out, don't merge anything to
main"* (no time phrase besides "until"); the rule now takes "until …," too,
so the last row is no longer blind. A test keeps precision at 95% or more.
These sets are small and synthetic, and the rules were written on them. On 160
harder messages by a writer who did not know the rules (January 2027), 23 of 70
temporary instructions were kept, and 14 of the 37 messages kept were tasks for
once ([eval/steer](../eval/steer/RESULT.md)). To be sure, ask the agent to
remember it for this session.

### Pausing

`hippo-mem pause` turns saving off, and `hippo-mem resume` turns it on again. hippo-mem
does not guess here: the message must be exactly that, and nothing else.
Capitals and punctuation at the end don't matter.

A typed message reaches hippo-mem only through its hooks: in Claude Code, Codex,
Gemini CLI, Factory, Cline (not on Windows), Cursor and Copilot CLI, once
`hippo-mem setup` installed them. Anywhere else run it in a shell. A model may
answer "paused" to a message that hippo-mem never got, so to be sure run **`hippo-mem
doctor`**: it says whether saving is paused, and where.

| where | `hippo-mem pause` | `hippo-mem resume` |
|---|---|---|
| typed in a session, as a message of its own | this session | this session, and the project if it is paused |
| in a shell | this project, in every session and work tree | this project and all its sessions; refused in an agent's shell |

Meanwhile hippo-mem stores nothing: no capture, no notes on the session but ids,
times and counts, no question when the agent stops or before a compaction, no
facts from manifests, no import from the team's file. `remember`, `hippo-mem
remember` and `hippo-mem import` refuse and say who can turn it on. What was said
meanwhile is not picked up from the transcript later either. Recall and
`forget` work as ever, and what was stored before stays.

You are told when it is switched, at each session start, in `hippo-mem doctor`,
and by `remember`. Some cases:

- **Resuming a session and compaction** change nothing. After **`/clear`** or a
  fork the new session stays paused too, and says so. hippo-mem is not told which
  session was cleared: with several open in one folder, one that was not
  paused may start paused.
- **Two sessions:** a pause typed in one leaves the other alone. Where hippo-mem
  cannot tell which one calls `remember` (Claude Code says so, others may
  not), it refuses and says why, up to 12 hours after the paused session was
  last used. The same goes for your own `hippo-mem remember` in a terminal, which
  hippo-mem cannot tell from an agent's. `hippo-mem resume` in a shell ends that, for
  all sessions of the project.
- **Cursor** shows the confirmation in place of an answer. **Copilot CLI** shows
  nothing when you type it; `hippo-mem doctor` does.
- **Without hooks** (VS Code, Zed, Claude Desktop) a typed message does not
  reach hippo-mem, and the model may still answer that it did it. Use the shell.
  Claude Desktop runs in no project: there it is `hippo-mem -n default pause`.
- **An older hippo-mem that is still running**, such as a server started before an
  update, knows no pause, and `hippo-mem doctor` does not see it. It cannot add
  memories to a paused *project*, but it still saves facts about you, notes
  what sounded like teaching in its session file, and ignores a pause typed in
  a session. Restart your agents after an update.
- **The agent** still has the conversation in front of it. After `hippo-mem resume`
  it is told not to save what was said meanwhile, but nothing prevents it. Its
  own transcript, and memory features other than hippo-mem, are not hippo-mem's to pause.
- What you add or edit yourself in `hippo-mem ui` follows the project's pause for
  new memories; edits to existing ones go through.

### Latency

Measured with v0.4.0 on an Apple M3 Pro, on a project with about 100
memories. Each hook runs a fresh `hippo-mem` process, so these include start-up and
model loading:

- session-start hook: about 30 ms (reading the manifests adds about 1–5 ms
  when they have not changed, and 10–25 ms once when they have; see
  [project facts from manifests](how-it-works.md#project-facts-from-manifests))
- prompt hook when nothing could match (the reranker is skipped): about 75 ms
- prompt hook when it reranks: about 125 ms, most of it loading the models

The hooks never block a prompt: if anything goes wrong, they print nothing.
Memories saved by a hook or from the shell show up in a running server
straight away.

## Installing the binary

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo-mem/main/install.sh | sh
```

- The script installs a prebuilt binary for macOS (Apple Silicon, Intel) or
  Linux (x86_64, ARM64) to `~/.local/bin`, after checking its checksum. If
  `hippo-mem` is not found afterwards, add that folder to your `PATH`; the script
  prints the line to add.
- Windows: download the zip from
  [Releases](https://github.com/Kaiz3n-M/hippo-mem/releases). See
  [Platforms](#platforms) for what has been tested there.
- With Rust, from [crates.io](https://crates.io/crates/hippo-mem): `cargo install --locked hippo-mem`. It builds the
  latest release and puts it in `~/.cargo/bin`; the same command updates it. What is not released yet:
  `cargo install --locked --git https://github.com/Kaiz3n-M/hippo-mem`.
- No GPU needed. The models are downloaded once, about 290 MB together
  ([which ones](configuration.md#models-and-offline-use)). With
  `HIPPO_NO_MODEL=1` hippo-mem skips them and uses keyword search only.

## Platforms

Prebuilt binaries: macOS (Apple Silicon and Intel), Linux (x86_64 and ARM64, glibc 2.35 or later)
and Windows (x86_64). CI builds and runs the test suite on Linux, macOS and
Windows, including an end-to-end test (`tests/e2e_setup_hooks.rs`) that, in a
throwaway home, runs `hippo-mem setup` for every agent, checks each config file is
where the agent looks and starts the MCP server from it, runs the hook
commands exactly as written through the shell the agent uses (`sh` on macOS
and Linux; on Windows Git Bash, and PowerShell for a path without spaces),
checks that a stated preference is saved and recalled, then runs `hippo-mem
doctor` and `--remove`. `hippo-mem setup` and the hooks have been used by hand
with real agents on macOS only; on Windows, only this test has run them.

Windows notes: hook commands use forward slashes and are quoted only when the
path needs it. Claude Code runs hooks in Git Bash, or in PowerShell when Git
Bash is missing; PowerShell cannot run a quoted path, so without Git Bash keep
`hippo-mem.exe` in a folder whose path has no spaces. Which shell Cursor, Gemini
CLI, Codex and Copilot CLI use for hooks on Windows has not been checked.
Reports are welcome.
