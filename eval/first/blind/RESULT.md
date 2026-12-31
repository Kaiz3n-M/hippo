# The blind run of the server's choice: missed by its lower end

30 December 2026. **Bar 1 is missed, so the choice is not on by default:** 17 points more of the needed parts came into view, where 10 were asked, but the range reaches down to 3.8 and 2.4 points, and its lower end had to be above 4. All other bars held. One run; it is not repeated on these texts.

| bar | small store, 679 notes | large, 1,679 |
|---|---|---|
| 1. needed parts in view at tasks, at least +10 points, lower end above +4 | 37.3 to 54.6%, **+17.4** (3.8 to 31.1): **missed** | 32.3 to 49.1%, **+16.8** (2.4 to 33.7): **missed** |
| 2. tasks with all parts in view that a note says, more | 17 to 27 of 72: held | 12 to 23 of 72: held |
| 3. notes at `open` messages, no more | 55 to 31: held | 66 to 57: held |
| 3. notes at `ordinary` messages, no more | 122 to 71: held | 131 to 79: held |
| 4. `open` messages with any note, at most 3 more | 15 to 16 of 36: held | 19 to 20 of 36: held |
| 5. text at a task, at most 1,500 characters, at most 2.2 times | at most 1,438; 1.45 times: held | at most 1,438; 1.68 times: held |
| 6. time | held: median -11 to +16 ms | held: -14 to +27 ms; at 10,000 notes -5 to +19 |
| 7. off, or without a server, the same bytes as 0.33.0 | 174 of 174: held | 174 of 174: held |

Ranges: 95%, projects and conversations drawn again. The plan and the bars, fixed before: [PLAN.md](../PLAN.md); the checksums: [FROZEN.md](FROZEN.md).

- **The figures from the material it was fitted on were flattering:** there it was +28 and +26 points on the blind set before this one, and +19 and +22 on the sets of eval/together. New texts gave +17.
- **Why the range is so wide: the projects differ.** Small store: gansey +26, picot +21, putlog +35, wellspring +19, duskwing +9, pennant **-6**. Large: gansey +49, picot +21, putlog +19, wellspring +17, duskwing -3, pennant -2. Six projects can't settle a gain of this size: by [power.py](power.py), a choice that truly gains 17 points passes bar 1 in about one of three such tests.
- **It isn't better everywhere.** Small store: more parts in view at 24 tasks, fewer at 12, as many at 36. Large: 21, 8 and 43.
- **It holds only for messages that come once the server has loaded.** In the run every message waited for that. All 72 tasks are the first message of a session, and in a script (`claude -p`), or if somebody sends the first message at once, the server is not that far yet: then the hook chooses, as in 0.33.0, and nothing of this gain is there. How long it takes: [below](#when-the-server-can-choose).
- **In what agents then do, no gain is shown so far.** In another test, with sessions of Claude Haiku 5.5 in projects of 16 to 54 notes, they did what had been decided in 23 of 71 tasks with this choice and in 21 with 0.33.0: +2.8 points (-6.8 to +12.5). That was a comparison beside the bars of that test ([eval/small](../../small/test/README.md)), one session a task and projects far smaller than these, so it doesn't decide anything here.
- Parts that no note says (24 of 245) are left out of bars 1 and 2. Counted as missed, it is 31.9 to 47.3% in the small store and 27.2 to 43.2% in the large one, and tasks with all their parts in view go from 10 to 15 and from 6 to 15 of 72 (more than 53 cannot be: the other 19 have a part that no note says).

## Where the missing parts are

Looked at afterwards with a build that writes down how the server rates each note ([lost.py](lost.py), the ratings in the record). Its choice was the same as in the run at all 560 messages. This is a lead, not a finding: nothing was changed because of it, and nothing of it goes into the choice before it is tested again.

| tasks | small: tasks | parts in view | large: tasks | parts in view |
|---|---:|---|---:|---|
| the server chose notes | 43 | 56 to **102** of 134 | 40 | 50 to **90** of 122 |
| it found no note near enough; the hook's best one, and rules | 29 | 22 to **13** of 87 | 20 | 8 to **5** of 62 |
| it left the choice to the hook: too few known conversations | 0 | | 12 | 8 to 8 of 37 |

(Where the tables below say that the server chose, both of the first two rows are meant.)

1. **Most of what is missing: the server found no note near enough.** 74 of the 106 parts that are missing in the small store, 57 of 118 in the large one. Of these, 39 and 25 stood among the eight notes it rated highest, below its line. But the same line keeps notes away from messages that ask for nothing: in the small store it held at 78 of 84 `open` and `ordinary` messages, and the best ratings at some of those are as high as at many of these tasks. So a lower line isn't free.
2. **In the large store it left the choice to the hook at 61 messages that brought notes, 10 of 67 tasks among them** (66 and 12 with those that brought none). One reason for all: fewer than 5 of the 15 nearest notes had a known conversation. The 1,000 notes that make the store large have none, like imported ones, and the server counts neighbours in a conversation. So this says how it does after a large import, not in a large store that grew by itself.
3. **Parts from the earlier of two conversations gained nothing**: 7 of 23 in view before and after, in both stores (28.1% as the tables below count it, task by task). (9 more of the 32 are in no note at all; of all other parts 15 of 213.) Of the 16 missing in the small store, 8 fell to tasks where the server found nothing near enough; at the other 8 it chose, and 6 times it showed a part from the later conversation and not this one. The rating lifts a note whose neighbours in the same conversation fit too. That helps the conversation it has found, not the other one the rule was begun in.
4. At tasks where the server found nothing near enough it shows less than the hook alone would, 13 parts instead of 22. Of the tasks with fewer parts than before, 6 of 12 are of this kind in the small store and 3 of 8 in the large one.

## When the server can choose

Measured after the run ([start.py](../start.py)): a new server each time, opened as Claude Code opens it, on this run's stores and on 60 notes of the small one; 12 starts each, files in the disk cache, load 2 to 4. Seconds from the server's start until it can choose, median and range:

| notes | the build of this run | since then |
|---:|---:|---:|
| 60 | 0.20 (0.19 to 0.26) | 0.16 (0.14 to 0.17) |
| 679 | 0.27 (0.26 to 0.30) | 0.24 (0.22 to 0.25) |
| 1,679 | 0.36 (0.36 to 0.42) | 0.33 (0.32 to 0.34) |

And with the real hook: at how many of 12 starts the server chose for a first message that came so long after its start (three stores, so of 36):

| | at the same moment | when the session start hook is done | 0.1 s | 0.2 s | 0.3 s | 0.5 s and later |
|---|---:|---:|---:|---:|---:|---:|
| the build of this run | 0 | 0 | 0 | 29 | 34 | all |
| since then | 0 | 1 | 28 | 30 | 36 | all |

- **So a message that is sent as the session starts does not get the server's choice, and one that comes half a second later does.** `claude -p` is the first case: seen in the trials of [eval/small](../../small/test/README.md), which therefore waits 8 seconds before each first message.
- "Since then": the server loads the encoders beside everything else instead of after it, checks its files at the same time instead of one after the other, and looks for them more often. Nothing in the choice changed; for all 560 messages of this run the notes are the same, byte for byte.
- **Not measured:** how long Claude Code itself takes from its start until it starts the server, and a computer that has just been turned on, which has to read some 170 MB from the disk first.

## How it was made

- **Frozen twice.** The first freeze was before the texts were written. A review of that build then found faults that change which notes are shown: a long note was never shown even if it was the nearest, questions about the past went to the server, settings were passed over. No message had gone through any program yet. They were mended by somebody who had not seen the texts, without a new fit, with the same bars and the same FORMAT.md, and the program was frozen again; what changed is in [FROZEN.md](FROZEN.md). So the build is younger than the texts.
- **Seven writers, all of them models:** three for the conversations (A) and three for the later messages (B), two projects each, and one for the marks (C), each without the work that FORMAT.md keeps from it. All three A went over their conversations a second time.
- **The writers had an index of this project's notes in view.** It said that the test before this one had failed and that the gap is finding the first note. It said nothing of the method. FORMAT.md asks that they read nothing else, so this is a deviation.
- **gansey/c1a has two parts, not three:** its conversation says no third. 72 decisions, 245 parts.
- **The form checker stopped at the number of projects** as long as there were fewer than six, so the writers' own checks said nothing more. The check of all six before the reading found that one fault. A second one was only seen when the next test was prepared: one long report of putlog has 335 characters, not 350. It counts as long all the same (from 200 on), so no figure changes. No message was changed.
- **The conversations were read into notes by the build of the first freeze** (36 calls to a small model, none failed; 221 of the 245 parts are in a note). What was mended does not touch reading.
- **C's doubtful cases:** it counted a note that says a part in a narrower form, and did not count a rule that only two notes together say. One decision has a note that still says what was replaced.
- The server's answer was never late (0 of 473 messages that brought notes). The load was 3.8 to 8.6 during the run, 2.9 to 3.9 while times were taken.

The record: [result/record.jsonl](result/record.jsonl) (for each message the numbers of the notes, before and after, and how the server rated the best twelve), [result/time.json](result/time.json), [result/to-mark.md](result/to-mark.md) (the notes made from the conversations), [material](material) and its checksums from before the run, [result/material.sha256](result/material.sha256). The stores are not here; `run.py report` needs them.

## In full

### Small store, 679 notes; 221 of 245 parts are in a note

| bar | | |
|---|---|---|
| 1. needed parts in view at tasks, at least +10 points, lower end above +4 | 37.3% to 54.6%, +17.4 (3.8 to 31.1) | **missed** |
| 2. tasks with all parts in view, more | 17 to 27 of 72 | held |
| 3. notes at `open` messages, no more | 55 to 31 at 36 messages | held |
| 3. notes at `ordinary` messages, no more | 122 to 71 at 48 messages | held |
| 4. `open` messages with any note, at most 3 more | 15 to 16 of 36 | held |
| 5. notes at a task, at most 1,500 characters, on average 2.2 times | at most 1438; 479 to 693, 1.45 times | held |
| 7. off, and without a server, the released program's bytes | 174 of 174 the same | held |

The server chose at 221 of 227 messages that brought notes, at 68 of 68 tasks. At 0 its answer came too late; at 6 it leaves the choice to the hook. Load 4.0 to 7.1.

Beside the bars:

| | parts in view | | all parts | |
|---|---|---|---|---|
| long reports, 36 | 25.0% | 50.9% | 6 | 11 |
| short ones, 36 | 49.5% | 58.3% | 11 | 16 |
| decisions over two conversations, 24 | 31.9% | 42.0% | 3 | 4 |
| - their parts from the earlier one, 16 | 28.1% | 28.1% | 4 | 4 |
| - from the later one, 24 | 34.0% | 44.4% | 5 | 8 |
| decisions of one conversation, 48 | 39.9% | 60.9% | 14 | 23 |

Of the notes at tasks 89 of 192, now 143 of 280 belong to the decision; 0 and 1 say what was replaced.
Sessions of several messages, off: 18.4 notes and 3255 characters a session, 12 notes again.
Sessions of several messages, on: 12.7 notes and 2428 characters a session, 13 notes again.

### Large store, 1679 notes; 221 of 245 parts are in a note

| bar | | |
|---|---|---|
| 1. needed parts in view at tasks, at least +10 points, lower end above +4 | 32.3% to 49.1%, +16.8 (2.4 to 33.7) | **missed** |
| 2. tasks with all parts in view, more | 12 to 23 of 72 | held |
| 3. notes at `open` messages, no more | 66 to 57 at 36 messages | held |
| 3. notes at `ordinary` messages, no more | 131 to 79 at 48 messages | held |
| 4. `open` messages with any note, at most 3 more | 19 to 20 of 36 | held |
| 5. notes at a task, at most 1,500 characters, on average 2.2 times | at most 1438; 407 to 686, 1.68 times | held |
| 7. off, and without a server, the released program's bytes | 174 of 174 the same | held |

The server chose at 185 of 246 messages that brought notes, at 57 of 67 tasks. At 0 its answer came too late; at 61 it leaves the choice to the hook. Load 3.8 to 8.6.

Beside the bars:

| | parts in view | | all parts | |
|---|---|---|---|---|
| long reports, 36 | 21.3% | 42.4% | 4 | 8 |
| short ones, 36 | 43.3% | 55.8% | 8 | 15 |
| decisions over two conversations, 24 | 25.3% | 31.6% | 1 | 2 |
| - their parts from the earlier one, 16 | 28.1% | 28.1% | 4 | 4 |
| - from the later one, 24 | 25.7% | 31.9% | 3 | 5 |
| decisions of one conversation, 48 | 35.8% | 57.8% | 11 | 21 |

Of the notes at tasks 75 of 168, now 131 of 277 belong to the decision; 0 and 1 say what was replaced.
Sessions of several messages, off: 19.9 notes and 3568 characters a session, 13 notes again.
Sessions of several messages, on: 16.6 notes and 3085 characters a session, 11 notes again.

### Time

| bar | | |
|---|---|---|
| 6. 679 notes, server, first message, long: median +20, 95% +60 | 96 to 97, +1; at 95% +3; 45 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server, later message, long: median +20, 95% +60 | 96 to 96, +0; at 95% -1; 45 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server, first message, short: median +20, 95% +60 | 101 to 102, +1; at 95% +8; 45 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server, later message, short: median +20, 95% +60 | 102 to 100, -2; at 95% -2; 45 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server hangs, first message, long: median +30 | 95 to 112, +16; at 95% +13; 15 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server hangs, first message, short: median +30 | 105 to 116, +11; at 95% +15; 15 times; load 3.3 to 3.9 | held |
| 6. 679 notes, no server, first message, long: median +30 | 97 to 92, -4; at 95% -4; 15 times; load 3.3 to 3.9 | held |
| 6. 679 notes, no server, first message, short: median +30 | 99 to 100, +0; at 95% -10; 15 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 0 s before, first message, long: median +30 | 101 to 100, -1; at 95% +2; 6 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 0 s before, first message, short: median +30 | 108 to 106, -2; at 95% -2; 6 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 0.25 s before, first message, long: median +30 | 112 to 122, +10; at 95% +20; 6 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 0.25 s before, first message, short: median +30 | 120 to 120, +0; at 95% +8; 6 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 1 s before, first message, long: median +30 | 151 to 154, +3; at 95% +9; 6 times; load 3.3 to 3.9 | held |
| 6. 679 notes, server started 1 s before, first message, short: median +30 | 160 to 149, -11; at 95% -9; 6 times; load 3.3 to 3.9 | held |
| 6. 1679 notes, server, first message, long: median +20, 95% +60 | 101 to 102, +1; at 95% +11; 45 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server, later message, long: median +20, 95% +60 | 101 to 105, +4; at 95% +3; 45 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server, first message, short: median +20, 95% +60 | 104 to 100, -5; at 95% +4; 45 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server, later message, short: median +20, 95% +60 | 103 to 98, -5; at 95% +3; 45 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server hangs, first message, long: median +30 | 102 to 118, +16; at 95% +20; 15 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server hangs, first message, short: median +30 | 105 to 124, +19; at 95% +28; 15 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, no server, first message, long: median +30 | 98 to 103, +5; at 95% +8; 15 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, no server, first message, short: median +30 | 103 to 106, +4; at 95% +4; 15 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 0 s before, first message, long: median +30 | 101 to 100, -2; at 95% -2; 6 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 0 s before, first message, short: median +30 | 111 to 111, +0; at 95% +3; 6 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 0.25 s before, first message, long: median +30 | 110 to 137, +27; at 95% +8; 6 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 0.25 s before, first message, short: median +30 | 113 to 112, -1; at 95% +8; 6 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 1 s before, first message, long: median +30 | 159 to 158, -1; at 95% +15; 6 times; load 3.9 to 2.9 | held |
| 6. 1679 notes, server started 1 s before, first message, short: median +30 | 166 to 152, -14; at 95% -15; 6 times; load 3.9 to 2.9 | held |
| 6. 10000 notes, server, first message, long: median +30, 95% +60 | 116 to 117, +1; at 95% +16; 45 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server, later message, long: median +30, 95% +60 | 115 to 118, +3; at 95% +4; 45 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server, first message, short: median +30, 95% +60 | 116 to 120, +3; at 95% +2; 45 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server, later message, short: median +30, 95% +60 | 114 to 120, +6; at 95% +7; 45 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server hangs, first message, long: median +30 | 115 to 134, +19; at 95% +14; 15 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server hangs, first message, short: median +30 | 119 to 136, +16; at 95% +5; 15 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, no server, first message, long: median +30 | 114 to 113, -1; at 95% +10; 15 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, no server, first message, short: median +30 | 120 to 115, -5; at 95% +1; 15 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 0 s before, first message, long: median +30 | 124 to 121, -3; at 95% -6; 6 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 0 s before, first message, short: median +30 | 122 to 123, +1; at 95% -3; 6 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 0.25 s before, first message, long: median +30 | 124 to 123, -1; at 95% +0; 6 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 0.25 s before, first message, short: median +30 | 118 to 130, +12; at 95% +19; 6 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 1 s before, first message, long: median +30 | 166 to 173, +7; at 95% +14; 6 times; load 2.9 to 3.8 | held |
| 6. 10000 notes, server started 1 s before, first message, short: median +30 | 179 to 181, +2; at 95% -2; 6 times; load 2.9 to 3.8 | held |

MISSED: 1 (needed parts in view at tasks, at least +10 points, lower end above +4)
