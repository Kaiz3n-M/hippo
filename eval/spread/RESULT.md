# Result: all bars held

Run once on the two stores nobody had opened ([plan](PLAN.md)), with the released 0.49.0 and this build. General notes shown at the start of a session:

| | 0.49.0 | this build | bar |
|---|---:|---:|---|
| 80 notes, two stores | 7 of 28 | **16 of 28** | at least 14, and twice as many |
| with 300 plain facts saved after them | 0 of 28 | **15 of 28** | the same |
| median start at 10,000 notes | 41.7 ms | 58.0 ms | at most 20 ms more |

On the two stores it was built with, 5 and 21 of 28.

**What gives way:** of the 80-note stores, notes about one part went from 17 to 11 and plain facts from 9 to 6.

**What it doesn't show:**

- 12 of 28 general notes still don't come. The word list is English, and a rule in words of its own ("Noor wants to see the licence first") has no sign. The start has room for about 15 notes.
- One writer made all four stores, and the 300 facts are of one template, which speaks of no work.
- No agent was run: whether sessions go better is not measured.
- The first build took 25.5 ms more at 10,000 notes, over the bar. The lookup was then made cheaper, with the same notes chosen on all four stores; the times above are of that build. An attempt in between showed none of the old notes, which
  the comparison found and a test now holds.
