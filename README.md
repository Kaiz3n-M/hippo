<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.png">
    <img src="assets/logo.png" width="180" alt="hippo logo: a friendly hippo with a small constellation of memories on its forehead">
  </picture>
</p>

<h1 align="center">hippo</h1>

<p align="center">
  <b>hippo gives your AI coding agent a memory that lasts between sessions, stored on your own machine.</b><br>
  It remembers your preferences, how your project is deployed and why you decided things. Works over MCP.
</p>

<p align="center">
  <a href="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml"><img src="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Kaiz3n-M/hippo/releases"><img src="https://img.shields.io/github/v/release/Kaiz3n-M/hippo" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#supported-agents">Agents</a> ·
  <a href="#main-results">Results</a> ·
  <a href="#known-limits">Limits</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#documentation">Docs</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/ui-dark.png">
    <img src="assets/ui.png" width="820" alt="The hippo page for an example project. The question 'where does production run?' is answered with one memory, 'Production runs on Fly.io, in the Amsterdam region', which is lit on a map between Deploy and Fly.io. Below the answer are memories that came close but were left out.">
  </picture>
</p>

## What you get

- **You say it once.** Tell Claude Code *"I prefer pnpm over npm"*, and a later
  session gets that back when it matters.
- **Notes about your project, picked per question.** Ask how to deploy, and the
  agent gets the line or two that apply, not a pasted history.
- **Warnings for old notes.** A note says to run `./scripts/deploy.sh`, but the
  file is gone: the agent sees it marked *may be outdated*.
- **Memory you can read and fix.** `hippo ui --open` shows every memory on a
  local page, where you can edit or delete it.
- **Sharing with your team through git, with no server.**
  `hippo team init`, then `hippo remember --share "Deploys go through make release"`,
  then `git add .hippo/memories.jsonl .hippo/.gitattributes` and commit
  ([how](docs/cli.md#sharing-with-a-team)).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo/main/install.sh | sh
hippo setup claude-code      # or codex, gemini, cursor, copilot, vscode, zed, claude-desktop
hippo import                 # shows the notes you already have; add --yes to save them
```

Then start a new agent session. In Codex, restart it and run `/hooks` once to
trust hippo's hooks. `hippo doctor` checks that everything is in place.

`hippo import`, run inside a repository, finds `CLAUDE.md`, `AGENTS.md`, Cursor
and Copilot rules, Claude Code's memory folder and more. It can also read other
memory servers' data ([what it reads](docs/cli.md#import-the-notes-you-already-have)).

The script covers macOS and Linux. For Windows, building from source and
checksums, see [installing](docs/agents.md#installing-the-binary). Setup
downloads small models once (about 290 MB), keeps a backup of every config file
it changes, and shows the changes first with `--dry-run`.

## Today, and a week later

The picture at the end of this section is from a real run. In short:

Today, in Claude Code:

```
you    › I prefer pnpm over npm. Can you add a lint script?
hippo  ✓ saved: User prefers pnpm over npm.
```

A week later, in a new session:

```
you    › Which package manager should I use to install lodash?
hippo  ↳ recalled: User prefers pnpm over npm.
agent  › Use pnpm (pnpm add lodash), since that is your saved preference.

you    › What's the capital of Australia?
hippo  · nothing relevant stored, so nothing added
```

In Claude Code, Codex and Gemini CLI, hooks do this on every prompt without the
agent calling a tool. More in [using hippo day to day](docs/daily-use.md).

<p align="center">
  <img src="assets/demo.svg" width="860" alt="Session 1: the user says they prefer pnpm over npm and hippo saves it without an LLM call. Session 2, the next day: asked which package manager to use for lodash, hippo recalls the preference and Claude answers pnpm. An unrelated question about Australia gets nothing added.">
</p>

## What is different

- **Local.** Memories are one SQLite file on your machine. No account, no API
  key, no telemetry.
- **No language model needed.** Search and ranking use small local models on
  your CPU. They score text and never write any.
- **It can stay quiet.** When nothing clears its threshold, the prompt hook adds
  nothing: on the held-out half of our dataset, for 93% of off-topic questions.
  When the agent calls `recall` itself, it also gets the closest memories, marked
  as possibly not answering (`HIPPO_STRICT=1` turns that off).
- **Tests you can check.** The methods and data are in [`eval/`](eval/),
  including the tests hippo failed or lost ([what was tried](docs/how-it-works.md#tried-measured-not-shipped)).

**Optional: `hippo capture on`.** Agents do not save everything worth keeping.
With capture on, a model (by default Haiku on your own Claude plan) reads each
Claude Code session afterwards and saves the lasting facts. It is off unless you
turn it on.

- It sends what you and the assistant said, the start of each command, file path
  or search, and up to 40 stored memories, personal ones too. Not file contents or
  command output, unless quoted in the talk. Recognised secrets are masked.
- In our test it took one call and about 16,000 tokens a session ($0.006 at list
  price), counted against your plan.
- In a blind test on 30 written sessions, 87% of questions were answered right,
  against 72% with an agent that saves by itself. 3.8% of its memories were wrong
  and 4.3% outdated ([details](docs/how-it-works.md#what-is-sent-what-it-costs-what-it-got-wrong)).

## Supported agents

| agent | `hippo setup …` | recall on every prompt | keeps what you state | session brief |
|---|---|:---:|:---:|:---:|
| Claude Code | `claude-code` | yes | yes | yes |
| Codex CLI | `codex` | yes | yes | yes |
| Gemini CLI | `gemini` | yes | yes | yes |
| Factory Droid | `factory` | yes | yes | yes |
| Cline | `cline` | yes (macOS, Linux) | yes | yes |
| Cursor | `cursor` | via tools | yes | yes |
| GitHub Copilot CLI | `copilot` | via tools, asked by an instructions file | yes | yes |
| VS Code | `vscode` | via tools | no | no |
| Zed | `zed` | via tools, asked by its rules file | no | no |
| Claude Desktop | `claude-desktop` | via tools | no | no |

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
| 11 scripted coding tasks: did the agent do what an earlier session taught it? ([outcomes](docs/benchmarks.md#coding-agent-outcomes)) | 98% with hippo 0.11.0, 82% with Claude Code's auto-memory, 62% with none |
| 16 small projects: questions about earlier sessions ([test](eval/save/README.md)) | 86% right, up from 33% with 0.19.1; the work cost 29% more |

Against other local memory servers hippo comes out ahead on some sets and behind
on others. On one of our short-fact sets, two tools that never stay silent
answered more ([comparison](docs/comparison.md),
[where hippo loses](docs/comparison.md#where-hippo-loses)).

## Known limits

- With hundreds of memories, unconfirmed rules often never reach the agent: one was broken in 27 of 36 test sessions. Confirm them with `hippo rules` (then 4 of 72).
- English works best.
- Near misses often still get an answer: silent on only 51% of them in the held-out half of our dataset.
- Questions that share no words with the answer, or name only a category, are often missed.
- "Don't save this" does not always work; `hippo pause` does.
- Old notes are flagged only when the code or version they name changes.

The numbers and conditions are in [all known limits](docs/limits.md).

## Privacy

- Your memories are in `~/.hippo/memory.db` on your machine. The file is not encrypted.
- By default nothing leaves your machine; the only network access is the model download.
- Only if you opt in, `hippo capture` or [model mode](docs/configuration.md#model-mode) sends text to the model you chose.
- Secrets hippo recognises are masked before saving. Its patterns miss some, so do not paste them.
- Recalled memories are labelled as notes, not instructions ([security and privacy](docs/how-it-works.md#security-and-privacy)).

## Documentation

- [Using hippo day to day](docs/daily-use.md): what happens on its own, everyday commands
- [Command line and MCP tools](docs/cli.md): import, team sharing, rules, forgetting, the memory page
- [Connecting agents](docs/agents.md) and [configuration](docs/configuration.md)
- [How it works](docs/how-it-works.md) and [known limits](docs/limits.md)
- [Benchmarks](docs/benchmarks.md) and [comparison](docs/comparison.md)
- [Development and contributing](docs/development.md); [changes per release](CHANGELOG.md)

## Uninstall

```sh
hippo setup claude-code --remove   # repeat for each agent you set up; also removes the rule files
rm ~/.local/bin/hippo
rm -rf ~/.hippo                    # deletes your memories and the models; hippo export first to keep them
```

The npm tool hippo-memory keeps its own data in `~/.hippo` too: if you use it,
delete only `memory.db*`, `models/` and `sessions/` there.

## License

MIT. See [LICENSE](LICENSE).
