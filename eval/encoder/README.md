# A sentence encoder for the wider reply

When an agent calls `recall` it gets what matches and then what is close
([`eval/ask2`](../ask2/README.md)). In large stores the memory that answers is
often not among the close ones, and re-mixing the scores there are did not help.
Would a small contextual sentence encoder? An earlier
study used one to decide between an answer
and silence, and it answered questions it should not have. Here it decides
nothing of the kind: what matches is as it is, hooks and the session brief are as
they are, and the encoder may only choose and order the close lines.

## The rule, written before anything was measured

**Data.** Sets A (`eval/closest/blind.json`) and B (`eval/ask/setB.json`), 320
answerable questions and 200 others, both used up as blind sets. Stores of 160,
1,160 and 5,160 memories, made by `eval/ask2/mix.py` from `eval/ask/fill.jsonl`.
Baseline: the frozen second version, commit `f1e6fed`, through its real server.
"Held" means that the expected memory's text is in the reply.

**Replay.** Offline and in Python. It counts only if, with today's ordering, it
gives the held figures of the real server within 2 of 320 in every store.

**Tuning.** One setting for all store sizes. Five folds, with questions on one
memory in the same fold; encoder, text encoded, way of use and the at most two
numbers are all chosen on four folds (most held over the three stores) and
counted on the fifth; mean of 20 random divisions into folds.

**Worth building** only if all of these hold for that cross-validated figure:

1. At least 15 more of 320 held at 1,160 **and** at least 15 more at 5,160, each
   with at least twice as many gained as lost.
2. At 160 memories at most 2 fewer held.
3. The same token budgets (350 when nothing matches, 60 beside a match), and on
   average no more than 3% more tokens a reply, on answerable and on
   unanswerable questions alike.
4. The gain is not the filler's doing. The filler names its owner in every text,
   which the sets' memories often don't. So the chosen setting is also counted
   with sets A and B as each other's distractors, and with 1,000 and 5,000
   distractors that name nobody (LoCoMo turns without the speaker's name). It
   may lose nothing in the first, and must gain at least 8 in each of the others.
5. LoCoMo, run once with the setting chosen on everything: the share of
   answerable questions with evidence in the reply is no lower than today.
6. At most 100 MB more to download, a licence that is clearly permissive for the
   weights, and at most 15 ms more for a warm `recall` (median, 4 threads).

If one fails, the recommendation is not to build it. No Rust is written here
either way.

## Result, 2026-12-22: worth building, in its simplest form

**Order the close lines by the encoder's similarity alone, over the whole store,
with the key in the encoded text.** Nothing else changes. That form meets all
six points. The setting that won the search (the encoder's 60 nearest,
reranked, plus 4 times the similarity) finds no more and **fails point 6**: it
gives the reranker some 40 more pairs, and 40 more cost hippo 20 ms a recall
(89 to 109). The simple form was preferred after that was measured. It
has no tuned number, but the choice was made with all figures known.

Held, of 320, counted out of fold (mean of 20 divisions; gained and lost):

| | 160 | 1,160 | 5,160 |
|---|---:|---:|---:|
| `f1e6fed`, real server | 307 | 255 | 214 |
| the same, replayed | 307 | 255 | 215 |
| everything chosen in the folds, 12 encoders | +9.6 | +34.5 (36.0, 1.5) | +41.6 (47.4, 5.8) |
| **encoder alone, encoder and text chosen in the folds** | **+9.8** | **+33.4 (36.6, 3.2)** | **+43.4 (48.4, 5.1)** |
| encoder alone, without keys or hints | +9.9 | +19.8 (24.8, 5.1) | +25.9 (30.8, 4.9) |
| today's candidates, reordered with an encoder | +4.5 | +15.2 | +10.2 |
| wider candidates, order by the reranker alone | -6.0 | +3.0 | +14.8 |

The folds choose `gte-small` with the key nearly every time. On all questions
it holds 317, 289 and 259. (255 and 214 are not the 251 and 211 of
`eval/ask2`: probably another draw of distractors, which was not checked. The
search of mcp-memory-service, imitated with all-MiniLM-L6-v2 and ten results,
holds 317, 269 and 234 here, and its real server held 317, 268 and 234 there.)

### By encoder

Held at 160 / 1,160 / 5,160. "Out of fold": text and use chosen in the folds.

| encoder | licence | download, MB | alone, bare text | alone, with key | reranked, with key | out of fold |
|---|---|---:|---|---|---|---|
| gte-small | MIT | 67 | 314 / 275 / 234 | **317 / 289 / 259** | 317 / 291 / 259 | +9.6 / +34.6 / +42.0 |
| mdbr-leaf-ir | Apache-2.0 | 92 | 317 / 275 / 241 | 318 / 285 / 253 | 318 / 288 / 255 | +10.8 / +31.9 / +38.5 |
| mdbr-leaf-mt | Apache-2.0 | 93 | 315 / 272 / 239 | 318 / 281 / 253 | 318 / 284 / 255 | +9.8 / +29.4 / +40.8 |
| granite-embedding-30m | Apache-2.0 | 62 | 310 / 265 / 242 | 316 / 281 / 250 | 315 / 281 / 252 | +9.0 / +28.3 / +35.9 |
| granite-embedding-small-r2 | Apache-2.0 | 99 | 308 / 270 / 238 | 311 / 280 / 249 | 312 / 282 / 252 | +4.7 / +26.5 / +34.6 |
| all-MiniLM-L6-v2 | Apache-2.0 | 91 | 315 / 268 / 234 | 316 / 276 / 250 | 316 / 281 / 251 | +8.8 / +26.3 / +32.8 |
| arctic-embed-xs | Apache-2.0 | 91 | 305 / 265 / 225 | 313 / 271 / 239 | 314 / 274 / 243 | +7.0 / +20.9 / +27.2 |
| Winzling-Embed (4 bits) | MIT | 40 | 313 / 256 / 223 | 313 / 262 / 231 | 313 / 268 / 229 | +5.8 / +12.4 / +11.9 |
| blink-8M (static) | MIT | 31 | 288 / 230 / 204 | 299 / 246 / 220 | 300 / 250 / 225 | +1.2 / +8.0 / +8.6 |
| arctic-embed-s | Apache-2.0 | 134, too big | 315 / 261 / 229 | 316 / 277 / 241 | 316 / 277 / 245 | +9.9 / +22.9 / +31.9 |
| e5-small-v2 | MIT | 134, too big | 306 / 246 / 215 | 316 / 278 / 248 | 316 / 280 / 247 | +8.3 / +22.2 / +28.4 |
| bge-small-en-v1.5 | MIT | 134, too big | 312 / 236 / 207 | 315 / 268 / 236 | 315 / 269 / 236 | +7.9 / +19.6 / +21.8 |

Weights from the publishers' own Hugging Face repositories, licences as on the
model cards. New since the last study: granite-small-r2, blink-8M and Winzling,
found among the Hub's small models up to today. The other recent small ones
seen are non-commercial, for other languages, need their own code, or are copies.
Glossary hints made no steady difference; rank fusion with today's order did
about as well as the encoder alone.

### Is it the key? Is it the filler?

The filler has no keys, so in the encoded text it was given invented ones
(`cinderanvil.eslint`). In the hostile version every distractor gets a key shaped
like the set's own (`user.sourdough`). "Free step": no encoder; the key
goes into today's static vector and into what the reranker reads, and the 60
nearest by that vector join the candidates.

| distractors | keys | today | free step | gte-small alone |
|---|---|---:|---:|---:|
| sets A and B, each other's | their own | 293 | 297 | **308** |
| 1,000 naming an owner | invented | 255 | 278 | **289** |
| | hostile | 255 | 273 | **286** |
| | none | 255 | 256 | **275** |
| 5,000 naming an owner | invented | 215 | 244 | **259** |
| | hostile | 215 | 236 | **253** |
| | none | 215 | 219 | **234** |
| 1,000 naming nobody | hostile | 231 | 247 | **268** |
| | none | 231 | 232 | **261** |
| 5,000 naming nobody | hostile | 207 | 216 | **248** |
| | none | 207 | 208 | **229** |

So the filler is not the reason: against distractors that name nobody the gain is
as large. But **part of it is the key, and that part needs no encoder.** Today
the key's words are in the keyword index but not in the vector or the
reranker's text. The free step gives half or more of the gain where the
distractors name an owner, and little where they don't. What the encoder adds
to it is 11 to 32 questions of 320.

### Where the misses are

| | 1,160: today | gte-small, reranked | 5,160: today | gte-small, reranked |
|---|---:|---:|---:|---:|
| held | 255 | 291 | 215 | 259 |
| not among the 60 candidates | 37 | 5 | 79 | 18 |
| among them, no room beside a match | 19 | 21 | 19 | 36 |
| among them, ranked out, no match | 9 | 3 | 7 | 7 |

The encoder repairs the first line. What is left is mostly the 60 tokens beside
a match: something else matched, wrongly, and only two close lines fit.

By kind, with the encoder alone: plain questions (120) stay at 120, 119 and
120; reworded ones (200) go from 187, 136 and 95 to 197, 170 and 139. Replies
get less than 1% longer, on unanswerable questions too (276, 312 and 332
tokens, from 276, 311 and 330). Whether *what* they now show misleads a reader
more often was not measured.

**LoCoMo**, run once: evidence in the reply for 1,239 of 1,536 today (1,235 from
what matches, the documented figure), 1,264 with the winning setting (27
gained, 2 lost), 1,259 with the encoder alone, in the same run. LoCoMo's
turns have no keys. "Today" is replayed there, not read from the server.

### Costs, `gte-small`

- **Download** 67 MB (half floats) on top of 121. **Vector:** 384 numbers, 1.5 KB; as
  bytes 384 B, with the same number held in all three stores.
- **Time:** 8.6 ms for a question, 8.7 ms for a memory, 377 memories a second to
  fill an old database, in PyTorch on 4 threads and a busy machine. A
  6-layer encoder takes 6.7 ms there and 1.3 ms in ONNX Runtime, so expect some
  3 ms for these 12 layers in a faster runtime; hippo's own was not timed.
  A database of 5,000 fills in about 13 s.
- **Memory** (worked out, not measured): about 85 MB for the layers as 32-bit
  floats, the word table staying in the mapped file as the reranker's does.
  **Start-up:** 60 to 90 ms to load a 6-layer one in ONNX Runtime. Hooks need none
  of it.
- **In hippo:** the encoder in `src/rerank.rs` is a BERT of this shape. To change:
  weight names without the `bert.` prefix, no classifier, and the mean over all
  tokens instead of the first one, so the last layer's shortcut must go.
  The word table already reads half floats. The leaf models need one more matrix;
  arctic-xs reads the first token as is; the granite ones are another
  architecture. Beyond that: a second vector per memory, with a tag for model and
  key, and filling in the background with today's order until it is done.

### Against the rule

| | |
|---|---|
| Replay within 2 of the real server | holds: 0, 0 and 1 off |
| 1. 15 more at both sizes, twice as many gained as lost | holds: +33.4 and +43.4 |
| 2. at most 2 fewer at 160 | holds: 9.8 more |
| 3. tokens, at most 3% more | holds: under 1% |
| 4. not the filler's doing | holds: +15; +30 and +22 without keys, +37 and +41 with hostile ones |
| 5. LoCoMo no lower | holds: +20 of 1,536 |
| 6. download, licence, time | holds for the encoder alone; **fails for the winning setting** (about +20 ms, and the encoding) |

### Doubts

- Held is not answered. A reader used 91 to 93% of what our replies held; with
  the encoder that has to be measured again, on a new blind set.
- Sets A and B are two authors' and used up, and the ask2 reply was shaped on
  them. The folds guard against choosing among settings, not against that.
- The free step was tried in few forms, after the main search and outside
  the folds. It should be built first, and the encoder judged against it.
- All of it is English and short facts.

`run.sh` does the whole study; the scripts beside it say what each part is.
