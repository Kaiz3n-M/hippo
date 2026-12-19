# Changelog

## 0.4.0

- **More agents:** `hippo setup codex`, `copilot`, `vscode` and `zed` register
  the MCP server (Codex's `config.toml` is edited in place, keeping comments).
- **Automatic memory beyond Claude Code:** `hippo setup codex` and `gemini`
  install hooks that recall on every prompt, keep what you state and brief at
  session start. `cursor` and `copilot` install a session-start brief and
  capture on each prompt (their prompt hooks cannot add context).
  `hippo hook --format gemini|cursor|copilot` speaks each agent's JSON.
- `hippo doctor` reports the setup of every agent installed on the machine.
- `--remove` deletes a config file it leaves empty (a backup is still kept).
- **`hippo tidy`:** finds near-duplicate memories ("We deploy to Fly.io" / "The
  shop deploys to Fly.io from main") and older values of one attribute ("User's
  editor is Helix" / "... is Neovim"), within a namespace and between a project
  and global memory. A dry run by default; `--apply` supersedes the others
  (nothing is deleted), `--undo` brings them back, `--all` covers every
  namespace. It proposes nothing on the 422 memories of our eval datasets and
  merges 1 of 90 look-alike different-fact pairs; it finds 30–70% of reworded
  duplicates and 62–85% of updates (see docs/benchmarks.md).
- **Tidy view in `hippo ui`:** the proposed groups, with a button to merge
  each one. The server only accepts a merge that tidy currently proposes.
- **Fix:** `remember` treated two memories with the same words in a different
  order as the same ("Alice reports to Bob" / "Bob reports to Alice", "prefers
  Vitest over Jest" / "Jest over Vitest") and dropped the second. Word order
  now counts.
- **Reranking about twice as fast, same results.** The cross-encoder packs the
  candidates instead of padding them to the longest (short memories with
  glossary hints vary a lot in length, so padding was about half the work),
  and fuses biases, GELU and layer norms into vectorised in-place loops.
  Logits match the old encoder to about 1e-5; `bench` tables are identical on
  both eval sets. Drops the candle-transformers dependency.
- **Name check (opt-in, `--name-check`):** when a name in the question ("Copilot", "AUR", "Spark"; not
  months, days or generic acronyms like "API" or "PR") matches no candidate
  memory, verbatim or by word vector, recall stays silent instead of returning
  the nearest topic. No answers lost on our datasets; silence on unanswerable
  questions rises a little (held-out 40% → 43%, dev 36% → 52%, original set
  near misses 14% → 16%, off-topic 93% → 97%); LoCoMo unchanged at 70%
  delivered; LongMemEval 92% → 91% delivered, so it is off by default.
  `--name-check` / `HIPPO_NAME_CHECK=1` turns it on.
- **Hooks rerank 20 candidates again:** with the faster encoder, recall on
  short facts takes about 40 ms instead of 85.
- `bench --sweep` also reports the shipped defaults on both halves, and its
  threshold trade-off uses the shipped defaults.

## 0.3.1

- **LoCoMo benchmark:** converter in `eval/locomo/`. hippo finds an evidence
  turn in the top 5 for 74% of answerable questions (BM25: 59%). Run as in the
  paper's Table 3, it gets 65.7 / 70.4 / 77.5 at k = 5 / 10 / 25 (share of
  evidence found) against DRAGON's 56.7 / 66.2 / 76.7.
- **Hooks rerank 10 candidates instead of 20,** about twice as fast for that
  step, with the same delivered answers on LongMemEval and the held-out set.
  `--rerank-top` / `HIPPO_RERANK_TOP` sets it anywhere.
- **Correction:** the 0.3.0 glossary made reranking short facts slower (about
  85 ms instead of 50), because the reranker reads the hints. Measured: they
  are what makes it work (category questions 25% with them, 15% without), so
  they stay; the README's latency figures are updated.
- `bench` prints ranking per question kind, including `@25` and the share of
  evidence found.

## 0.3.0

- **`hippo ui`:** a local page to browse, search, edit and delete memories. A
  search shows what the agent would get and the closest candidates with their
  scores against the threshold. Loopback only, with a per-run key.
- **Developer-tool glossary:** about 870 tools in 119 categories, so "which
  package manager should I use?" finds "User prefers pnpm over npm". On a
  held-out set written blind, category questions answered go from 11% to 25%
  and delivered answers from 54% to 61%, with off-topic silence unchanged.
  Existing memories are re-embedded once on first load. `--no-glossary` turns
  it off.
- **Benchmarks search like the agent does:** project plus global memory.
- Two new evaluation sets of developer memories: `eval/dev_dataset.json` and
  `eval/heldout_dataset.json`.

## 0.2.1

- **Faster hooks.** Recall abstains without running the reranker when the first
  stage can't clear the threshold. The cut-off was picked on the dev half and
  changes no held-out result: 80% delivered on our dataset, 92% on
  LongMemEval. The prompt hook loads the reranker only when it can matter, so
  unrelated prompts take ~45 ms instead of ~85 ms.
- **`hippo list | head` and other pipes** exit quietly instead of panicking.
- **LongMemEval_M** (sample of 83 questions, ~2,400 messages of history each):
  92% delivered, in ~210 tokens against ~162,000 to paste the history.
- README: an animated demo of the Claude Code hooks.

## 0.2.0

Automatic memory, and fewer reasons to reach for anything else.

- **Automatic memory in Claude Code.** `hippo setup claude-code` registers the
  MCP server and two hooks. On every prompt hippo recalls what applies, and
  stays silent when nothing does. It keeps durable statements you make ("I
  prefer pnpm", "we deploy to Fly.io", "remember that…"), using rules
  rather than an LLM. At session start it adds a short brief. The rules were
  checked against 2,625 real prompts: precision first.
- **`hippo setup` for Claude Desktop, Cursor and Gemini CLI** as well.
- **Project and global memory.** Each git repository gets its own namespace
  automatically, and facts about you are shared by every project. `recall`
  searches both.
- **Time-aware recall.** "What did we decide last week?" lists what was saved
  then. Questions with a topic are answered by the topic, with the window used
  only to order results. This was measured on LongMemEval's dated questions.
- **Export, import and migration.** `hippo export` and `hippo import` use JSON
  Lines. `import` also reads the reference MCP memory server's `memory.jsonl`.
- **MCP over HTTP.** `hippo serve --http ADDR`, loopback by default. A bearer
  token is required on any other address.
- **One-line installer** with checksum verification, an Intel macOS build that
  works again, and a new Linux ARM build.
- **`hippo doctor`** checks the install end to end.
- **Faster and sturdier.** The first `serve` answers the MCP handshake at once
  and downloads models in the background. A running server sees writes from the
  CLI and hooks. Commands that never search don't load models.
- **Safe concurrent writes.** The server, hooks and CLI can write to the same
  database at once. Tested with 120 parallel writers, with no lost writes.
- Fixed a flaky test whose data sat exactly on the near-duplicate cutoff.

## 0.1.0

First release: MCP server with remember, recall, forget and list; hybrid
lexical and semantic search with a cross-encoder reranker; calibrated
abstention; keyed supersession; benchmark on our dataset and LongMemEval.
