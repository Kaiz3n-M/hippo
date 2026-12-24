# Configuration

[Back to the README](../README.md)

Every setting is an environment variable, and most also have a command-line
flag. Flags win over variables.

| env / flag | default | what it does |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | the SQLite file that holds every memory |
| `HIPPO_HOME` | `~/.hippo` | where models are downloaded, and where the default database lives |
| `HIPPO_NAMESPACE` / `-n` | `auto` | project namespace. `auto` is the enclosing git repository ([which one](how-it-works.md#which-project-a-folder-is)), or `default` outside one. Recall also searches `global` |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec embedding model: a Hugging Face repo id or a local folder |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder: a Hugging Face repo id or a local folder |
| `HIPPO_NO_RERANK=1` / `--no-rerank` | off | skip the reranker: recall in well under a millisecond instead of tens of milliseconds, fewer answers and weaker abstention (see [benchmarks](benchmarks.md#results-on-our-dataset)) |
| `HIPPO_RERANK_TOP` / `--rerank-top` | 20 | how many candidates the reranker scores. 10 is faster; it lost about 1 point of delivered answers on LoCoMo and none on LongMemEval |
| `HIPPO_STRICT=1` / `--strict` | off | `recall` answers an agent only with what passes the threshold, else "no memory", instead of adding the closest memories |
| `HIPPO_ENCODER` / `--encoder` | `thenlper/gte-small` | what orders the closest memories `recall` adds: by default this model with `mdbr-leaf-mt` and `all-mpnet-base-v2`, or alone a local folder with a BERT encoder of the same shape |
| `HIPPO_NO_ENCODER=1` / `--no-encoder` | off | don't download or load the sentence encoders: the closest memories come in the order of the search |
| `HIPPO_NO_MODEL=1` / `--no-model` | off | keyword search only: no downloads, no models loaded |
| `HIPPO_THRESHOLD` / `--threshold` | per scorer (-5.6 for the default) | the abstention threshold: lower answers more, higher stays silent more. See the [trade-off table](benchmarks.md#the-threshold-is-a-trade-off) |
| `HIPPO_TOKEN` / `serve --token` | none | bearer token for `serve --http`; required on any address other than loopback |
| `HIPPO_NO_GLOSSARY=1` / `--no-glossary` | off | don't add developer-tool and value hints to what is indexed (see [the glossary](how-it-works.md#the-glossary) and [value hints](how-it-works.md#value-hints)) |
| `HIPPO_NAME_CHECK=1` / `--name-check` | off | stay silent when the question names something no candidate memory mentions (see [the name check](how-it-works.md#the-name-check)) |
| `HIPPO_NO_ATTRIBUTE_CHECK=1` / `--no-attribute-check` | off | answer even when the question asks for an attribute ("who is Miso's vet?", "which Terraform version?") that the best match neither names nor holds a value of (see [the attribute check](how-it-works.md#the-attribute-check)) |
| `HIPPO_STOP_MISTAKES=1` / `--stop-mistakes` | off | Claude Code: stop a command or an edit that a memory's `avoid` describes, once per session, and ask about mistakes when the agent stops. Off, `remember` does not offer `avoid` and nothing is stopped. It has to be set for the hooks and for the MCP server (see [known mistakes](how-it-works.md#known-mistakes)) |
| `HIPPO_NO_MANIFEST=1` | off | don't read the repository's manifests into stack facts at session start or in `hippo scan`; the facts already stored for the project are removed the next time either runs (see [project facts from manifests](how-it-works.md#project-facts-from-manifests)) |
| `HIPPO_NO_QUALIFIER_CHECK=1` / `--no-qualifier-check` | off | answer even when the best match holds what the question asks for, but for another qualifier ("Release owner for the payments service" for "who is the release owner for the search service?", "Staging listens on 8443" for "what port does production use?"; see [the qualifier check](how-it-works.md#the-qualifier-check)) |

Agent config locations that `hippo setup` honours: `CODEX_HOME` (Codex),
`COPILOT_HOME` (Copilot CLI) and `XDG_CONFIG_HOME` (Zed); on Windows also
`USERPROFILE` (home) and `APPDATA` (VS Code, Zed, Claude Desktop). See
[agents.md](agents.md).

## Models and offline use

On first use hippo downloads five models into `~/.hippo/models` (about 290 MB
together): from Hugging Face the embedding model (about 30 MB) and the reranker
(about 95 MB), and from the release `models-1` of hippo's own repository three
sentence encoders (about 167 MB), converted from the published ones
([how, and their licences](../eval/encoders3/README.md#to-be-hosted)) and checked
against their checksums. If those cannot be had, it takes `gte-small` alone from
Hugging Face. Only the MCP server loads the
encoders, in the background; hooks and the session brief never do. Until they are
there, or without them, the closest memories come in the order of the search,
and what counts as a match is the same either way. A database from an older
hippo gets its vectors (about 1.8 KB a memory) behind the scenes while the
server runs. Nothing else is downloaded, and nothing is
sent anywhere after that. Downloads use the operating system's certificate
store, so they also work behind corporate TLS proxies.

To run without any download, set `HIPPO_NO_MODEL=1`: hippo then uses keyword
search alone. If a model is missing or fails to load, hippo falls back to
keyword-only recall instead of failing. To use models you fetched yourself,
point `HIPPO_MODEL`, `HIPPO_RERANKER` and `HIPPO_ENCODER` at local folders.

## Model mode

hippo runs on the CPU and calls no language model unless you turn model
mode on. CPU mode is the default, and in it hippo answers exactly as it
does without these settings. See [how model mode works](how-it-works.md#model-mode-opt-in)
and [what it measured](benchmarks.md#model-mode).

| env / flag | default | what it does |
|---|---|---|
| `HIPPO_MODE` / `--mode` | `cpu` | `cpu`: no model calls. `model`: use a model for the stages below |
| `HIPPO_LLM_PROVIDER` / `--llm-provider` | `claude-cli` | `claude-cli` (your Claude subscription, through `claude -p`), `ollama`, `anthropic`, `openai-compatible` |
| `HIPPO_LLM_MODEL` / `--llm-model` | `haiku` (claude-cli), `claude-haiku-5-5` (anthropic) | the model; required for `ollama` and `openai-compatible` |
| `HIPPO_LLM_STAGES` / `--llm-stages` | `recall` | comma-separated: `recall`, `deep`, `consolidate`, `prompt`, `passing` (see the table below) |
| `HIPPO_LLM_ROUNDS` / `--llm-rounds` | 2 | stage `deep`: most model calls for one `recall` (1 to 5) |
| `HIPPO_LLM_TIMEOUT_MS` / `--llm-timeout-ms` | 20000 | timeout of one `recall`, `deep` or `consolidate` call; a whole `deep` recall, searches included, gets this times `HIPPO_LLM_ROUNDS` |
| `HIPPO_LLM_HOOK_TIMEOUT_MS` / `--llm-hook-timeout-ms` | 1500 | timeout of the prompt hook's call |
| `HIPPO_LLM_MAX_CALLS` / `--llm-max-calls` | 200 | most model calls per day (UTC); past it hippo answers as in CPU mode |
| `HIPPO_LLM_URL` / `--llm-url` | `http://127.0.0.1:11434` for ollama | base URL for `ollama` or `openai-compatible` (e.g. `https://api.openai.com/v1`) |
| `HIPPO_LLM_KEY_ENV` / `--llm-key-env` | `ANTHROPIC_API_KEY` or `OPENAI_API_KEY` | the name of the variable that holds the API key (hippo never takes the key itself as a flag) |
| `HIPPO_LLM_COMMAND` / `--llm-command` | `claude` | the Claude Code executable, for `claude-cli` |

Stages:

| stage | what the model does | when | latency | privacy |
|---|---|---|---|---|
| `recall` | reads the top 30 candidates of the MCP `recall` tool and picks those that answer, or none; `no memory` also when CPU recall would say so and the model says its pick is not enough or only tailors a general question | each `recall` call the agent makes | one model call: about 4 s with `claude-cli` (most of it is the CLI starting), about 1–2 s over an API | the question and those 30 memories go to the provider |
| `deep` | as `recall`, and the model also names what may be missing, as up to 3 search queries; hippo runs them on the CPU and the model picks again among its first pick and what they found (up to 10 new memories a query), once with the default `HIPPO_LLM_ROUNDS`. Finds more of the evidence when the answer is spread over several memories. Replaces `recall` when both are named | each `recall` call the agent makes | two model calls: about 9 s with `claude-cli` | the question, those 30 memories and up to 30 more per search round go to the provider |
| `consolidate` | `hippo consolidate` saves the atomic facts in long memories as separate keyed memories, tagged `derived` | in the background, started by the Stop hook | none in the agent's path | the long memories, and up to 60 facts it derived earlier, go to the provider |
| `prompt` | drops the prompt hook's memories that do not apply | every prompt with memories to inject | at most the hook timeout; past it the CPU output stays | the prompt and the injected memories go to the provider |
| `passing` | reads what you typed in a session and saves the lasting things you mentioned in passing and nobody stored; see [below](#things-said-in-passing) | once, when a session has ended | none: it runs in the background, 4 s or so | your messages of that session and up to 30 of the closest memories go to the provider |

**Privacy.** With `claude-cli`, `anthropic` and `openai-compatible`, memory
text leaves your machine and goes to that provider, under that provider's
terms. Secrets are redacted before anything is sent (the same rules as
`remember`), but the rest of the text is sent as is. With `ollama` at its
default address, nothing leaves the machine; a remote `HIPPO_LLM_URL` or one
of Ollama's cloud models does send the text on. A model at `localhost` is
never called through a proxy (`HTTP_PROXY`); others are, if one is set.

**Cost.** With `claude-cli`, calls count against your Claude plan's usage;
with an API, they are billed to your key. `hippo stats` shows the calls made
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
claude mcp add hippo -s user -e HIPPO_MODE=model -e HIPPO_LLM_STAGES=recall -- hippo serve
```

For the most complete recall, at about twice the calls and the wait:
`HIPPO_LLM_STAGES=deep`.

### Things said in passing

"Fix the date in the report, and keep it narrow, my husband reads it on his
phone": the agent fixes the date, and the phone is seldom saved. With stage
`passing`, a small model reads your messages once the session has ended and
saves what will still hold in later sessions. It is off unless you name it.

**On.** The hooks do the work, so they must see the settings: put them in the
environment Claude Code itself runs in (those of `claude mcp add -e` reach
only the server). In `~/.claude/settings.json`:

```json
{ "env": { "HIPPO_MODE": "model", "HIPPO_LLM_STAGES": "recall,passing" } }
```

With `HIPPO_LLM_STAGES` set to `passing` alone, `recall` stays on the CPU. If you
set hippo up before this stage existed, run `hippo setup claude` once more: it
adds the SessionEnd hook.

**Off.** Take `passing` out of `HIPPO_LLM_STAGES`. What it saved stays, tagged
`in-passing` and with the source `passing`; `hippo list` shows it, `hippo forget <id>` deletes it.

**What is sent.** The messages you typed since the last reading, secrets masked:
at most 1,500 characters of each and 12,000 in all, the latest kept. Text you
pasted into a message is part of it. With them go up to 30 memories: those saved in the
session and the closest to your messages, so that nothing is saved twice. The
agent's replies, its tool calls and your files are not sent. hippo keeps
no copy of the messages; it reads them from Claude Code's own transcript.

**What it costs.** One call a session, about 2,000 tokens in and out (at most
some 5,000 for a very long one), counted by `hippo stats` and by the daily cap.
A session of fewer than 8 words is not read. Each `claude -p` you or a script
run is a session too and costs a call.

**When it runs.** The SessionEnd hook starts it and returns within 0.1 s, on
`/exit`, ctrl-d, a closed terminal and the end of `claude -p`. A session
that was killed is read when a later session starts, once it has been idle for
15 minutes. It reads Claude Code's transcripts only; other agents' sessions
are not read. Nor is anything typed before you turned the stage on.

The `claude -p` calls run isolated: from an empty directory, with no
settings, hooks, MCP servers, slash commands, tools or saved session, and with
`HIPPO_CHILD=1`, under which hippo's hooks print nothing and `hippo serve`
refuses to start. A model call cannot call back into hippo.
