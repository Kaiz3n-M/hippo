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
