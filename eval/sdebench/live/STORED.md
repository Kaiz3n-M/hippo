# What `capture past` kept of the ten pilot decisions

Judged by reading, after the stores were built and before any smoke or pilot session. "Whole" means every part of the benchmark's statement of the decision stands in the notes from that bug's conversation. Strict: what one could guess from the code counts as missing.

| bug | whole | missing |
|---|---|---|
| cachekey | yes | |
| mimemap | yes | |
| rounding | yes | |
| retryjitter | **no** | that 5xx is retried |
| dedupe | yes | |
| featflag | yes | |
| redact | **no** | the list of sensitive keys; that nested values are masked too |
| parseflag | **no** | that `true` and `on` are the whole set (it says to keep `on` and to refuse `1` and `yes`) |
| overage | yes | |
| discount | yes | |

**7 of 10**; the bar is 5. These stores were not used, see below. The 140 other conversations left 316 notes; with them the notes file is 61,000 to 64,000 characters long.

## The stores that the sessions use

The bugs' own conversations were read again after the correction in RULE.md, and judged again before any counted session: **9 of 10** are whole. `redact` and `parseflag` now have what was missing; `retryjitter` still does not say that 5xx is retried.
Nothing in hippo-mem changed between the two. The difference is how much one reading by the model varies from the next, so neither 7 nor 9 is a rate to quote alone.
