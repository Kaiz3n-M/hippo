# hippo-mem

Local long-term memory for AI agents, served over MCP. CPU only, no LLM calls.
This package runs the released binary of
[hippo-mem](https://github.com/Kaiz3n-M/hippo-mem); the documentation is there.

```sh
npx hippo-mem setup     # connects your agent; asks first
npx hippo-mem --help
```

## What it downloads

On first use it fetches the file of its own version from the project's GitHub
release and checks it against the SHA-256 that is part of this package. There
is no install script. The binary is kept in `~/.hippo/npm`; `setup` copies it
to `~/.hippo/npm/bin`, which is the path your agent's settings then name. After
an update, run `npx hippo-mem@latest setup` again. hippo-mem itself downloads
its models on first use, as with every other way of installing it.

If your MCP client runs `npx hippo-mem serve` itself, run `npx hippo-mem --version`
once before, so that the client does not wait for the download.

- `HIPPO_NPM_DIR`: another folder than `~/.hippo/npm`.
- `HIPPO_NPM_BASE_URL`: a mirror of the release downloads (`https:` or `file:`).
- Behind a proxy, Node 22.21 or 24 and newer use it with `NODE_USE_ENV_PROXY=1`.

A kept program that a full disk or a crash has left empty or cut off is fetched again.

To remove it: `npx hippo-mem uninstall`, then delete `~/.hippo/npm`.

## Platforms

macOS (Apple silicon and Intel), Linux with glibc 2.35 or newer (x64 and arm64;
Ubuntu 22.04, Debian 12 and later) and Windows x64. Elsewhere, build it: `cargo install --locked hippo-mem`.
