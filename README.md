<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.png">
    <img src="assets/logo.png" width="180" alt="hippo logo: a friendly hippo with a small constellation of memories on its forehead">
  </picture>
</p>

<h1 align="center">hippo</h1>

<p align="center">
  <b>Long-term memory for AI agents.</b><br>
  One Rust binary · runs on your CPU · zero LLM calls · speaks MCP
</p>

<p align="center">
  <a href="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml"><img src="https://github.com/Kaiz3n-M/hippo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Kaiz3n-M/hippo/releases"><img src="https://img.shields.io/github/v/release/Kaiz3n-M/hippo" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#tools">Tools</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#benchmark">Benchmarks</a> ·
  <a href="#known-limits">Limits</a>
</p>

---

Your agent learns things while it works: your preferences, how a project is
deployed, why a decision was made. hippo lets it keep them. The agent saves
short facts as it goes, and in a later session it asks for what's relevant and
gets back a line or two instead of a pasted history:

```
you    › where do I live these days?
agent  → recall("where do I live these days?")
hippo  ← #200 [user.city] User moved from London to Berlin in September; lives in Kreuzberg now. (2026-12-18)
```

When nothing stored answers the question, hippo says `no memory`, and the model
answers without it.

With the [Claude Code hooks](#automatic-memory-in-claude-code), it also works
without anyone calling a tool. Claude's reply below is from a real run in which
hippo carried a preference between two separate sessions:

<p align="center">
  <img src="assets/demo.svg" width="860" alt="Session 1: the user says they prefer pnpm over npm and hippo saves it without an LLM call. Session 2, the next day: asked which package manager to use for lodash, hippo recalls the preference and Claude answers pnpm. An unrelated question about Australia gets nothing added.">
</p>

### At a glance

- **0 LLM tokens** to save or recall. Search runs locally on CPU, and memories live in one SQLite file.
- **~30 tokens** per answer on average, instead of thousands for a pasted history.
- **92%:** on the public [LongMemEval](https://github.com/xiaowu0162/LongMemEval) benchmark, hippo returns the evidence for 92% of questions, without ever being tuned on it, and beats BM25 on every ranking metric. On [LoCoMo](https://github.com/snap-research/locomo) it roughly matches or beats the paper's DRAGON retriever, depending on how its recall is read (see Benchmark).
- **Finds answers by meaning:** "what car do I own?" finds "User drives a Tesla Model 3".
- **Knows what ~870 developer tools are:** "which package manager should I use?" finds "User prefers pnpm over npm", from a built-in glossary rather than an LLM.
- **See what it remembers:** `hippo ui` opens a local page to search, edit and delete memories, and shows why a question did or didn't get an answer.
- **Works with Claude Code, Codex, Gemini CLI, Cursor, Copilot CLI, VS Code, Zed and Claude Desktop:** `hippo setup <app>` connects each one. Any other MCP client works too, over stdio or HTTP.
- **Automatic in Claude Code, Codex and Gemini CLI:** one command sets up hooks that recall on every prompt and keep what you state, still with zero LLM calls. Nothing is added when nothing applies. Cursor and Copilot CLI get a brief at session start and keep what you state.
- **Project and personal memory:** each repo gets its own memories, and facts about you follow you everywhere.
- **Facts can change:** store a fact under a key like `user.city` and the new value replaces the old one.
- **~40 ms** per recall with the reranker on short facts (~65–95 ms on long chat messages), or about 1 ms without it.

## Quick start

**1. Install**

```sh
curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo/main/install.sh | sh
```

The script picks the prebuilt binary for your macOS or Linux machine, checks its
checksum and puts it in `~/.local/bin`. On Windows, download the zip from
[Releases](https://github.com/Kaiz3n-M/hippo/releases). With Rust installed you
can also build it yourself: `cargo install --git https://github.com/Kaiz3n-M/hippo`.
On first use, hippo
downloads two small models (about 120 MB) to `~/.hippo/models`. To skip them,
set `HIPPO_NO_MODEL=1` and hippo runs on keyword search alone.

**2. Connect your agent**

Claude Code, in one command:

```sh
hippo setup claude-code            # --dry-run to preview, --remove to undo
```

This downloads the models, registers the MCP server for all your projects,
and adds two [hooks](#automatic-memory-in-claude-code) to
`~/.claude/settings.json`. It keeps a backup and leaves your other hooks alone.
Use `--no-hooks` if you only want the MCP tools.

Other agents, also in one command each:

```sh
hippo setup codex           # or gemini, cursor, copilot, vscode, zed, claude-desktop
```

Each one adds hippo to that app's MCP config and, where the app has hooks
that can add context, installs them too. It keeps a backup of every file it
changes and leaves your other servers and hooks alone. `--dry-run`,
`--no-hooks` and `--remove` work as for Claude Code, and `hippo doctor` shows
what is set up.

| `hippo setup …` | MCP server | automatic memory (hooks) |
|---|---|---|
| `claude-code` | `claude mcp add` (user scope) | recall on every prompt, capture, session brief (`~/.claude/settings.json`) |
| `codex` | `[mcp_servers.hippo]` in `~/.codex/config.toml` (comments and the rest kept) | recall on every prompt, capture, session brief (`~/.codex/hooks.json`; trust them once with `/hooks`) |
| `gemini` | `~/.gemini/settings.json` | recall on every prompt (`BeforeAgent`), capture, session brief (same file) |
| `cursor` | `~/.cursor/mcp.json` | session brief and capture (`~/.cursor/hooks.json`); Cursor's prompt hook cannot add context, so recall goes through the tools |
| `copilot` | `~/.copilot/mcp-config.json` | session brief and capture (`~/.copilot/hooks/hippo.json`); same limit as Cursor |
| `vscode` | `servers` in the user `mcp.json` | none (MCP tools only) |
| `zed` | `context_servers` in `~/.config/zed/settings.json` | none (MCP tools only) |
| `claude-desktop` | `claude_desktop_config.json` | none (no hooks) |

`CODEX_HOME`, `COPILOT_HOME` and `XDG_CONFIG_HOME` (Zed) are honoured. hippo
will not edit a JSON file that has comments (VS Code and Zed allow them); it
says so, and you can add the entry by hand. For most apps it is:

```json
{
  "mcpServers": {
    "hippo": { "command": "hippo", "args": ["serve"] }
  }
}
```

VS Code uses `"servers"` (with `"type": "stdio"`) and Zed `"context_servers"`
instead of `"mcpServers"`.

**3. Try it**

Start a new session and mention something worth keeping: *"I prefer pnpm over
npm."* In a later session, in any project, ask it to add a dependency. To see
what's stored, use the same binary from your shell:

```sh
hippo list                 # this project's memories
hippo -n global list       # facts about you, shared by every project
hippo recall "package manager" --scores
```

## Automatic memory in Claude Code

MCP tools only help when the agent remembers to call them, and agents
under-save. `hippo setup claude-code` adds two hooks so memory works without
being asked, and still without an LLM (`hippo setup codex` and `hippo setup
gemini` do the same there; Cursor and Copilot CLI only let a hook add context
at session start, so there hippo keeps what you state on each prompt and
briefs at session start):

- **On every prompt**, hippo recalls from this project and your global memories,
  and adds anything relevant to Claude's context, under 1,000 characters.
  Because hippo [abstains](#benchmark) when nothing applies, most prompts add
  nothing. A memory layer that always returns its nearest matches would put
  noise into every turn.
- **From what you type**, it keeps durable statements: preferences and facts
  about you (*"I prefer pnpm"*, *"my editor is Helix"*) go to your global
  memory, and project conventions (*"we deploy to Fly.io from main"*, *"never
  push to main"*) go to the project. Anything you ask it to keep (*"remember
  that the staging DB is on port 5433"*) is always kept.
- **At session start**, it adds a short brief of the project's keyed and recent
  memories.

Capture uses rules, not a model, and leans hard toward precision: a missed fact
costs nothing, while a wrong one is noise in every later session. It skips
questions, requests, hedges ("I think"), feedback on the current output ("I like
the slides"), anything that only makes sense in context ("it", "this", "that")
and pasted text. We checked the rules against 2,625 real Claude Code prompts.
The first version would have saved about 390 sentences, nearly all of them
noise; the shipped version saves one, a genuine project decision. Auto-saved
memories are tagged `#auto`, so `hippo list` shows them and `hippo forget <id>`
removes one.

On a project with about 100 memories, the session-start hook takes about 30 ms.
The prompt hook takes about 75 ms when nothing could match, because it skips
the reranker, and about 125 ms when it reranks, most of which is loading the
models into a fresh process. The hooks never block a prompt: if anything goes wrong, they print nothing. Memories saved by a hook or from the shell show
up in a running server straight away.

## Tools

| tool | what it does | reply |
|---|---|---|
| `remember(text, key?, replaces?, tags?, scope?, namespace?)` | Stores a fact in this project, or with `scope: "global"` in the user's global memory. A known `key` replaces the old value. Exact restatements are not stored twice. | `saved #42`, plus any near-duplicate memories so the agent can replace one |
| `recall(query, k?, budget?, namespace?)` | Up to `k` relevant memories from this project and global memory, within an approximate token budget | one line per memory, or `no memory` |
| `forget(id? \| key?, namespace?)` | Deletes a memory, or a key with its history | `forgot #42` |
| `list(limit?, key_prefix?, namespace?)` | Most recent memories | one line per memory |

The same operations work from the shell, which helps when debugging:

```sh
hippo remember "The atlas API listens on port 8080"
hippo recall "which port does atlas use" --scores
hippo recall "which port does atlas use" --explain   # every score part, no threshold
hippo list
hippo stats
hippo doctor      # checks the database, models, project detection and each agent's setup
```

### Questions about time

hippo reads relative time in a question as a window on when memories were
saved: *yesterday*, *last week*, *this month*, *last Friday*, *3 days ago*, *in
the past 2 weeks*, *recently*.

- **A question only about time** ("what did we decide last week?") lists what
  was saved in that window, best matches first.
- **A question with a topic** ("what broke in the deploy last week?") is
  answered by the topic, with the usual threshold. Among the results, those from
  the right time come first. A prompt that just mentions a date doesn't pull in
  everything from that week.

We first tried a hard filter for topic questions too, and measured it on the 55
LongMemEval questions that contain a time phrase, with each question's own date
as "now". It *lost* answers: 58% delivered against 73% without it. In 20% of
those questions, the evidence sits outside the window the phrase implies
(something mentioned earlier than "last month" suggests, or spread over several
sessions). The shipped version scores the same as no time handling (73%), and
also answers time-only questions, which plain search can't. Days are UTC,
padded by a few hours either side.

### Backup, move, migrate

```sh
hippo export > memories.jsonl            # every namespace, oldest first
hippo import memories.jsonl              # on another machine; restatements are skipped
hippo import ~/memory.jsonl              # the reference MCP memory server's knowledge graph
```

`import` also reads the `memory.jsonl` of
[`@modelcontextprotocol/server-memory`](https://github.com/modelcontextprotocol/servers/tree/main/src/memory).
Each observation becomes a memory ("John_Smith: Speaks fluent Spanish"), and
each relation becomes a sentence ("John_Smith works at Anthropic"). They go to
your global memory unless you pass `--into <namespace>`.

### Sharing one server over HTTP

By default each agent starts its own `hippo serve` over stdio. To let several
agents, or another machine, share one process:

```sh
hippo serve --http 127.0.0.1:7878                         # local only
HIPPO_TOKEN=$(openssl rand -hex 24) hippo serve --http 0.0.0.0:7878
```

Point clients at `http://host:7878/mcp`. Without `HIPPO_TOKEN`, hippo only
accepts loopback connections. On any other address it refuses to start without
a token, and clients must then send `Authorization: Bearer <token>`.

### See and edit what it remembers

```sh
hippo ui --open
```

A local page lists each project's memories and your global ones, and lets you
edit or delete them. Type a question the way your agent would: the page shows
exactly what the agent would get back, and the closest candidates with their
scores against the threshold, so you can see why hippo answered or stayed
silent.

<p align="center"><img src="assets/ui.png" alt="hippo ui: a question, the memory the agent gets, and the closest candidates with score bars" width="760"></p>

It listens on `127.0.0.1` only. Each run prints a link with a random key after
the `#`, and every request must carry that key, so other websites open in your
browser can't read or change your memories.

### Tidy up duplicates and old values

As memory grows, it repeats itself: a hook saves "We deploy to Fly.io" when
"The shop deploys to Fly.io from main" is already there, or "User's editor is
Neovim" arrives while "User's editor is Helix" is still live. `hippo tidy`
finds these and proposes keeping one of each group:

```sh
hippo tidy            # this project and global memory; a dry run
hippo tidy --apply    # merge them
hippo tidy --all      # every namespace
hippo tidy --undo     # bring back everything a tidy merged away
```

```
keep [shop] #8 The shop deploys to Fly.io from main (2026-10-19)
  duplicate   [shop] #9 We deploy to Fly.io #auto (2026-12-16)
keep [global] #4 User's editor is Neovim #auto (2026-12-12)
  older value [global] #1 User's editor is Helix (2026-08-20)
```

- A **duplicate** says nothing the other doesn't, and the more complete wording
  is kept. An **older value** is the same sentence with one value swapped (a
  name, a number, a tool), and the newest is kept.
- Merging supersedes, as a keyed update does: nothing is deleted, and `--undo`
  restores it.
- A wrong merge would hide a true fact, so tidy only proposes clear cases.
  "Staging API listens on 8080" and "Production API listens on 9090" differ in
  two places, so they are two facts. Negations and contrasts ("never",
  "instead of", "but") block a merge, as do two different keys. Between a
  project and global memory it merges only duplicates, and keeps the global
  copy.
- `hippo ui` has a Tidy view that lists the same groups, with a button to
  merge each one.

How well it works, with `hippo tidy-eval` on files in `eval/`:

| set | proposed |
|---|---|
| `dev_dataset.json`, `heldout_dataset.json`, `dataset.json` (422 distinct memories, no duplicates) | 0 merges |
| `tidy_pairs.json`, 40 different facts that look alike | 0 merged |
| `tidy_pairs.json`, 40 reworded duplicates / 20 updates | 70% / 85% found |
| `tidy_blind_pairs.json`, 50 different facts that look alike | 1 merged (2%) |
| `tidy_blind_pairs.json`, 60 reworded duplicates / 40 updates | 30% / 62% found |

We wrote `tidy_pairs.json` while building the rules, so its recall is
optimistic. Another agent wrote `tidy_blind_pairs.json` without seeing the
rules. On its first run, 2 of its 50 different-fact pairs were merged ("User
lives in Lisbon" / "User works in Lisbon but lives in Cascais", and "every
week" / "every two weeks" was called a duplicate instead of an update), and we
fixed both. The one it still merges is "works from home on Fridays" into "works
from home on Mondays and Fridays", which keeps the longer one and loses
nothing. Rewordings that change most of the words ("User is allergic to
peanuts" / "User has a peanut allergy") are not found: tidy matches words, not
meaning.

## Why another memory server

Most memory layers call an LLM on every turn to pull out facts, or call a hosted
embedding API on every write and read. That costs money and time, and it sends
your context to someone else's server. hippo does all of its work locally, using
two small models that only score text and never generate any.

Three things it does differently:

- **It knows when to stay quiet.** Off-topic questions get `no memory`, not the
  nearest noise, which keeps your agent's context clean. That threshold is tuned
  on held-out data, and the trade-off is published below so you can move it.
- **Old facts don't win over new ones.** Keyed facts replace their old value,
  and when two results say nearly the same thing, the newer one comes first.
- **The numbers are honest.** Both benchmarks ship in the repo. Tuning uses one
  half of our dataset and the score comes from the other. The score counts what
  `recall` actually returns to the agent, and the weak spots are listed next to
  the ideas that didn't work.

## How it works

```
remember ──► SQLite (WAL) ──► in-memory index per namespace
                                │
recall(query)                   ▼
  1. candidates:  BM25 (stemmed, idf)  ∪  sentence-embedding cosine
  2. first stage: cosine + β·word-alignment + γ·weakest-word-match
  3. rerank:      cross-encoder on the top 20 (question + memory read together)
  4. abstain:     best score below the threshold, or the question names
                  something no candidate mentions → "no memory"
  5. reply:       the best memory, plus runners-up close to it; near-duplicates
                  newest first; compact lines under a token budget
```

- **Embeddings** come from [Model2Vec](https://github.com/MinishLab/model2vec)
  `potion-base-8M` (30 MB). This is a static model: it looks tokens up in a
  table and averages them, with no transformer pass, so a memory embeds in about
  0.2 ms.
- **Word alignment** checks each query word against the memory's words, either
  verbatim (stemmed) or by word-vector similarity, weighted by rarity. It helps
  with "dog" vs "cat": the memory is on topic, but the specific thing asked about
  is missing.
- **The name check.** A word the question capitalises mid-sentence ("Copilot",
  "AUR", "Spark") is a name; months, days and generic computing acronyms
  ("API", "PR", "URL") are not. If one of the question's names matches no
  candidate memory, verbatim or with word-vector similarity of at least 0.5,
  nothing stored can be about it, and hippo says so instead of returning the
  nearest topic: "Does the developer use GitHub Copilot?" no longer returns the
  memory about their GitHub handle. Each name may be found in a different
  memory ("Hawaii or Tokyo?"). It is **off by default** (`--name-check` or
  `HIPPO_NAME_CHECK=1`): it adds a little silence on our developer datasets
  and costs about 1 point of delivered answers on LongMemEval.
- **The reranker** is `cross-encoder/ms-marco-MiniLM-L6-v2`: a 22M-parameter
  BERT *classifier*, not a generative model. It runs in pure Rust on
  [candle](https://github.com/huggingface/candle) tensors, with an encoder that
  packs the candidates instead of padding them. It reads the question and a
  candidate memory together and scores whether the memory answers the question.
  That is what lifts zero-overlap recall and abstention.
- **The glossary** covers about 870 well-known developer tools in 119
  categories ("pnpm" is a JavaScript package manager, "Sentry" is error
  tracking). When a memory names one, a short plain sentence saying what it is
  goes into what is indexed, embedded and shown to the reranker, never into
  what is returned. LongMemEval's authors fill the same gap by having an LLM
  write extra facts for every memory; this is a lookup table. Names that are
  also everyday words ("rust", "age", "linear") only count when the sentence
  is about software.
- **Models download once** to `~/.hippo/models`. Downloads use the operating
  system's certificate store, so they also work behind corporate TLS proxies.
  If a model can't be loaded, hippo falls back to keyword-only recall instead of
  failing.

## Benchmark

`eval/dataset.json` holds 219 memories a developer's agent might save, in three
namespaces, and 368 questions:

| kind | n | what it tests |
|---|---:|---|
| lexical | 79 | shares obvious words with the answer |
| paraphrase | 79 | same meaning, partial overlap |
| zero_overlap | 71 | **no** content words in common with the answer (checked by the build script) |
| update | 20 | a keyed fact that changed: only the latest value counts |
| namespace | 16 | the answer is in this project; a look-alike is in another |
| unknown | 73 | **near misses**: on topic, but the store does not hold the answer ("who is Miso's vet?" when only Miso's breed is stored) |
| offtopic | 30 | unrelated questions an agent may send at the start of a task |

The data comes from `eval/build_dataset.py`. An agent that never saw hippo's
code wrote it, except the off-topic set, which hippo's author added.

**Method.** Queries are split by position into dev (even) and test (odd).
`hippo bench --sweep` tunes each scorer on dev and reports test. The tuning
goal: **answer as many answerable questions as possible (answer in the top 3)
while staying silent on at least 90% of off-topic queries.** Every scorer gets
the same goal, so the comparison is fair.

**Results on the held-out half** (Apple M3 Pro, CPU):

| scorer | answered | off-topic silent | near-miss silent | zero-overlap hit@3 | recall latency (p50) |
|---|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | **80%** | 93% | 8% | **40%** | ~40 ms |
| hippo, `HIPPO_NO_RERANK=1`: hybrid only | 72% | 100% | 38% | 20% | 0.2 ms |
| baseline: keywords only (BM25 coverage) | 67% | 100% | 43% | 6% | 0.2 ms |
| baseline: sentence embeddings only | 62% | 100% | 32% | 11% | 0.2 ms |

"Answered" means the answer is in the top 3 once the threshold lets the question
through. `hippo bench` also checks what `recall` actually returns. With the
shipped defaults on all 368 questions, it delivers the answer for **82%** of
answerable questions, in **1.4 memories (about 31 tokens)** per reply on average.
The hippo row uses the shipped defaults; the others are tuned by the sweep.
`--name-check` changes none of these test-half figures.

Run `hippo bench --sweep` for the full per-kind tables, and `hippo bench` for
results with the shipped defaults on all 368 questions.

**The threshold is a trade-off, and you can move it.** The default reranked
scorer on the held-out half:

| `HIPPO_THRESHOLD` | off-topic silent | near-miss silent | answered |
|---:|---:|---:|---:|
| -8.1 | 87% | 14% | 88% |
| **-5.6 (default)** | 93% | 16% | 80% |
| -3.7 | 100% | 24% | 73% |
| 4.3 | 100% | 68% | 59% |

### LongMemEval (public benchmark)

[LongMemEval](https://github.com/xiaowu0162/LongMemEval) (Wu et al., ICLR 2025)
gives each question its own chat history, about 50 sessions and 245 user
messages. The question is whether the message holding the answer can be found.
hippo indexes each user message as one memory and is **not tuned on this data**:
the defaults above are used as is.

We follow the official retrieval protocol (`eval/longmemeval/convert.py --paper`):
LongMemEval_S (cleaned), user turns, and 419 questions after the official filter
(abstention questions and assistant-only evidence removed). `any@k` means some
evidence turn is in the top k; `all@k` means every evidence turn is. The repo's
paper-style summary reports `all@k`.

| scorer | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | **0.721** | **0.952** | **0.969** | **0.797** | **0.878** | **0.826** |
| hippo: hybrid only | 0.652 | 0.938 | 0.967 | 0.726 | 0.854 | 0.777 |
| baseline: sentence embeddings (potion-base-8M) | 0.613 | 0.919 | 0.950 | 0.678 | 0.816 | 0.742 |
| baseline: BM25 | 0.609 | 0.885 | 0.933 | 0.675 | 0.800 | 0.730 |

With its defaults, `recall` returned the evidence for **92%** of these
questions, in 2.8 memories (about 180 tokens) per reply. Pasting the history
would take about 16,570 tokens. Median recall time is about 95 ms here, because
chat messages are much longer than agent-written facts.

**LongMemEval_M**, the setting of the paper's retrieval tables, has about 10×
more history per question: about 500 sessions and 2,400 user messages. We ran
every 5th question (83 after the same filter, 200k memories in all; the full
2.7 GB set doesn't fit our in-memory bench harness):

| scorer (M, 83-question sample) | any@1 | any@5 | any@10 | all@5 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo (default)**: hybrid + rerank | 0.687 | **0.928** | **0.928** | **0.735** | **0.807** | **0.780** |
| hippo: hybrid only | **0.711** | 0.904 | 0.928 | 0.675 | 0.783 | 0.758 |
| baseline: sentence embeddings | 0.566 | 0.807 | 0.892 | 0.542 | 0.699 | 0.644 |
| baseline: BM25 | 0.602 | 0.867 | 0.904 | 0.602 | 0.699 | 0.694 |

`recall` still delivered the evidence for **92%** of questions, in about 210
tokens, against about **162,000** to paste the history. The median recall time
stayed at about 150 ms (measured with v0.2's slower encoder), because the
reranker's cost doesn't grow with history.

Notes on comparing these with the paper:
- **Its setups differ from ours.** The paper retrieves *rounds* (a user message
  with the reply) over all 500 questions; we retrieve user messages over a
  sample. Our own BM25 already scores well above the paper's BM25, which is a
  sign the setups differ. Compare hippo with the baseline rows run on the same
  data. For orientation only: the paper's best round-level retriever (Stella V5
  1.5B with LLM-extracted facts) reports R@5 0.644 and NDCG@10 0.536.
- **NDCG is computed differently.** hippo uses the standard `1/log2(rank+1)`
  discount; the paper's code differs slightly.

`eval/longmemeval/REFERENCE.md` has the paper's tables and exact metric
definitions. `eval/longmemeval/README.md` explains how to reproduce the results.

### LoCoMo (public benchmark)

[LoCoMo](https://github.com/snap-research/locomo) (Maharana et al., ACL 2024)
has 10 very long conversations between two people (about 590 turns over 19 to 32
sessions each) and 1,982 questions with the turns that hold their evidence.
Every turn is a memory; each conversation is its own namespace.

| ranking, no abstention, 1,536 answerable questions | any@1 | any@5 | any@10 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|
| **hippo: hybrid + cross-encoder rerank** | **0.516** | **0.740** | **0.783** | **0.650** | **0.611** |
| hippo: hybrid, no reranker | 0.408 | 0.675 | 0.757 | 0.617 | 0.540 |
| baseline: BM25 | 0.342 | 0.589 | 0.673 | 0.551 | 0.471 |
| baseline: sentence embeddings only | 0.204 | 0.398 | 0.501 | 0.395 | 0.309 |

With the shipped threshold, `recall` delivers evidence for **70%** of answerable
questions, in about 170 tokens against about 25,000 to paste the conversation.
It doesn't abstain on LoCoMo's 446 adversarial questions (2% with
`--name-check`): they swap the speaker
("what did Caroline realize…" when Melanie said it), so the related turn
really is there. That is the near-miss limit described below.

For orientation, the paper's Table 3 reports the
[DRAGON](https://arxiv.org/abs/2302.07452) retriever over dialogue turns on all
questions, adversarial included. Run the same way (`convert.py --paper`):

| all 1,982 questions | @5 | @10 | @25 |
|---|---:|---:|---:|
| paper: DRAGON, dialogue turns | 56.7 | 66.2 | 76.7 |
| hippo: share of evidence turns found | 65.7 | 70.4 | 77.5 |
| hippo: at least one evidence turn found | 71.4 | 76.0 | 82.7 |

The paper doesn't define R@k for questions with several evidence turns, so both
common readings are shown. On the strictest reading (every evidence turn in the
top 10) hippo scores 65.3. The public file may also differ from the paper's
version. `eval/locomo/README.md` explains how to reproduce the results.

**Tokens.** On our dataset a `recall` reply averages about **31 tokens**. Pasting
every memory in the namespace into the prompt would cost about 2,400 (estimated
at 4 characters per token). That comparison flatters any retrieval system, so
take it as "why retrieval" rather than "why hippo". The tables above are the
comparison that matters.

### Questions that name a category, not the tool

"Which package manager should I use?" shares no words with "User prefers pnpm
over npm", and neither the embeddings nor the reranker reliably know what pnpm
is. The glossary (see How it works) is the fix. Two sets of developer memories,
with questions of every kind, were written by separate agents that saw neither
hippo's code nor the table:

- `eval/dev_dataset.json` (91 memories, 200 questions) was used to grow the
  table, so its numbers are not a fair test.
- `eval/heldout_dataset.json` (112 memories, 205 questions, other tools and
  domains) was written after the table was finished and is the honest
  measurement:

| held-out set | without glossary | with glossary |
|---|---:|---:|
| category questions answered in the top 3 | 11% | **25%** |
| answer delivered, all answerable questions | 54% | **61%** |
| keyword and paraphrase questions | 100% / 91% | 100% / 91% |
| silent on off-topic questions | 100% | 100% |
| silent on unanswerable in-domain questions | 43% | 40% |

With `--name-check` (see How it works), silence on unanswerable in-domain
questions goes from 40% to 43% with no answer lost; the set had been consulted
while designing the check, so take that as indicative.

On the original dataset, delivered goes from 80% to 82% with off-topic silence
unchanged at 93%. LongMemEval is unchanged (92%): its chat history is mostly
not about software tools.

### Known limits

- **Zero-overlap questions and abstention pull against each other.** A question
  that shares no words with its answer looks a lot like an unrelated question.
  With the reranker and no abstention, hippo finds 73% of zero-overlap answers in
  the top 3. Under the default threshold that falls to 34% (both figures over all
  368 questions). Lower the threshold if recall matters more to you than silence.
- **Near misses often get an answer.** `--name-check` catches some questions
  about things the store never mentions, but "Who is Miso's vet?" still returns the
  memory about Miso. It costs a few tokens, and the model can see that the vet
  isn't mentioned, but hippo doesn't abstain. LongMemEval shows the same: hippo stays
  silent on only 3 of its 30 abstention questions. Catching these reliably needs
  reading comprehension that a 22M-parameter classifier doesn't have.
- **Automatic capture is deliberately narrow.** It keeps plain statements and
  explicit "remember that…" requests, and misses facts that come up indirectly in
  a conversation. Automatic recall uses the same threshold as the tool, so a
  prompt that shares no words with the memory it needs ("how do we ship this?"
  against "we deploy to Fly.io") usually gets nothing. The agent can still call
  `recall` itself.
- **Category questions still mostly miss:** 75% on the held-out set. Tools
  outside the glossary get no help, and for some inside it the reranker scores
  the pair just under the threshold.
- **Our own dataset is small and synthetic** (368 questions, written by a model).
  LongMemEval is the external check.
- **Search is exhaustive.** Brute-force cosine over each namespace is
  sub-millisecond at thousands of memories and fine at tens of thousands. Past
  that, it needs an approximate nearest-neighbour index.

### Tried, measured, not shipped

Each of these was measured on the held-out half and left out:
- **A bigger reranker (MiniLM-L12, 33M parameters):** 75% answered vs 79%, at
  twice the cost.
- **A smaller reranker (TinyBERT-L2, 4M parameters):** 68%, worse than no
  reranker.
- **Larger embedding models (`potion-base-32M`, `potion-retrieval-32M`):** no
  gain over `potion-base-8M`.
- **Rewriting questions into the third person** ("where do I live" → "where
  does the user live") before reranking: 79% either way.
- **A learned answerability gate** (logistic regression over 8 signals) instead
  of one threshold: much better near-miss silence (35% vs 8%), but fewer answers
  and less off-topic silence. Not convincing on a few hundred training
  questions; it stays in `bench --sweep` as a diagnostic.
- **Reranking in small batches sorted by length:** slower than a single batch
  of 20.
- **Missing-word signals for near misses:** the idf-weighted share of question
  words the best memory lacks, the rarest such word, and how much the reranker
  score *rises* when one word is deleted from the question (it should, if the
  memory doesn't cover that word). Combined with the score in a tuned cut-off,
  none separated near misses from paraphrased answers on the dev questions,
  and none held up on the test half.
- **The name check on the best memory only,** instead of on every candidate:
  more near misses caught ("which Berlin restaurant?" against a London one),
  but on LoCoMo delivered fell from 70% to 59%, because the best turn is often
  the other speaker's, and questions name months the turns don't. Months and
  days are now not names; that change was made after seeing LoCoMo, so LoCoMo
  is not a clean held-out test of the name check.
- **A stricter name check,** counting every all-caps word as a name and
  needing one memory to match all of a question's names: silence on held-out
  unknown questions rose to 57%, but it silenced "what port does the API
  listen on?" against "the backend server listens on port 8080", and
  LongMemEval delivered fell from 92% to 85% ("Hawaii or Tokyo?" questions).

## Configuration

| env / flag | default | |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | SQLite file |
| `HIPPO_HOME` | `~/.hippo` | models and default database |
| `HIPPO_NAMESPACE` / `-n` | `auto` | project namespace: `auto` uses the enclosing git repository's name (`default` outside one). Recall also searches `global` |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec repo id or local folder |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder repo id or local folder |
| `HIPPO_NO_RERANK=1` | off | hybrid only: recall in about 1 ms instead of 40 to 95, somewhat lower quality |
| `HIPPO_RERANK_TOP` / `--rerank-top` | 20 | candidates the reranker scores; 10 is faster and lost about 1 point of delivered answers on LoCoMo, none on LongMemEval |
| `HIPPO_NO_MODEL=1` | off | keywords only, no downloads |
| `HIPPO_THRESHOLD` | per scorer | abstention threshold (see the trade-off table) |
| `HIPPO_TOKEN` / `serve --token` | none | bearer token for `serve --http`; required off loopback |
| `HIPPO_NO_GLOSSARY=1` / `--no-glossary` | off | don't add developer-tool hints to what is indexed |
| `HIPPO_NAME_CHECK=1` / `--name-check` | off | stay silent when the question names something no memory mentions |

## Development

```sh
cargo test                          # unit tests + an MCP stdio round trip (offline)
cargo run --release -- bench        # benchmark with the shipped defaults
cargo run --release -- bench --sweep --failures   # retune and list every miss
# LongMemEval: see eval/longmemeval/README.md
python3 eval/build_dataset.py       # regenerate the dataset (asserts its own rules)
```

## Roadmap

- approximate nearest-neighbour index for 100k+ memories
- LongMemEval with its real session dates, to measure time-aware recall
- recall on every prompt in Cursor and Copilot CLI, once their prompt hooks can add context

## Contributing

Issues and pull requests are welcome. If you change ranking or abstention, run
`cargo run --release -- bench --sweep` before and after, and include both
results in the PR. Report the held-out (test) numbers, not the dev ones.

## License

MIT. See [LICENSE](LICENSE).
