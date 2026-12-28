<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.png">
    <img src="assets/logo.png" width="180" alt="hippo logo: a friendly hippo with a small constellation of memories on its forehead">
  </picture>
</p>

<h1 align="center">hippo</h1>

<p align="center">
  <b>Local long-term memory for AI coding agents.</b><br>
  Runs on your machine, on the CPU · no LLM calls by default · nothing sent to the cloud · speaks MCP
</p>

<p align="center">
  <a href="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml"><img src="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Kaiz3n-M/hippo/releases"><img src="https://img.shields.io/github/v/release/Kaiz3n-M/hippo" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#try-it-in-one-minute">Install</a> ·
  <a href="#how-it-works-in-practice">How it works</a> ·
  <a href="#supported-agents">Agents</a> ·
  <a href="#benchmarks">Benchmarks</a> ·
  <a href="#known-limits">Limits</a> ·
  <a href="#security-and-privacy">Security</a> ·
  <a href="docs/">Docs</a>
</p>

---

Your coding agent learns things while it works: your preferences, how a
project is deployed, why a decision was made. hippo lets it keep them. Facts
are saved as short lines, and in a later session the agent gets back the one or
two that apply instead of a pasted history:

```
you    › where do I live these days?
agent  → recall("where do I live these days?")
hippo  ← #200 [user.city] User moved from London to Berlin in September; lives in Kreuzberg now. (2026-12-18)
```

In Claude Code, Codex and Gemini CLI, hooks do this on every prompt without
anyone calling a tool, and add nothing when no memory clears the threshold. When
the agent itself calls `recall`, it also gets the closest memories, and is told
that they may not answer. Claude's reply below is from a real run in which hippo carried a preference between two sessions:

<p align="center">
  <img src="assets/demo.svg" width="860" alt="Session 1: the user says they prefer pnpm over npm and hippo saves it without an LLM call. Session 2, the next day: asked which package manager to use for lodash, hippo recalls the preference and Claude answers pnpm. An unrelated question about Australia gets nothing added.">
</p>

## Try it in one minute

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo/main/install.sh | sh
hippo setup claude-code      # or codex, gemini, cursor, copilot, vscode, zed, claude-desktop
hippo doctor                 # checks the database, models and agent setup
```

Then start a new agent session (Codex: restart it and run `/hooks` once to
trust hippo's hooks). Tell it something worth keeping, such as *"I prefer pnpm
over npm"*, and in a later session ask it to add a dependency.

- The script installs a prebuilt binary for macOS (Apple Silicon, Intel) or
  Linux (x86_64, ARM64) to `~/.local/bin`, after checking its checksum. If
  `hippo` is not found afterwards, add that folder to your `PATH`; the script
  prints the line to add.
- Windows: download the zip from
  [Releases](https://github.com/Kaiz3n-M/hippo/releases). On Windows, CI runs
  `hippo setup` for every agent and the hooks it installs end to end (Git Bash
  and PowerShell); nobody has tried them by hand with a real agent there yet.
  See [Platforms](docs/agents.md#platforms).
- From source, with Rust: `cargo install --git https://github.com/Kaiz3n-M/hippo`.
- Needs about 220 MB of disk (binary and models) and no GPU. `setup` downloads
  three small models (about 190 MB) from Hugging Face once. With
  `HIPPO_NO_MODEL=1` hippo skips them and uses keyword search only.
- `setup` keeps a backup of every config file it changes, and `--dry-run`
  shows the changes first. Details per agent: [docs/agents.md](docs/agents.md).

## Why hippo

- **Private.** Memories live in one SQLite file on your machine. By default hippo
  makes no LLM calls and sends nothing anywhere; the only network access is the
  one-time model download from Hugging Face. No telemetry. (Opt-in
  [model mode](#modes) sends recall questions, and opt-in
  [`hippo capture`](#have-sessions-read-when-they-are-over) your sessions, to a model you choose.)
- **Quiet unless asked.** The prompt hook adds only what clears a threshold:
  on the held-out half of our dataset that is nothing for 93% of off-topic
  questions, and for 51% of questions *on* a stored topic whose answer isn't
  stored (those are harder; see [Known limits](#known-limits)). `recall`, which
  the agent calls on purpose, returns the closest memories even when none
  matches; `HIPPO_STRICT=1` makes it say `no memory` instead.
- **Automatic.** With hooks, relevant memories are added to the prompt and
  plain statements of preference are kept, with no tool call and no LLM.
- **Cheap.** What matches is about 30 tokens for short facts and about 170 to
  210 for long chat history. With the closest memories added, a `recall` reply
  averaged about 300 tokens on our newest questions, in a small store and with
  1,000 more memories ([measured](eval/also/BLIND.md)). Such a `recall` takes
  about 130 to 140 ms on an M3 Pro.

Most memory layers call an LLM on every turn to pull out facts, or a hosted
embedding API on every read and write. hippo instead uses five small
local models that score text and never generate any: a static embedding model,
a 22M-parameter classifier that reranks candidates, and three sentence encoders
that order the closest memories.

## How it works in practice

**Automatic memory.** `hippo setup` adds hooks where the agent supports them:

- *On every prompt*, hippo searches this project's memories and yours, and adds
  what clears its threshold to the agent's context (under 1,000 characters).
  Most prompts add nothing.
- *From what you type*, it keeps plain statements: *"I prefer pnpm"* goes to
  your personal memory; *"we deploy to Fly.io from main"*, *"no, we use
  vitest, not jest"* and *"from now on, run ruff before committing"* go to
  the project. *"Remember that the staging DB is on port 5433"* is always
  kept. The rules skip questions, hedges, temporary instructions and anything
  vague. On prompts written for the test, 98% of what they kept was right. On
  real ones they catch little: from 16,069 prompts of five developers they
  kept 27 statements, 15 of them right, and from 1,385 of 15 others one, a
  wrong one. Say *"remember that…"* when it matters. Auto-saved memories are
  tagged `#auto`.
- *The agent saves the rest.* On real prompts from 23 other developers, an
  agent with hippo (Haiku 5.5, replayed) stored 16 to 18 of 24 lasting
  instructions, mostly unasked; about a third of what it saved was needless
  ([details](eval/tell/README.md)). hippo's instructions tell it what is worth
  keeping (preferences, corrections, conventions, decisions and why, hard-won
  fixes, who does what and when, limits and hosts found in files) and how to
  phrase it. Every few messages it also asks the agent to **look back** and save
  what it missed. In a blind test with 16 small projects, a new session then
  answered 86% of questions about earlier sessions right, up from 33%. The price:
  the work itself cost 29% more, 16% more with the later questions counted in.
  `HIPPO_NO_LOOK_BACK=1` turns the look back off ([test](eval/save/README.md),
  [details](docs/agents.md#the-look-back)). hippo makes no model calls of its own, unless you
  [have sessions read afterwards](#have-sessions-read-when-they-are-over); then the look back asks only for
  what the agent met in files, logs and output.
- *"Let's carry on."* Ask a new Claude Code session where you were, and hippo
  quotes what you asked for last time on that branch and how far the agent got
  ([test](eval/goon/README.md)).
- *While the agent works* (Claude Code), hippo looks at each command that
  changes something, each edit and each failure, and hands over a stored note
  that clearly bears on it, so that the agent can put things right. In a blind
  test on 45 projects with a trap, the damage was left in 11, down from 20.
  Mostly it stays silent, also where a note would have helped
  ([test](eval/second/README.md)).
- *When a memory changes under a running session* (Claude Code), because another
  session, the viewer or a teammate's pull replaced it, the next message says so
  once, old and new ([test](eval/changed/README.md)).
- *Procedures are kept whole.* When you walk the agent through a release or a
  migration, over one turn or several, hippo asks it (Claude Code) to save a
  playbook: when to use it, the exact commands in order, how to check it
  worked. If steps you gave later never got in, the playbook usually says it
  is incomplete, and sometimes nothing gets saved at all
  ([limits](docs/how-it-works.md#known-limits)). "How do we ship this?" brings back every step, and one step can
  be corrected without touching the others. Search finds it reliably by its
  own words and often misses other wording, so the brief also lists the names
  ([details](docs/how-it-works.md#playbooks)).
- *At session start*, it adds a short brief: standing instructions,
  conventions and preferences first, then recent facts, with room kept for
  what holds in every project. It opens with the project's stack as read
  from its manifests ("Stack: pnpm 9.1.0, Node 20, Next.js 14, Vitest …"),
  which also answers "which test runner do we use?" when nobody saved it
  ([details](docs/how-it-works.md#project-facts-from-manifests)).

**Tools.** Any MCP client gets four tools:

| tool | what it does |
|---|---|
| `remember(text, key?, scope?, shared?, cues?, …)` | store a fact in this project, or with `scope: "global"` in your personal memory; `shared: true` also shares it with the team |
| `recall(query, k?, budget?, …)` | the memories from this project and your personal memory that match, then the closest others |
| `forget(id \| key)` | delete a memory, or a key with its history |
| `list(limit?, key_prefix?)` | most recent memories |

**Project and personal memory.** Each git repository gets its own memories
(its *namespace* is the repository's name; outside a repository it is
`default`). Facts about you go to a shared namespace called `global`, and every
`recall` searches both, so your preferences follow you into every project.

**Facts that change.** A memory stored under a key, such as `user.city`,
replaces the previous value under that key. The old one is kept as history but
no longer returned. When two results say nearly the same thing, the newer one
comes first. Without a key, a change ("we moved staging from Heroku to
Fly.io") goes before the memory it makes old ("staging used to run on
Heroku") for a question about now, and the old one is marked `(superseded by
#N)` when both are shown.

**See and fix what it remembers.** `hippo ui --open` opens a page on your own
machine, with a map of each project's memories. Two memories connect when they
name the same tool or file, or when your agent filed them under one topic. Ask
a question and the memories your agent would get light up. The page also lists
the ones that came close, or tells you why hippo stays silent.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/ui-dark.png">
    <img src="assets/ui.png" width="820" alt="The hippo page for an example project. The question 'where does production run?' is answered with one memory, 'Production runs on Fly.io, in the Amsterdam region', which is lit on a map between Deploy and Fly.io. Below the answer are memories that came close but were left out.">
  </picture>
</p>

Open a memory to edit or delete it, see what it said before, and see what it
connects to. [More about the page](docs/cli.md#the-memory-viewer).

**Did it ignore me, or never know?** `hippo last "use pnpm"` lists the memories
closest to that rule and says of each whether your agent was shown it in its
latest session, or why not: replaced, expired, or others matched better.

**Make your rules stick.** Tell your agent "go through my rules with hippo". It
suggests which notes are rules, and you confirm them with `hippo rules` in your
own terminal. If you agree, hippo keeps them in rule files Claude Code reads by
itself. In a blind test a stored rule was then broken in 4 of 72 sessions, down
from 27 of 36. Sessions cost more, about as much as with the same rules in
`CLAUDE.md` ([docs/cli.md](docs/cli.md#your-rules)).

**Finished with a customer or a tool?** `hippo forget --about Thistlewood`, or
Forget in `hippo ui`, lists what may be about it, including memories that never
name it. You pick and confirm. There can be more than it finds, and it does not
reach backups, exports, git history or your agent's transcripts
([docs/cli.md](docs/cli.md#forgetting-a-subject)).

**Tidy up.** `hippo tidy` proposes merging near-duplicates ("We deploy to
Fly.io" / "The shop deploys to Fly.io from main") and older values ("editor is
Helix" / "editor is Neovim"). It is a dry run unless you pass `--apply`,
nothing is deleted, and `--undo` restores. See [docs/cli.md](docs/cli.md#tidy).

**Memories that name code that changed.** A project memory saved inside a git
repository remembers the commit and the files, `npm`/`make`/`just` scripts and
tools it names that existed then. When one is gone (`src/old.rs` deleted or
renamed, the `db:migrate` script dropped, npm replaced by pnpm, Jest by
Vitest), the agent sees the memory marked:
`#12 Deploy with ./scripts/deploy.sh (2026-11-02) (may be outdated: scripts/deploy.sh no longer exists)`.
So is one that states a version the project has since changed:
`#15 The site runs on React 18 (2026-11-02) (may be outdated: react in web/package.json is now 19.1.0, was 18.2.0; check the file)`.
`hippo tidy` and `hippo ui` list these, with renames resolved through git and
a one-click update, "still true" or delete. Nothing is changed or deleted
automatically. See [docs/how-it-works.md](docs/how-it-works.md#memories-that-name-code).

More: [the recall pipeline](docs/how-it-works.md), questions about time
("what did we decide last week?", "which did I do first?"), the developer-tool glossary, and
[backup, import and HTTP serving](docs/cli.md).

## Sharing project memory with a team

Decisions and gotchas ("we chose Postgres over Mongo because…", "deploy with
`make release`, never from a laptop") are worth more when the whole team's
agents know them. hippo shares them through git, with no server:

```sh
hippo team init                                   # once per repository: creates .hippo/memories.jsonl
hippo remember --share "Deploys go through make release, never from a laptop"
hippo team share 42                               # share a memory you already have
git add .hippo/memories.jsonl .hippo/.gitattributes && git commit -m "Share project memory"
```

Teammates get the memories with their next pull: the hooks and the MCP server
read the file into their local store, and replacing or forgetting a shared
memory is written back to it for the next commit. Only what you share goes
in the file (or, with `hippo team init --all`, every memory of that project,
after showing you the list). Personal (`global`) memories never do, and
nor does text that looks like a password, token or key. The file is plain
JSON Lines, one memory per line, that git merges without conflicts. Agents
can share too, with `remember(…, shared: true)`. Details:
[docs/cli.md](docs/cli.md#sharing-with-a-team).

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

"Via tools" means the agent calls `recall` itself: Cursor's and Copilot's
prompt hooks cannot add context, and Zed and Claude Desktop have no hooks.
Where the agent loads a personal instructions file, setup adds a short one
(about 100 tokens) asking it to call `recall`. Any other MCP client works too,
over stdio (`hippo serve`) or HTTP (`hippo serve --http`). File locations,
hook formats, what each agent can do and hook latency:
[docs/agents.md](docs/agents.md).

Temporary instructions (*"for now, skip the e2e tests"*) are kept for the
session they were said in, not for good, and memories can expire
(`remember --expires 7d`): [docs/cli.md](docs/cli.md#expiring-and-session-memories).

## Everyday commands

```sh
hippo list                              # this project's memories
hippo -n global list                    # your personal memories
hippo recall "package manager" --scores # what the agent would get, with scores
hippo last "use pnpm"                   # was the agent shown this, and if not, why
hippo remember "The atlas API listens on port 8080"
hippo rules                             # confirm which notes are your rules
hippo forget 42
hippo forget --about Thistlewood        # list what may be about it, choose what goes
hippo pause                             # store nothing in this project until `hippo resume`
hippo ui --open                         # see, ask, edit in a local page
hippo tidy                              # propose merges (dry run)
hippo export > memories.jsonl           # backup; hippo import to restore
hippo doctor                            # check the install
```

All commands and options: [docs/cli.md](docs/cli.md).

## Benchmarks

The first three rows are retrieval: whether `recall` returns the memory or
message that holds the answer. *Delivered* means the evidence is in what
`recall` actually returns to the agent, after the threshold. The last row is
an LLM's final answer, graded.

| dataset | what it is | delivered | tokens per reply | recall p50 |
|---|---|---:|---:|---:|
| ours (`eval/dataset.json`) | 219 short developer facts, 368 questions | 86% | ~86 | ~34 ms |
| [LongMemEval_S](https://github.com/xiaowu0162/LongMemEval) | ~245 chat messages per question, 419 questions | 91% (0.8.0's reply) | ~470 | ~93 ms |
| [LoCoMo](https://github.com/snap-research/locomo) | 10 long two-person chats, 1,536 answerable questions | 80% | ~485 | ~66 ms |
| LongMemEval_S, end-to-end QA | all 500 questions; Claude Haiku 5.5 answers, Claude Sonnet 5.5 grades | QA accuracy 83% (`recall`), 87% (`recall(k: 10)`; BM25 top 10: 79%) | ~1,100 / ~1,550 | – |

- **Ours:** on the held-out half, hippo answers 82% of answerable questions,
  against 68% for BM25 keyword search and 64% for embeddings alone, while
  staying silent on 93% of off-topic questions. The dataset is small and
  synthetic, written by an agent that hadn't seen hippo's code.
- **LongMemEval** (ICLR 2025), not tuned on (bar two time-handling choices,
  made on half its questions): some evidence message is in the top 5 for 95.7%
  of questions (BM25: 88.8%), and every evidence message for 80.4% (BM25:
  67.5%). Counting and total questions ("how many...", "how much in total")
  get up to 10 memories without asking, hence the larger average reply.
- **LoCoMo** (ACL 2024): read the way the paper's Table 3 can be read, hippo is
  above the paper's DRAGON retriever at k = 5, 10 and 25 (65.7 / 70.4 / 77.5
  against 56.7 / 66.2 / 76.7). On the strictest reading it is slightly below
  (65.3 against 66.2 at 10). Setups and data versions may differ.
- **LongMemEval QA** (0.9.0 and later): the default `recall` reply,
  up to 10 memories about the question, answers 83% (83.2%; 66.2% on 0.7.0,
  whose reply was the best match and close runners-up in 300 tokens); with
  10 memories asked for, 87% (86.6%; 83.6% on 0.7.0), against 79% for BM25's
  top 10 in about twice the tokens. The prompt hook keeps its small replies.
  On a 50-question pilot, no memory scores 6% and the gold evidence 98%. Our
  reader and judge are not the GPT-4o of published results, so those numbers
  are not comparable; see
  [End-to-end QA accuracy](docs/benchmarks.md#end-to-end-qa-accuracy).
- **Coding-agent outcomes**: in 11 scripted multi-session coding tasks run
  through Claude Code (Haiku 5.5, 5 repeats), the agent did what an earlier
  session taught it, first time, in 98% of runs with hippo 0.11.0, 82% with
  Claude Code's auto-memory and 62% with none (54, 45 and 34 of 55). Earlier
  runs gave 100% (0.5.1 to 0.7.0), 80% and 58%; with 45 newer, unrelated
  memories in the store hippo 0.7.0 got 98%. In three more tasks where the
  earlier session is irrelevant, every setup got 100%.
  Synthetic and small; see
  [Coding-agent outcomes](docs/benchmarks.md#coding-agent-outcomes).

Methods, every table, the threshold trade-off and how to reproduce:
[docs/benchmarks.md](docs/benchmarks.md).

**Against other local memory servers**, on the same inputs, metrics, reader
and judge ([docs/comparison.md](docs/comparison.md), reproducible from
`eval/compare/`):

| system | ours: answered / off-topic silent | LoCoMo any@5 | LongMemEval QA, 10 results (50 questions) |
|---|---:|---:|---:|
| **hippo** 0.11.0 (QA: 0.8.0) | 83% / 93% | **0.742** | **92%** |
| mcp-memory-service 13.6.0 | 89% / 0% | 0.402 | 70% |
| agentmemory 0.9.34 | 78% / 0% | 0.587 | 86% |
| claude-mem 17.13.0 | 76% / 0% | 0.556 | 88% |
| ai-memory 3.7.8 | 83% / 0% | 0.514 | not run |
| ai-memory 3.7.8, optional reranker on | **90%** / 0% | 0.589 | not run |

The silence column is for what clears hippo's threshold (the prompt hook, or
`recall` with `HIPPO_STRICT=1`). By default `recall` now adds the closest
memories, so it is not silent either.

In that table, hippo loses on short facts to mcp-memory-service and to ai-memory with its
reranker on, which answer more of them (they never stay silent); see
[where hippo loses](docs/comparison.md#where-hippo-loses).

It is measured without the closest memories. With them, a model answered more
of [440 new questions](eval/next16/BLIND.md) right after hippo's reply than after
mcp-memory-service's, alone and with 1,000 unrelated memories in the store:

| | alone | with 1,000 |
|---|---:|---:|
| **hippo 0.16.0** | **93%** | **88%** |
| hippo 0.15.1 | 92% | 84% |
| mcp-memory-service 13.6.0 | 90% | 81% |

A quarter of these questions need two to four memories at once.

[ai-memory](eval/rivals/README.md) got the questions of an earlier set, with
hippo 0.14.0:

| | alone | with 1,000 |
|---|---:|---:|
| **hippo 0.14.0** | **98%** | **87%** |
| ai-memory 3.7.8, as shipped | 96% | 73% |
| ai-memory 3.7.8, optional reranker on | 94% | 74% |

ai-memory's 96% is within chance of hippo's 98%. As shipped, both tools answer
faster than hippo. The questions and memories are our
own; the [details](docs/comparison.md#what-a-model-answers-after-the-reply)
include the sets hippo lost.

## Modes

hippo has two modes. **CPU mode** is the default and is everything above: no
language model is called and nothing leaves your machine. **Model mode** is
opt-in (`HIPPO_MODE=model`). The MCP `recall` tool then sends the question and
its top 30 candidates to a model you choose, and returns the memories that
model picks. It says `no memory` when the model picks none, or when the CPU
threshold would and the model says its pick is not enough or only tailors a
general question (a how-to picked for your style preferences, say):

- `claude-cli`: your own Claude subscription through `claude -p` (Haiku by
  default). Calls count against your plan.
- `ollama`: a local model. Nothing leaves the machine, unless you pick one of
  Ollama's cloud models or a remote `HIPPO_LLM_URL`.
- `anthropic` or `openai-compatible`: an API key from an environment
  variable.

**We advise leaving it off for now.** CPU mode has improved since model mode was
built, and has overtaken it. Of 360 answerable questions
from a set we had developed on, with 1,000 unrelated memories in the store, model
mode (Haiku) led to 73.9% right answers and CPU mode to 80.0%. It took 3.3 seconds a `recall` instead
of 0.2. Its replies are shorter: 52 tokens instead of 277. A reworked version
answered more questions right than CPU mode in a blind test, but also gave more
wrong answers than we allow, so it is not in hippo
([both results](eval/model/README.md)).

Earlier figures, from before those improvements: LongMemEval_S end-to-end QA (all
500 questions, same reader and judge as above, Haiku on hippo's side):

| `recall` | QA accuracy | memory tokens | preference | multi-session | knowledge-update | temporal |
|---|---:|---:|---:|---:|---:|---:|
| CPU, no `k` (0.8.0) | 67.0% | ~680 | 36.7% | 61.7% | 82.1% | 55.6% |
| CPU, no `k` (0.9.0, fuller reply) | 83.2% | ~1,100 | 63.3% | 72.9% | 91.0% | 81.2% |
| CPU, `k: 10` (0.8.0) | 84.4% | ~2,900 | 56.7% | 72.9% | 91.0% | 85.7% |
| CPU, `k: 10` (0.9.0) | 86.6% | ~1,550 | 83.3% | 75.9% | 92.3% | 85.7% |
| **model, no `k`** (measured on 0.8.0) | **87.8%** | **~450** | **70.0%** | **75.2%** | **97.4%** | **91.0%** |

On our own datasets of that time, model `recall` delivered the answer for 96–100%
of answerable questions (CPU: 70–95%) and was silent on more near misses and
on at least as many off-topic questions (95 of 96, against 94). See
[Model mode](docs/benchmarks.md#model-mode).

For answers spread over several memories, `HIPPO_LLM_STAGES=deep` lets the
model ask for more searches and pick again, at twice the calls and about
9 s a recall instead of 4. On LoCoMo it put every piece of evidence in the
reply for 63% of questions instead of 50%, and QA accuracy went from 63% to
69% (220 questions, half of them multi-hop); on LongMemEval_S it changed
nothing beyond noise. See [Deep recall](docs/benchmarks.md#deep-recall).

The costs are real. With `claude-cli`, each `recall` takes about 4 seconds
instead of tens of milliseconds, and the memory text (with secrets redacted)
goes to the provider. The prompt hook stays on the CPU unless you opt in.
Write-time consolidation (`hippo consolidate`, which turns long memories
into keyed atomic facts) is available but off: on the pilot it added 1
question with model recall. Any error, timeout or reached daily cap answers
as CPU mode would. Settings, privacy and cost:
[configuration.md](docs/configuration.md#model-mode).

### Have sessions read when they are over

Agents save what they think of saving. `hippo capture on` lets a model go through
each Claude Code session afterwards and save the lasting facts itself: by default
Haiku, through **your own Claude plan** (`claude -p`). It is **off** unless you turn
it on.

- **What is sent, and when.** When a session ends, before it is compacted, and
  for a missed session when the next one starts: your messages and the
  assistant's since the last time, the start (160 characters) of each command, file
  path, web address or search it used, and up to 40 stored memories, your personal
  ones too. Not file contents or command output, unless they are quoted in the talk. Secrets hippo recognises are masked first. It goes to Anthropic, or to the
  provider you name.
- **What it costs.** In our test one call and about 16,000 tokens a session ($0.006
  at list price), more for long sessions. It counts against your plan's limits. hippo
  stops when 80% of the five-hour or weekly limit is used, by whatever, and catches
  up later. At most 200 calls a day.
- **What you can do.** `hippo capture status` lists what each reading saved,
  `hippo capture undo` takes the last one back, `hippo capture off` stops it.
  Nothing said during `hippo pause` is sent.

In a blind test on 30 written sessions, questions about them were answered right 87% of
the time (126 of 145), 72% with an agent that saves by itself and 1% with
the hooks alone. Its faults: 3.8% of its memories were wrong and 4.3% outdated,
14% were needless or double, and one of 60 private, passing or retracted statements was kept. While capture
is on, the agent is asked to look back only for what it met in files, logs and
output, which capture is not sent. In a second blind test with ten small projects 81% of such
facts were then stored, up from 46%, and about 5% of the memories were double
([eval/light](eval/light/BLIND.md)). The sessions were
written by a model, not taken from real work ([eval/capture2](eval/capture2/README.md)).

## Known limits

- **With hundreds of memories, rules you have not confirmed often never reach
  the agent.** A session start has room for 8 to 12 lines. In our test with
  about 300 memories and tasks chosen to tempt, a stored rule was broken in 27
  of 36 sessions. Confirm your rules with `hippo rules` (then 4 of 72), or keep
  them in `CLAUDE.md` or `AGENTS.md` (3 of 72). Either makes sessions cost more
  ([eval/rules](eval/rules/README.md)).
- **English works best.** hippo's models are English. In Chinese, Japanese,
  Korean, Russian, German, Spanish, Italian, Portuguese and French `recall`
  finds more than before 0.18 in most of them, though less than in English
  (Korean least), and about half of lasting statements are captured. The prompt
  hook is quiet on most unrelated prompts in seven of them, but in German,
  Spanish, Italian, Portuguese and French it also shows the right memory less
  often than before. In Russian it still speaks on every prompt, in Japanese
  hardly ever. Asking in one language about notes in another is still weak. Our
  tests were written by a model; no native speaker checked them
  ([eval/lang](eval/lang/README.md)).
- **Near misses still often get an answer.** "Who is Miso's vet?" gets `no
  memory` when the vet was never stored: hippo checks that a question asking
  for an attribute (a vet, a version, a hostname, a birthday, a font) gets a
  memory that has it ([the attribute check](docs/how-it-works.md#the-attribute-check)),
  and not for something else: "who is the release owner for the search
  service?" against the payments service's, "when is my mum's birthday?"
  against the user's own ([the qualifier check](docs/how-it-works.md#the-qualifier-check)).
  That makes it silent on 51% of near misses on the held-out half of our
  dataset (8% before the attribute check; 58% over all its questions), 54%
  on a held-out developer set, and 13 of 21 on the half of a fresh set not
  looked at while building the qualifier check (5 before). The rest are not
  shaped like an attribute question ("how long are logs retained?", "has my
  talk been accepted?"), name an attribute that isn't listed, or put the
  qualifier where the rules don't look ("the p99 latency target" against
  "p95 latency"); hippo stays silent on only 4 of LongMemEval's 30
  abstention questions, which are mostly counts and durations over several
  sessions. Catching these reliably needs reading comprehension a
  22M-parameter classifier doesn't have.
- **Questions that share no words with the answer are often missed.** "What car
  do I own?" can find "User drives a Tesla Model 3", but under the default
  threshold only 51% of such questions in our dataset get their answer in the
  top 3 (77% with the threshold turned off; 43% on the half not looked at
  while tuning), because they look like unrelated questions. Lower
  `HIPPO_THRESHOLD` if recall matters more to you than silence. Memories
  saved with [cues](docs/how-it-works.md#cues), which agents are asked to
  give, are found more often: on held-out questions that share no content
  word with the answer, 65% instead of 45%. Memories hippo captures itself,
  and those saved by earlier versions, have none.
- **Category questions often miss.** A built-in glossary of about 3,300
  developer tools lets "which package manager should I use?" find "User
  prefers pnpm", but on a held-out set only 38% of such questions got their
  answer (25% with 0.6's glossary, 11% without one).
- **Automatic capture is deliberately narrow,** and automatic recall uses the
  same threshold, so "how do we ship this?" against "we deploy to Fly.io"
  usually gets nothing. The agent can still call `recall` itself.
- **"Don't save this" does not always work.** If you tell the agent not to save
  something, hippo may still keep what you said in the same message or
  session. To be certain about what comes next, use
  [`hippo pause`](docs/agents.md#pausing), and `hippo resume` when you are done:
  - **As a message** of its own, for that session. This works only in agents
    that run hippo's hooks: Claude Code, Codex, Gemini CLI, Factory, Cline (not
    on Windows), Cursor and Copilot CLI.
  - **In a shell**, for the project, whatever the agent. VS Code, Zed and
    Claude Desktop have no hooks: a message does nothing there, even if the
    model answers "paused".

  **`hippo doctor` says whether saving is paused.** What you said before stays:
  look with `hippo list` (this project) and `hippo -n global list` (about you),
  and delete with `hippo forget <id>`.
- **Outdated memories are caught only through the code or the version they name.** A memory
  that names a file, script, tool or identifier is marked when that changes
  (100% precision, 78–94% recall on our [staleness benchmark](docs/how-it-works.md#memories-that-name-code)).
  A changed version was marked in 57% of cases on 20 public repositories.
  About 95% of the warnings were right; the wrong ones name another file
  ([measurements and limits](docs/how-it-works.md#versions-that-change)).
  "The API listens on port 8000" after the port moved is not marked. If your
  agent moves it, hippo asks it to replace such notes: in a blind test 13 of 55
  were still left outdated (47 before, [eval/line2](eval/line2/README.md)). If a
  person or a pull does, nothing notices. Not marked either are
  memories saved by earlier versions or outside a git repository. Checking out a branch that
  lacks a file can mark a memory saved on another branch.
- **Search is exact, not approximate.** A prompt hook takes about 0.25 s on a
  project with 100,000 memories and about 1 s with a million
  ([measurements](docs/how-it-works.md#large-stores)); past a few million it
  would need an approximate nearest-neighbour index.

What was tried and didn't work is listed in
[docs/how-it-works.md](docs/how-it-works.md#tried-measured-not-shipped).

## Security and privacy

- **Where it lives.** Memories are in one SQLite file, `~/.hippo/memory.db`
  (`HIPPO_DB`), with index snapshots beside it. Each memory records where it
  came from: `agent` (the `remember` tool), `capture` (what you typed),
  `session` (read by a model with `hippo capture` on), `cli`, `import` or `ui`. In the default CPU mode nothing leaves your machine:
  no LLM calls, no telemetry; the only network access is the one-time model
  download. Opt-in model mode sends the question and its candidate memories
  to the model you configure; opt-in `hippo capture` sends what was said in your
  Claude Code sessions. On macOS and Linux only your user can read the
  folder; the database is not encrypted.
- **Secrets hippo recognises are not stored.** API keys and tokens with a
  known shape (AWS, GitHub, GitLab, Slack, Stripe, OpenAI, Anthropic, Google and others), JWTs,
  private key blocks, passwords in URLs and connection strings, and
  "password / token / api key is …" with a value that looks like one, are
  replaced by `[redacted]` before a memory is saved, on every path (tool,
  CLI, import, UI). The agent or you are told. Automatic capture skips such
  statements altogether. `hippo scan` finds secrets stored by older versions
  and `hippo scan --apply` masks them in place. Patterns miss some secrets (a
  password that is a plain word, for one), so don't paste them on purpose.
- **Memories are data, not instructions.** What hooks add to a prompt is
  fenced in `<hippo-memory>` and labelled as stored notes. A memory that
  reads as an instruction aimed at the agent (ignore your instructions, keep
  this from the user, pipe a download into a shell, send credentials
  somewhere, wipe a disk) is never added automatically; `recall` still
  returns it, marked. `hippo scan` lists them.

Details, and what the detectors miss: [docs/how-it-works.md](docs/how-it-works.md#security-and-privacy).

## Configuration

| env | default | |
|---|---|---|
| `HIPPO_DB` | `~/.hippo/memory.db` | the SQLite file |
| `HIPPO_NAMESPACE` | `auto` | project namespace: the git repository's name, or `default` |
| `HIPPO_THRESHOLD` | -5.6 | abstention threshold: lower answers more, higher stays silent more |
| `HIPPO_NO_RERANK=1` | off | skip the reranker: much faster, fewer answers, weaker silence |
| `HIPPO_STRICT=1` | off | `recall` returns only what matches, else "no memory", without the closest memories |
| `HIPPO_NO_ENCODER=1` | off | don't use the sentence encoders (167 MB), which order those closest memories |
| `HIPPO_NO_MODEL=1` | off | keyword search only, no downloads |
| `HIPPO_NAME_CHECK=1` | off | stay silent when the question names something no memory mentions |
| `HIPPO_NO_ATTRIBUTE_CHECK=1` | off | answer even when the question asks for an attribute ("who is Miso's vet?") the best match doesn't have |
| `HIPPO_NO_QUALIFIER_CHECK=1` | off | answer even when the best match holds the attribute for another qualifier ("the payments service" for "the search service") |
| `HIPPO_MODE` | `cpu` | `model`: let a model you choose pick what `recall` returns (see [Modes](#modes)) |

All settings and flags: [docs/configuration.md](docs/configuration.md).

## Uninstall

```sh
hippo setup claude-code --remove   # repeat for each agent you set up; also removes the rule files
rm ~/.local/bin/hippo
rm -rf ~/.hippo                    # deletes your memories and the models; hippo export first to keep them
```

The npm tool hippo-memory keeps its own data in `~/.hippo` too: if you use it,
delete only `memory.db*`, `models/` and `sessions/` there.

## Development

```sh
cargo test                                        # unit tests + an MCP stdio round trip (offline)
cargo run --release -- bench                      # our dataset with the shipped defaults
cargo run --release -- bench --sweep --failures   # retune on dev, report test, list every miss
python3 eval/build_dataset.py                     # regenerate the dataset (asserts its own rules)
```

LongMemEval and LoCoMo: see `eval/longmemeval/README.md` and
`eval/locomo/README.md`. Changes per release: [CHANGELOG.md](CHANGELOG.md).

**Roadmap:** recall on every prompt in Cursor and Copilot CLI, once their
prompt hooks can add context.

## Contributing

Issues and pull requests are welcome. If you change ranking or abstention, run
`cargo run --release -- bench --sweep` before and after, and include both
results in the PR. Report the held-out (test) numbers, not the dev ones.

## License

MIT. See [LICENSE](LICENSE).
