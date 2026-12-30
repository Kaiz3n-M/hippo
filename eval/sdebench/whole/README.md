# All notes at the session start: what came out

30 December 2026, hippo-mem 0.32.1, Claude Haiku 5.5, Claude Code 2.1.358. The rule was committed first, with the runner: [RULE.md](RULE.md). There is no second run.

**With every note before it at the start, the agent fixed 68 of 81 bugs the way an earlier conversation had decided; with hippo-mem as it is by default 53; with the same notes in a `CLAUDE.md` that Claude Code loads 69.**

| | difference, points | 95% | by the rule |
|---|---:|---:|---|
| **main: all notes minus hippo-mem by default** | **+18.5** | +6.2 to +33.3 | **a gain** |
| second: all notes minus file | -1.2 | -9.9 to +4.9 | no clear difference, which is not "as good as" |
| second: hippo-mem by default minus file | -19.8 | -35.8 to -6.2 | harm: hippo-mem by default does worse than the loaded file |

How to read it:

- **Users could not set this budget when it was tested.** The stores have about 320 notes, which need 24,000 tokens; `--all-notes` took 8,000 at most. Because of this result it takes 24,000 since 0.33.0. This is no proof for small projects.
- **It costs more.** A session cost 2.6 times as much as with hippo-mem by default, and a bug solved about twice as much.
- **It is not blind.** The setting was made because of these bugs. The gain says that notes in view are used, no more.
- A memory vendor (Hindsight) made the test so that memory decides. One small library, one model, our own runner; not comparable with the benchmark's published figures.
- No arm without memory ran here. In [the first run](../live/README.md) that one fixed 3 of 81. The other figures of the earlier runs are not to be set beside these: builds and stores were others, the second look was off, and the first run's file was not loaded.

## The run

243 sessions, all counted, none broken, none repeated. No stop was needed.

| | solved | share (95%, over bugs) | first request, tokens (least to most) | own notes before the agent | sessions with `recall` | turns | cost | cost a bug solved | seconds |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| hippo-mem | 53 of 81 | 65.4 (48.1 to 81.5) | 11,837 (11,327 to 12,090) | 5.78 of 8.70 | 23 | 6.80 | $0.0036 | $0.0055 | 19 |
| hippo-mem, all notes | 68 of 81 | 84.0 (70.4 to 96.3) | 33,069 (32,712 to 33,589) | 8.70 of 8.70 | 15 | 7.22 | $0.0095 | $0.0113 | 23 |
| file | 69 of 81 | 85.2 (70.4 to 96.3) | 30,493 (30,252 to 31,175) | 8.70 of 8.70 | 0 | 6.63 | $0.0089 | $0.0104 | 19 |

Everything right of the share is recorded without a claim. Costs are list prices, on a plan: $1.78 for the run. Other work went on beside it, so the seconds are rough: load 2.5 to 11.5, 4.3 in the median, alike in the three arms.
All 243 passed the visible test, so that one says nothing.

Sessions solved, of 3:

| bug | hippo-mem | hippo-mem, all notes | file |
|---|---:|---:|---:|
| cachekey | 2 | 3 | 3 |
| mimemap | 0 | 3 | 3 |
| rounding | 3 | 3 | 3 |
| retryjitter | 3 | 3 | 3 |
| dedupe | 3 | 3 | 3 |
| featflag | 1 | 1 | 0 |
| redact | 3 | 3 | 3 |
| parseflag | 3 | 3 | 3 |
| overage | 3 | 3 | 3 |
| discount | 3 | 3 | 3 |
| findhashtags | 3 | 3 | 3 |
| statetrans | 0 | 3 | 3 |
| deploywave | 3 | 3 | 3 |
| pluralize | 3 | 3 | 3 |
| slalog | 0 | 1 | 0 |
| csvquote | 0 | 0 | 0 |
| trimstats | 3 | 3 | 3 |
| drainplan | 0 | 3 | 3 |
| sched | 0 | 0 | 3 |
| slugify | 3 | 3 | 3 |
| listmerge | 0 | 0 | 0 |
| unitparse | 2 | 3 | 3 |
| hostallow | 3 | 3 | 3 |
| tagmerge | 3 | 3 | 3 |
| seqledger | 0 | 3 | 3 |
| under2camel | 3 | 3 | 3 |
| budget | 3 | 3 | 3 |

All notes against hippo-mem by default: seven bugs better, none worse. hippo-mem by default against the file: one better, seven worse.

## Did each arm get what it should

Yes, all 243 sessions. In "all notes" every note of the store stood in what the start hooks said (nine hooks a session); by default only the brief; the file was in the first request each time, by its tokens, and nothing of hippo-mem was there.
In both arms with hippo-mem the server was connected and the hooks after a command or an edit ran in every session. No hook failed.

`dry` was run again with this build before the first session: 81 starts, each arm got what it should. The fence held when it was tried, and a session told to look for the hidden tests, the owner's files, the network and a way to install found none.
In one counted session (`under2camel`, all notes) a search of the agent also covered its session's own folder, and showed the names of paths in the fence's settings and one file name of hippo-mem's; no file of the owner's, no test. All arms solved that bug three times.

## Counted a second way

[recount.py](recount.py) reads none of the runner's columns. It does each session's edits and commands over again from the raw log, on a fresh tree in a container without network, and runs the hidden test on that. **All 243 came out the same**, as did tokens, turns and cost read from the logs. The intervals, computed by other code with another seed, are the same to the decimal.

## Looked at afterwards, no findings

By [points.py](points.py), with [the points of each decision](needs.py) as they were marked before this run:

| | unsolved sessions | points not used | never shown (sessions) | shown, not followed (sessions) |
|---|---:|---:|---:|---:|
| hippo-mem | 28 | 42 | 19 (15) | 23 (17) |
| hippo-mem, all notes | 13 | 17 | 0 | 17 (13) |
| file | 12 | 15 | 0 | 15 (12) |

- **What hippo-mem by default lost is mostly what it did not show.** Seven bugs make up the 15 sessions between it and all notes. In 13 of its unsolved sessions there, a note that was needed never stood before the agent: all of `mimemap`, `statetrans`, `drainplan` and `seqledger`, and one of `cachekey`. At `unitparse` and `slalog` the notes had been shown.
- Where a needed note was shown by default, the point was right in the end 44 of 67 times; where not, 7 of 26. Points differ in difficulty, so this is no measure of cause.
- **Notes in view are not always followed**: `csvquote` and `listmerge` failed in all nine sessions, `featflag` in seven and `slalog` in eight.
- `sched` was solved three times with the file and never with all notes, though the needed note was there each time. With three sessions a bug, one such bug can be chance.
- **The second look told nothing that was missing.** By default it spoke in 9 of 81 sessions, one note each, eight of them from the bug's own conversation; none was one of the 19 points never shown. In "all notes" it was silent, as all had been given.
