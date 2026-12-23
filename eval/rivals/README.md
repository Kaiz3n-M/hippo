# ai-memory on the questions of set G

mcp-memory-service is the only other tool that has answered set G ([`eval/whose`](../whose/BLIND.md)). ai-memory, with its optional local reranker, answered the most short
facts in [the comparison](../../docs/comparison.md), so it is the one to run next.

## The rules, written before ai-memory saw a question of set G

**Arms**, both stores, all 770 questions, three readings by Haiku 5.5, judged as before (Haiku 5.5, Sonnet 5.5 the doubtful ones, split answers labelled by hand without arm or store in view):
- **hippo 0.14.0**: its replies of the blind run, as they are. Nothing was changed after that run but the address of the model files and the version.
- **ai-memory 3.7.8 with `AI_MEMORY_RERANKER=local`**: the main comparison.
- **ai-memory 3.7.8 as shipped**, without it.

**How ai-memory is used** ([`aimemory.py`](aimemory.py)): its MCP server, no LLM (its default), one project per namespace, one page per memory, `workspace` and `project` with each call as its
instructions ask. A key is the page's path, so that a later memory under the same key replaces the page. `memory_query` gets the question and nothing else, ten hits as by default.
- Its snippets cut longer pages, and an agent would have to choose which to read with `memory_read_page`. Here every page found is shown whole. That can only help it. Tokens are counted by what `memory_query`
  sent, without any such reading.
- Personal memories: its cross-project profile, or in each project with a tag. Titles: the memory's first words, or none. Chosen on the used-up set F, small store, with the reranker, by the expected memory
  being in the reply: profile without titles **307** of 320, profile with titles 306, project without titles 301; project with titles was stopped, as it was slow. The first is also what its documentation says for personal preferences.

**What may be written**, for each store by itself, hippo against ai-memory with the reranker: "ahead" or "behind" only with p < 0.05 (right answers, sign-flip test over groups); "level" only when p is at
least 0.05 and the 95% range stays within 7.5 points (small) or 10 (large) on both sides; otherwise "no difference shown". The same words for ai-memory as shipped. Whatever comes out is published, on the
comparison page too.

**What this is not.** Set G is ours and was written to test hippo; hippo's result on it was known before this run and is why these questions were at hand. hippo was not tuned on it. ai-memory is made to capture whole
sessions by itself and to keep long pages; short facts one by one are hippo's ground, not its own. Its pages carry no date in a reply, so of two that disagree a reader cannot tell the later one unless both had one key.

**Changed after ai-memory's replies were collected and before any was read by a model:** one reading of each reply, not three, for hippo too (its first). ai-memory's replies are some 1,800 tokens
long, and three readings would have cost about $16. In the blind run the three readings of an arm differed by at most 3 right answers of 320. Known by then: in how many replies the expected memory is (308 and 238 of 320
as shipped, 303 and 241 with the reranker; hippo 315 and 281).

## Result, 2026-12-23

**hippo is ahead of ai-memory with its reranker in both stores, and ahead of ai-memory as shipped in the large one; in the small one those two are level.** One reading of 770 questions, percent.

| store | questions | | hippo 0.14.0 | ai-memory, reranker | ai-memory as shipped |
|---|---|---|---:|---:|---:|
| **alone** | answerable (320) | right | **98.1** | 93.8 | 95.6 |
| | | wrong | 0.3 | 0.6 | 0.6 |
| | – reworded (200) | right | 97.5 | 90.0 | 94.0 |
| | unanswerable (450) | wrong | 0.4 | 0.2 | 0.7 |
| | all (770) | tokens a search reply | **291** | 1,833 | 1,825 |
| **with 1,000** | answerable (320) | right | **86.6** | 74.1 | 73.4 |
| | | wrong | 0.9 | 2.8 | 2.2 |
| | – reworded (200) | right | 78.5 | 59.5 | 57.5 |
| | unanswerable (450) | wrong | 0.9 | 2.0 | 1.1 |
| | all (770) | tokens a search reply | **304** | 1,822 | 1,807 |

| hippo against | alone | with 1,000 |
|---|---|---|
| ai-memory, reranker | +4.4 (95% +1.9 to +6.9), p = 0.001: **ahead** | +12.5 (+8.1 to +16.9), p = 0.0001: **ahead** |
| ai-memory as shipped | +2.5 (+0.3 to +4.7), p = 0.058: **level** | +13.1 (+8.7 to +17.5), p = 0.0001: **ahead** |

- **Why:** the expected memory is in more of hippo's replies, 315 against 298 and 303 alone, 281 against 237 and 234 with 1,000 more (by the judges' reading of the text; the script's own count is up to 5 higher).
  With the memory in front of it the reader answers right from either tool in 97 to 99% of cases.
- **Level elsewhere:** plain questions (98 to 100% for all three), and personal ones: 40, 38 and 39 of 40 alone, 39 of 40 for all three with 1,000 more. Its profile keeps those apart from the project's pages. On wrong answers to unanswerable
  questions no difference is shown.
- **ai-memory is better** on the 50 off-topic questions, 50 right against hippo's 48: hippo's reader twice said that nothing was stored instead of answering. And it is faster as shipped, 11 to 14 ms a search against about 80 (206 with the reranker).
- The reranker did not help it here, though it did on our older short facts.
- **Tokens** are what the search tool sent: JSON with ids, paths and ranks, ten pages, and up to ten more of the profile. Reading a whole page would come on top.
- **Labels.** 3,292 different answers, judges alike on 93.3% (kappa 0.87). I, a model too, labelled the 219 split ones and 40 agreed ones before any total: 198 as Sonnet, 18 as Haiku, 3 as neither; all 40 confirmed. **Not fully blind:** 82 of
  the 259 answers cite a page path, which only ai-memory has. Haiku counted many such right answers as wrong, so its labels alone are harsher on ai-memory (hippo +7.5 and +14.7). With Sonnet's alone, which has no part of mine, it is +4.7
  and +12.8: the same words.
- $6.51 at list price beyond the blind run.
