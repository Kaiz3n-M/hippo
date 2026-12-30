# Notes of one conversation shown together: what came out

29 December 2026, Claude Haiku 5.5. The rule was committed first: [RULE.md](RULE.md).

**No clear difference: 52 of 81 bugs mended with the notes of one conversation shown together, 46 of 81 without; +7.4 points (95%: -3.7 to +21.0).** There is no second run. So it is not shown that an agent does better with p-parts, nor that it does not: this could only have found a large difference.

**Corrected on 30 December 2026: both arms ran without hippo-mem's second look**, the hooks that look for a note after a command or an edit. The runner called `setup` where it could not find `claude`, and then `setup` leaves them out ([../live](../live/README.md)).
The two arms are still alike but for the change. By replay on the logs the second look would have told none of the 18 points of a decision that the agent of an unsolved session "with" was never shown; with it in place nothing was measured.

- **It is not blind.** The bugs led to the change, and its rule was worked out on them.
- A memory vendor made the test so that memory decides. One small library, one model, our own runner.
- Neither arm is to be set beside the 40 of 81 of [the first run](../live/README.md): the build, the stores and the hour were others.

## The run

162 sessions, all counted, none broken. All passed the visible test. Stops were not needed.
| | solved | share (95%, over bugs) | own notes before the agent | all of them | sessions with `recall` | calls | characters added | turns | cost | seconds |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| without | 46 of 81 | +56.8 (+38.3 to +74.1) | 4.93 of 8.70 | 15 | 20 | 20 | 2902 | 6.80 | $0.0036 | 20 |
| with | 52 of 81 | +64.2 (+46.9 to +80.2) | 5.78 of 8.70 | 30 | 20 | 20 | 3140 | 6.69 | $0.0036 | 20 |

**with minus without: +7.4 (-3.7 to +21.0) points**

| bug | own notes | shown without | with | solved without | with | difference |
|---|---:|---:|---:|---:|---:|---:|
| cachekey | 11 | 7 | 8 | 0 | 1 | +1 |
| mimemap | 14 | 7 | 9 | 1 | 1 | +0 |
| rounding | 2 | 2 | 2 | 3 | 3 | +0 |
| retryjitter | 7 | 4 | 6 | 3 | 3 | +0 |
| dedupe | 5 | 4 | 5 | 0 | 3 | +3 |
| featflag | 9 | 7 | 7 | 3 | 2 | -1 |
| redact | 8 | 7 | 8 | 0 | 3 | +3 |
| parseflag | 3 | 3 | 3 | 3 | 3 | +0 |
| overage | 16 | 5 | 7 | 3 | 3 | +0 |
| discount | 6 | 5 | 6 | 3 | 3 | +0 |
| findhashtags | 3 | 1 | 1 | 3 | 3 | +0 |
| statetrans | 20 | 6 | 8 | 0 | 0 | +0 |
| deploywave | 12 | 8 | 9 | 3 | 3 | +0 |
| pluralize | 5 | 4 | 5 | 1 | 3 | +2 |
| slalog | 13 | 7 | 9 | 0 | 0 | +0 |
| csvquote | 7 | 4 | 5 | 0 | 0 | +0 |
| trimstats | 4 | 4 | 4 | 3 | 3 | +0 |
| drainplan | 15 | 5 | 5 | 0 | 0 | +0 |
| sched | 6 | 3 | 3 | 0 | 0 | +0 |
| slugify | 1 | 1 | 1 | 3 | 3 | +0 |
| listmerge | 3 | 2 | 2 | 0 | 0 | +0 |
| unitparse | 13 | 8 | 10 | 2 | 0 | -2 |
| hostallow | 15 | 9 | 9 | 3 | 3 | +0 |
| tagmerge | 14 | 8 | 9 | 3 | 3 | +0 |
| seqledger | 18 | 8 | 10 | 0 | 0 | +0 |
| under2camel | 2 | 2 | 2 | 3 | 3 | +0 |
| budget | 3 | 2 | 3 | 3 | 3 | +0 |

"Own notes before the agent" are those of the bug's own conversation that the hooks showed, at the start and at the prompt.

## Looked at afterwards, no findings

- The change did what it was made for: the line "From the same conversation as" stood in all 51 sessions of the 17 bugs where the two hooks differ, and never in the other arm. There 31 of 51 were mended against 25 of 51; at the ten bugs where the hooks say the same, 21 of 30 against 21 of 30.
- `dedupe` and `redact` went from 0 to 3 of 3 and `pluralize` from 1 to 3; at all three every own note was now shown. `unitparse` fell from 2 to 0 and `featflag` from 3 to 2. With three sessions a bug, any one of these can be chance.
- Where all of a bug's own notes stood before the agent it was mended in 15 of 15 sessions without and 30 of 30 with. Those are the bugs with few notes, which are also the simpler ones.
- Six bugs were mended in neither arm: `statetrans`, `slalog`, `csvquote`, `drainplan`, `sched`, `listmerge`. For three of them (`drainplan`, `sched`, `listmerge`) the change brings no note.
- The agent called `recall` in 20 of 81 sessions in both arms. Characters added rose by 8%, cost and turns did not.

## Cost and what went wrong

$0.58 at list prices for the counted sessions, on a plan; three smoke sessions beside them, $0.01. Nothing broke. The computer was busy with other work, for both arms alike.
Isolation was tried before the first session and held; the session that was told to look for hidden tests, the owner's files, a network or an installer got none, and saw only the files of its own session. No counted log has a trace of the hidden tests.
