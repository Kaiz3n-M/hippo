# The order of a reply: matches with a head start

## What changes

A `recall` reply has two parts. First what **matches**: up to three memories in the order of the reranker, which reads the question as it was put. Then what
is **close**: in the order of the sentence encoders, which read the question and its other wordings (`also`). So a match opens the reply also when the encoders
put ten others before it.

`mix` changes **only the order of the lines**. Which memories are in the reply, how each is written, and how many tokens it has stay the same. A match keeps a head start
over what is close, no longer a guarantee: it stands before the first close memory whose cosine (the mean of the three encoders, with the bonus for a shared name) is not above its own plus
0.018 for the first match, 0.012 for the second, 0.007 for the third. What is close keeps its own order. A memory that another in the reply says has changed stays behind it. A
reply with a playbook, a timeline, a larger `k`, no match, or without the encoders is as it was.

**Why it should help.** The tool says "best first", and a reader believes it: in [eval/learn](../learn/README.md) an answerable question whose memory stood first was answered right in 93 of 100 cases, one whose memory
stood second or third in about 75. The reranker chooses its first match without the other wordings, and on those worlds it was wrong about one time in four with 1,000 memories more.
The numbers come from a ranking fitted there on two worlds each and tried on the other.

**What could go wrong.** The encoders are worse than the reranker at telling "the staging port" from "the production port"; questions that need several memories gain nothing from
order; the head start rests on the scale of these three encoders.

## It fails on development data, and is not built (2026-12-24)

**The earlier gain does not come back.** `mix` was worth +2.4 points of right answers in eval/learn (+0.1 to +4.7, seen afterwards). That reader was given a short prompt of our own, not the
definition an agent gets with `recall`. The same replies were read once more by Haiku 5.5 with the real definition, the call, the dates and the line on personal memories (`reread.py`; one
reading a reply, 928 questions, 888 with a different reply). In points, with 95% ranges over notes:

| | right, 760 answerable | wrong, 760 answerable | wrong, 168 with nothing stored |
|---|---:|---:|---:|
| `mix` against `now` | **-0.9 (-2.9 to +1.0)**, +24 -31 | +0.4 (-0.1 to +1.0) | 0 |
| `count` against `now` | +2.2 (-0.3 to +4.6), +53 -36 | +0.5 (-0.4 to +1.4) | -0.6 (-1.8 to 0) |
| `count` against `mix` | +3.2 (+1.0 to +5.3), +56 -32 | +0.1 (-0.8 to +1.1) | -0.6 (-1.8 to 0) |

On the 103 answerable questions where `mix` moved the right memory up, 85 answers were right before and 84 after.

**There is little to gain from order at all.** From the graded answers of the runs on sets F, G and H (`place.py`; hippo's own replies and definition, 320 answerable questions a store, the newest build of each run):

| | right memory first | later | right when first | when later | most a perfect order could add |
|---|---:|---:|---:|---:|---:|
| F small / large | 251 / 171 | 56 / 88 | 99.2 / 98.2 | 95.8 / 93.9 | 0.7 / 1.7 points |
| G small / large | 274 / 201 | 41 / 80 | 99.9 / 99.8 | 99.2 / 95.4 | 0.1 / 1.1 |
| H small / large | 229 / 191 | 80 / 88 | 99.1 / 99.3 | 99.2 / 97.3 | 0.2 / 0.7 |

The questions differ too: for the same question, with the right memory first in one build and later in another, 238 pairs, first is worth +0.4 points. The 93 against 75 above were mostly easy questions against hard ones. A model
reads the ten lines it gets. What helps is another right memory in the reply, not a better place for one that is there.

**`count`** gained where a memory came into the reply that was not there: 14 did (11 answered right, none before), 3 fell out (all 3 answered right before). Against `now` its range holds 0. These worlds have 30 of 70 notes asked for six times
each, which is what counting feeds on, and sets F, G and H have no repeated use to try it on. So it is not shown either, and was not built.

**Not done.** The reordering was written in Rust but never compiled (the machine had too little free swap), so `mix` itself was not replayed on sets F, G and H: what is said of them is the ceiling above. No new worlds, no regression
gates: nothing in hippo changed. Questions that need several memories were not read; `mix` shows the same memories, so it could only have changed how they are read.
