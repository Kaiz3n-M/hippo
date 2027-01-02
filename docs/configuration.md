# Configuration

[Back to the README](../README.md)

Every setting is an environment variable, and most also have a command-line
flag. Flags win over variables.

| env / flag | default | what it does |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | the SQLite file that holds every memory |
| `HIPPO_HOME` | `~/.hippo` | where models are downloaded, and where the default database lives |
| `HIPPO_NAMESPACE` / `-n` | `auto` | project namespace. `auto` is the enclosing git repository ([which one](how-it-works.md#which-project-a-folder-is)), or `default` outside one. Recall also searches `global` |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec embedding model: a Hugging Face repo id or a local folder (a relative one as `./models/x`: `models/x` reads as a repo id) |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder: a Hugging Face repo id or a local folder (named as for `--model`) |
| `HIPPO_NO_RERANK=1` / `--no-rerank` | off | skip the reranker: recall in well under a millisecond instead of tens of milliseconds, fewer answers and weaker abstention (see [benchmarks](benchmarks.md#results-on-our-dataset)) |
| `HIPPO_RERANK_TOP` / `--rerank-top` | 20 | how many candidates the reranker scores. 10 is faster; it lost about 1 point of delivered answers on LoCoMo and none on LongMemEval |
| `HIPPO_STRICT=1` / `--strict` | off | `recall` answers an agent, and the command line, only with what passes the threshold, else "no memory", instead of adding the closest memories |
| `HIPPO_ENCODER` / `--encoder` | `thenlper/gte-small` | what orders the closest memories `recall` adds: by default this model with `mdbr-leaf-mt` and `all-mpnet-base-v2`, or alone a local folder with a BERT encoder of the same shape |
| `HIPPO_NO_ENCODER=1` / `--no-encoder` | off | don't download or load the sentence encoders: the closest memories come in the order of the search |
| `HIPPO_NO_MODEL=1` / `--no-model` | off | keyword search only: no downloads, no models loaded |
| `HIPPO_THRESHOLD` / `--threshold` | per scorer (-5.6 for the default) | the abstention threshold: lower answers more, higher stays silent more. It counts for the scorer in use (reranker, `HIPPO_NO_RERANK` or `HIPPO_NO_MODEL`), each with its own scale, in the hooks, the server and the commands alike. See the [trade-off table](benchmarks.md#the-threshold-is-a-trade-off) |
| `HIPPO_TOKEN` / `serve --token` | none | bearer token for `serve --http`; required on any address other than loopback |
| `HIPPO_NO_GLOSSARY=1` / `--no-glossary` | off | don't add developer-tool and value hints to what is indexed (see [the glossary](how-it-works.md#the-glossary) and [value hints](how-it-works.md#value-hints)) |
| `HIPPO_NAME_CHECK=1` / `--name-check` | off | stay silent when the question names something no candidate memory mentions (see [the name check](how-it-works.md#the-name-check)) |
| `HIPPO_NO_ATTRIBUTE_CHECK=1` / `--no-attribute-check` | off | answer even when the question asks for an attribute ("who is Miso's vet?", "which Terraform version?") that the best match neither names nor holds a value of (see [the attribute check](how-it-works.md#the-attribute-check)) |
| `HIPPO_SECOND_LOOK=0` / `--second-look=false` | on | Claude Code: after a command, an edit or a failure, tell the agent a stored note that bears on it. It is read by the server, so set it where the server starts, and restart the agent |
| `HIPPO_FIRST_NOTE=1` / `--first-note` | off | Claude Code, macOS and Linux: let the running server choose the notes that come with a message ([first note](#first-note)). `setup` writes it into the prompt hook, and the server reads it there; `HIPPO_FIRST_NOTE=0` in the agent's environment turns it off again, for the server and for the hook. `setup` goes by the option only, not by the variable |
| `HIPPO_WIDE_RECALL=on` / `--wide-recall on` | off | what `recall` does when the agent asks for more than ten notes: use the question's other wordings (`also`) too, and bring more of the conversation most of the notes are from ([wide recall](#wide-recall)). An option for large projects: it missed the main bar of its blind test. Set it for the MCP server. `wordings` and `conversation` turn on one half, for tests |
| `HIPPO_NO_LOOK_BACK=1` / `--no-look-back` | off | don't ask the agent, every few messages, to go through the session for facts it did not save (see [the look back](agents.md#the-look-back)). Set it where the hooks run |
| `HIPPO_ALL_NOTES=0` / `--all-notes 3000` | 4000 | Claude Code: give the agent all notes of the project at the session start while they fit this many tokens. `hippo-mem setup claude-code` writes it into the hooks: 4000, the number given, or what an earlier setup had. `HIPPO_ALL_NOTES=0` where the hooks run turns it off whatever they say ([all notes](#all-notes)) |
| `HIPPO_NEWEST_NOTES=1` / `--newest-notes` | off | Claude Code: where a project's notes do not fit `--all-notes`, but twice as much would hold them, start with the newest conversations instead of the brief ([newest notes](#newest-notes)). `setup` writes it into the hooks and goes by the option only, not by the variable; where the hooks run the variable, 1 or 0, wins over them |
| `HIPPO_STOP_MISTAKES=1` / `--stop-mistakes` | off | Claude Code: stop a command or an edit that a memory's `avoid` describes, once per session, and ask about mistakes when the agent stops. Off, `remember` does not offer `avoid` and nothing is stopped. It has to be set for the hooks and for the MCP server (see [known mistakes](how-it-works.md#known-mistakes)) |
| `HIPPO_SESSIONS_HINT=1` | off | when a message asks about an earlier session, the prompt hook tells the agent how to search them (about 40 tokens, on such messages only; see [past sessions](how-it-works.md#search-of-past-sessions)). Set it where the hooks run |
| `HIPPO_NO_MANIFEST=1` | off | don't read the repository's manifests into stack facts at session start or in `hippo-mem scan`; the facts already stored for the project are removed the next time either runs (see [project facts from manifests](how-it-works.md#project-facts-from-manifests)) |
| `HIPPO_NO_QUALIFIER_CHECK=1` / `--no-qualifier-check` | off | answer even when the best match holds what the question asks for, but for another qualifier ("Release owner for the payments service" for "who is the release owner for the search service?", "Staging listens on 8443" for "what port does production use?"; see [the qualifier check](how-it-works.md#the-qualifier-check)) |

Agent config locations that `hippo-mem setup` honours: `CODEX_HOME` (Codex),
`COPILOT_HOME` (Copilot CLI) and `XDG_CONFIG_HOME` (Zed); on Windows also
`USERPROFILE` (home) and `APPDATA` (VS Code, Zed, Claude Desktop). See
[agents.md](agents.md).

## All notes

A session starts with a brief of 1,500 characters (and up to 750 for notes on how work is done), and each message brings the
few notes that match it. In Claude Code, while a project's notes take no more than
4,000 tokens (some 60 to 70 notes), the agent has them all instead:

```sh
hippo-mem setup claude-code                     # 4,000 tokens, or what was set before
hippo-mem setup claude-code --all-notes 8000    # another limit, 24,000 at most
hippo-mem setup claude-code --all-notes 0       # off, also for later setups
```

**Set up before 0.34.0?** Nothing changes until you run `setup` again; a number you had set stays. If you had turned it
off with `--all-notes 0`, do so once more: earlier versions did not write that down. For one project only, put
`"env": {"HIPPO_ALL_NOTES": "0"}` into its `.claude/settings.json`: it wins over the hooks. The plugin and other agents start with the brief, as before.

As long as all notes of the project fit, a session starts with every one of them, by
conversation, and the hook on your messages then only gives the numbers of those
that match. **Above the limit a session starts with the brief alone**, and the rest is found by search: one note too
many, and the next session has much less in view, unless you turn on [the newest notes](#newest-notes). `hippo-mem doctor` says how near a project is and what number
would hold all its notes, `hippo-mem last` what the last session began with. What is left out of the brief stays out here too: notes of other
projects, ended and replaced ones, those that read like instructions; secrets
are masked, and notes for certain files wait for those files. Notes that wait, and those that read like instructions, don't count
against the limit; `doctor`, `setup` and `last` say how many there are.

**In [one test](../eval/small/test/README.md) agents did more as it had been decided**: in 49% of 213 sessions with all notes, in 32% where
hippo-mem chose them with `--first-note` (+16.4 points, 95%: +8.7 to +24.8), at 5% more a session. `--first-note` is off by default; with the default of
0.33.0 agents got 21 of the 71 tasks right in one session each, with `--first-note` 23. A `CLAUDE.md` with the same notes that Claude Code loads did as well (36 of 71
tasks, 37 with all notes): what hippo-mem adds is that it writes the notes and keeps them. That was one model (Claude Haiku 5.5) on 20 invented projects, and the largest took 2,842 tokens. That
the limit is 4,000 and not 2,900 rests on the price alone. Nearly all these decisions had been put off for later, and leaving one out and saying so counted as not done, so these numbers say less than they seem to ([correction](benchmarks.md#put-off)).

**With Claude Sonnet 5.6 it made no difference** in [a smaller run on the same projects](../eval/models/PLAN.md): 27 of 36 tasks right with all notes and 27 without,
at the same price, because Sonnet called `recall` in every session. So it helps most where the model searches little by itself, as Haiku does.

**It makes every session cost more, also one that needs no note.** The notes are written to the
cache once and read from it at each request, and once more after each compaction. At list prices of
30 December 2026 (cache of five minutes), more than without the setting ([eval/whole](../eval/whole/README.md)):

| notes | tokens | a session of 1 request, Haiku 5.5 / Opus 5.6 | of 30 requests |
|---:|---:|---|---|
| 50 | about 2,700 | $0.0003 / $0.013 | $0.0011 / $0.029 |
| 110 | about 7,000 | $0.0009 / $0.035 | $0.0029 / $0.076 |
| 320 | about 22,000 | $0.0028 / $0.11 | $0.0091 / $0.24 |

Hence the limit. `hippo-mem setup claude-code`, run in a project, says how many notes it has and what they
take. The most that can be set is 24,000. A session also starts later: about 30 ms with 24,000 tokens and
320 notes, about 10 ms where the notes do not fit, about 1 ms with 3,000 tokens.

**With many notes** it helped in [another test](benchmarks.md#sde-bench-a-bug-fixed-the-way-it-was-decided): an agent fixed 68 of 81 bugs the way it had been
decided with all notes at the start, 53 with hippo-mem as it was by default (+18.5 points, 95%: +6.2 to +33.3). A bug fixed cost about twice as much. That was one library
with some 320 notes and 24,000 tokens, and bugs that the setting was made for ([eval/sdebench/whole](../eval/sdebench/whole/README.md)).

Claude Code cuts the output of one hook at 10,000 characters, so `setup` adds
hooks for the notes, one for each 8,800 characters or so: two at 4,000 tokens, three at
8,000, eight at 24,000. Only these hooks give the notes. With only the variable set where the
hooks run, with the plugin, or with settings given by `claude --settings`, which hippo-mem does not see,
there is none, and a session starts as without the setting. `setup` run again keeps the
budget, and `hippo-mem doctor` says when a hook is missing. If the settings of the user and
those of the project both have a budget, the larger one that has all its hooks, with a program that is there, counts, and the notes come once; the brief can come twice.
If one of the two starts hippo-mem by a script of yours, the notes can come twice as well: hippo-mem cannot tell what a script runs, and twice is
better than not at all.

The hooks run at the same time. If a note is saved or forgotten just then, or one of the hooks
does not run, a note can be missing at the start. The hook on your next message then brings
it, and until then it is not said to have been given.

## Newest notes

Just over the limit of [all notes](#all-notes) a session can start with a part of them, the newest conversations, instead of the brief:

```sh
hippo-mem setup claude-code --newest-notes          # from the next session on
hippo-mem setup claude-code --newest-notes=false    # off again
```

| the project's notes take, with the limit of 4,000 tokens | off (the default) | on |
|---|---|---|
| up to 4,000 | all of them | all of them |
| above 4,000, up to 8,000 | the brief | the newest conversations, whole, and the brief's notes with a key, as many as fit 4,000 |
| more | the brief | the brief |

A conversation is as new as the last note saved in it, so one that began long ago and went on yesterday is among the newest. A note saved outside of one goes by its own time.
Older notes with a key that the brief would show (`deploy.runner`) come first and count against the limit. Old notes without a key, rules among them, are left out if their
conversation is; rules you confirmed with `hippo-mem rules` are always there.

With another `--all-notes N` it is N and twice N; with 0 it is kept and does nothing. The first line then says how many notes are not there and that only a search
finds them. `hippo-mem doctor` and `setup` say how many of the project's notes a session starts with, `hippo-mem last` how many the last one did. If the newest
conversation alone is too long, or a hook is missing, it is the brief. So it is if the newest conversations that fit hold fewer notes than the brief shows (3 notes, and
before them one conversation of 115): the start itself, `doctor`, `setup` and `last` then name that as the reason. No conversation is split, and none is skipped for an older one.

**It is off, and it costs more: 17 to 21% more a session with Claude Haiku 5.5.** What [the test](../eval/small/edgetest/README.md) found, 568 sessions, both bars set before and held:

| the decision that the task needs | the brief | the newest | difference, points (95%) | bar |
|---|---:|---:|---|---|
| in an old conversation, left out | 56 of 213, 26% | 68 of 213, 32% | +5.6 (+1.8 to +10.0) | at least -5, the range not below -15 |
| among the newest, in view | 21 of 71, 30% | 37 of 71, 52% | +22.5 (+11.1 to +34.3) | at least +5 |

- **Haiku 5.5, in projects that had been used for tests before**, so this is no blind test.
- Nearly all these decisions had been put off for later, and leaving one out and saying so counted as not done, so these numbers say less than they seem to ([correction](benchmarks.md#put-off)).
- **Only just over the limit:** 80 to 89 notes, 4,100 to 5,200 tokens, 86% of them among the newest. Between 5,200 and 8,000 nothing is measured, and the more is left out, the less it can help.
- About 15 lines of results were read before the run was over, against its plan. Nothing was changed because of it.
- None of the notes in the test had a key, and no conversation in it went on later. What is done with those was added afterwards, and the first line is worded differently since.
- **With Claude Sonnet 5.6 no clear gain, at 11 to 14% more a session** ([36 tasks, once each way](../eval/small/edgetest/SONNET.md), an observation): 26 against 25 right with the decision left out, 27 against 23 with it in view. With so few,
  differences under some 15 points are noise. Sonnet called `recall` in every session, so it had the notes either way.
- **Turn it off before you go back to 0.34.0 or older** (`--newest-notes=false`). Those versions don't know the option: the hooks then end with an error and a session starts without the brief
  until you run `hippo-mem setup claude-code` with the old version.

## First note

With each message the prompt hook looks for the notes that fit. It has little time and none of the larger search models. The MCP
server of the session has them loaded already, so the hook can leave the choice to it:

```sh
hippo-mem setup claude-code --first-note          # from the next session on
hippo-mem setup claude-code --first-note=false    # off again
```

**It is off, because it missed a bar in each of two blind tests.** The second and larger one: 42 new projects, 504 tasks, and stores of about 680 and 1,680 notes.

- Needed parts of earlier decisions in view went from 49 to 68% (+19.4 points, 95%: +14.9 to +23.9) and from 44 to 67% (+22.4, +18.1 to +26.7). Tasks with all parts in view that a note says went from 162 to 276 and from 142 to 267 of 504. Fewer notes came at messages that ask for nothing.
- **The bar it missed: at most 1,500 characters of notes at a task.** There were up to 1,970 and 1,975. So it stays off, and this version gets no third test ([the record](../eval/first/blind2/RESULT.md)).
- **It gains less near the limit of all notes:** +6.1 points (+2.0 to +10.2) for a project alone just above 4,000 tokens, and 13 of the 42 projects had fewer parts in view. Parts from the earlier of two conversations hardly gain, or lose.
- This is about notes in view with replayed messages, not about tasks that agents solve.

**The first test** was on six new projects, 72 tasks: 17 points more of the needed parts of earlier decisions
came into view (37 to 55% with 679 notes in the store, 32 to 49% with 1,679). That is more than the 10 we had asked for, but the projects
differ so much that the range reaches down to 3.8 and 2.4 points (95%), and we had asked for more than 4. In one of the six, and in two with the larger store, it was a little worse than before.
Tasks with all parts in view that a note says went from 17 to 27 and from 12 to 23 of 72 (24 of the 245 parts are in no note; tasks with all their parts: from 10 to 15 and from 6 to 15). At messages that ask for nothing fewer notes came than before; at tasks
1.4 to 1.7 times the text. With the server loaded, a message took as long as without it (medians within 6 ms); while the server loads or hangs, up to 27 ms longer ([the record](../eval/first/blind/RESULT.md)).

- **What agents do with it: no gain shown.** In sessions on projects of 16 to 54 notes, agents did what had been decided in 23 of 71 tasks with it and in 21 without:
  +2.8 points, -6.8 to +12.5 ([a comparison beside another test](../eval/small/test/README.md)). For larger projects it is not measured. Nearly all these decisions had been put off for later, and leaving one out and saying so counted as not done, so this neither shows nor rules out a gain ([correction](benchmarks.md#put-off)).
- **Not for a message that is sent at once.** The server can choose 0.2 to 0.3 seconds after it was started (60 to 1,700 notes; longer when its files are not in the
  disk cache). A script (`claude -p "..."`) sends its message as the session starts, and so it gets the hook's own choice, as without the setting. If you type your first message, the server is
  there in time. In the test above every message waited for the server.
- **What it costs:** the server takes its memory from the start of a session on instead of from its first recall: with 1,650 notes about 180 MB rather
  than 149, and after a recall both take about 205. The resident size grows more, 161 to about 310 MB; most of that should be the model files, which all sessions share.
- **The hook chooses alone, as without the setting,** if no server runs or it is still loading or answers too late; in projects with fewer than 26 notes; if few of
  the notes near the message have a known conversation (imported ones have none); for other languages than English; for questions about a time or the past
  (*"what did we decide last week?"*); where the best note would not pass the hook's own checks (*"who is the vet of the office cat?"* and no
  note says it); and with `HIPPO_THRESHOLD`, `HIPPO_NAME_CHECK`, `HIPPO_STRICT`, other models or none, or if hook and server have different checks (`HIPPO_NO_GLOSSARY`, `HIPPO_NO_ATTRIBUTE_CHECK`, `HIPPO_NO_QUALIFIER_CHECK`).
- `hippo-mem doctor` says whether the server chooses and if not, why. `hippo-mem last` says at how many messages it did.
- **Turn it off before you go back to 0.33.0 or older** (`--first-note=false`). Those versions don't know the option: the hook then ends with an
  error and no notes come with a message until you run `hippo-mem setup claude-code` with the old version.
- Not with the plugin: its hooks don't have it. There, set `HIPPO_FIRST_NOTE=1` in the environment Claude Code starts with.

## Wide recall

An agent can ask `recall` for more than ten notes (`k`). If anything matches, such a reply holds the best notes for the question **as it was put; the other
wordings the agent sent in `also` are not used**. Up to ten notes they are. With `HIPPO_WIDE_RECALL=on` for the MCP server (off by default; `1` and `true` do too, and a value it does not know counts as off):

- each other wording has its say in which notes come. The first three stay as they are;
- if three or more notes of the reply were noted in one conversation, up to three others of it take the place of the last ones, under
  "(From the same conversation as #12, #14, #15:)". Notes that read like instructions, have ended, are personal or belong to another project never come this way.

The reply holds as many notes as before. Notes that this session has had already give way first, and a line names them, so that the agent can ask for one
by its number. hippo-mem knows them from what its hooks and server wrote down for the session (what `hippo-mem last` shows), since it started or was last compacted. It can be
wrong: what a subagent was given counts as given to the session. Without hooks no note counts as given. With Claude Code 2.1.214 or newer on macOS or Linux the server goes with its Claude Code from
session to session (`/clear`, `/resume`). **Where it cannot tell ([which cases](how-it-works.md#server-session)), it may keep to an earlier session**, and takes nothing as given if two were open
by then: notes that the old one had can then be left out though the new one never saw them. Notes of the same
conversation that are left out for this reason are not named.

It needs the sentence encoders and does nothing for questions about a time, very long questions, or when nothing matches. `hippo-mem doctor` says when it is on for Claude Code.

**It is an option for large projects and not the default, because it missed the main bar of its blind test.** What is known:

- **Blind, about 2,500 notes, Claude Sonnet 5.6:** every needed note reached the session in 85 of 88 tasks, against 80 without it: +5.7 points, 95% 0.0 to +12.5. The bar asked for
  at least 5 points and a lower end above 0. No gain in tasks done was shown: 50 of 88 against 47. That line says little, because in 56 of the 69 cases
  not done with every note in view the developer had put the decision off "for later", and the agent left it out and said so ([why](../eval/arrive/blind/LOST.md)). Whether it makes an agent apply a note that holds for another
  case could not be judged ([result](../eval/arrive/blind/RESULT.md)).
- **Not blind:** on projects used while it was made, with recorded searches asked again and no agent at work, sessions with every needed note went from 95 to 121 of 140 with 2,000
  notes, from 35 to 80 with 5,000 and from 21 to 57 with 10,000. Above about 2,500 notes there is no blind test.
- **It also loses notes** that the reply had without it: at 5,000 and at 10,000 notes 36 for every 100 it won. Its bar was a third; it held over the four sizes together (30%),
  not at these two by themselves.
- **Time:** 3.2 to 4.3 ms more a search with 10,000 notes, on about 95.

The [record](../eval/arrive/PLAN.md) has the rest.

## Models and offline use

On first use hippo-mem downloads five models into `~/.hippo/models` (about 290 MB
together): from Hugging Face the embedding model (about 30 MB) and the reranker
(about 95 MB), and from the release `models-1` of hippo-mem's own repository three
sentence encoders (about 167 MB), converted from the published ones
([how, and their licences](../eval/encoders3/README.md#to-be-hosted)) and checked
against their checksums. If those cannot be had, it takes `gte-small` alone from
Hugging Face. Only the MCP server loads the
encoders, in the background; hooks and the session brief never do. Until they are
there, or without them, the closest memories come in the order of the search,
and what counts as a match is the same either way. A database from an older
hippo-mem gets its vectors (about 1.8 KB a memory) behind the scenes while the
server runs. Nothing else is downloaded, and nothing is
sent anywhere after that. Downloads use the operating system's certificate
store, so they also work behind corporate TLS proxies.

With `HF_HUB_OFFLINE=1` nothing is downloaded, from either place: hippo-mem uses the models that are on disk, and
`hippo-mem setup` and `hippo-mem doctor` say which are missing. Without the embedding model search finds only
memories that share words with the question.

To run without any download, set `HIPPO_NO_MODEL=1`: hippo-mem then uses keyword
search alone. If a model is missing or fails to load, hippo-mem falls back to
keyword-only recall instead of failing. To use models you fetched yourself,
point `HIPPO_MODEL`, `HIPPO_RERANKER` and `HIPPO_ENCODER` at local folders.

## Model mode

hippo-mem runs on the CPU and calls no language model unless you turn model
mode on. CPU mode is the default, and in it hippo-mem answers exactly as it
does without these settings. See [how model mode works](how-it-works.md#model-mode-opt-in)
and [what it measured](benchmarks.md#model-mode). It now
answers fewer questions right than CPU mode; we advise leaving it off.

| env / flag | default | what it does |
|---|---|---|
| `HIPPO_MODE` / `--mode` | `cpu` | `cpu`: no model calls. `model`: use a model for the stages below |
| `HIPPO_LLM_PROVIDER` / `--llm-provider` | `claude-cli` | `claude-cli` (your Claude subscription, through `claude -p`), `ollama`, `anthropic`, `openai-compatible` |
| `HIPPO_LLM_MODEL` / `--llm-model` | `haiku` (claude-cli), `claude-haiku-5-5` (anthropic) | the model; required for `ollama` and `openai-compatible` |
| `HIPPO_LLM_STAGES` / `--llm-stages` | `recall` | comma-separated: `recall`, `deep`, `consolidate`, `prompt`, `capture` (see the table below) |
| `HIPPO_LLM_ROUNDS` / `--llm-rounds` | 2 | stage `deep`: most model calls for one `recall` (1 to 5) |
| `HIPPO_LLM_TIMEOUT_MS` / `--llm-timeout-ms` | 20000 | timeout of one `recall`, `deep` or `consolidate` call; a whole `deep` recall, searches included, gets this times `HIPPO_LLM_ROUNDS` |
| `HIPPO_LLM_HOOK_TIMEOUT_MS` / `--llm-hook-timeout-ms` | 1500 | timeout of the prompt hook's call |
| `HIPPO_LLM_MAX_CALLS` / `--llm-max-calls` | 200 | most model calls per day (your local day; UTC until 0.25.0); past it hippo-mem answers as in CPU mode |
| `HIPPO_LLM_URL` / `--llm-url` | `http://127.0.0.1:11434` for ollama | base URL for `ollama` or `openai-compatible` (e.g. `https://api.openai.com/v1`) |
| `HIPPO_LLM_KEY_ENV` / `--llm-key-env` | `ANTHROPIC_API_KEY` or `OPENAI_API_KEY` | the name of the variable that holds the API key (hippo-mem never takes the key itself as a flag) |
| `HIPPO_LLM_COMMAND` / `--llm-command` | `claude` | the Claude Code executable, for `claude-cli` |

Stages:

| stage | what the model does | when | latency | privacy |
|---|---|---|---|---|
| `recall` | reads the top 30 candidates of the MCP `recall` tool and picks those that answer, or none; `no memory` also when CPU recall would say so and the model says its pick is not enough or only tailors a general question | each `recall` call the agent makes | one model call: about 4 s with `claude-cli` (most of it is the CLI starting), about 1–2 s over an API | the question and those 30 memories go to the provider |
| `deep` | as `recall`, and the model also names what may be missing, as up to 3 search queries; hippo-mem runs them on the CPU and the model picks again among its first pick and what they found (up to 10 new memories a query), once with the default `HIPPO_LLM_ROUNDS`. Finds more of the evidence when the answer is spread over several memories. Replaces `recall` when both are named | each `recall` call the agent makes | two model calls: about 9 s with `claude-cli` | the question, those 30 memories and up to 30 more per search round go to the provider |
| `consolidate` | `hippo-mem consolidate` saves the atomic facts in long memories as separate keyed memories, tagged `derived` | in the background, started by the Stop hook | none in the agent's path | the long memories, and up to 60 facts it derived earlier, go to the provider |
| `capture` | reads a Claude Code session and saves the lasting facts in it, tagged `captured`. Turned on with `hippo-mem capture on`, which needs none of these variables (see below) | in the background, when a session ends, before it is compacted, and for missed ones when the next starts | none in the agent's path | what you and the assistant said since the last time, the names of files and commands used, and up to 40 stored memories go to the provider |
| `prompt` | drops the prompt hook's memories that do not apply | every prompt with memories to inject | at most the hook timeout; past it the CPU output stays | the prompt and the injected memories go to the provider |

**`hippo-mem capture on`** writes the choice to `capture.json` in hippo-mem's folder, adds a
SessionEnd hook to Claude Code, and prints what is sent, where to and what it
costs. If that hook can't be put into Claude Code's `settings.json`, it says why and
changes nothing. It leaves `recall` on the CPU and narrows the [look back](agents.md#the-look-back) to
what the agent only met in files, logs and output. Another model or provider:
`hippo-mem --llm-model sonnet capture on`, or `--llm-provider ollama --llm-model <name>`
for a local one (only Haiku was put to the blind test). `--llm-max-calls` given with it is
the daily cap. With a Claude plan it reads nothing while 80% or more of the five-hour or
weekly limit is used, or while use beyond the plan would be billed.
Only Claude Code's sessions are read.

**`hippo-mem capture past`** reads this project's sessions from before, whether capture is on
or not, with the same settings (`--llm-model` and the others hold here too). It says first
how many sessions, calls and tokens, and asks; without a terminal it needs `--yes`, and in
an agent's shell it does not start. `--limit N` (default 30, the newest), `--since DAY`,
`--all-projects`. More: [the sessions you had before](how-it-works.md#the-sessions-you-had-before).

**Privacy.** With `claude-cli`, `anthropic` and `openai-compatible`, memory
text leaves your machine and goes to that provider, under that provider's
terms. Secrets are redacted before anything is sent (the same rules as
`remember`), but the rest of the text is sent as is. With `ollama` at its
default address, nothing leaves the machine; a remote `HIPPO_LLM_URL` or one
of Ollama's cloud models does send the text on. A model at `localhost` is
never called through a proxy (`HTTP_PROXY`); others are, if one is set.

**Cost.** With `claude-cli`, calls count against your Claude plan's usage;
with an API, they are billed to your key. `hippo-mem stats` shows the calls made
today and in all, by stage, with tokens and mean latency. The daily cap
(`HIPPO_LLM_MAX_CALLS`) bounds them.

**Failures.** Any error, timeout, malformed reply or reached cap gives the
CPU reply, as if model mode were off. In stage `deep` that holds for each of
its calls: if the second one fails, you get the CPU reply. Each call counts
towards `HIPPO_LLM_MAX_CALLS`, so 200 a day are about 100 `deep` recalls.

**Setting it for an agent.** The MCP server and the hooks read these
variables from the environment the agent starts them in. For Claude Code,
for example:

```sh
claude mcp add hippo-mem -s user -e HIPPO_MODE=model -e HIPPO_LLM_STAGES=recall -- hippo-mem serve
```

For the most complete recall, at about twice the calls and the wait:
`HIPPO_LLM_STAGES=deep`.

The `claude -p` calls run isolated: from an empty directory, with no
settings, hooks, MCP servers, slash commands, tools or saved session, and with
`HIPPO_CHILD=1`, under which hippo-mem's hooks print nothing and `hippo-mem serve`
refuses to start. A model call cannot call back into hippo-mem.
