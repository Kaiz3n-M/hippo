# Configuration

[Back to the README](../README.md)

Every setting is an environment variable, and most also have a command-line
flag. Flags win over variables.

| env / flag | default | what it does |
|---|---|---|
| `HIPPO_DB` / `--db` | `~/.hippo/memory.db` | the SQLite file that holds every memory |
| `HIPPO_HOME` | `~/.hippo` | where models are downloaded, and where the default database lives |
| `HIPPO_NAMESPACE` / `-n` | `auto` | project namespace. `auto` uses the name of the enclosing git repository, or `default` outside one. Recall also searches `global` |
| `HIPPO_MODEL` / `--model` | `minishlab/potion-base-8M` | Model2Vec embedding model: a Hugging Face repo id or a local folder |
| `HIPPO_RERANKER` / `--reranker` | `cross-encoder/ms-marco-MiniLM-L6-v2` | BERT cross-encoder: a Hugging Face repo id or a local folder |
| `HIPPO_NO_RERANK=1` / `--no-rerank` | off | skip the reranker: recall in well under a millisecond instead of tens of milliseconds, fewer answers and weaker abstention (see [benchmarks](benchmarks.md#results-on-our-dataset)) |
| `HIPPO_RERANK_TOP` / `--rerank-top` | 20 | how many candidates the reranker scores. 10 is faster; it lost about 1 point of delivered answers on LoCoMo and none on LongMemEval |
| `HIPPO_NO_MODEL=1` / `--no-model` | off | keyword search only: no downloads, no models loaded |
| `HIPPO_THRESHOLD` / `--threshold` | per scorer (-5.6 for the default) | the abstention threshold: lower answers more, higher stays silent more. See the [trade-off table](benchmarks.md#the-threshold-is-a-trade-off) |
| `HIPPO_TOKEN` / `serve --token` | none | bearer token for `serve --http`; required on any address other than loopback |
| `HIPPO_NO_GLOSSARY=1` / `--no-glossary` | off | don't add developer-tool and value hints to what is indexed (see [the glossary](how-it-works.md#the-glossary) and [value hints](how-it-works.md#value-hints)) |
| `HIPPO_NAME_CHECK=1` / `--name-check` | off | stay silent when the question names something no candidate memory mentions (see [the name check](how-it-works.md#the-name-check)) |
| `HIPPO_NO_ATTRIBUTE_CHECK=1` / `--no-attribute-check` | off | answer even when the question asks for an attribute ("who is Miso's vet?", "which Terraform version?") that the best match neither names nor holds a value of (see [the attribute check](how-it-works.md#the-attribute-check)) |
| `HIPPO_NO_MANIFEST=1` | off | don't read the repository's manifests into stack facts at session start or in `hippo scan`; the facts already stored for the project are removed the next time either runs (see [project facts from manifests](how-it-works.md#project-facts-from-manifests)) |
| `HIPPO_NO_QUALIFIER_CHECK=1` / `--no-qualifier-check` | off | answer even when the best match holds what the question asks for, but for another qualifier ("Release owner for the payments service" for "who is the release owner for the search service?", "Staging listens on 8443" for "what port does production use?"; see [the qualifier check](how-it-works.md#the-qualifier-check)) |

Agent config locations that `hippo setup` honours: `CODEX_HOME` (Codex),
`COPILOT_HOME` (Copilot CLI) and `XDG_CONFIG_HOME` (Zed); on Windows also
`USERPROFILE` (home) and `APPDATA` (VS Code, Zed, Claude Desktop). See
[agents.md](agents.md).

## Models and offline use

On first use hippo downloads two models from Hugging Face into
`~/.hippo/models` (about 125 MB together): the embedding model (about 30 MB)
and the reranker (about 95 MB). Nothing else is downloaded, and nothing is
sent anywhere after that. Downloads use the operating system's certificate
store, so they also work behind corporate TLS proxies.

To run without any download, set `HIPPO_NO_MODEL=1`: hippo then uses keyword
search alone. If a model is missing or fails to load, hippo falls back to
keyword-only recall instead of failing. To use models you fetched yourself,
point `HIPPO_MODEL` and `HIPPO_RERANKER` at local folders.
