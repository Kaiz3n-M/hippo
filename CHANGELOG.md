# Changelog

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
