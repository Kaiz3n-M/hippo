# The second half of an answer

"Is there a gap coming in the alerting for the photo store?" Its disk alarm pages only Tobias, says one note; Tobias is on leave from May, says another. The question names neither him nor his leave. In
[stage 1 against Mem0](../compare/BIG3.md) hippo and Mem0 both answered only 45 to 59% of such questions.

## Where they are lost

**Stage 1** (used for causes only): 29 linked questions, hippo as it is, equal room. 15 misses: in **12** one of the two notes was not in the reply, not even in 4,000 characters; in **3** both were and Haiku did not use them. With both in the reply 14 of 17 were right, with one 0 of 12.

**New development material** ([gen.py](gen.py)): six invented projects with 245 notes each, 240 linked questions, 139 with one fact, 48 with near-duplicates, 130 that nothing stored answers. Sonnet 5.6 wrote them, told of no tool, by two different briefs; a question was kept only
if two readers with all notes before them got it right. "Small" is a project alone, "large" has 1,000 unrelated notes more. Haiku 5.5 wrote each call from `recall`'s own definition.

| hippo 0.19.0, 240 linked questions | small | large |
|---|---:|---:|
| all needed notes in one reply | 98 | 74 |
| a note missing, but another needed one among the reply's first three | 89% | 86% |
| missing notes, by the encoders' order: 11th to 20th | 26 | 11 |
| 21st to 50th | 56 | 26 |
| further down | 82 | 157 |
| in the first ten, but no room left | 4 | 5 |

So **the first note is nearly always there, and the second is not even a candidate**: it has nothing to do with the question's words or meaning. A better order, more room or a stricter choice cannot bring it in. Haiku seldom notices that something is missing: with half of the answer before it,
it called again in 22 of 64 cases, and was then right in 14.

## What was tried

Replayed from the vectors and scores of the real server, every reply as long as it was; two memories added behind the first three unless it says otherwise. All needed notes in the reply, of 240 linked questions, and the right one, of 139 with one fact. Weights were fitted on five projects and tried on the sixth.

| | linked: small, large | one fact: small, large |
|---|---:|---:|
| 0.19.0 (replayed) | 97, 71 | 129, 123 |
| **rare words that the best match shares** (without those asked with), and nearness to the question | 127, 114 | 128, 121 |
| the same from the first three memories, all alike | 110, 98 | 128, 120 |
| nearness of the two notes by the encoders in place of shared words, by rank 1 to 2 only | 37 of 201, 22 of 210 found; shared words 73, 71 | |
| the question and the best match encoded together, a second search | 109, 89 | 129, 122 |
| shared words, and that second search | 130, 116 | 129, 122 |
| shared words, and the reranker reading (best match, candidate), five weights | 126 to 129, 105 to 110 | 129, 122 |
| the reranker reading (question + best match, candidate) | 118 to 125, 102 to 110 | 129, 121 |
| from the first link on to a third note | 122, 109 | 128, 120 |
| one, three, four memories added | 124, 108; 135, 127; 146, 129 | 129, 122; 126, 118; 125, 114 |
| a memory that covers the words of the question the first three leave out | 98, 70 | 131, 125 |
| **two when reranker and encoders agree on the best match, else one** | 128, 111 | 129, 122 |
| **the same, a word written as a name counting double** | 131, 115 | 129, 122 |
| pairs of words that stand together in both, digits counting more | 125 to 128, 107 to 110 | 129, 121 |

(Rows three, nine and ten were fitted with the notes' length as a feature, which was dropped: our filler notes are longer than the needed ones, so it was a fault of the material that helped.)

- **A graph of shared entities** is what this is, one step wide: every rare word is a node. A list of names, tools and files alone misses "heron", "the web-admin alias" and "release 4.8", which are half of the links.
- **Where the two disagree on the best match**, nothing is gained for single facts and four are lost, so only one memory is added there.
- **A line that names what is not shown** ("3 more with ...") was looked at and not tested: the words were mostly noise.

**From papers** (found by search, read in extracts): spreading activation over a graph ([2512.15922](https://arxiv.org/abs/2512.15922)), gating each step by nearness to the question ([2606.30133](https://arxiv.org/abs/2606.30133)), judging a candidate given the bridge ([BridgeRAG, 2604.03384](https://arxiv.org/abs/2604.03384),
with a language model). Here the gate is the encoders' score; the judge, with our small reranker, added nothing.

**Why not a failed idea again.** `Following a name` lifts what shares a capitalised name with the first three by 0.025: too little for a note that stands 100th, and no name in small letters. [eval/reach](../reach/README.md) made replies longer by the encoders' lead. Neither gives a place to a note the question does not point to.

## What changes

In a `recall` reply with the encoders' order, the best match leads to up to two memories, placed behind the first three: those with the highest sum of nearness to the question and 0.65 times the share of rare words (squared rarity, words of the question and of `also` left out, a name double).
The reply keeps its length, so they take the place of the last ones. No model, no file, no word in a tool's text. The prompt hook, `about`, `remember`'s note on an older memory, `k` above 10 and stores without the encoders are as they were.

On real servers, the first form (always two, names not doubled) and then what is tested below:
