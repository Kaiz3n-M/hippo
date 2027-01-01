# Searching with the code a message names: no

31 December 2026. [Plan](PLAN.md), with its bars, committed before anything was measured
(27565d6). **Step 1 said no, so nothing was built.** No model but hippo-mem's own, no session
of an agent. Script: [replay.py](replay.py), with the released 0.39.0; figures:
[choose.json](choose.json), [choose.after.json](choose.after.json).

On the choosing half (10 projects, 58 tasks, 38 with a decision; one store of 685 notes),
parts of the decision in view, at no more notes than today:

| | parts in view | points gained (95% by project) | wrong notes |
|---|---:|---:|---:|
| today | 37.7% | | 34 |
| **best setting**: names and definitions, searched as the hook does, the message keeps its first 3 | 40.8% | **+3.1 (-0.9 to +6.8)** | 31 |
| definitions alone, best | 39.3% | +1.5 (-4.2 to +7.9) | 31 |
| names split into words alone (no file read), best | 36.8% | -0.9 (-8.3 to +4.3) | 29 |

Step 2 needed +8 with the range above 0. The best of 162 settings has less than half, and
its figure flatters, being the best. The held-out half and sde-bench were not run.

**Why.** A place given to what the code finds is taken from a note that the message found,
and the two are about equally good. The code does find needed notes, but so does the
message, further down its own list. Added after step 1 had failed, and without a bar: what
each second search brings when its notes are **added** to today's instead of taking places.

| second search | 2 more places | 10 more places |
|---|---:|---:|
| the message's own words, as `recall` ranks them | +12.7 (+7.7 to +17.5) | +29.4 (+17.6 to +41.0) |
| names and definitions, as `recall` ranks them | +13.6 (+6.1 to +22.6) | +27.0 (+15.4 to +38.2) |
| names and definitions, as the hook searches | +13.2 (+5.7 to +20.9) | +20.2 (+9.0 to +32.0) |
| names alone, as `recall` ranks them | +5.7 (+2.6 to +8.6) | +17.1 (+9.2 to +26.3) |

(With "2 more" 1.2 to 1.8 notes were added to a message on average, with "10 more" 4 to 6.)
So the code is no better a lead to what is missing than the message's own ranking. What
those points would cost in notes that do not apply was not counted.

**What this does not show.**

- A merge inside the search (the text as a wording before the reranker, or fused ranks) was
  not tried; only the two results were merged. Nor was it tried with the notes that come
  along from the same conversation worked out anew.
- Every one of these tasks names a file or a function. Of real prompts about one in three
  names the file ([trail](../trail/README.md)), so a gain there would be smaller still.
- The definitions were short (a median of 235 characters searched with), so the caps of 700
  and 1,500 hardly differ. New functions that do not exist yet leave little to read.
- The definitions are found by a few lines of Python, not by a parser.
- Time was not measured: a second search with the reranker in the hook would not obviously
  have fitted in 15 ms.
- Invented projects, one store of 20 of them under one name.
