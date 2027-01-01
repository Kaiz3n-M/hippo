# hippo-mem against other local memory servers

[Back to the README](../README.md) · [Benchmarks](benchmarks.md)

Published memory benchmarks are mostly self-reported, each with its own
reader, judge, metric and subset, so they cannot be lined up. This page runs
seven open-source memory servers and hippo-mem on **the same inputs, through the
same harness**: the same memories in, one call per memory through each
system's own API; the same questions; the same metrics; and on LongMemEval
the same reader and judge, reading each system's top results. Everything is
in [`eval/compare/`](../eval/compare/README.md) and can be re-run.

**Versions.** On 29 December 2026 hippo-mem's retrieval figures on this page
(short facts, LoCoMo, LongMemEval turns) were run again with 0.28.1 and the
0.29.0 candidate: every one is the same as before, no better and no worse
([record](../eval/compare/RERUN.md)). The QA accuracy, reply and cost tables
are from the older versions they name and were not run again. The QA replies
have changed in length since they were graded, so those accuracy figures say
nothing sure about today's. The other tools' rows stay as recorded, for the versions named;
several have released newer ones since.

**In short.** On the same inputs, hippo-mem ranks first on long chat history
(LoCoMo: the answer in the top 5 for 74% of questions, against 40–59% for the
others; 0.8.0 and 0.11.0 rank the same) and, with claude-mem, on end-to-end LongMemEval QA (50 questions, the same
reader and judge: with 10 results hippo-mem 92%, claude-mem 88%, agentmemory 86%,
mcp-memory-service 70%; with 20, hippo-mem and claude-mem both 94%). Of the systems that return anything, it is the only one silent
on nearly all off-topic questions as shipped. **It loses on short developer
facts to mcp-memory-service**, whose plain hybrid search ranks about as well
as hippo-mem on both of our sets (better at 5 and 10 on the held-out one, worse
at 1), and which answers more of those questions, because hippo-mem's threshold
also silences some answerable ones. On two blind sets a model answered 61% and
63% of the questions right after hippo-mem's reply and 98% after
mcp-memory-service's. `recall` now adds the closest memories, ordered by three sentence
encoders, and takes other wordings of the question from the agent: 93% against 90% on the newest blind set, and 88%
against 81% in a larger store
([below](#what-a-model-answers-after-the-reply)). By default `recall` is therefore no longer
silent; the silence measured here is that of the threshold, which the prompt hook uses. Its default reply was the shortest, and with it hippo-mem's QA accuracy
(62%) only tied mcp-memory-service's default five results; the fuller
default reply since then scores 86 to 88% on the same questions.

**ai-memory**, the closest to hippo-mem in design (one binary, no LLM by default),
was added on 21 December 2026. As shipped it ranks below hippo-mem on all four
sets in the top 5, answers as many short facts or more because it never stays silent, and
captures far more of the work, from many more agents. With its optional local
reranker it answers the most of our short facts here (90%, a question or two
ahead of mcp-memory-service) and is level with hippo-mem on LongMemEval turns, but not on LoCoMo (0.589 against
0.742 at 5). See [feature by feature](#ai-memory-and-hippo-mem-feature-by-feature).

**hippo-memory** is another project, whose command is `hippo`, as ours was up to
0.25; it was added on 22 December 2026, against version 0.11.3 of ours. As
shipped it ranks below hippo-mem on short facts and LoCoMo, is one or two
questions behind on LongMemEval turns, and its `recall` never stays silent; but
it captures far more, supports more agents and has a team server. The two are
not affiliated. If you have both installed, read
[how they get along](#if-both-are-installed).

- [Who was compared](#who-was-compared)
- [How](#how)
- [Short developer facts: ranking and staying silent](#short-developer-facts-ranking-and-staying-silent)
- [Long chat history: LoCoMo and LongMemEval](#long-chat-history-locomo-and-longmemeval)
- [ai-memory and hippo-mem, feature by feature](#ai-memory-and-hippo-mem-feature-by-feature)
- [hippo-memory: the other `hippo`](#hippo-memory-and-hippo-mem)
- [End-to-end QA on LongMemEval](#end-to-end-qa-on-longmemeval)
- [Cost of running it](#cost-of-running-it)
- [Where hippo-mem loses](#where-hippo-mem-loses)
- [Caveats](#caveats)

## Who was compared

The most used open-source memory servers whose core retrieval runs locally
with no API key, as of December 2026 (GitHub stars in brackets):

| system | version (commit) | what it stores and how it searches | settings used |
|---|---|---|---|
| [claude-mem](https://github.com/thedotmack/claude-mem) (124k) | npm 17.13.0 ([`e632127`](https://github.com/thedotmack/claude-mem/commit/e632127cada4098f4139e72f54010623988c1ecd)) | observations in SQLite; FTS5 and all-MiniLM-L6-v2 vectors fused by reciprocal rank | its local worker; memories saved with `save_memory` (`POST /api/memory/save`), searched with `search` (`GET /api/search`); results asked in relevance order |
| [agentmemory](https://github.com/rohitg00/agentmemory) (31k) | npm 0.9.34 ([`edc8b49`](https://github.com/rohitg00/agentmemory/commit/edc8b497cbe5ff33bb6d411af77f0ee90d243751)), iii engine 0.25.1 | memories in the iii state store; BM25 and all-MiniLM-L6-v2 vectors (`EMBEDDING_PROVIDER=local`), hybrid | its daemon with the environment of its own evaluation sandbox (no LLM provider, no compression, consolidation or graph extraction); `POST /remember`, `POST /search` as its eval adapter does |
| [ai-memory](https://github.com/akitaonrails/ai-memory) (17k) | 3.7.8 ([`05b14e8`](https://github.com/akitaonrails/ai-memory/commit/05b14e803b955b6bbb8d3c8ebadfe4df1a5c205c)), the macOS release binary | Markdown pages in a git-backed wiki, indexed in SQLite; FTS5, all-MiniLM-L6-v2 vectors, entities and links fused by reciprocal rank | its HTTP MCP server, no LLM provider: `memory_write_page` one page per memory, `memory_query` in the store's project. Default configuration, and again with its optional local reranker (`AI_MEMORY_RERANKER=local`, a 250 MB cross-encoder) |
| [hippo-memory](https://github.com/kitfunso/hippo-memory) (809) | npm 3.31.0 ([`7302069`](https://github.com/kitfunso/hippo-memory/commit/7302069b16e2d3403872400e562c5eb7ad4aca4d)) | SQLite with Markdown copies; BM25 and all-MiniLM-L6-v2 vectors, weighted by strength and recency | saved with its MCP tool `hippo_remember`, searched with `hippo recall --json`; the embedder `hippo init` installs; token budget lifted so 20 results fit, automatic sleep off, recalls read-only. Again without the embedder |
| [mcp-memory-service](https://github.com/doobidoo/mcp-memory-service) (2.2k) | PyPI 13.6.0 ([`0d9a941`](https://github.com/doobidoo/mcp-memory-service/commit/0d9a941a9fa05440d4ff25b8fa69b98442f96fff)) | SQLite-vec; BM25 and all-MiniLM-L6-v2 (ONNX), hybrid by default | in process, through the `MemoryService` its MCP tools call (`store_memory`, `retrieve_memory`); one conversation id per store, so turns are not dropped as near-duplicates; ONNX on the CPU provider |
| [basic-memory](https://github.com/basicmachines-co/basic-memory) (5k) | PyPI 1.1.0 ([`51036fb`](https://github.com/basicmachines-co/basic-memory/commit/51036fbadc850dc1686dcb9c22df76885d153201)) | Markdown notes indexed in SQLite; full text and bge-small-en-v1.5 vectors (FastEmbed), hybrid, similarity floor 0.55 | its MCP server over stdio: `bm_write` one note per memory, `bm_search` in the store's folder |
| [MCP reference memory server](https://github.com/modelcontextprotocol/servers/tree/main/src/memory) | npm 2026.8.31 ([`a40bc27`](https://github.com/modelcontextprotocol/servers/commit/a40bc270fb5ece62673f8a1196f57116d885c5eb)) | a knowledge graph in a JSON-lines file; `search_nodes` is a case-insensitive substring match | its MCP server over stdio: one entity per memory, `search_nodes` with the question |
| **hippo-mem** | 0.11.0; 0.8.0 for the QA and cost tables; 0.11.3 beside hippo-memory, with the same rankings on all four sets; retrieval again with 0.28.1 and the 0.29.0 candidate | SQLite; BM25-style keywords and potion-base-8M static embeddings, then a 22M cross-encoder reranks; a threshold says `no memory` | `hippo-mem bench` on the same dataset files, shipped defaults |

**Not included.** [Mem0](https://github.com/mem0ai/mem0) (71k) calls an LLM
to extract facts on every write; without one (`infer=False`) it is an
embedder over a vector store, which three of the rows above already are
(agentmemory's own comparison ran it that way). Hosted products (Zep,
Supermemory, Mem0 Platform) are out of scope: they are not local.

## How

**Same memories, one store per namespace.** Each dataset is a hippo-mem bench
file. Every namespace becomes one isolated store in each system (a project,
a folder, a database file or a graph file), holding that namespace's
memories and those of `global`, which is what hippo-mem searches for a question
in that namespace. Memories are added in dataset order, one call each. Exact
duplicate texts are skipped where a system refuses them; none is evidence.

**Same questions, the system's own top k.** Each question is searched once
with k = 20 (`run.py`), and the returned ids are scored with hippo-mem bench's
own definitions (`score.py`): any@k (some evidence in the top k), all@10
(all of it), NDCG@10; *answered* (the answer in the top 3, and something
returned) and *silent* (nothing returned) on off-topic and near-miss
questions. A system with no threshold is never silent. Where a system
returns a score, it also gets a threshold chosen exactly as hippo-mem's sweep
chooses its own: on the even-numbered questions, the one that answers the
most while staying silent on at least 90% of off-topic questions; reported
on the odd-numbered ones.

**Same reader and judge.** For the end-to-end QA, each system's top results
are given to the reader in hippo-mem's reply format (`#n text (date)`, one line
per memory, with the session's date), so the reader sees the same layout and
the same dates whatever the system. That is generous to the systems that do
not return dates; only retrieval differs. Reader Claude Haiku 5.5 and judge
Claude Sonnet 5.5, with the official LongMemEval prompts, exactly as in
[eval/qa](../eval/qa/README.md) (`claude -p` with no tools, settings, hooks
or MCP servers).

**Isolation.** Each system was installed at a pinned version in its own
scratch directory with its own virtualenv or `node_modules`, with `HOME`,
the XDG directories and every cache pointed inside it, and without its
installer (they configure agents); nothing was registered with any agent,
and every process was stopped afterwards. No system was given an LLM or an
API key; claude-mem's worker looked for a logged-in Claude Code to run its
observer and did not find one, so it made no LLM call.

## Short developer facts: ranking and staying silent

`eval/dataset.json` (219 facts, 368 questions) and `eval/heldout_dataset.json`
(a second set written later by another agent, 112 memories, 205 questions),
described in [benchmarks](benchmarks.md#our-dataset). All questions, ranking
only, no threshold:

| system | ours any@1 | ours any@5 | ours NDCG@10 | held-out any@1 | held-out any@5 | held-out NDCG@10 |
|---|---:|---:|---:|---:|---:|---:|
| **hippo-mem** | **0.834** | 0.932 | **0.898** | **0.719** | 0.837 | **0.798** |
| mcp-memory-service | 0.796 | 0.936 | 0.888 | 0.674 | **0.874** | **0.798** |
| ai-memory | 0.634 | 0.894 | 0.798 | 0.585 | 0.822 | 0.735 |
| ai-memory, local reranker on | 0.792 | **0.943** | 0.884 | 0.652 | 0.778 | 0.749 |
| hippo-memory | 0.634 | 0.845 | 0.767 | 0.526 | 0.741 | 0.653 |
| hippo-memory, no embedder | 0.547 | 0.679 | 0.627 | 0.444 | 0.541 | 0.495 |
| basic-memory | 0.623 | 0.860 | 0.771 | 0.548 | 0.741 | 0.665 |
| claude-mem | 0.623 | 0.826 | 0.746 | 0.526 | 0.667 | 0.645 |
| agentmemory | 0.660 | 0.800 | 0.754 | 0.541 | 0.689 | 0.642 |
| MCP reference server | 0 | 0 | 0 | 0 | 0 | 0 |

The reference server's `search_nodes` matches the whole question as one
substring, so a question never matches a stored sentence: it returns nothing,
for every question, on every dataset here.

What the agent actually gets: *answered* is the answer in the top 3 and
something returned; *silent* is nothing returned. Odd-numbered questions,
the half no threshold was tuned on:

| system | setting | ours: answered | off-topic silent | near-miss silent | held-out: answered | off-topic silent | near-miss silent |
|---|---|---:|---:|---:|---:|---:|---:|
| **hippo-mem** | shipped | 83% | 93% | 51% | 65% | 100% | 47% |
| **hippo-mem** | threshold tuned on the even half | 83% | 93% | 51% | 77% | 100% | 32% |
| mcp-memory-service | shipped (no threshold) | 89% | 0% | 0% | **86%** | 0% | 0% |
| mcp-memory-service | threshold on its similarity score, tuned the same way | 80% | **100%** | 19% | 85% | 100% | 16% |
| ai-memory | shipped (no threshold) | 83% | 0% | 0% | 77% | 0% | 0% |
| ai-memory | threshold on its best cosine similarity | 77% | 100% | 19% | 76% | 100% | 16% |
| ai-memory, local reranker on | shipped (no threshold) | **90%** | 0% | 0% | 75% | 0% | 0% |
| ai-memory, local reranker on | threshold on its reranker score | 86% | 87% | 8% | 73% | 100% | 11% |
| hippo-memory | shipped (no threshold) | 78% | 0% | 0% | 62% | 0% | 0% |
| hippo-memory | threshold on its best cosine similarity | 74% | 100% | 19% | 61% | 100% | 16% |
| hippo-memory, no embedder | shipped (no threshold) | 64% | 13% | 5% | 48% | 0% | 11% |
| hippo-memory, prompt hook only | shipped (shared words) | 46% | 100% | **59%** | 39% | 100% | **100%** |
| agentmemory | shipped (no threshold) | 78% | 0% | 0% | 66% | 0% | 0% |
| agentmemory | threshold on its combined score | 70% | 87% | 19% | 49% | 100% | 74% |
| basic-memory | shipped (similarity floor 0.55) | 80% | 33% | 0% | 68% | 75% | 0% |
| basic-memory | threshold on its score | 66% | 93% | 24% | 56% | 100% | 47% |
| claude-mem | shipped (returns no score) | 76% | 0% | 0% | 63% | 0% | 0% |
| MCP reference server | shipped | 0% | 100% | 100% | 0% | 100% | 100% |

- As shipped, hippo-mem is the only system that is silent on nearly all
  off-topic questions when asked and still answers: five always return
  something, basic-memory's similarity floor silences a third to three quarters of
  them, and the reference server returns nothing at all. Given a threshold
  tuned exactly as hippo-mem's own, mcp-memory-service is silent on all off-topic questions too, but on
  under a fifth of near misses (hippo-mem: about half).
- **hippo-memory's prompt hook** is stricter than its `recall`: it adds only
  memories that share words with the prompt, so it is silent on every
  off-topic question and on more near misses than hippo-mem, and brings the answer
  for a little over half as many questions. The hippo-mem row is its `recall`;
  its hook uses the same threshold on fewer candidates and was not scored
  separately.
- **ai-memory answers more too.** As shipped it ties hippo-mem on ours (83%)
  and beats hippo-mem's shipped threshold on the held-out set (77% against
  65%); with its local reranker it answers the most of all on ours (90%).
  It never stays silent as shipped. Its `min_relevance` setting can make it,
  once the reranker is on; tuned as hippo-mem's is, it is silent on 87% and 100%
  of off-topic questions but on only about a tenth of near misses.
- **mcp-memory-service answers more.** As shipped it has no threshold, so it
  never loses an answerable question to silence; with a threshold it still
  answers 85% of the held-out set against hippo-mem's 65–77%. Most of the gap
  is in the questions that share no words with the memory: on ours,
  mcp-memory-service puts the answer in its top 3 for 85% of them, hippo-mem
  ranks it in the top 5 for 82% but its threshold then silences 45% of
  them, and the other systems manage 31–38%. On the held-out set's
  "category" questions (what is in a given kind of thing), hippo-mem answers 38%
  and mcp-memory-service 65%.

### What a model answers after the reply

Ranking is not the whole of it: what counts is what the agent says next. Two
blind sets by someone who did not write the code (22 December 2026, 260
questions each on 160 short facts; 160 answerable, 100 of them asked in other
words), each reply read three times by Claude Haiku 5.5, answers labelled
blind. mcp-memory-service 13.6.0 ran through its own MCP server with its
defaults, ten results.

| set, store | | hippo-mem 0.12.0 | mcp-memory-service |
|---|---|---:|---:|
| A, 160 memories | right, of 160 | 97.3 (61%) | **157.3 (98%)** |
| | wrong, of 160 | 10.7 | **1.7** |
| | tokens per reply | **49** | 558 |
| B, 160 memories | right, of 160 | 100.3 (63%) | **156.0 (98%)** |
| | wrong, of 160 | 11.7 | **2.0** |
| | tokens per reply | **47** | 555 |
| B, with 1,000 unrelated memories | right, of 160 | 98.7 (62%) | **123.0 (77%)** |
| | wrong, of 160 | 15.0 | **3.3** |
| | tokens per reply | **155** | 616 |

**hippo-mem 0.12.0 is far behind here**: by 37.5 points on set A (95% 30.1 to
44.9), 34.8 on set B (27.3 to 42.9) and 15.2 in the larger store (7.9 to 22.7).
On questions asked in the memory's own words the two are about even (98%
against 97% on B); on reworded ones hippo-mem gets 42% and mcp-memory-service 98%.
Neither tool made the reader claim more than one or two false things on the
100 questions nothing stored answers: silence does not make hippo-mem safer here.

Repairs were built and tested against rules written beforehand, and none
ships: one to three close memories on some silent questions
([`eval/closest`](../eval/closest/README.md)), then the nearest memories after
every `recall`, marked as such ([`eval/ask`](../eval/ask/README.md)). The
second got 94% right on set B for 210 tokens a reply, level with
mcp-memory-service within the margin set, and 72% in the larger store, where
it was not shown level and gave more wrong answers than the rule allowed.

A second attempt ([`eval/ask2`](../eval/ask2/README.md)) ran on a third blind set
(320 answerable questions, 200 not; stores of 40 memories, then with 1,000
unrelated ones more), and it does not ship either. Answered right: hippo-mem 0.12.0
49% and 48%, that attempt 84% and 61%, mcp-memory-service 95% and 75%, with the
key given to it as a tag. A reader used what it was given equally well from
each; hippo-mem's search puts the right memory among the first few less often.

**The third attempt** ([`eval/recall3`](../eval/recall3/README.md)):
a small sentence encoder orders the closest memories, and `recall` adds them after
what matches. A fourth blind set (23 December 2026; 320 answerable questions, 200
not), same method:

| store | | hippo-mem 0.12.0 | hippo-mem with the encoder | mcp-memory-service |
|---|---|---:|---:|---:|
| 80 memories | right | 50.5% | 89.9% | **92.1%** |
| | wrong | 10.5% | 1.6% | **1.5%** |
| | tokens per reply | **94** | 311 | 709 |
| with 1,000 unrelated memories | right | 49.7% | 69.2% | **72.1%** |
| | wrong | 10.3% | 4.1% | **3.9%** |
| | tokens per reply | **226** | 367 | 695 |

It is still behind, by 2.2 points (95% range 5.1 behind to 0.6 ahead) and 2.9 (7.2
behind to 1.3 ahead). On the 40 questions about the user, not the project, the gap is
wider: 83% against 93%, and 69% against 75%. One limit written beforehand was missed:
350 tokens a reply, where the larger store took 367. And `recall` no longer says
`no memory`: it returned something for all 520 questions, like mcp-memory-service;
0.12.0 said `no memory` to 41 of the 50 off-topic ones in the small store. The prompt
hook still adds nothing there.

**A fifth blind set** of the same shape and size (23 December 2026), the same build and method,
without 0.12.0:

| store | | hippo-mem with the encoder | mcp-memory-service |
|---|---|---:|---:|
| 80 memories | right | 94.0% | **94.8%** |
| | wrong | 1.7% | **1.2%** |
| | tokens per reply | **300** | 692 |
| with 1,000 unrelated memories | right | 72.1% | **78.8%** |
| | wrong | **4.0%** | 4.9% |
| | tokens per reply | **327** | 648 |

In the small store the difference is within chance (0.8 points behind, 95% range 4.0 behind to 2.3
ahead). **In the large store it is behind**, by 6.7 points (11.0 to 2.4 behind, p = 0.002).
Three encoders in place of one, on the same questions: 95.6% and 79.3% right, level with
mcp-memory-service in both stores (0.8 ahead, 1.8 behind to 3.5 ahead; 0.5 ahead, 3.6 behind to 4.7 ahead).
But they gave more wrong answers to questions that nothing stored answers, 1.8% against 0.3%, than the
rule allowed, so that did not ship ([`eval/encoders3`](../eval/encoders3/BLIND.md)).

**What went into 0.14.0** is those three encoders and a sentence in `recall`'s description that asks the
agent to check what a memory is about. A sixth blind set (23 December 2026; 320 answerable questions and 450
not, the rule written before it existed, [`eval/whose`](../eval/whose/BLIND.md)):

| store | | hippo-mem with one encoder | hippo-mem 0.14.0 | mcp-memory-service |
|---|---|---:|---:|---:|
| 80 memories | right | 96.5% | **98.4%** | 94.2% |
| | wrong | 0.2% | **0.0%** | 1.5% |
| | wrong where nothing stored answers | 0.5% | **0.4%** | 0.5% |
| | tokens per reply | 292 | **291** | 601 |
| with 1,000 unrelated memories | right | 77.5% | **86.1%** | 77.3% |
| | wrong | 2.8% | **1.0%** | 4.9% |
| | wrong where nothing stored answers | 2.2% | **1.6%** | 3.1% |
| | tokens per reply | **303** | 304 | 604 |

Ahead of mcp-memory-service in both stores, by 4.3 points (95% range 2.0 to 6.8) and 8.9 (4.8 to
12.9). On the set before, the same encoders were level with it, so how large the lead is depends on the questions.
The questions and memories are our own, written by a model that saw neither hippo-mem's code nor its
results; the reader is Claude Haiku 5.5.

**ai-memory on the same questions** (3.7.8, added after hippo-mem's result was known; rules fixed before it saw one,
[`eval/rivals`](../eval/rivals/README.md); one reading a reply, so hippo-mem's figures differ a little from those above):

| store | | hippo-mem 0.14.0 | ai-memory, local reranker on | ai-memory as shipped |
|---|---|---:|---:|---:|
| 80 memories | right | **98.1%** | 93.8% | 95.6% |
| | wrong | **0.3%** | 0.6% | 0.6% |
| | tokens per search reply | **291** | 1,833 | 1,825 |
| with 1,000 unrelated memories | right | **86.6%** | 74.1% | 73.4% |
| | wrong | **0.9%** | 2.8% | 2.2% |
| | tokens per search reply | **304** | 1,822 | 1,807 |

hippo-mem is ahead of ai-memory with its reranker in both stores, by 4.4 points (95% range 1.9 to 6.9) and 12.5 (8.1 to 16.9). As
shipped, ai-memory is level with hippo-mem in the small store (2.5 behind, p = 0.058) and 13.1 behind in the large one. ai-memory got
every long page shown whole, which its search does not do. It searches faster (11 to 14 ms as shipped, hippo-mem about 80), and
short facts saved one by one are hippo-mem's ground: ai-memory is made to capture whole sessions.

**hippo-mem 0.15.0** also takes `also`, two to four other wordings of the question that the asking agent writes.
A seventh blind set (23 December 2026; again 320 answerable questions and 450 not, the rule first,
[`eval/also`](../eval/also/BLIND.md)). Unlike above, an agent (Claude Haiku 5.5) wrote each tool's whole call from
the tool's own definition, as agents do:

| store | | hippo-mem 0.14.0 | hippo-mem 0.15.0 | mcp-memory-service |
|---|---|---:|---:|---:|
| 80 memories | right | 93.4% | **95.5%** | 89.7% |
| | wrong | **0.7%** | 0.9% | 1.8% |
| | wrong where nothing stored answers | 0.3% | **0.1%** | 1.3% |
| | tokens per reply | 294 | **285** | 644 |
| with 1,000 unrelated memories | right | 80.7% | **85.4%** | 73.6% |
| | wrong | 0.9% | **0.6%** | 3.0% |
| | wrong where nothing stored answers | **0.5%** | 0.7% | 2.1% |
| | tokens per reply | 307 | **303** | 643 |

Ahead of mcp-memory-service in both stores, by 5.8 points (95% range 2.6 to 9.2) and 11.8 (6.7 to 16.9), and of
0.14.0 in the larger one only, by 4.7 (0.9 to 8.5); with calls by Claude Sonnet 5.6 no gain over 0.14.0 is shown.
mcp-memory-service is much faster (21 ms against about 130 to 140), and on the 40 questions about the user it had more right
(34 against 32, and 28 against 26).

**What is in hippo-mem now** also follows rare names from the first memories to others, and the tool's description says when to
ask again. An eighth blind set (24 December 2026; 440 answerable questions, 120 of them needing two to four memories,
and 450 not; the rule first, [`eval/next16`](../eval/next16/BLIND.md)). Haiku could call each tool again, up to three times:

| store | | hippo-mem 0.15.1 | hippo-mem now | mcp-memory-service |
|---|---|---:|---:|---:|
| 80 memories | right | 91.9% | **92.9%** | 90.1% |
| | right where several memories are needed | 78.3% | **81.1%** | 74.2% |
| | wrong where nothing stored answers | **0.2%** | 0.5% | 2.4% |
| | tokens of all replies to a question | **267** | 272 | 675 |
| with 1,000 unrelated memories | right | 84.3% | **87.7%** | 80.8% |
| | right where several memories are needed | 59.7% | **67.8%** | 52.5% |
| | wrong where nothing stored answers | 1.2% | **0.8%** | 2.5% |
| | tokens of all replies to a question | **280** | 286 | 721 |

Ahead of mcp-memory-service in both stores, by 2.8 points (95% range 0.3 to 5.3) and 6.9 (3.8 to 10.0). Ahead of 0.15.1 where
several memories are needed in the larger store, by 8.1 (1.6 to 14.7); elsewhere no gain over it is shown. On the 80
questions about the user hippo-mem and mcp-memory-service are level, and mcp-memory-service is still faster.

## Long chat history: LoCoMo and LongMemEval

**LoCoMo** (10 long two-person chats, every turn a memory, 1,536 answerable
questions):

| system | any@1 | any@5 | any@10 | all@10 | NDCG@10 | silent on the 446 adversarial questions |
|---|---:|---:|---:|---:|---:|---:|
| **hippo-mem** | **0.518** | **0.742** | **0.784** | **0.652** | **0.613** | 1% |
| agentmemory | 0.322 | 0.587 | 0.678 | 0.548 | 0.459 | 0% |
| claude-mem | 0.293 | 0.556 | 0.642 | 0.516 | 0.428 | 0% |
| hippo-memory | 0.310 | 0.562 | 0.660 | 0.539 | 0.442 | 0% |
| hippo-memory, no embedder | 0.258 | 0.494 | 0.577 | 0.472 | 0.381 | 0% |
| ai-memory | 0.268 | 0.514 | 0.605 | 0.486 | 0.395 | 0% |
| ai-memory, local reranker on | 0.413 | 0.589 | 0.633 | 0.506 | 0.479 | 0% |
| mcp-memory-service | 0.180 | 0.402 | 0.504 | 0.398 | 0.301 | 0% |
| MCP reference server | 0 | 0 | 0 | 0 | 0 | 100% |

basic-memory writes about 2–4 s per note here, so it ran on the first two
chats only (231 answerable questions). On those: hippo-mem 0.740 any@5, basic-memory
0.606, agentmemory 0.580, claude-mem 0.537, mcp-memory-service 0.381.

LoCoMo's adversarial questions ask about things that happened to the other
speaker, in the same chat; no system here, hippo-mem included, stays silent on
them.

**LongMemEval_S**, every turn indexed, on the 50 questions of the QA run
below (47 with evidence; about 500 turns per question):

| system | any@1 | any@5 | any@10 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|
| **hippo-mem** | **0.596** | 0.851 | **0.936** | 0.809 | 0.726 |
| ai-memory, local reranker on | **0.596** | **0.894** | 0.915 | **0.830** | **0.733** |
| agentmemory | 0.468 | 0.809 | 0.872 | 0.745 | 0.599 |
| claude-mem | 0.468 | 0.830 | 0.872 | 0.745 | 0.632 |
| hippo-memory | 0.553 | 0.830 | 0.915 | 0.809 | 0.681 |
| ai-memory | 0.383 | 0.787 | 0.872 | 0.766 | 0.593 |
| mcp-memory-service | 0.277 | 0.745 | 0.787 | 0.596 | 0.484 |

The comparison runs on these 50 questions because the other systems write a
memory in 0.1–2 s, and LongMemEval_S has 25,000 turns for 50 questions. On
47 questions one question is 0.02, so hippo-mem and ai-memory with its reranker
are level here. For
hippo-mem on all 500 questions, see [benchmarks](benchmarks.md#longmemeval).

## ai-memory and hippo-mem, feature by feature

ai-memory 3.7.8 (`05b14e8`) against hippo-mem 0.11.0. *Code* means read in the
source at that commit, *docs* means stated in its documentation and not
checked, *run* means seen while running it here. None of its hooks was run
against a live agent.

| | ai-memory | hippo-mem |
|---|---|---|
| What it captures | prompts, tool calls and session boundaries through hooks, with no LLM; a page per session (docs, hooks in code). The assistant's replies only if you opt in twice (docs) | plain statements in what you type; the agent saves the rest with `remember`. No tool calls, no transcript (opt-in: `capture`, and a search of past sessions) |
| What it stores | Markdown pages, versioned in git, with a SQLite index (run) that can be rebuilt from them (docs) | short facts in one SQLite file |
| What reaches the agent unasked | at session start, a handoff from the last session and a digest of your habits; a project brief if you turn it on. On a prompt, only a recap you ask for with `reload context` and, if you turn it on, a notice of waiting messages (code) | on every prompt, the memories that clear the threshold, in Claude Code, Codex, Gemini CLI, Factory Droid and Cline; at session start a brief, in Claude Code all of the project's notes while they fit 4,000 tokens |
| Agents | about 40 in its support matrix, about 30 of them with hooks (docs) | 16, 9 of them with hooks; 6 of the 16 tested on their config files only |
| Procedural memory | a `procedural` tier and `procedures/` pages that an agent can write; writing them from sessions needs an LLM (code) | none as a type: a procedure is stored as an ordinary fact |
| Lessons from errors | failed tool calls are captured like other tool events; `gotchas/` pages are written by the agent or an LLM. We found no code that brings back an earlier fix when a command fails (code) | no error capture; the agent is asked to save hard-won fixes |
| Handing work between agents | typed handoffs, claimed once, and messages between projects (code) | none |
| Team sharing | one server for the team, with users, API keys, per-project access and an audit log (docs) | a JSON Lines file in the repository, shared through git; no server |
| Several machines | point them at one server (docs) | through the shared file, or export and import |
| Stale memories | `memory_lint` flags pages whose cited source files changed, when asked; memories decay with age and disuse (docs) | a memory naming a file, script or tool that is gone is marked when recalled |
| Nothing relevant stored | returns the nearest pages; `min_relevance` can cut them, off by default and only with the reranker (code) | `no memory` |
| Secrets | patterns redacted before storing (code) | patterns redacted before storing |
| Privacy | local, no telemetry, no encryption at rest (docs); one model download (run) | local, no telemetry, no encryption at rest; one model download |
| Runs as | a background server, or over stdio | a process per agent session; no daemon |
| Licence | MIT | MIT |

### Where ai-memory is better than hippo-mem

- **It answers more short facts.** 77% of the held-out set as shipped against
  hippo-mem's 65%, and with its reranker 90% of ours against 83%. The cost is
  that it answers every off-topic question too.
- **At 10 results it finds slightly more short facts**: any@10 is 0.962
  against 0.951 on ours and 0.896 against 0.881 on the held-out set, as shipped.
- **With its reranker it is slightly ahead at 5 on ours and on LongMemEval
  turns** (0.943 against 0.932, and 0.894 against 0.851, which is two
  questions). At 1 hippo-mem is ahead on ours (0.834 against 0.792) and they tie
  on LongMemEval.
- **Breadth.** It captures the session itself, supports about four times as many
  agents, and hands unfinished work from one agent to the next. hippo-mem does
  none of that.
- **Files you can read.** Memory is Markdown under git, with history, that you
  can edit in any editor.
- **Teams.** Accounts, access per project and an audit log, for teams that
  want a server.

hippo-mem is better at staying silent, at ranking long two-person chats, and at
putting a relevant memory in front of the agent on each prompt without a tool
call. It writes several hundred times faster and uses less disk; as shipped,
ai-memory queries faster and uses less RAM ([cost](#cost-of-running-it)).

## hippo-memory and hippo-mem

[hippo-memory](https://github.com/kitfunso/hippo-memory) is a different project
by a different author, and the two are not affiliated. Up to 0.25 ours was
called hippo and installed the same command, `hippo`; that clash is why it is
now hippo-mem. hippo-memory is the older one (March 2026; ours, December 2026)
and the more used (809 GitHub stars and about 15,000 npm downloads in the 30
days to 21 December 2026).
This compares its 3.31.0
([`7302069`](https://github.com/kitfunso/hippo-memory/commit/7302069b16e2d3403872400e562c5eb7ad4aca4d),
the commit its npm release was built from), read and run on 22 December 2026,
with a build of our 0.11.3 and the then unreleased changes after it
(`b6f24f4`); the rows about ours were brought up to 0.39.0 on 31 December.
Our rankings were run again with 0.28.1 and the 0.29.0 candidate and are
unchanged; hippo-memory's were not. Since 0.14.0 `recall` also adds the closest
memories, which these figures leave out.
*Run*, *code* and *docs* mean what they do above; none of its hooks was run
inside a live agent.

### Which one do I have?

| | hippo-mem | hippo-memory |
|---|---|---|
| Command | `hippo-mem` (`hippo` up to 0.25) | `hippo` |
| `--version` | `hippo-mem 0.39.0`, or `hippo 0.25.1` and the like | `3.31.0`, the number alone |
| Installed by | `install.sh` or `cargo`, to `~/.local/bin` or `~/.cargo/bin` | `npm install -g hippo-memory` |
| Written in | Rust, one binary | TypeScript, needs Node.js 22.16 or later |
| MCP server | `hippo-mem serve`, named `hippo-mem` (`hippo` or `hippo-mcp` up to 0.25); tools `remember`, `recall`, `forget`, `list` | `hippo mcp`, named `hippo-memory` in its guides and `hippo` where its installer writes it; 13 tools, all `hippo_…` |
| Hook commands | `/full/path/hippo-mem hook …` | `hippo context …`, `hippo session-end …` and others, with no path |
| Memories | `~/.hippo/memory.db` | `.hippo/hippo.db` in each project, and `~/.hippo/hippo.db` |

### If both are installed

Both can stay installed, and since 0.26 in any order on `PATH`: the commands
and the MCP servers have different names, and the two never share a database
file. If you had ours as `hippo`, run `hippo-mem setup` again for each agent and
then delete the old `hippo` (`~/.local/bin/hippo`, a link after an update):
while it comes first on `PATH`, hippo-memory's hooks reach it and do nothing.
They do not block your prompts. `hippo-mem doctor` says whether that is so.

Tested with configs written like hippo-memory's, not with hippo-memory itself.

Still true:

- **Both sets of hooks run** in Claude Code and Codex, so a prompt can get two
  blocks of memories. Neither installer removes the other's there.
- **Folders.** Both use `~/.hippo` and read `HIPPO_HOME`, with different file
  names inside: deleting `~/.hippo` to remove one removes both. In a repository
  both use `.hippo/`: ours for the committed `memories.jsonl`, hippo-memory for
  its database, Markdown copies and lock files, of which its `.gitignore`
  covers only `server.key`.
- **Environment variables.** Besides `HIPPO_HOME`, both read
  `HIPPO_LLM_MODEL` and `HIPPO_LLM_TIMEOUT_MS`.

### Feature by feature

| | hippo-memory | hippo-mem |
|---|---|---|
| What it captures | at session end, rules, decisions and errors found by word patterns, and every message you type of three words or more (docs, code); failed tool calls as they happen (run); lessons from git commits and other agents' own memory files (docs) | plain statements in what you type; the agent saves the rest with `remember`. No tool calls, no transcript (opt-in: `capture`, and a search of past sessions) |
| What it stores | SQLite, with Markdown copies you can read and commit; editing a copy does not change the store (docs) | short facts in one SQLite file |
| How it recalls | BM25 and all-MiniLM-L6-v2 vectors, weighted by strength and recency (code). `hippo init` adds the embedder (about 480 MB) to a global npm install; otherwise keywords only (docs) | BM25-style keywords and static embeddings, then a cross-encoder |
| Nothing relevant stored | `recall` returns the nearest memories; beyond pinned rules, the prompt hook adds nothing unless at least two words match (code, run) | `recall` says that nothing matched and adds the closest memories, marked as such (`HIPPO_STRICT=1`: `no memory`); the hook stays silent |
| What reaches the agent unasked | pinned rules at session start, and on each prompt pinned rules plus up to 5 memories sharing words with it (code, run) | on every prompt, the memories that clear the threshold; at session start a brief, in Claude Code all of the project's notes while they fit 4,000 tokens |
| Forgetting | strength halves every 365 days without use and grows with each recall; faded memories go dormant and can be restored for 180 days (docs) | nothing fades; `expires` when you set it |
| Consolidation | `hippo sleep`, at session end and daily: merges related memories by word overlap, removes duplicates (docs) | `hippo-mem tidy` proposes merges; nothing changes unless you apply it |
| Procedures | no type of its own that we found (code) | playbooks: a name, when to use it, and numbered steps |
| Feedback | `outcome --good` or `--bad` strengthens or weakens what was last recalled (docs) | none |
| Lessons from errors | failed tool calls become memories, and come back when a prompt shares their words (run) | no error capture; the agent is asked to save hard-won fixes |
| Stale memories | commits that replace a tool weaken memories naming it (docs); a check for changed files is off by default (code) | a memory naming a file, script or tool that is gone is marked when recalled |
| Agents | 14 named, plus any MCP client; hooks or a plugin for Claude Code, Codex, Copilot, OpenCode, OpenClaw, Hermes and Pi (docs) | 16, 9 of them with hooks; 6 of the 16 tested on their config files only |
| Team sharing | the Markdown copies in git, or a server with API keys, roles and an audit log, and Slack and GitHub connectors; single sign-on is in a paid edition (docs) | a JSON Lines file in the repository; no server |
| Needs a model or key | no. If `ANTHROPIC_API_KEY` is set, `hippo sleep` sends memory text to Anthropic unless you turn extraction off (docs, code) | no. Model mode is opt-in |
| Secrets | patterns redacted before storing (run) | patterns redacted before storing |
| Telemetry | none found (code) | none |
| Runs as | a Node process per command or session, and a daily cron job unless you pass `--no-schedule` | a process per agent session; no daemon |
| Licence | MIT, with a separate commercial team edition | MIT |

### Where hippo-memory is better than hippo-mem

- **It keeps what nobody saved.** Failed tool calls, rules and decisions said
  in passing, lessons in git history and other agents' memory files all become
  memories. hippo-mem keeps plain statements you type and what the agent saves.
- **It learns from use.** Recall and `outcome` strengthen a memory, disuse
  fades it, and a faded one can be brought back. We did not measure whether
  that helps.
- **More agents, and a team server** with roles and an audit log.
- **It answers some questions hippo-mem's threshold silences**, because its
  `recall` has none. Counting only what passes the threshold, hippo-mem still
  answers more in total on both sets
  ([table](#short-developer-facts-ranking-and-staying-silent)).
- **Its prompt hook adds less that is off the subject**: silent on 59% and 100%
  of near misses on the two sets, against 51% and 47% for hippo-mem's threshold. It
  also brings the answer for only 46% and 39% of the questions, against 83% and 65%.
- **It tests the outcome in public.** Its evaluation plans are written before
  the runs, and it publishes the ones that failed.

hippo-mem is better at ranking short facts and long two-person chats (on LongMemEval
turns the two are within two questions of each other), at telling a
match from a near miss in `recall`, and at finding a memory for a prompt that uses other words. It is one
binary with no Node.js, and writes faster ([cost](#cost-of-running-it)).

### What it publishes about itself

Its own figures, not checked here:

- **Repeated mistakes.** How often Claude Sonnet 5.5 repeats a mistake it was
  corrected on, per 100 chances:
  [83.0 with Claude Code's built-in memory, 10.9 with hippo-memory](https://github.com/kitfunso/hippo-memory/blob/7302069b16e2d3403872400e562c5eb7ad4aca4d/docs/evals/2026-12-20-z0-round5-result.md).
  Appending each correction to `CLAUDE.md` gave 14.9, which its report calls a
  match. It is not comparable with our
  [coding scenarios](benchmarks.md#coding-agent-outcomes), which use other tasks.
- **LongMemEval_S**, the right session in the top 5: 85.6% as shipped without
  the embedder, 87.8% with it, about 97% with the token budget lifted.
- **LoCoMo**, evidence in the top 10, without embeddings: 52.1%, against 53.1%
  for plain BM25.

## End-to-end QA on LongMemEval

The 50 questions `run_qa.py --questions pilot` picks (stratified by type),
each system's results as the reader's context, Claude Haiku 5.5 reading and
Claude Sonnet 5.5 grading, as in [eval/qa](../eval/qa/README.md). *Default*
is what the system returns when the agent does not ask for a number; *k = 10*
is ten results.

| system | setting | QA accuracy | context tokens |
|---|---|---:|---:|
| **hippo-mem** | `recall(k: 20)` | **94%** | 6,644 |
| claude-mem | default (20) | **94%** | 5,913 |
| **hippo-mem** | `recall(k: 10)` | **92%** | 2,778 |
| claude-mem | 10 | 88% | 2,633 |
| agentmemory | default (10) | 86% | 2,821 |
| mcp-memory-service | 10 | 70% | 2,430 |
| mcp-memory-service | default (5) | 62% | 1,151 |
| ai-memory | – | not run | – |
| hippo-memory | – | not run | – |
| **hippo-mem** | default `recall` | 62% | 547 |

hippo-mem's rows are 0.8.0's. On the same 50 questions, 0.28.1 and the 0.29.0
candidate (29 December) return 3,200 tokens at `k: 20` instead of 6,644, 1,477
at `k: 10` instead of 2,778, and 1,071 by default instead of 547: less to read
at 10 and 20, nearly twice as much by default. No model was run on these
replies, so whether they score as well as 94% and 92% is **not known**.

With 50 questions one question is 2 points: at 10 results hippo-mem is two
questions ahead of claude-mem and three of agentmemory, and at 20 it ties
claude-mem's default. The order follows the retrieval table above.
mcp-memory-service, best on short facts, is last here: LongMemEval turns
are long, and its ranking puts the evidence first for 28% of questions
(hippo-mem 60%). hippo-mem's default reply is sized for an agent's prompt, a tenth
of claude-mem's default in tokens, and loses 30 points against asking for
ten. (Since this run, hippo-mem's default `recall` returns up to 10 memories
about the question: on the same 50 questions with the same reader and
judge it scores 86 to 88% in about 1,070 tokens, and 83.2% on all 500; see
[a fuller reply by default](benchmarks.md#a-fuller-reply-by-default).) The
whole QA run (8 contexts × 50 questions, reader and judge) cost
$2.51.

## Cost of running it

Measured with 0.8.0 and 0.11.x. Nothing here was measured again for 0.28.1 or
0.29.0: the machine was busy, and these versions load more models than those
did.

On the same Mac (Apple Silicon, 11 cores), which other work kept at a load
average of 100–300 throughout: the latencies are several times what a quiet
machine gives (hippo-mem's quiet p50 on ours is ~34 ms), and only their order is
worth reading.

| system | write per memory (ours / LoCoMo) | query p50 | peak RAM | disk per 1,000 memories (LoCoMo) | installed size | needs at runtime |
|---|---:|---:|---:|---:|---:|---|
| **hippo-mem** | **0.4 / 5.7 ms** | 212 ms | 280–450 MB | **1.5 MB** | 16 MB binary + 116 MB models | nothing (models fetched once) |
| claude-mem | 262 / 336 ms | 17 ms | 800–990 MB | 3.9 MB | ~280 MB runtime + 117 MB models, Bun | a worker daemon (models fetched once) |
| agentmemory | 50 / 91 ms | 73 ms | 490–530 MB | 10 MB | 930 MB `node_modules` + iii engine + 90 MB model | iii engine + 2 workers + Node daemon (fetched once) |
| mcp-memory-service | 205 / 460 ms | 159 ms | 270–280 MB | 5.7 MB | 200 MB venv + 170 MB models | nothing (models fetched once) |
| basic-memory | 2,650 ms / – | 573 ms | 565 MB | 13 MB (ours) | 370 MB venv + model | nothing (model fetched once) |
| MCP reference server | 7 / 7 ms | 1 ms | 80–120 MB | 0.2 MB | 27 MB | nothing |

Query times are from ours (219 memories, 368 questions); hippo-mem's
p50 includes its cross-encoder rerank.

ai-memory was measured later, so it is not in that table. Back to back with
hippo-mem 0.11.0 on ours, under load (load average 23–36):

| system | write per memory | query p50 | peak RAM | disk, LoCoMo (5,882 memories) | installed size | needs at runtime |
|---|---:|---:|---:|---:|---:|---|
| **hippo-mem** 0.11.0 | **0.4 ms** | 73 ms | 358 MB | **8 MB** | 17 MB binary + 116 MB models | nothing (models fetched once) |
| ai-memory | 249 ms | **31 ms** | **245 MB** | 29 MB with batched commits, more with one per page | 57 MB binary + 87 MB model | a server process (model fetched once) |
| ai-memory, local reranker on | same | 511 ms | 1,464 MB | same | + 250 MB model | same |

ai-memory commits every page to git, and the commits slow down as the store
grows: 0.4 s per memory in the first LoCoMo chat, 1.6 s in the sixth.

hippo-memory, back to back with hippo-mem 0.11.3 on ours, on another day (load
average 5–13):

| system | write per memory | query p50 | peak RAM | disk, LoCoMo (5,882 memories) | installed size | needs at runtime |
|---|---:|---:|---:|---:|---:|---|
| **hippo-mem** 0.11.3 | **0.2 ms** | 31 ms | 398 MB | **8 MB** (0.11.0) | 17 MB binary + 116 MB models | nothing (models fetched once) |
| hippo-memory | 12 ms | **26 ms** (MCP), 339 ms (CLI) | 370–389 MB | 40 MB | 15 MB + 482 MB embedder + 87 MB model | Node.js (model fetched once) |
| hippo-memory, no embedder | 5 ms | 111 ms (CLI) | **90 MB** | 27 MB | 15 MB | Node.js |

Its CLI starts Node and loads the model for each question; its MCP server
keeps them loaded, as hippo-mem's bench does.

None of these systems calls an LLM or needs a
key for anything measured here.

## Where hippo-mem loses

- **Memory and download, against a single small model.** Three sentence encoders are a
  download of 167 MB and make the server take 50 to 80 MB more memory than one did.
- **Short facts, against mcp-memory-service.** Same ranking quality on ours,
  better on the held-out set (any@5 0.874 against 0.837), and more questions
  answered, because hippo-mem's threshold silences answerable questions that
  share no words with the memory. hippo-mem's silence on near misses is what
  that buys, and it is a trade the threshold sweep lets you move
  (`HIPPO_THRESHOLD`), but at no setting does hippo-mem answer as many of the
  held-out questions.
- **Default reply on LongMemEval.** hippo-mem's default `recall` is the shortest
  reply here and ties mcp-memory-service's five results (62%); claude-mem's
  default 20 results get 94%. Agents that ask hippo-mem for 10 get 92%, for 20
  94%.
- **claude-mem's default on long chats.** At 20 results claude-mem matches
  hippo-mem's QA accuracy, and its ranking is close to hippo-mem's at 5 on
  LongMemEval (0.830 against 0.851), though not on LoCoMo (0.556 against
  0.742).
- **Short facts and breadth, against ai-memory.** See
  [where ai-memory is better](#where-ai-memory-is-better-than-hippo-mem).
- **What gets captured, and by how many agents, against hippo-memory.** See
  [where hippo-memory is better](#where-hippo-memory-is-better-than-hippo-mem).
- **Query latency.** The cross-encoder makes hippo-mem's queries slower than
  claude-mem's and agentmemory's under the same load. Writes are 15× or more
  faster than any other system that embeds.
- **LoCoMo adversarial questions.** hippo-mem is silent on 1%, like everyone else.

## Caveats

- **One run, one machine, heavy load.** Rankings are deterministic; timings
  are not. QA accuracy on 50 questions moves by a few points between runs.
- **Dates for everyone.** The QA reader gets each memory's session date
  whatever the system; claude-mem, agentmemory and mcp-memory-service store
  their own write time instead, so without this help their temporal answers
  would be worse.
- **ai-memory was run a page per memory.** That is the input every system got,
  and its own tool for saving a note, but it was built around pages per
  session, and its hooks were not used.
  On the same 50 LongMemEval questions with one page per session (user turns
  joined; 2,433 pages) the systems are level: any@1 / any@5 / NDCG@10 is
  0.872 / 0.936 / 0.897 for ai-memory, 0.915 / 0.936 / 0.930 with its
  reranker, and 0.894 / 0.957 / 0.929 for hippo-mem.
  Its pages carried no title, which its tool asks for; with the memory's
  first words as the title the results moved by 0.03 or less, up and down
  (NDCG@10 0.805 against 0.798 on ours, 0.726 against 0.735 on the held-out set).
  With vectors off (`embedding_provider = "none"`), any@5 drops to 0.653 and
  0.481. Its other embedding models were not tried.
- **ai-memory's thresholds.** As shipped its score is a fused rank and says
  nothing about relevance, so the threshold row uses the best cosine
  similarity, which it only reports in `explain` output: you could not set
  that threshold in the product. The reranker's can be set, as `min_relevance`.
- **ai-memory's writes.** One call per memory on the short-fact sets; its batch
  tool on LoCoMo and LongMemEval, because each call makes a git commit that
  gets slower as the store grows. Where both were run (1,515 questions) the
  rankings were identical.
- **hippo-memory's own ideas were not tested.** Every memory here was saved
  minutes before the questions, so fading and strengthening had nothing to
  act on. Automatic sleep was off, as in its own retrieval runs, because
  merged memories cannot be scored, and recalls were read-only
  (`HIPPO_READ_ONLY=1`), because each one would change the next ranking. Its
  default budget of 4,000 tokens was lifted, which helps it on long turns.
- **hippo-memory's two ways to search.** Its CLI and its MCP tool ranked
  the same on the short facts, but not on LoCoMo: any@5 0.546 by MCP, 0.562 by
  CLI. We did not trace why. On LongMemEval any@1, 5 and 10 were the same both
  ways. The tables use the CLI, as its own published figures do.
- **hippo-memory's limits here.** It refuses texts under 3 characters, so 19
  LongMemEval turns ("hi", "OK") were left out; none is evidence. Its cosine is reported by `recall --json --why`; we
  found no setting that applies a threshold to it.
- **One store per question.** Each system scoped its stores its own way:
  a database file (mcp-memory-service, hippo-mem's bench), a project
  (claude-mem; stores in one worker share its keyword statistics),
  a folder (basic-memory), a fresh daemon per store (agentmemory, as its own
  evaluation sandbox does). agentmemory with one daemon for all stores
  ranked the same on ours and LoCoMo (within 0.01) and better on the
  held-out set (any@10 0.859 against 0.770); the tables use the fresh
  daemons, the resource row the shared one.
- **Throughput settings, not ranking.** mcp-memory-service ran ONNX on the
  CPU provider (CoreML was slower); claude-mem's embedding process ran at
  normal priority without pauses between batches
  (`CLAUDE_MEM_EMBEDDING_PROCESS_NICE=0`, `..._BACKFILL_PAUSE_RATIO=0`).
- **Not every feature.** These systems do more than search: claude-mem
  compresses tool use into observations with an LLM, agentmemory can
  consolidate and build a graph with one, basic-memory links notes. Here
  each stores the same text and is searched; with an LLM in the write path
  results could differ, at a cost hippo-mem does not have.
- **Our datasets are ours.** The short-fact sets were written for hippo-mem
  (the held-out one by an agent that had not seen its code); LoCoMo and
  LongMemEval are public and hippo-mem was not tuned on LoCoMo.
