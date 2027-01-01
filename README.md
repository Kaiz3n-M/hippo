<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.png">
    <img src="assets/logo.png" width="180" alt="hippo-mem logo: a friendly hippo with a small constellation of memories on its forehead">
  </picture>
</p>

<h1 align="center">hippo-mem</h1>

<p align="center">
  <b>hippo-mem gives your AI coding agent a memory that lasts between sessions, stored on your own machine.</b><br>
  It remembers your preferences, how your project is deployed and why you decided things. Works over MCP.
</p>

<p align="center">
  <a href="https://github.com/Kaiz3n-M/hippo-mem/actions/workflows/ci.yml"><img src="https://github.com/Kaiz3n-M/hippo-mem/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Kaiz3n-M/hippo-mem/releases"><img src="https://img.shields.io/github/v/release/Kaiz3n-M/hippo-mem" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center"><sub>Called <b>hippo</b> until 0.25: <a href="#updating-from-hippo">updating takes two commands</a>.
Not affiliated with hippo-memory; <a href="docs/comparison.md#hippo-memory-and-hippo-mem">how the two compare</a>.</sub></p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#supported-agents">Agents</a> ·
  <a href="#main-results">Results</a> ·
  <a href="#known-limits">Limits</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#documentation">Docs</a>
</p>

> **Please update: older versions can permanently delete notes you wrote.**
> This affects 0.5.0 to 0.28.0 if you use a team file or `tidy`, and with a team file also 0.28.1, where `capture undo` could delete a teammate's older value.
> Check with `hippo-mem --version`, [install the latest version](docs/agents.md#installing-the-binary) (if your command is still `hippo`, check with `hippo --version` and [follow these steps](#updating-from-hippo)), then restart your agents and ask your teammates to do the same.
> hippo-mem cannot restore what is already deleted: [what happened and where a copy may be](CHANGELOG.md#0281).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/ui-dark.png">
    <img src="assets/ui.png" width="820" alt="The hippo-mem page for an example project. The question 'where does production run?' is answered with one memory, 'Production runs on Fly.io, in the Amsterdam region', which is lit on a map between Deploy and Fly.io. Below the answer are memories that came close but were left out.">
  </picture>
</p>

## What you get

- **You say it once.** Tell Claude Code *"I prefer pnpm over npm"*, and a later
  session gets that back when it matters.
- **Notes about your project, picked per question.** Ask how to deploy, and the
  agent gets the line or two that apply, not a pasted history.
- **Warnings for old notes.** A note says to run `./scripts/deploy.sh`, but the
  file is gone: the agent sees it marked *may be outdated*.
- **Memory you can check.** `hippo-mem show <id>` says which session it is from, who
  said it there, you or the assistant, and in which words. With `hippo-mem review on`, what the agent saves waits for your yes.
- **Memory you can read and fix.** `hippo-mem ui --open` shows every memory on a
  local page, where you can edit or delete it. `hippo-mem history deploy.target`
  shows the values a fact had.
- **Things it must not keep.** `<private>…</private>` in a message, or
  `hippo-mem never salary` for good.
- **Past sessions, searched word for word.** `hippo-mem sessions search "flaky test"`
  looks in Claude Code's transcripts, on your machine, once you run it.
- **Sharing with your team through git, with no server.**
  `hippo-mem team init`, then `hippo-mem remember --share "Deploys go through make release"`,
  then `git add .hippo/memories.jsonl .hippo/.gitattributes` and commit
  ([how](docs/cli.md#sharing-with-a-team)).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo-mem/main/install.sh | sh
hippo-mem setup                  # finds your agents, shows what it would change, asks once
hippo-mem import                 # shows the notes you already have; add --yes to save them
```

With Rust, `cargo install --locked hippo-mem` builds it from
[crates.io](https://crates.io/crates/hippo-mem) instead of the first line.

Then start a new agent session. In Codex, restart it and run `/hooks` once to
trust hippo-mem's hooks. `hippo-mem doctor` checks that everything is in place,
and `hippo-mem demo` shows what it does without touching anything of yours.

`hippo-mem import`, run inside a repository, finds `CLAUDE.md`, `AGENTS.md`, Cursor
and Copilot rules, Claude Code's memory folder and more. It can also read other
memory servers' data ([what it reads](docs/cli.md#import-the-notes-you-already-have)).

`hippo-mem lint` reads `CLAUDE.md`, `AGENTS.md` and rules folders where they are and
names lines that point to files, folders or scripts that are gone. It changes nothing, and does not find all
of them (43 of 67 in [a test](docs/how-it-works.md#notes-files)).

In Claude Code there is also a [plugin](docs/agents.md#the-claude-code-plugin).
The script covers macOS and Linux. For Windows, building with cargo and
checksums, see [installing](docs/agents.md#installing-the-binary). Setup
downloads small models once (about 290 MB), keeps a backup of every config file
it changes, and shows the changes first with `--dry-run`.

## Today, and a week later

The picture at the end of this section is from a real run. In short:

Today, in Claude Code:

```
you        › I prefer pnpm over npm. Can you add a lint script?
hippo-mem  ✓ saved: User prefers pnpm over npm.
```

A week later, in a new session:

```
you        › Which package manager should I use to install lodash?
hippo-mem  ↳ recalled: User prefers pnpm over npm.
agent      › Use pnpm (pnpm add lodash), since that is your saved preference.

you        › What's the capital of Australia?
hippo-mem  · nothing relevant stored, so nothing added
```

In Claude Code, Codex and Gemini CLI, hooks do this on every prompt without the
agent calling a tool. More in [using hippo-mem day to day](docs/daily-use.md).

<p align="center">
  <img src="assets/demo.svg" width="860" alt="Session 1: the user says they prefer pnpm over npm and hippo-mem saves it without an LLM call. Session 2, the next day: asked which package manager to use for lodash, hippo-mem recalls the preference and Claude answers pnpm. An unrelated question about Australia gets nothing added.">
</p>

## What is different

- **Local.** Memories are in a SQLite database on your machine. No account, no
  API key, no telemetry.
- **No language model needed.** Search and ranking use small local models on
  your CPU. They score text and never write any.
- **It can stay quiet.** When nothing clears its threshold, the prompt hook adds
  nothing: on the held-out half of our dataset, for 93% of off-topic questions.
  When the agent calls `recall` itself, it also gets the closest memories, with
  no mark on them, so not all it gets answers (`HIPPO_STRICT=1` turns that off).
- **Tests you can check.** The methods and data are in [`eval/`](eval/),
  including the tests hippo-mem failed or lost ([what was tried](docs/how-it-works.md#tried-measured-not-shipped)).

**Optional: `hippo-mem capture on`.** Agents do not save everything worth keeping.
With capture on, a model (by default Haiku on your own Claude plan) reads each
Claude Code session afterwards and saves the lasting facts. It is off unless you
turn it on.

- It sends what you and the assistant said, the start of each command, file path
  or search, and up to 40 stored memories, personal ones too. Not file contents or
  command output, unless quoted in the talk. Recognised secrets are masked.
- In our test it took one call and about 16,000 tokens a session ($0.006 at list
  price), counted against your plan.
- `hippo-mem capture past` does the same for the sessions you had before: it says what
  that sends and costs, and asks. About 1 in 25 old values came back as current (3 of 70, over the 2 we had
  allowed beforehand); look through what was saved, `capture past --undo` takes it all back ([details](docs/how-it-works.md#the-sessions-you-had-before)).
- In a blind test on 30 written sessions, 87% of questions were answered right,
  against 72% with an agent that saves by itself. 3.8% of its memories were wrong
  and 4.3% outdated. The one answering could search the memory but not open the
  project's files; with them the gap may be smaller ([details](docs/how-it-works.md#what-is-sent-what-it-costs-what-it-got-wrong)).

## Supported agents

| agent | `hippo-mem setup …` | recall on every prompt | keeps what you state | session brief |
|---|---|:---:|:---:|:---:|
| Claude Code | `claude-code` | yes | yes | yes, or all notes while they are few |
| Codex CLI | `codex` | yes | yes | yes |
| Gemini CLI | `gemini` | yes | yes | yes |
| Factory Droid | `factory` | yes | yes | yes |
| Cline | `cline` | yes (macOS, Linux) | yes | yes |
| Cursor | `cursor` | via tools | yes | yes |
| GitHub Copilot CLI | `copilot` | via tools, asked by an instructions file | yes | yes |
| VS Code | `vscode` | via tools | no | no |
| Zed | `zed` | via tools, asked by its rules file | no | no |
| Claude Desktop | `claude-desktop` | via tools | no | no |
| Kiro* | `kiro` | yes (CLI V3) | yes (CLI V3) | yes (CLI V3) |
| Qwen Code* | `qwen` | yes | yes | yes |
| OpenCode* | `opencode` | via tools, asked by its rules file | no | no |
| Windsurf / Devin* | `windsurf` | via tools, asked by its rules file | no | no |
| Antigravity* | `antigravity` | via tools, asked by its rules file | no | no |
| Amp* | `amp` | via tools, asked by its rules file | no | no |

\* New: built from the vendor's documentation and tested on the config files,
not yet inside the agent itself.

"Via tools" means the agent calls `recall` itself. Any other MCP client works
over stdio or HTTP ([connecting agents](docs/agents.md)). On Windows, automated
tests run setup and hooks, but nobody has tried them by hand with a real agent.

## Main results

Our own tests, mostly on data written by models. Read the linked pages for the
conditions.

| test | result |
|---|---|
| Our 219 short developer facts, held-out half ([benchmarks](docs/benchmarks.md#our-dataset)) | answers 82% of answerable questions (BM25 keyword search: 68%); silent on 93% of off-topic ones |
| LongMemEval_S, 500 questions, Claude Haiku 5.5 answers and Sonnet 5.5 grades ([QA accuracy](docs/benchmarks.md#end-to-end-qa-accuracy)) | 83% with `recall`, 87% with 10 results (BM25 top 10: 79%); not comparable with published GPT-4o results |
| 11 scripted coding tasks: did the agent do what an earlier session taught it? ([outcomes](docs/benchmarks.md#coding-agent-outcomes)) | 98% with hippo-mem 0.11.0, 82% with Claude Code's auto-memory, 62% with none |
| 12,175 long messages (bug reports, logs, tasks) about ten invented code bases ([test](eval/find/SIZES.md)); development figures, not a blind test | the prompt hook shows the needed note whole for 58%, up from 32% with 0.27; it speaks up at 21% of those about another project, down from 42% |
| 35,400 long messages about ten other invented code bases, a blind test ([test](eval/find/QUIET.md)) | about something not stored the hook speaks up at 36%, down from 54% with 0.28.0; about another project at 9%, down from 20%; it shows the needed note for 55% (54%) |
| [sde-bench](eval/sdebench/whole/README.md): 27 bugs that an earlier conversation had decided how to fix, 81 agent sessions each way (Claude Haiku 5.5), about 320 notes. A memory vendor made this test so that memory decides: the obvious fix is wrong on purpose | fixed as decided: 53 of 81 with hippo-mem 0.32.1 as it is by default, 69 of 81 with every note in a `CLAUDE.md`, a clear lead for the file, at 2.5 times the cost a session. With every note given by hippo-mem at the start of the session 68 of 81, 15 more than by default and no clear difference to the file; that is a setting, [`--all-notes 24000`](docs/configuration.md#all-notes), and cost 2.6 times as much a session as the default. Without memory 3 of 81, in [an earlier run](eval/sdebench/live/README.md) |
| 20 small invented repositories with 16 to 54 notes, 71 tasks that an earlier conversation had decided, Claude Haiku 5.5 ([test](eval/small/test/README.md)) | done as decided: 32% of 213 sessions where hippo-mem chose the notes with `--first-note` (off by default; in one session each it got 23 of the 71 tasks, the default of 0.33.0 21), 49% with [all notes at the start](docs/configuration.md#all-notes), the default for new Claude Code setups while they fit 4,000 tokens. A loaded `CLAUDE.md` with the same notes did as well (36 of 71 tasks, all notes 37). **Read these with care:** nearly all these decisions had been put off for later, and an agent that left one out and said so counts as "not done" ([correction](docs/benchmarks.md#put-off)). **With Claude Sonnet 5.6 the gain did not show:** 27 of 36 tasks both with all notes and without, because Sonnet searched the notes itself in every session; a loaded `CLAUDE.md` also got 27, no memory 0 ([one session each, on the same projects](eval/models/PLAN.md)). The largest project took 2,842 tokens; the limit above that rests on the price |
| 16 small projects: questions about earlier sessions ([test](eval/save/README.md)) | 86% right, up from 33% with 0.19.1; the work cost 29% more |

Against other local memory servers hippo-mem comes out ahead on some sets and behind
on others. On one of our short-fact sets, two tools that never stay silent
answered more ([comparison](docs/comparison.md),
[where hippo-mem loses](docs/comparison.md#where-hippo-mem-loses)).

## Known limits

- With hundreds of memories, unconfirmed rules often never reach the agent: one was broken in 27 of 36 test sessions. Confirm them with `hippo-mem rules` (then 4 of 72).
- English works best.
- Near misses often still get an answer: silent on only 51% of them in the held-out half of our dataset.
- At a long message about something not stored, the hook still adds notes 36% of the time.
- Questions that share no words with the answer, or name only a category, are often missed.
- "Don't save this" does not always work; `hippo-mem pause` does.
- Old notes are flagged only when the code or version they name changes.

The numbers and conditions are in [all known limits](docs/limits.md).

## Privacy

- Your memories are in `~/.hippo/memory.db` on your machine. The file is not encrypted.
  What was saved last may still be in `memory.db-wal` beside it, so back up or move them with
  [`hippo-mem export`](docs/cli.md#backup-and-move), not by copying that one file.
- By default nothing leaves your machine; the only network access is the model download.
- Only if you opt in, `hippo-mem capture` or [model mode](docs/configuration.md#model-mode) sends text to the model you chose.
- Secrets hippo-mem recognises are masked before saving. Its patterns miss some, so do not paste them.
- Recalled memories are labelled as notes, not instructions ([security and privacy](docs/how-it-works.md#security-and-privacy)).

## Documentation

- [Using hippo-mem day to day](docs/daily-use.md): what happens on its own, everyday commands
- [Command line and MCP tools](docs/cli.md): import, team sharing, rules, forgetting, the memory page
- [Connecting agents](docs/agents.md) and [configuration](docs/configuration.md)
- [How it works](docs/how-it-works.md) and [known limits](docs/limits.md)
- [What forgetting clears, and what it doesn't](docs/forgetting.md)
- [Benchmarks](docs/benchmarks.md) and [comparison](docs/comparison.md)
- [Development and contributing](docs/development.md); [changes per release](CHANGELOG.md)

## Updating from `hippo`

Up to 0.25 this tool and its command were called `hippo`, like another tool's.
Your memories, settings and `HIPPO_…` variables stay as and where they are.

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo-mem/main/install.sh | sh
hippo-mem setup               # for all your agents; or one by name
rm ~/.local/bin/hippo         # once every agent is done: by then a link to hippo-mem
```

- **Until you run setup again, everything goes on working** through that link.
- **The MCP server is now called `hippo-mem`**, so your agent may ask once more
  for leave to use its tools. Rules you wrote for `mcp__hippo__…` need the new
  name, `mcp__hippo-mem__…`.
- **Installed with cargo or by hand?** Get the new one with
  `cargo install --locked hippo-mem`. There is no link: run setup with the new
  binary first, then `cargo uninstall hippo` or delete the old one.
- In a chat, `hippo pause` and `hippo resume` still work, beside
  `hippo-mem pause` and `hippo-mem resume`.

## Uninstall

```sh
hippo-mem uninstall          # takes it out of every agent; your memories stay
hippo-mem uninstall --data   # also deletes your memories and the models, after a typed yes
                             # (close open agent sessions: their servers keep running)
rm ~/.local/bin/hippo-mem    # the program itself
```

`hippo-mem export > memories.jsonl` first keeps a copy of the memories. The npm tool
hippo-memory keeps its own data in `~/.hippo` too; `--data` leaves that alone.

## License

MIT. See [LICENSE](LICENSE).
