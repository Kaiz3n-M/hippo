# hippo against other local memory servers

[Back to the README](../README.md) · [Benchmarks](benchmarks.md)

Published memory benchmarks are mostly self-reported, each with its own
reader, judge, metric and subset, so they cannot be lined up. This page runs
six open-source memory servers and hippo on **the same inputs, through the
same harness**: the same memories in, one call per memory through each
system's own API; the same questions; the same metrics; and on LongMemEval
the same reader and judge, reading each system's top results. Everything is
in [`eval/compare/`](../eval/compare/README.md) and can be re-run.

**In short.** On the same inputs, hippo ranks first on long chat history
(LoCoMo: the answer in the top 5 for 74% of questions, against 40–59% for the
others; 0.8.0 and 0.11.0 rank the same) and, with claude-mem, on end-to-end LongMemEval QA (50 questions, the same
reader and judge: with 10 results hippo 92%, claude-mem 88%, agentmemory 86%,
mcp-memory-service 70%; with 20, hippo and claude-mem both 94%). Of the systems that return anything, it is the only one silent
on nearly all off-topic questions as shipped. **It loses on short developer
facts to mcp-memory-service**, whose plain hybrid search ranks about as well
as hippo on both of our sets (better at 5 and 10 on the held-out one, worse
at 1), and which answers more of those questions, because hippo's threshold
also silences some answerable ones. On two blind sets a model answered 61% and
63% of the questions right after hippo's reply and 98% after
mcp-memory-service's. `recall` now adds the closest memories, ordered by three sentence
encoders, and takes other wordings of the question from the agent: 96% against 90% on the newest blind set, and 85%
against 74% in a larger store
([below](#what-a-model-answers-after-the-reply)). By default `recall` is therefore no longer
silent; the silence measured here is that of the threshold, which the prompt hook uses. Its default reply was the shortest, and with it hippo's QA accuracy
(62%) only tied mcp-memory-service's default five results; the fuller
default reply since then scores 86 to 88% on the same questions.

**ai-memory**, the closest to hippo in design (one binary, no LLM by default),
was added on 21 December 2026. As shipped it ranks below hippo on all four
sets in the top 5, answers as many short facts or more because it never stays silent, and
captures far more of the work, from many more agents. With its optional local
reranker it answers the most of our short facts here (90%, a question or two
ahead of mcp-memory-service) and is level with hippo on LongMemEval turns, but not on LoCoMo (0.589 against
0.742 at 5). See [feature by feature](#ai-memory-and-hippo-feature-by-feature).

- [Who was compared](#who-was-compared)
- [How](#how)
- [Short developer facts: ranking and staying silent](#short-developer-facts-ranking-and-staying-silent)
- [Long chat history: LoCoMo and LongMemEval](#long-chat-history-locomo-and-longmemeval)
- [ai-memory and hippo, feature by feature](#ai-memory-and-hippo-feature-by-feature)
- [End-to-end QA on LongMemEval](#end-to-end-qa-on-longmemeval)
- [Cost of running it](#cost-of-running-it)
- [Where hippo loses](#where-hippo-loses)
- [Caveats](#caveats)

## Who was compared

The most used open-source memory servers whose core retrieval runs locally
with no API key, as of December 2026 (GitHub stars in brackets):

| system | version (commit) | what it stores and how it searches | settings used |
|---|---|---|---|
| [claude-mem](https://github.com/thedotmack/claude-mem) (124k) | npm 17.13.0 ([`e632127`](https://github.com/thedotmack/claude-mem/commit/e632127cada4098f4139e72f54010623988c1ecd)) | observations in SQLite; FTS5 and all-MiniLM-L6-v2 vectors fused by reciprocal rank | its local worker; memories saved with `save_memory` (`POST /api/memory/save`), searched with `search` (`GET /api/search`); results asked in relevance order |
| [agentmemory](https://github.com/rohitg00/agentmemory) (31k) | npm 0.9.34 ([`edc8b49`](https://github.com/rohitg00/agentmemory/commit/edc8b497cbe5ff33bb6d411af77f0ee90d243751)), iii engine 0.25.1 | memories in the iii state store; BM25 and all-MiniLM-L6-v2 vectors (`EMBEDDING_PROVIDER=local`), hybrid | its daemon with the environment of its own evaluation sandbox (no LLM provider, no compression, consolidation or graph extraction); `POST /remember`, `POST /search` as its eval adapter does |
| [ai-memory](https://github.com/akitaonrails/ai-memory) (17k) | 3.7.8 ([`05b14e8`](https://github.com/akitaonrails/ai-memory/commit/05b14e803b955b6bbb8d3c8ebadfe4df1a5c205c)), the macOS release binary | Markdown pages in a git-backed wiki, indexed in SQLite; FTS5, all-MiniLM-L6-v2 vectors, entities and links fused by reciprocal rank | its HTTP MCP server, no LLM provider: `memory_write_page` one page per memory, `memory_query` in the store's project. Default configuration, and again with its optional local reranker (`AI_MEMORY_RERANKER=local`, a 250 MB cross-encoder) |
| [mcp-memory-service](https://github.com/doobidoo/mcp-memory-service) (2.2k) | PyPI 13.6.0 ([`0d9a941`](https://github.com/doobidoo/mcp-memory-service/commit/0d9a941a9fa05440d4ff25b8fa69b98442f96fff)) | SQLite-vec; BM25 and all-MiniLM-L6-v2 (ONNX), hybrid by default | in process, through the `MemoryService` its MCP tools call (`store_memory`, `retrieve_memory`); one conversation id per store, so turns are not dropped as near-duplicates; ONNX on the CPU provider |
| [basic-memory](https://github.com/basicmachines-co/basic-memory) (5k) | PyPI 1.1.0 ([`51036fb`](https://github.com/basicmachines-co/basic-memory/commit/51036fbadc850dc1686dcb9c22df76885d153201)) | Markdown notes indexed in SQLite; full text and bge-small-en-v1.5 vectors (FastEmbed), hybrid, similarity floor 0.55 | its MCP server over stdio: `bm_write` one note per memory, `bm_search` in the store's folder |
| [MCP reference memory server](https://github.com/modelcontextprotocol/servers/tree/main/src/memory) | npm 2026.8.31 ([`a40bc27`](https://github.com/modelcontextprotocol/servers/commit/a40bc270fb5ece62673f8a1196f57116d885c5eb)) | a knowledge graph in a JSON-lines file; `search_nodes` is a case-insensitive substring match | its MCP server over stdio: one entity per memory, `search_nodes` with the question |
| **hippo** | 0.11.0; 0.8.0 for the QA and cost tables | SQLite; BM25-style keywords and potion-base-8M static embeddings, then a 22M cross-encoder reranks; a threshold says `no memory` | `hippo bench` on the same dataset files, shipped defaults |

**Not included.** [Mem0](https://github.com/mem0ai/mem0) (71k) calls an LLM
to extract facts on every write; without one (`infer=False`) it is an
embedder over a vector store, which three of the rows above already are
(agentmemory's own comparison ran it that way). Hosted products (Zep,
Supermemory, Mem0 Platform) are out of scope: they are not local.

## How

**Same memories, one store per namespace.** Each dataset is a hippo bench
file. Every namespace becomes one isolated store in each system (a project,
a folder, a database file or a graph file), holding that namespace's
memories and those of `global`, which is what hippo searches for a question
in that namespace. Memories are added in dataset order, one call each. Exact
duplicate texts are skipped where a system refuses them; none is evidence.

**Same questions, the system's own top k.** Each question is searched once
with k = 20 (`run.py`), and the returned ids are scored with hippo bench's
own definitions (`score.py`): any@k (some evidence in the top k), all@10
(all of it), NDCG@10; *answered* (the answer in the top 3, and something
returned) and *silent* (nothing returned) on off-topic and near-miss
questions. A system with no threshold is never silent. Where a system
returns a score, it also gets a threshold chosen exactly as hippo's sweep
chooses its own: on the even-numbered questions, the one that answers the
most while staying silent on at least 90% of off-topic questions; reported
on the odd-numbered ones.

**Same reader and judge.** For the end-to-end QA, each system's top results
are given to the reader in hippo's reply format (`#n text (date)`, one line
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
| **hippo** | **0.834** | 0.932 | **0.898** | **0.719** | 0.837 | **0.798** |
| mcp-memory-service | 0.796 | 0.936 | 0.888 | 0.674 | **0.874** | **0.798** |
| ai-memory | 0.634 | 0.894 | 0.798 | 0.585 | 0.822 | 0.735 |
| ai-memory, local reranker on | 0.792 | **0.943** | 0.884 | 0.652 | 0.778 | 0.749 |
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
| **hippo** | shipped | 83% | 93% | **51%** | 65% | 100% | **47%** |
| **hippo** | threshold tuned on the even half | 83% | 93% | 51% | 77% | 100% | 32% |
| mcp-memory-service | shipped (no threshold) | 89% | 0% | 0% | **86%** | 0% | 0% |
| mcp-memory-service | threshold on its similarity score, tuned the same way | 80% | **100%** | 19% | 85% | 100% | 16% |
| ai-memory | shipped (no threshold) | 83% | 0% | 0% | 77% | 0% | 0% |
| ai-memory | threshold on its best cosine similarity | 77% | 100% | 19% | 76% | 100% | 16% |
| ai-memory, local reranker on | shipped (no threshold) | **90%** | 0% | 0% | 75% | 0% | 0% |
| ai-memory, local reranker on | threshold on its reranker score | 86% | 87% | 8% | 73% | 100% | 11% |
| agentmemory | shipped (no threshold) | 78% | 0% | 0% | 66% | 0% | 0% |
| agentmemory | threshold on its combined score | 70% | 87% | 19% | 49% | 100% | 74% |
| basic-memory | shipped (similarity floor 0.55) | 80% | 33% | 0% | 68% | 75% | 0% |
| basic-memory | threshold on its score | 66% | 93% | 24% | 56% | 100% | 47% |
| claude-mem | shipped (returns no score) | 76% | 0% | 0% | 63% | 0% | 0% |
| MCP reference server | shipped | 0% | 100% | 100% | 0% | 100% | 100% |

- As shipped, hippo is the only system that is silent on nearly all
  off-topic questions and still answers: four always return something,
  basic-memory's similarity floor silences a third to three quarters of
  them, and the reference server returns nothing at all. Given a threshold
  tuned exactly as hippo's own, mcp-memory-service is silent on all off-topic questions too, but on
  under a fifth of near misses (hippo: about half).
- **ai-memory answers more too.** As shipped it ties hippo on ours (83%)
  and beats hippo's shipped threshold on the held-out set (77% against
  65%); with its local reranker it answers the most of all on ours (90%).
  It never stays silent as shipped. Its `min_relevance` setting can make it,
  once the reranker is on; tuned as hippo's is, it is silent on 87% and 100%
  of off-topic questions but on only about a tenth of near misses.
- **mcp-memory-service answers more.** As shipped it has no threshold, so it
  never loses an answerable question to silence; with a threshold it still
  answers 85% of the held-out set against hippo's 65–77%. Most of the gap
  is in the questions that share no words with the memory: on ours,
  mcp-memory-service puts the answer in its top 3 for 85% of them, hippo
  ranks it in the top 5 for 82% but its threshold then silences 45% of
  them, and the other systems manage 31–38%. On the held-out set's
  "category" questions (what is in a given kind of thing), hippo answers 38%
  and mcp-memory-service 65%.

### What a model answers after the reply

Ranking is not the whole of it: what counts is what the agent says next. Two
blind sets by someone who did not write the code (22 December 2026, 260
questions each on 160 short facts; 160 answerable, 100 of them asked in other
words), each reply read three times by Claude Haiku 5.5, answers labelled
blind. mcp-memory-service 13.6.0 ran through its own MCP server with its
defaults, ten results.

| set, store | | hippo 0.12.0 | mcp-memory-service |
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

**hippo 0.12.0 is far behind here**: by 37.5 points on set A (95% 30.1 to
44.9), 34.8 on set B (27.3 to 42.9) and 15.2 in the larger store (7.9 to 22.7).
On questions asked in the memory's own words the two are about even (98%
against 97% on B); on reworded ones hippo gets 42% and mcp-memory-service 98%.
Neither tool made the reader claim more than one or two false things on the
100 questions nothing stored answers: silence does not make hippo safer here.

Repairs were built and tested against rules written beforehand, and none
ships: one to three close memories on some silent questions
([`eval/closest`](../eval/closest/README.md)), then the nearest memories after
every `recall`, marked as such ([`eval/ask`](../eval/ask/README.md)). The
second got 94% right on set B for 210 tokens a reply, level with
mcp-memory-service within the margin set, and 72% in the larger store, where
it was not shown level and gave more wrong answers than the rule allowed.

A second attempt ([`eval/ask2`](../eval/ask2/README.md)) ran on a third blind set
(320 answerable questions, 200 not; stores of 40 memories, then with 1,000
unrelated ones more), and it does not ship either. Answered right: hippo 0.12.0
49% and 48%, that attempt 84% and 61%, mcp-memory-service 95% and 75%, with the
key given to it as a tag. A reader used what it was given equally well from
each; hippo's search puts the right memory among the first few less often.

**The third attempt** ([`eval/recall3`](../eval/recall3/README.md)):
a small sentence encoder orders the closest memories, and `recall` adds them after
what matches. A fourth blind set (23 December 2026; 320 answerable questions, 200
not), same method:

| store | | hippo 0.12.0 | hippo with the encoder | mcp-memory-service |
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

| store | | hippo with the encoder | mcp-memory-service |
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

| store | | hippo with one encoder | hippo 0.14.0 | mcp-memory-service |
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
The questions and memories are our own, written by a model that saw neither hippo's code nor its
results; the reader is Claude Haiku 5.5.

**ai-memory on the same questions** (3.7.8, added after hippo's result was known; rules fixed before it saw one,
[`eval/rivals`](../eval/rivals/README.md); one reading a reply, so hippo's figures differ a little from those above):

| store | | hippo 0.14.0 | ai-memory, local reranker on | ai-memory as shipped |
|---|---|---:|---:|---:|
| 80 memories | right | **98.1%** | 93.8% | 95.6% |
| | wrong | **0.3%** | 0.6% | 0.6% |
| | tokens per search reply | **291** | 1,833 | 1,825 |
| with 1,000 unrelated memories | right | **86.6%** | 74.1% | 73.4% |
| | wrong | **0.9%** | 2.8% | 2.2% |
| | tokens per search reply | **304** | 1,822 | 1,807 |

hippo is ahead of ai-memory with its reranker in both stores, by 4.4 points (95% range 1.9 to 6.9) and 12.5 (8.1 to 16.9). As
shipped, ai-memory is level with hippo in the small store (2.5 behind, p = 0.058) and 13.1 behind in the large one. ai-memory got
every long page shown whole, which its search does not do. It searches faster (11 to 14 ms as shipped, hippo about 80), and
short facts saved one by one are hippo's ground: ai-memory is made to capture whole sessions.

**What is in hippo now** also takes `also`, two to four other wordings of the question that the asking agent writes.
A seventh blind set (23 December 2026; again 320 answerable questions and 450 not, the rule first,
[`eval/also`](../eval/also/BLIND.md)). Unlike above, an agent (Claude Haiku 5.5) wrote each tool's whole call from
the tool's own definition, as agents do:

| store | | hippo 0.14.0 | hippo now | mcp-memory-service |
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

## Long chat history: LoCoMo and LongMemEval

**LoCoMo** (10 long two-person chats, every turn a memory, 1,536 answerable
questions):

| system | any@1 | any@5 | any@10 | all@10 | NDCG@10 | silent on the 446 adversarial questions |
|---|---:|---:|---:|---:|---:|---:|
| **hippo** | **0.518** | **0.742** | **0.784** | **0.652** | **0.613** | 1% |
| agentmemory | 0.322 | 0.587 | 0.678 | 0.548 | 0.459 | 0% |
| claude-mem | 0.293 | 0.556 | 0.642 | 0.516 | 0.428 | 0% |
| ai-memory | 0.268 | 0.514 | 0.605 | 0.486 | 0.395 | 0% |
| ai-memory, local reranker on | 0.413 | 0.589 | 0.633 | 0.506 | 0.479 | 0% |
| mcp-memory-service | 0.180 | 0.402 | 0.504 | 0.398 | 0.301 | 0% |
| MCP reference server | 0 | 0 | 0 | 0 | 0 | 100% |

basic-memory writes about 2–4 s per note here, so it ran on the first two
chats only (231 answerable questions). On those: hippo 0.740 any@5, basic-memory
0.606, agentmemory 0.580, claude-mem 0.537, mcp-memory-service 0.381.

LoCoMo's adversarial questions ask about things that happened to the other
speaker, in the same chat; no system here, hippo included, stays silent on
them.

**LongMemEval_S**, every turn indexed, on the 50 questions of the QA run
below (47 with evidence; about 500 turns per question):

| system | any@1 | any@5 | any@10 | all@10 | NDCG@10 |
|---|---:|---:|---:|---:|---:|
| **hippo** | **0.596** | 0.851 | **0.936** | 0.809 | 0.726 |
| ai-memory, local reranker on | **0.596** | **0.894** | 0.915 | **0.830** | **0.733** |
| agentmemory | 0.468 | 0.809 | 0.872 | 0.745 | 0.599 |
| claude-mem | 0.468 | 0.830 | 0.872 | 0.745 | 0.632 |
| ai-memory | 0.383 | 0.787 | 0.872 | 0.766 | 0.593 |
| mcp-memory-service | 0.277 | 0.745 | 0.787 | 0.596 | 0.484 |

The comparison runs on these 50 questions because the other systems write a
memory in 0.1–2 s, and LongMemEval_S has 25,000 turns for 50 questions. On
47 questions one question is 0.02, so hippo and ai-memory with its reranker
are level here. For
hippo on all 500 questions, see [benchmarks](benchmarks.md#longmemeval).

## ai-memory and hippo, feature by feature

ai-memory 3.7.8 (`05b14e8`) against hippo 0.11.0. *Code* means read in the
source at that commit, *docs* means stated in its documentation and not
checked, *run* means seen while running it here. None of its hooks was run
against a live agent.

| | ai-memory | hippo |
|---|---|---|
| What it captures | prompts, tool calls and session boundaries through hooks, with no LLM; a page per session (docs, hooks in code). The assistant's replies only if you opt in twice (docs) | plain statements in what you type; the agent saves the rest with `remember`. No tool calls, no transcript |
| What it stores | Markdown pages, versioned in git, with a SQLite index (run) that can be rebuilt from them (docs) | short facts in one SQLite file |
| What reaches the agent unasked | at session start, a handoff from the last session and a digest of your habits; a project brief if you turn it on. On a prompt, only a recap you ask for with `reload context` and, if you turn it on, a notice of waiting messages (code) | on every prompt, the memories that clear the threshold, in Claude Code, Codex, Gemini CLI, Factory Droid and Cline; a brief at session start |
| Agents | about 40 in its support matrix, about 30 of them with hooks (docs) | 10, 7 of them with hooks |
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

### Where ai-memory is better than hippo

- **It answers more short facts.** 77% of the held-out set as shipped against
  hippo's 65%, and with its reranker 90% of ours against 83%. The cost is
  that it answers every off-topic question too.
- **At 10 results it finds slightly more short facts**: any@10 is 0.962
  against 0.951 on ours and 0.896 against 0.881 on the held-out set, as shipped.
- **With its reranker it is slightly ahead at 5 on ours and on LongMemEval
  turns** (0.943 against 0.932, and 0.894 against 0.851, which is two
  questions). At 1 hippo is ahead on ours (0.834 against 0.792) and they tie
  on LongMemEval.
- **Breadth.** It captures the session itself, supports about four times as many
  agents, and hands unfinished work from one agent to the next. hippo does
  none of that.
- **Files you can read.** Memory is Markdown under git, with history, that you
  can edit in any editor.
- **Teams.** Accounts, access per project and an audit log, for teams that
  want a server.

hippo is better at staying silent, at ranking long two-person chats, and at
putting a relevant memory in front of the agent on each prompt without a tool
call. It writes several hundred times faster and uses less disk; as shipped,
ai-memory queries faster and uses less RAM ([cost](#cost-of-running-it)).

## End-to-end QA on LongMemEval

The 50 questions `run_qa.py --questions pilot` picks (stratified by type),
each system's results as the reader's context, Claude Haiku 5.5 reading and
Claude Sonnet 5.5 grading, as in [eval/qa](../eval/qa/README.md). *Default*
is what the system returns when the agent does not ask for a number; *k = 10*
is ten results.

| system | setting | QA accuracy | context tokens |
|---|---|---:|---:|
| **hippo** | `recall(k: 20)` | **94%** | 6,644 |
| claude-mem | default (20) | **94%** | 5,913 |
| **hippo** | `recall(k: 10)` | **92%** | 2,778 |
| claude-mem | 10 | 88% | 2,633 |
| agentmemory | default (10) | 86% | 2,821 |
| mcp-memory-service | 10 | 70% | 2,430 |
| mcp-memory-service | default (5) | 62% | 1,151 |
| ai-memory | – | not run | – |
| **hippo** | default `recall` | 62% | 547 |

With 50 questions one question is 2 points: at 10 results hippo is two
questions ahead of claude-mem and three of agentmemory, and at 20 it ties
claude-mem's default. The order follows the retrieval table above.
mcp-memory-service, best on short facts, is last here: LongMemEval turns
are long, and its ranking puts the evidence first for 28% of questions
(hippo 60%). hippo's default reply is sized for an agent's prompt, a tenth
of claude-mem's default in tokens, and loses 30 points against asking for
ten. (Since this run, hippo's default `recall` returns up to 10 memories
about the question: on the same 50 questions with the same reader and
judge it scores 86 to 88% in about 1,070 tokens, and 83.2% on all 500; see
[a fuller reply by default](benchmarks.md#a-fuller-reply-by-default).) The
whole QA run (8 contexts × 50 questions, reader and judge) cost
$2.51.

## Cost of running it

On the same Mac (Apple Silicon, 11 cores), which other work kept at a load
average of 100–300 throughout: the latencies are several times what a quiet
machine gives (hippo's quiet p50 on ours is ~34 ms), and only their order is
worth reading.

| system | write per memory (ours / LoCoMo) | query p50 | peak RAM | disk per 1,000 memories (LoCoMo) | installed size | needs at runtime |
|---|---:|---:|---:|---:|---:|---|
| **hippo** | **0.4 / 5.7 ms** | 212 ms | 280–450 MB | **1.5 MB** | 16 MB binary + 116 MB models | nothing (models fetched once) |
| claude-mem | 262 / 336 ms | 17 ms | 800–990 MB | 3.9 MB | ~280 MB runtime + 117 MB models, Bun | a worker daemon (models fetched once) |
| agentmemory | 50 / 91 ms | 73 ms | 490–530 MB | 10 MB | 930 MB `node_modules` + iii engine + 90 MB model | iii engine + 2 workers + Node daemon (fetched once) |
| mcp-memory-service | 205 / 460 ms | 159 ms | 270–280 MB | 5.7 MB | 200 MB venv + 170 MB models | nothing (models fetched once) |
| basic-memory | 2,650 ms / – | 573 ms | 565 MB | 13 MB (ours) | 370 MB venv + model | nothing (model fetched once) |
| MCP reference server | 7 / 7 ms | 1 ms | 80–120 MB | 0.2 MB | 27 MB | nothing |

Query times are from ours (219 memories, 368 questions); hippo's
p50 includes its cross-encoder rerank.

ai-memory was measured later, so it is not in that table. Back to back with
hippo 0.11.0 on ours, under load (load average 23–36):

| system | write per memory | query p50 | peak RAM | disk, LoCoMo (5,882 memories) | installed size | needs at runtime |
|---|---:|---:|---:|---:|---:|---|
| **hippo** 0.11.0 | **0.4 ms** | 73 ms | 358 MB | **8 MB** | 17 MB binary + 116 MB models | nothing (models fetched once) |
| ai-memory | 249 ms | **31 ms** | **245 MB** | 29 MB with batched commits, more with one per page | 57 MB binary + 87 MB model | a server process (model fetched once) |
| ai-memory, local reranker on | same | 511 ms | 1,464 MB | same | + 250 MB model | same |

ai-memory commits every page to git, and the commits slow down as the store
grows: 0.4 s per memory in the first LoCoMo chat, 1.6 s in the sixth.

None of these systems calls an LLM or needs a
key for anything measured here.

## Where hippo loses

- **Memory and download, against a single small model.** Three sentence encoders are a
  download of 167 MB and make the server take 50 to 80 MB more memory than one did.
- **Short facts, against mcp-memory-service.** Same ranking quality on ours,
  better on the held-out set (any@5 0.874 against 0.837), and more questions
  answered, because hippo's threshold silences answerable questions that
  share no words with the memory. hippo's silence on near misses is what
  that buys, and it is a trade the threshold sweep lets you move
  (`HIPPO_THRESHOLD`), but at no setting does hippo answer as many of the
  held-out questions.
- **Default reply on LongMemEval.** hippo's default `recall` is the shortest
  reply here and ties mcp-memory-service's five results (62%); claude-mem's
  default 20 results get 94%. Agents that ask hippo for 10 get 92%, for 20
  94%.
- **claude-mem's default on long chats.** At 20 results claude-mem matches
  hippo's QA accuracy, and its ranking is close to hippo's at 5 on
  LongMemEval (0.830 against 0.851), though not on LoCoMo (0.556 against
  0.742).
- **Short facts and breadth, against ai-memory.** See
  [where ai-memory is better](#where-ai-memory-is-better-than-hippo).
- **Query latency.** The cross-encoder makes hippo's queries slower than
  claude-mem's and agentmemory's under the same load. Writes are 15× or more
  faster than any other system that embeds.
- **LoCoMo adversarial questions.** hippo is silent on 1%, like everyone else.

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
  reranker, and 0.894 / 0.957 / 0.929 for hippo.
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
- **One store per question.** Each system scoped its stores its own way:
  a database file (mcp-memory-service, hippo's bench), a project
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
  results could differ, at a cost hippo does not have.
- **Our datasets are ours.** The short-fact sets were written for hippo
  (the held-out one by an agent that had not seen its code); LoCoMo and
  LongMemEval are public and hippo was not tuned on LoCoMo.
