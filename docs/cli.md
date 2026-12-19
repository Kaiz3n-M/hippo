# Command line

[Back to the README](../README.md)

The same binary is the MCP server, the hook runner and a CLI. Run
`hippo <command> --help` for every option.

| command | what it does |
|---|---|
| `hippo serve` | run the MCP server on stdio (what agents start), or over HTTP with `--http` |
| `hippo remember "<text>"` | store a memory (`--key` for a keyed fact, `--global` for a fact about you) |
| `hippo recall "<question>"` | search, as the agent would; `--scores` shows scores, `--explain` every score part with no threshold |
| `hippo list` | most recent memories of this project (`-n global` for yours) |
| `hippo forget <id>` | delete a memory |
| `hippo tidy` | propose merging near-duplicates and old values (a dry run unless `--apply`) |
| `hippo stats` | counts per namespace |
| `hippo doctor` | check the database, models, project detection and each agent's setup |
| `hippo ui` | browse, search, edit and delete memories in a local web page |
| `hippo export` / `hippo import` | JSON Lines backup and restore |
| `hippo setup <agent>` | connect an agent (see [agents.md](agents.md)) |
| `hippo hook <event>` | run as an agent hook (installed by `setup`) |
| `hippo bench` | evaluate retrieval on a labelled dataset (see [benchmarks.md](benchmarks.md)) |

```sh
hippo remember "The atlas API listens on port 8080"
hippo recall "which port does atlas use" --scores
hippo recall "which port does atlas use" --explain
hippo -n global list
```

## MCP tools

| tool | what it does | reply |
|---|---|---|
| `remember(text, key?, replaces?, tags?, scope?, namespace?)` | Stores a fact in this project, or with `scope: "global"` in the user's global memory. A known `key` replaces the old value. Exact restatements are not stored twice. | `saved #42`, plus any near-duplicate memories so the agent can replace one |
| `recall(query, k?, budget?, namespace?)` | Up to `k` relevant memories from this project and global memory, within an approximate token budget | one line per memory, or `no memory` |
| `forget(id? \| key?, namespace?)` | Deletes a memory, or a key with its history | `forgot #42` |
| `list(limit?, key_prefix?, namespace?)` | Most recent memories | one line per memory |

## Backup, move, migrate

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

## Sharing one server over HTTP

By default each agent starts its own `hippo serve` over stdio. To let several
agents, or another machine, share one process:

```sh
hippo serve --http 127.0.0.1:7878                         # local only
HIPPO_TOKEN=$(openssl rand -hex 24) hippo serve --http 0.0.0.0:7878
```

Point clients at `http://host:7878/mcp`. Without `HIPPO_TOKEN`, hippo only
accepts loopback connections. On any other address it refuses to start without
a token, and clients must then send `Authorization: Bearer <token>`. The
server speaks plain HTTP; put it behind TLS if it leaves your machine.

## The memory viewer

```sh
hippo ui --open
```

A local page lists each project's memories and your global ones, and lets you
edit or delete them. Type a question the way your agent would: the page shows
exactly what the agent would get back, and the closest candidates with their
scores against the threshold, so you can see why hippo answered or stayed
silent. A Tidy view lists what [`hippo tidy`](#tidy) proposes, with a button to
merge each group; the server only accepts a merge that tidy currently proposes.

<p align="center"><img src="../assets/ui.png" alt="hippo ui: a question, the memory the agent gets, and the closest candidates with score bars" width="760"></p>

It listens on `127.0.0.1` only. Each run prints a link with a random key after
the `#`, and every request must carry that key, so other websites open in your
browser can't read or change your memories.

## Tidy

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
- Tidy matches words, not meaning: rewordings that change most of the words
  are not found.

How often it finds duplicates and how rarely it merges different facts is in
[benchmarks.md](benchmarks.md#tidy).
