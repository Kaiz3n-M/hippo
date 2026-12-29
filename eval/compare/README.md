# Head-to-head with other local memory servers

Results and method: [docs/comparison.md](../../docs/comparison.md).

Every system gets the same memories, one call per memory through its own API
or MCP tools, and the same questions; its top k is scored with hippo bench's
metrics, and on LongMemEval it becomes the reader's context in
[eval/qa](../qa/README.md), with the same reader, judge and prompts as hippo.

| file | what it does |
|---|---|
| `subset.py` | writes the question subsets as hippo bench datasets |
| `run.py` | ingests a dataset into one system, one store per namespace, and records each query's ranking, latency, disk and peak RAM |
| `adapters/*.py` | one per system: `claude_mem`, `agentmemory`, `mcp_memory_service`, `basic_memory`, `server_memory`, `ai_memory`, `hippo_memory` (another project that also installs a `hippo` command) |
| `score.py` | retrieval and abstention metrics, the threshold sweep, and QA contexts (`dump`) |
| `summarize.py` | all tables from a directory of runs |

hippo-mem's own retrieval rows were run again for 0.28.1 and the 0.29.0
candidate: [RERUN.md](RERUN.md).

Stdlib only, except that the `mcp_memory_service` and `basic_memory`
adapters must run under the Python that has those packages installed.

## Isolation

Install each system in its own scratch directory, with `HOME`, the XDG
directories and the package caches pointed inside it, so nothing reads or
writes your real configuration, and nothing is registered with any agent.
None of them is installed with its own installer (those configure agents):

```sh
export SCRATCH=/tmp/memcompare            # anywhere disposable
isolate() {                               # isolate <name>: a home of its own
  export D=$SCRATCH/$1 HOME=$SCRATCH/$1/home
  export XDG_CONFIG_HOME=$HOME/.config XDG_CACHE_HOME=$HOME/.cache XDG_DATA_HOME=$HOME/.local/share XDG_STATE_HOME=$HOME/.local/state
  export UV_CACHE_DIR=$HOME/.cache/uv npm_config_cache=$HOME/.cache/npm HF_HOME=$HOME/.cache/hf
  mkdir -p $HOME
}
```

The two Python packages need a Python that can load SQLite extensions (a
uv-managed one does; some pyenv and system builds do not, and then
mcp-memory-service refuses to start and basic-memory silently turns semantic
search off).

```sh
(isolate mcp-memory-service; cd $D && uv venv --managed-python -p 3.12 .venv && uv pip install -p .venv/bin/python "mcp-memory-service[sqlite]==13.6.0")
(isolate basic-memory;       cd $D && uv venv --managed-python -p 3.12 .venv && uv pip install -p .venv/bin/python "basic-memory==1.1.0")
(isolate server-memory; cd $D && npm init -y && npm install --ignore-scripts @modelcontextprotocol/server-memory@2026.8.31)
(isolate claude-mem;    cd $D && npm init -y && npm install --ignore-scripts claude-mem@17.13.0)
(isolate agentmemory;   cd $D && npm init -y && npm install --ignore-scripts @agentmemory/agentmemory@0.9.34)
```

**agentmemory** runs on the iii engine and two iii workers, which its CLI
downloads on first start. Fetch them yourself, and check the engine against
the SHA-256 its CLI pins (`III_RELEASE_SHA256` in `dist/cli.mjs`) before
unpacking it:

```sh
isolate agentmemory; mkdir -p $D/iii $D/workers
curl -fsSLo $D/iii.tgz https://github.com/iii-hq/iii/releases/download/iii/v0.25.1/iii-aarch64-apple-darwin.tar.gz
shasum -a 256 $D/iii.tgz      # compare with the pin in dist/cli.mjs
tar -xzf $D/iii.tgz -C $D/iii
for w in state/0.22.22 http/0.22.8; do
  curl -fsSLo $D/w.tgz https://api.workers.iii.dev/download/$w/aarch64-apple-darwin && shasum -a 256 $D/w.tgz && tar -xzf $D/w.tgz -C $D/workers
done
```

Every `remember` holds one global lock and compares the new memory with the
memories already stored, so writes slow down as a store grows. The adapter
therefore starts a fresh daemon per store (`--opt spawn=1`), as agentmemory's
own evaluation sandbox does (`eval/runner/sandbox.ts`), with that sandbox's
environment (no LLM provider, no compression, consolidation or graph
extraction) plus `EMBEDDING_PROVIDER=local` for its on-device semantic
recall, and stops it after the store's questions.

**claude-mem**'s worker (needs Bun). Its embedding process runs at nice 10
and pauses between batches by default; the two variables below only change
throughput, which matters on a busy machine:

```sh
isolate claude-mem; CLAUDE_MEM_DATA_DIR=$D/data CLAUDE_MEM_WORKER_PORT=13777 CLAUDE_CONFIG_DIR=$HOME/.claude \
  CLAUDE_MEM_EMBEDDING_PROCESS_NICE=0 CLAUDE_MEM_EMBEDDING_BACKFILL_PAUSE_RATIO=0 \
  bun $D/node_modules/claude-mem/plugin/scripts/worker-service.cjs start    # ... stop
```

**ai-memory** is one binary. Take the release archive and check it against the
published checksum; do not run `install.sh` or `ai-memory setup`, which install
a service and wire your agents. Start the server with an empty environment, so
that it sees no API key:

```sh
isolate ai-memory; R=https://github.com/akitaonrails/ai-memory/releases/download/v3.7.8; cd $D
curl -fsSLO $R/ai-memory-macos-aarch64.tar.gz && curl -fsSL $R/ai-memory-macos-aarch64.tar.gz.sha256 | shasum -a 256 -c -
mkdir -p bin && tar -xzf ai-memory-macos-aarch64.tar.gz -C bin
aim() { env -i PATH=/usr/bin:/bin HOME=$HOME CLAUDE_CONFIG_DIR=$HOME/.claude RUST_LOG=warn "$@" \
  $D/bin/ai-memory serve --transport http --bind 127.0.0.1:18761 --data-dir $D/data; }
aim env &       # first start: downloads all-MiniLM-L6-v2 in the background. Stop it once
                # $D/data/models/all-MiniLM-L6-v2 has three files, and start it again: vectors are on from then
aim env AI_MEMORY_RERANKER=local &            # the same store with the local reranker (250 MB, once)
aim env AI_MEMORY_EMBEDDING_PROVIDER=none &   # the same store without vectors
```

Every page write is a git commit that walks the wiki, so writes slow down as
the store grows (0.4 s each in the first LoCoMo chat, 1.6 s in the sixth).
`--opt batch=50` writes with its batch tool, one commit per 50 pages. The
rankings were identical on ours (368 questions) and on the first six LoCoMo
chats (1,147), so LoCoMo and LongMemEval used it; LongMemEval also used a fresh
server per question.

**hippo-memory** has no install script, but `hippo init` edits agent configs
and adds a crontab line, and `crontab` ignores `HOME`: the adapter passes
`--no-hooks --no-schedule --no-learn`. Its embedder is the one `hippo init`
would install, at the version it pins. Keep its `hippo` off your real `PATH`
(see [both installed](../../docs/comparison.md#if-both-are-installed)):

```sh
isolate hippo-memory; npm install -g --prefix $D/npm --ignore-scripts hippo-memory@3.31.0 @huggingface/transformers@4.3.2
```

## Run

```sh
cd eval/compare
# LongMemEval, every turn indexed (convert.py --granularity turn): the 50 questions
# run_qa.py --questions pilot:50 picks, with their haystacks
python3 subset.py qa longmemeval_s_cleaned.json lme_turn.json lme_turn_qa50.json --n 50
# LoCoMo: eval/locomo/convert.py > locomo.json

AM="--opt spawn=1 --opt cli=$SCRATCH/agentmemory/node_modules/@agentmemory/agentmemory/dist/cli.mjs \
    --opt iii=$SCRATCH/agentmemory/iii/iii --opt workers=$SCRATCH/agentmemory/workers --opt root=$SCRATCH/am-stores"
python3 run.py --system agentmemory $AM --data ../dataset.json --out runs/agentmemory.dataset.jsonl
python3 run.py --system claude_mem --data ../dataset.json --out runs/claude_mem.dataset.jsonl
MCP_MEMORY_ONNX_PROVIDERS=CPUExecutionProvider $SCRATCH/mcp-memory-service/.venv/bin/python run.py \
    --system mcp_memory_service --opt dir=$SCRATCH/mms-stores --data ../dataset.json --out runs/mcp_memory_service.dataset.jsonl
$SCRATCH/basic-memory/.venv/bin/python run.py --system basic_memory \
    --opt bin=$SCRATCH/basic-memory/.venv/bin/basic-memory --opt notes=$SCRATCH/bm-notes \
    --data ../dataset.json --out runs/basic_memory.dataset.jsonl
python3 run.py --system server_memory --opt cmd=$SCRATCH/server-memory/node_modules/@modelcontextprotocol/server-memory/dist/index.js \
    --data ../dataset.json --out runs/server_memory.dataset.jsonl
python3 run.py --system ai_memory --opt data=$SCRATCH/ai-memory/data --opt vectors=1 --opt score=cosine \
    --data ../dataset.json --out runs/ai_memory.dataset.jsonl
# the same pages, on the server with the reranker and on the one without vectors
python3 run.py --system ai_memory --opt reuse=1 --opt score=rerank --data ../dataset.json --out runs/ai_memory_rerank.dataset.jsonl
python3 run.py --system ai_memory --opt reuse=1 --data ../dataset.json --out runs/ai_memory_fts.dataset.jsonl
HM="--system hippo_memory --opt bin=$SCRATCH/hippo-memory/npm/lib/node_modules/hippo-memory/bin/hippo.js"
python3 run.py $HM --opt dir=$SCRATCH/hm-stores --data ../dataset.json --out runs/hippo_memory.dataset.jsonl
# its prompt hook on the same stores; without the embedder (embed=0) in new ones.
# via=mcp searches with its MCP tool instead: the same rankings on the short facts, others on LoCoMo.
# --opt ca=<PEM file> if its model download fails behind a TLS proxy: it then saves without vectors
python3 run.py $HM --opt dir=$SCRATCH/hm-stores --opt reuse=1 --opt via=hook --data ../dataset.json --out runs/hippo_memory_hook.dataset.jsonl
python3 run.py $HM --opt dir=$SCRATCH/hm-kw --opt embed=0 --data ../dataset.json --out runs/hippo_memory_kw.dataset.jsonl
# ... the same for heldout_dataset.json, locomo.json (out: <system>.locomo.jsonl)
# and lme_turn_qa50.json (out: <system>.qa50.jsonl);
# --shard i/n splits a set across parallel runs, merged when scored

# hippo, on the same files
HIPPO_HOME=$SCRATCH/hippo hippo bench ../dataset.json --sweep > runs/hippo.dataset_sweep.txt
HIPPO_HOME=$SCRATCH/hippo hippo bench lme_turn_qa50.json --dump runs/hippo.qa50.dump.jsonl > runs/hippo.qa50.txt

python3 summarize.py runs

# end-to-end QA: the same 50 questions, reader and judge for every system
python3 score.py dump --data lme_turn_qa50.json --k-default 20 --out runs/x.claude_mem.jsonl runs/claude_mem.qa50*.jsonl
python3 ../qa/run_qa.py --data longmemeval_s_cleaned.json --questions pilot:50 --out runs/qa.jsonl \
    --dump runs/hippo.qa50.dump.jsonl --context hippo:default --context hippo:k10 --context hippo:k20_open \
    --xdump claude_mem=runs/x.claude_mem.jsonl --context x:claude_mem:default --context x:claude_mem:k10
```
