# Using hippo-mem day to day

[Back to the README](../README.md)

Your coding agent learns things while it works: your preferences, how a
project is deployed, why a decision was made. hippo-mem lets it keep them. Facts
are saved as short lines, and in a later session the agent gets back the one or
two that apply instead of a pasted history:

```
you    › where do I live these days?
agent  → recall("where do I live these days?")
hippo-mem  ← #200 [user.city] User moved from London to Berlin in September; lives in Kreuzberg now. (2026-12-18)
```

In Claude Code, Codex and Gemini CLI, hooks do this on every prompt without
anyone calling a tool, and add nothing when no memory clears the threshold. When
the agent itself calls `recall`, it also gets the closest memories, after those
that match and with no mark on them; the tool's description tells it that not all
of them answer.

## Why hippo-mem works this way

- **Private.** Memories live in a SQLite database on your machine. By default hippo-mem
  makes no LLM calls and sends nothing anywhere; the only network access is the
  one-time model download from Hugging Face. No telemetry. (Opt-in
  [model mode](benchmarks.md#cpu-mode-against-model-mode) sends recall questions, and opt-in
  [`hippo-mem capture`](how-it-works.md#reading-a-session-when-it-is-over) your sessions, to a model you choose.)
- **Quiet unless asked.** The prompt hook adds only what clears a threshold:
  on the held-out half of our dataset that is nothing for 93% of off-topic
  questions, and for 51% of questions *on* a stored topic whose answer isn't
  stored (those are harder; see [Known limits](limits.md)). `recall`, which
  the agent calls on purpose, returns the closest memories even when none
  matches; `HIPPO_STRICT=1` makes it say `no memory` instead.
- **Automatic.** With hooks, relevant memories are added to the prompt and
  plain statements of preference are kept, with no tool call and no LLM.
- **Cheap.** What matches is about 30 tokens for short facts and about 170 to
  210 for long chat history. With the closest memories added, a `recall` reply
  averaged about 300 tokens on our newest questions, in a small store and with
  1,000 more memories ([measured](../eval/also/BLIND.md)). Such a `recall` takes
  about 130 to 140 ms on an M3 Pro.

Most memory layers call an LLM on every turn to pull out facts, or a hosted
embedding API on every read and write. hippo-mem instead uses five small
local models that score text and never generate any: a static embedding model,
a 22M-parameter classifier that reranks candidates, and three sentence encoders
that order the closest memories.

## What happens on its own

**Automatic memory.** `hippo-mem setup` adds hooks where the agent supports them:

- *On every prompt*, hippo-mem searches this project's memories and yours, and adds
  what clears its threshold to the agent's context (under 2,000 characters).
  Most prompts add nothing.
- *From what you type*, it keeps plain statements: *"I prefer pnpm"* goes to
  your personal memory; *"we deploy to Fly.io from main"*, *"no, we use
  vitest, not jest"* and *"from now on, run ruff before committing"* go to
  the project. *"Remember that the staging DB is on port 5433"* is always
  kept. It is not kept if it holds a password, key or token, or a word on your
  [never-save list](cli.md#never-save), and hippo-mem then says that it did not
  save it. The rules skip questions, hedges, temporary instructions and anything
  vague. On prompts written for the test, 98% of what they kept was right. On
  real ones they catch little: from 16,069 prompts of five developers they
  kept 27 statements, 15 of them right, and from 1,385 of 15 others one, a
  wrong one. Say *"remember that…"* when it matters. Auto-saved memories are
  tagged `#auto`.
- *The agent saves the rest.* On real prompts from 23 other developers, an
  agent with hippo-mem (Haiku 5.5, replayed) stored 16 to 18 of 24 lasting
  instructions, mostly unasked; about a third of what it saved was needless
  ([details](../eval/tell/README.md)). hippo-mem's instructions tell it what is worth
  keeping (preferences, corrections, conventions, decisions and why, hard-won
  fixes, who does what and when, limits and hosts found in files) and how to
  phrase it. Every few messages it also asks the agent to **look back** and save
  what it missed. In a blind test with 16 small projects, a new session then
  answered 86% of questions about earlier sessions right, up from 33%. The price:
  the work itself cost 29% more, 16% more with the later questions counted in.
  `HIPPO_NO_LOOK_BACK=1` turns the look back off ([test](../eval/save/README.md),
  [details](agents.md#the-look-back)). hippo-mem makes no model calls of its own, unless you
  [have sessions read afterwards](how-it-works.md#reading-a-session-when-it-is-over); then the look back asks only for
  what the agent met in files, logs and output.
- *"Let's carry on."* Ask a new Claude Code session where you were, and hippo-mem
  quotes what you asked for last time on that branch and how far the agent got
  ([test](../eval/goon/README.md)).
- *While the agent works* (Claude Code), hippo-mem looks at each command that
  changes something, each edit and each failure, and hands over a stored note
  that clearly bears on it, so that the agent can put things right. In a blind
  test on 45 projects with a trap, the damage was left in 11, down from 20.
  Mostly it stays silent, also where a note would have helped
  ([test](../eval/second/README.md)).
- *When a memory changes under a running session* (Claude Code), because another
  session, the viewer or a teammate's pull replaced it, the next message says so
  once, old and new ([test](../eval/changed/README.md)).
- *Procedures are kept whole.* When you walk the agent through a release or a
  migration, over one turn or several, hippo-mem asks it (Claude Code) to save a
  playbook: when to use it, the exact commands in order, how to check it
  worked. If steps you gave later never got in, the playbook usually says it
  is incomplete, and sometimes nothing gets saved at all
  ([limits](how-it-works.md#known-limits)). "How do we ship this?" brings back every step, and one step can
  be corrected without touching the others. Search finds it reliably by its
  own words and often misses other wording, so the brief also lists the names
  ([details](how-it-works.md#playbooks)).
- *At session start*, it adds a short brief: standing instructions,
  conventions and preferences first, then recent facts, with room kept for
  what holds in every project and for how work is done in this one. It opens with the project's stack as read
  from its manifests ("Stack: pnpm 9.1.0, Node 20, Next.js 14, Vitest …"),
  which also answers "which test runner do we use?" when nobody saved it
  ([details](how-it-works.md#project-facts-from-manifests)).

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
no longer returned, and what replaces it by number (`remember --replaces 12`)
keeps the key. When two results say nearly the same thing, the newer one
comes first. Without a key, a change ("we moved staging from Heroku to
Fly.io") goes before the memory it makes old ("staging used to run on
Heroku") for a question about now, and the old one is marked `(superseded by
#N)` when both are shown. This reads a few
fixed patterns in the words, so many changes go unmarked: "... on port 9090 now,
not 8080" beside "... on port 8080" marks neither, and both come back as plain
facts. Use a key, or have the old one replaced.

**See and fix what it remembers.** `hippo-mem ui --open` opens a page on your own
machine, with a map of each project's memories. Two memories connect when they
name the same tool or file, or when your agent filed them under one topic. Ask
a question and the memories your agent would get light up. The page also lists
the ones that came close, or tells you why hippo-mem stays silent.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/ui-dark.png">
    <img src="../assets/ui.png" width="820" alt="The hippo-mem page for an example project. The question 'where does production run?' is answered with one memory, 'Production runs on Fly.io, in the Amsterdam region', which is lit on a map between Deploy and Fly.io. Below the answer are memories that came close but were left out.">
  </picture>
</p>

Open a memory to edit or delete it, see what it said before, and see what it
connects to. [More about the page](cli.md#the-memory-viewer).

**Did it ignore me, or never know?** `hippo-mem last "use pnpm"` lists the memories
closest to that rule and says of each whether your agent was shown it in its
latest session, or why not: replaced, expired, or others matched better.

**Make your rules stick.** Tell your agent "go through my rules with hippo-mem". It
suggests which notes are rules, and you confirm them with `hippo-mem rules` in your
own terminal. If you agree, hippo-mem keeps them in rule files Claude Code reads by
itself. In a blind test a stored rule was then broken in 4 of 72 sessions, down
from 27 of 36. Sessions cost more, about as much as with the same rules in
`CLAUDE.md` ([docs/cli.md](cli.md#your-rules)).

**Finished with a customer or a tool?** `hippo-mem forget --about Thistlewood`, or
Forget in `hippo-mem ui`, lists what may be about it, including memories that never
name it. You pick and confirm. There can be more than it finds, and it does not
reach backups, exports, git history or your agent's transcripts
([docs/cli.md](cli.md#forgetting-a-subject)).

**Tidy up.** `hippo-mem tidy` lists notes with the same text, what may be the
same ("We deploy to Fly.io" / "The shop deploys to Fly.io from main") and what
may be an older value ("editor is Helix" / "editor is Neovim"). It is a dry run
unless you pass `--apply`, which merges only the notes with the same text and asks
about each of the others in a terminal. Nothing is deleted, and `--undo`
restores. See [docs/cli.md](cli.md#tidy).

**Memories that name code that changed.** A project memory saved inside a git
repository remembers the commit and the files, `npm`/`make`/`just` scripts and
tools it names that existed then. When one is gone (`src/old.rs` deleted or
renamed, the `db:migrate` script dropped, npm replaced by pnpm, Jest by
Vitest), the agent sees the memory marked:
`#12 Deploy with ./scripts/deploy.sh (2026-11-02) (may be outdated: scripts/deploy.sh no longer exists)`.
So is one that states a version the project has since changed:
`#15 The site runs on React 18 (2026-11-02) (may be outdated: react in web/package.json is now 19.1.0, was 18.2.0; check the file)`.
`hippo-mem tidy` and `hippo-mem ui` list these, with renames resolved through git and
a one-click update, "still true" or delete. Nothing is changed or deleted
automatically. See [docs/how-it-works.md](how-it-works.md#memories-that-name-code).

More: [the recall pipeline](how-it-works.md), questions about time
("what did we decide last week?", "which did I do first?"), the developer-tool glossary, and
[backup, import and HTTP serving](cli.md).

## What it must not keep

Put `<private>` and `</private>` around a part of a message, and hippo-mem neither
saves nor searches with it; your agent still sees it. `hippo-mem never <word>`
keeps everything that names the word out of the store. Both are in
[docs/cli.md](cli.md#private-parts). To look at what the agent saves before it counts, run
[`hippo-mem review on`](cli.md#review-before-saving).

## Memories that do not last

Temporary instructions (*"for now, skip the e2e tests"*) are kept for the
session they were said in, not for good, and memories can expire
(`remember --expires 7d`): [docs/cli.md](cli.md#expiring-and-session-memories).

## Everyday commands

```sh
hippo-mem list                              # this project's memories
hippo-mem -n global list                    # your personal memories
hippo-mem recall "package manager" --scores # what the agent would get, with scores
hippo-mem last "use pnpm"                   # was the agent shown this, and if not, why
hippo-mem remember "The atlas API listens on port 8080"
hippo-mem rules                             # confirm which notes are your rules
hippo-mem forget 42                         # asks first if older values would go too
hippo-mem history deploy.target             # the values a fact had, oldest first
hippo-mem never salary                      # store nothing that names it
hippo-mem sessions search "flaky test"      # what was said in past Claude Code sessions
hippo-mem forget --about Thistlewood        # list what may be about it, choose what goes
hippo-mem pause                             # store nothing in this project until `hippo-mem resume`
hippo-mem ui --open                         # see, ask, edit in a local page
hippo-mem tidy                              # repeats and old values (dry run)
hippo-mem export > memories.jsonl           # backup; hippo-mem import to restore
hippo-mem doctor                            # check the install
```

All commands and options: [docs/cli.md](cli.md).
