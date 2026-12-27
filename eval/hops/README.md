# The second half of an answer

"Is there a gap coming in the alerting for the photo store?" Its disk alarm pages only Tobias, says one note; Tobias is on leave from May, says another. The question names neither him nor his leave. In
the first stage of the comparison with Mem0 (eval/compare), on notes given as they are, hippo answered 17 of 29 such questions and, with both given equal room, 14; Mem0 16 and 16. On facts drawn from conversations Mem0 was ahead: 11 and 12 of 17 against 7 and 7, Haiku writing the notes.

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

**On real servers**, 0.19.1 (in the lower half 0.19.0) and then this; tokens a reply are the same to within one. The first two rows chose the numbers, the others are sets used up before or public ones (LoCoMo: the five conversations of its development part; LongMemEval_S: 70 of its even questions):

| | | all needed in one reply | one fact, in the reply |
|---|---|---:|---:|
| the six projects | small | 98, **127** of 240: +12.1 points (+7.9 to +16.7) | 129, 129 of 139 |
| | large | 74, **109** of 240: +14.6 (+10.0 to +19.6) | 122, 121 of 139 |
| the same, Haiku having added cues to each note | small | 105, **138** of 240: +13.8 (+9.6 to +18.3) | 132, 130 of 139 |
| | large | 77, **120** of 240: +17.9 (+12.9 to +22.9) | 126, 125 of 139 |
| two of them behind 9,750 other notes | | 17, **30** of 87 | 42, 41 of 47 |
| [eval/several](../several/README.md) | alone; 900 more | 105, 107 of 120; 95, 98 | |
| LoCoMo, multi-hop and single-hop | | 43, 44 of 142 | 339, 335 of 418 |
| LongMemEval_S, several and one | | 42, 42 of 49 | 21, 21 of 21 |

Chats gain nothing: a turn of a conversation shares few rare words with the one that completes it. The four single facts lost in LoCoMo are the price to watch.

**Answers** of an earlier form (names not doubled), half of the questions, small, Haiku with up to two further calls: linked right 52.7 to 58.2% of 110 (+5.5, -0.9 to +11.8), wrong 20.0 to 14.5%, further calls 28 to 18; one fact and near-duplicates right 94 and 93 of 98; nothing stored, wrong 3 and 3 of 58.
With all it needed in the first reply Haiku was right in 57 of 61 cases, with a part in 1 of 43. A reader who calls again makes up for some of what the first reply lacks, so answers gain less than replies do.

**Time**, both builds by turns, median: 121.5 and 117.1 ms small, 78.3 and 81.2 ms with 10,000 notes (load 18 to 24 from other work; pair by pair -1.5 and 0.0 ms).

## The rule for the blind test, written before its material exists

**Material.** `gen.py WORK blind`: six other invented projects, the same briefs and counts, 1,000 new unrelated notes. Only counts are looked at before the run. **Builds:** *old* is 0.19.1 (e091a83), *new* this branch on top of it, both release builds of this Mac (SHA-256 9d943fa5c884bbd4... and 9b4a509018e4d32a...).
**Stores** as above, small and large, filled by the old build, notes without cues. Each build answers the calls through two servers in turn, and a third decides where they differ. Haiku 5.5 writes the call of each question once, for both. **Reading:** Haiku answers from the reply with the real definition and may call twice more, each build answering its own calls; one reading; all questions in the small store, the linked ones and those
that nothing answers in the large one. Sonnet 5.6 marks the answers against the reference, without knowing the build. Ranges are 95% over questions (bootstrap, a question's two stores together where both are meant). Run once.

It ships only if all of this holds, *new* against *old*:

1. **Linked, all needed notes in the first reply:** more in each store, the lower end above 0 in each.
2. **Linked, right answers,** mean of the two stores: at least +4 points, the lower end above 0.
3. **One fact and near-duplicates, the needed note in the first reply:** at most 1.5 points fewer in the mean of the two stores. (For near-duplicates it is the one of the three that shares most of its words with question and answer.)
4. **One fact and near-duplicates, right answers,** small: at most 2 points fewer, the lower end above -6.
5. **Nothing stored, wrong answers,** mean of the two stores: at most 1.5 points more, the upper end at most +5.
6. **Linked, wrong answers,** mean of the two stores: not more.
7. **Tokens:** the first reply at most 2% longer in each store; all replies a question together at most 3% longer over all that is read.
8. **Time:** the median `recall`, both builds by turns, no build running: at most 15% more in a small store and in one of 10,000.
9. **10,000 notes** (windrow and gantry behind 9,750 others): linked, all in the first reply, more often; one fact at most one question fewer of about 45.
10. **Silence:** `hippo bench` on every set of the gates gives the same output as the old build, and the prompt hook, which nobody asked, the same bytes on all blind questions (it has a deadline, so on a busy machine a build can differ from itself: a difference counts if it is there again when asked twice more).

The program is [blind.sh](blind.sh). Where both builds show Haiku the same text, it reads it once for both. This costs some 3,600 model calls, at most two at a time. A call cut off by sleep, network or a limit is repeated by the class that makes it, whatever it said. What fails stays out, and no bar is moved.

**Changed after the rule was committed,** before any store or reply existed: the writer put one project's list of cases (marlowe) into an object, four times, and `gen.py` could not read it and stopped. It now takes the list out. Only the form of those answers was looked at; the other five projects were finished and stay as they were.

## Result, 27 December 2026: every point holds

2,466 notes, 576 questions: 259 linked, 139 with one fact, 47 near-duplicates, 131 that nothing stored answers (SHA-256 of the material 516460ee9a999e5e...). Ranges as in the rule.

| | 0.19.1 | this | |
|---|---:|---:|---|
| 1. linked, all needed in the first reply, small | 38.2% | **55.6%** | +17.4 (+12.7 to +22.4), 47 won, 2 lost |
| the same, large | 29.7% | **48.6%** | +18.9 (+13.9 to +23.9), 51 and 2 |
| 2. linked, right answers, both stores | 48.3% | **60.0%** | +11.8 (+7.7 to +16.0) |
| small; large | 51.4; 45.2% | 62.9; 57.1% | +11.6 (+6.6 to +16.6); +12.0 (+6.9 to +17.0) |
| 3. one fact and near, needed note in the first reply (186) | 94.1% | 93.8% | -0.3 (-1.9 to +1.3) |
| 4. their right answers, small | 94.6% | 94.6% | 0.0 (-3.8 to +3.8), 6 and 6 |
| 5. nothing stored, wrong answers | 5.7% | 3.4% | -2.3 (-5.3 to +0.4) |
| 6. linked, wrong answers | 13.9% | 13.1% | -0.8 (-3.7 to +2.1); large alone 14.7 to 15.1% |
| 7. tokens, first reply, small; large | 384.9; 422.7 | 384.8; 422.4 | all replies a question 503.9 to 490.9 (-2.6%); further calls 233 to 207 on 966 |
| 8. median time, small; 10,000 notes | 33.4; 40.8 ms | 33.2; 40.5 ms | load 5, no build running |
| 9. 10,000 notes: linked; one fact | 23 of 83; 38 of 46 | 29; 39 | +7.2 (0.0 to +14.5) |
| 10. gates; prompt hook | | | the same numbers in all eight; 576 of 576 the same |

- In the gates' tables the order of some rows differs. It differs between runs of the old builds too; sorted, the outputs are the same.
- The usage limit cut the second build's reading off once. It was taken up again from the calls already kept; none was made anew for what it said. No two servers differed in a replay. One of 576 calls was not readable, and the question itself was asked instead.
- **What is left:** 40% of the linked questions are still not answered rightly, and in a large store every second one lacks a note in the first reply.
- **What this does not show:** material and marks come from one model (Sonnet 5.6), the reader is another small one (Haiku 5.5), one reading each. The notes are invented, short and tidy. In chats (LoCoMo) nothing is gained and 4 of 418 single facts left the reply. With 10,000 notes only replies were compared, not answers.
- Cost: 5,405 calls, $35.81 at list price; 3,580 and $19.62 of it for the blind test.
