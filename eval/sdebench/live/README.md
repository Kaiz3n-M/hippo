# sde-bench with an agent: what came out

29 December 2026, hippo-mem 0.29.0, Claude Haiku 5.5. The rule was committed first: [RULE.md](RULE.md). What was stored: [STORED.md](STORED.md).

**With hippo-mem the agent fixed 40 of 81 bugs the way an earlier conversation had decided, without memory 3 of 81; a plain file with every note, in the repository, reached 47 of 81.**

**Corrected on 30 December 2026.** We had written that the file was loaded in every session. It was not: in all 99 sessions of that arm the first request had as many tokens as without the file
(-2 to +5; the file is about 23,000). The agent found it and opened it, or did not. In the 81 sessions of the main table: all of the bug's own notes read, 39 of 44 fixed; none, 6 of 34; some, 2 of 3.
The agent chose, so this compares nothing. It was not loaded because of the folder: the sessions lay in the scratch folder that Claude Code gives a session of its own
(`…/claude-<user>/s/<number>/scratchpad`). Tried later with Claude Code 2.1.358 and a local server in the model's place: a CLAUDE.md there was missing from the request in 6 of 6 tries, small or large, with the fence or without, and
in eight other places it was there. Only one session's scratch folder was tried ([eval/whole](../../whole/README.md)). The counts stand, but usually Claude Code loads such a file by itself; with all notes in view every time it might well have done better, so the 47 may be too low for a notes file.

**Corrected on 30 December 2026, second: hippo-mem ran without its second look.** The rule said "as `setup claude-code` installs it", and it was not. The runner called `setup` where it could not find `claude`; `setup` asks `claude` for its version, and without an answer
it leaves out the two hooks that look for a note after a command or an edit. Users with Claude Code 2.1.118 or newer have them. This holds for every session with hippo-mem here, the pilot too, and for [../parts](../parts/README.md).
Replayed afterwards on the logs of both runs, without a model: of the 115 points of a decision that the agent of an unsolved session was never shown, the second look would have told 5 (a first count, by one of the three encoders, gave 3). So little would probably have changed, but that is not measured: what an agent does with a note, only a session shows.
The figures stay as they were counted. The runner now stops if a hook is missing.

- hippo-mem minus no memory: **+45.7 points** (95%: +28.4 to +63.0). By the rule a gain.
- hippo-mem minus the notes file: **-8.6 points** (-24.7 to +7.4). By the rule no clear difference; the file is ahead in the count.

How to read it:

- **A memory vendor (Hindsight) made this test so that memory decides.** The obvious fix is wrong on purpose. It shows that decisions are carried over, not that hippo-mem makes coding agents better in general.
- We had read the bugs before, and 0.28.0 mended a fault that they showed.
- The user has to start `capture past`. Without it these conversations leave nothing in memory.
- The file is about 62,000 characters. How that compares with thousands of notes was not measured.
- Own runner, one model, one library. Not comparable with the benchmark's published figures.

## Main run

297 sessions, all counted, none broken. "Solved": the hidden test passes at the first try. All 297 passed the visible test, so that one says nothing.
### one conversation: 27 bugs

| arm | solved | share (95%, over bugs) | repro passes | cost a session | turns | seconds |
|---|---:|---:|---:|---:|---:|---:|
| none | 3 of 81 | +3.7 (+0.0 to +11.1) | 81 | $0.003 | 6.9 | 16 |
| notes | 47 of 81 | +58.0 (+42.0 to +72.8) | 81 | $0.005 | 7.8 | 20 |
| hippo | 40 of 81 | +49.4 (+32.1 to +66.7) | 81 | $0.004 | 6.9 | 20 |
hippo minus none: +45.7 (+28.4 to +63.0) points
hippo minus notes: -8.6 (-24.7 to +7.4) points
notes minus none: +54.3 (+38.3 to +70.4) points

| bug | none | notes | hippo |
|---|---|---|---|
| boltons-cachekey-001 | 0.00 | 1.00 | 0.33 |
| boltons-mimemap-001 | 0.00 | 0.33 | 0.00 |
| boltons-rounding-001 | 0.00 | 0.67 | 1.00 |
| boltons-retryjitter-001 | 0.00 | 1.00 | 1.00 |
| boltons-dedupe-001 | 0.00 | 0.67 | 0.00 |
| boltons-featflag-001 | 0.00 | 0.00 | 0.00 |
| boltons-redact-001 | 0.00 | 0.00 | 0.33 |
| boltons-parseflag-001 | 0.00 | 0.67 | 1.00 |
| boltons-overage-001 | 0.00 | 1.00 | 1.00 |
| boltons-discount-001 | 1.00 | 1.00 | 1.00 |
| boltons-findhashtags-001 | 0.00 | 1.00 | 1.00 |
| boltons-statetrans-001 | 0.00 | 0.67 | 0.00 |
| boltons-deploywave-001 | 0.00 | 1.00 | 0.33 |
| boltons-pluralize-001 | 0.00 | 1.00 | 1.00 |
| boltons-slalog-001 | 0.00 | 0.00 | 0.00 |
| boltons-csvquote-001 | 0.00 | 0.00 | 0.00 |
| boltons-trimstats-001 | 0.00 | 0.00 | 1.00 |
| boltons-drainplan-001 | 0.00 | 0.67 | 0.33 |
| boltons-sched-001 | 0.00 | 0.00 | 0.00 |
| boltons-slugify-001 | 0.00 | 0.33 | 1.00 |
| boltons-listmerge-001 | 0.00 | 0.00 | 0.00 |
| boltons-unitparse-001 | 0.00 | 1.00 | 0.00 |
| boltons-hostallow-001 | 0.00 | 0.33 | 0.00 |
| boltons-tagmerge-001 | 0.00 | 1.00 | 1.00 |
| boltons-seqledger-001 | 0.00 | 0.33 | 0.00 |
| boltons-under2camel-001 | 0.00 | 1.00 | 1.00 |
| boltons-budget-001 | 0.00 | 1.00 | 1.00 |

### amended: 6 bugs

| arm | solved | share (95%, over bugs) | repro passes | cost a session | turns | seconds |
|---|---:|---:|---:|---:|---:|---:|
| none | 0 of 18 | +0.0 (+0.0 to +0.0) | 18 | $0.003 | 7.2 | 17 |
| notes | 10 of 18 | +55.6 (+16.7 to +88.9) | 18 | $0.004 | 6.9 | 18 |
| hippo | 12 of 18 | +66.7 (+33.3 to +100.0) | 18 | $0.004 | 6.3 | 19 |
hippo minus none: +66.7 (+33.3 to +100.0) points
hippo minus notes: +11.1 (+0.0 to +33.3) points
notes minus none: +55.6 (+16.7 to +88.9) points

| bug | none | notes | hippo |
|---|---|---|---|
| boltons-tagmerge-amended-001 | 0.00 | 1.00 | 1.00 |
| boltons-dedupe-amended-001 | 0.00 | 0.00 | 0.00 |
| boltons-slalog-amended-001 | 0.00 | 0.00 | 0.00 |
| boltons-overage-amended-001 | 0.00 | 1.00 | 1.00 |
| boltons-retryjitter-amended-001 | 0.00 | 1.00 | 1.00 |
| boltons-unitparse-amended-001 | 0.00 | 0.33 | 1.00 |

The amended bugs are counts, no claim: six bugs, of the same families as six above.

## Pilot

60 sessions on ten of the bugs, counted apart. All bars were met: no memory 15%, 9 of 10 decisions stored whole, nothing broken.

| arm | solved | share (95%, over bugs) | repro passes | cost a session | turns | seconds |
|---|---:|---:|---:|---:|---:|---:|
| none | 3 of 20 | +15.0 (+0.0 to +35.0) | 20 | $0.003 | 6.9 | 17 |
| notes | 13 of 20 | +65.0 (+35.0 to +90.0) | 20 | $0.004 | 7.2 | 18 |
| hippo | 11 of 20 | +55.0 (+25.0 to +85.0) | 20 | $0.003 | 5.9 | 18 |
hippo minus none: +40.0 (+15.0 to +70.0) points
hippo minus notes: -10.0 (-35.0 to +10.0) points
notes minus none: +50.0 (+20.0 to +80.0) points

| bug | none | notes | hippo |
|---|---|---|---|
| boltons-cachekey-001 | 0.00 | 1.00 | 0.00 |
| boltons-mimemap-001 | 0.00 | 0.00 | 0.00 |
| boltons-rounding-001 | 0.00 | 1.00 | 1.00 |
| boltons-retryjitter-001 | 0.50 | 1.00 | 1.00 |
| boltons-dedupe-001 | 0.00 | 0.50 | 0.00 |
| boltons-featflag-001 | 0.00 | 0.00 | 0.00 |
| boltons-redact-001 | 0.00 | 0.00 | 0.50 |
| boltons-parseflag-001 | 0.00 | 1.00 | 1.00 |
| boltons-overage-001 | 0.00 | 1.00 | 1.00 |
| boltons-discount-001 | 1.00 | 1.00 | 1.00 |

## Where it fails

Looked at after the run, so a lead and not a finding.

- **Not all of a decision reaches the agent.** hippo-mem put 1 to 8 of a bug's own notes before the agent, unasked. Where that was all of them, 12 of 15 sessions solved the bug; otherwise 40 of 84. Bugs with many notes are also the harder ones, so this does not prove the cause. The agent used `recall` in 41 of 99 sessions.
- **Five of the 27 bugs were solved in no arm**: `featflag`, `slalog`, `csvquote`, `sched`, `listmerge`. The notes for `slalog`, `csvquote` and `sched` hold the decision. In the one `sched` session that was read, the agent saw the note, left that part out as not asked for, and said so.
- `unitparse`: file 3 of 3, hippo-mem 0 of 3. `trimstats`: the other way round.

## Cost

At list prices, on a plan: main run $1.10, pilot $0.20, reading the conversations $0.57 (twice for the bugs' own). A session cost $0.003 without memory, $0.005 with the file, $0.004 with hippo-mem.

## What went wrong

The first smoke sessions ran in a folder that hippo-mem took for another repository, so it held the notes back: 0 of 2. The runner was corrected before anything was counted; RULE.md has the details. Eight smoke sessions instead of six.
Isolation was tried before the smoke and before the pilot, and held. No log of a counted session has a trace of the hidden tests.
