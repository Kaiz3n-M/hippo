# Result: more than twice as many, and none lost in the stores measured; two of the five bars narrowly missed

The [second version](PLAN.md) run once on three unopened projects with 110 notes each and 30 notes on the user, against the released 0.49.0:

| | 0.49.0 | this build | bar |
|---|---:|---:|---|
| notes that 0.49.0 shows and this build doesn't | | **0** | 0: held |
| notes on how work is done, shown | 11 of 75 | **26 of 75** | 30, and twice as many: **missed by 4**, the second half held |
| the same with 300 plain facts saved after them | 0 of 75 | **16 of 75** | 20: **missed by 4** |
| characters at the start | 1,886, 1,885, 1,856 | 2,642, 2,598, 2,607 | at most 800 more: held |
| median start at 10,000 notes | 42.9 ms | 59.8 ms | at most 20 ms more: held |

Our other sets and gates are compared before each release; they print the same as with 0.49.0.

**We ship it all the same**: nothing shown before is lost, and the gain is large. The bars were not moved and nothing was tuned on these stores.

**What it doesn't show.** 49 of 75 notes on work still don't come at the start: there is room for about seven more, the word list is English, and a rule in words of its own has no sign. Of 36 hard limits that are not about work 10 were shown (8 before), and of 18 facts with a
key 1, as before, in stores this full. No agent was run: whether sessions go better is not measured.

After this run the review found two rare corners where notes were still lost (beside `--newest-notes`, and where rules and news fill the 10,000 characters of a start) and an outdated rule shown beside its newer wording. They are mended in what is released; the
figures above were measured again and came out the same.

## The first version

It ranked such notes above all others within the same room. It held its bars on two unopened stores (16 of 28 general notes, 7 before; 15 and none with 300 later facts; 16 ms more at 10,000 notes). The review then showed what the bars had not asked: in a store
with many notes on work it lost 7 of 7 fresh limits, 6 of 6 facts with a key and some of the user's preferences. It was not released.
