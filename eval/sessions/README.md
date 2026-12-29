# Search of past sessions: how to rank

`hippo-mem sessions search` (`src/transcripts.rs`). The question, written down before measuring: do hippo's models, over the
best word matches, find the answering exchange clearly more often than words alone? If not, words alone.

`python3 dev.py <hippo> <scratch dir> -v`: 20 made-up sessions (with a few lines of everyday chatter each), 48
questions, 26 in the session's words and 22 put differently. Development data, written with the feature; no blind test.

Right exchange first / among the first five (all 48; the 22 worded differently in brackets):

| ranking | first | first five |
|---|---|---|
| words (shipped) | 28 (3) | 33 (7) |
| words, best 20 reordered by the reranker | 29 (5) | 31 (6) |
| every exchange also ranked by the embedding model, fused | 28 (5) | 37 (12) |
| both | 31 (7) | 37 (12) |

Words alone were kept. With both models 4 more of 48 come among the first five, all of them questions worded
differently, and 1 fewer in the session's words: too few to tell from chance at this size, and it would need two
models loaded and a vector per exchange kept. It is the thing to try if users report that search misses. The model
variants were run with a temporary switch that is not in the code.
