# The second blind test of the server's choice: missed bar 5, stays off

31 December 2026. **Bar 5 is missed in both stores, so `--first-note` stays off by default.** At most 1,500 characters of notes at a task were asked. There were up to 1,970 in the small store and 1,975 in the large one. [The plan](PLAN.md) says that one missed bar is enough, and that there is no third test of this version. That stands.

All other bars held. One run, and `report` was run once. It is about notes in view when messages are replayed through the hook, not about tasks that agents solve.

## The bars

42 new projects in seven sets, 1,937 messages a store. "Today" is 0.33.0.

| bar | small store, 621 to 708 notes | large, 1,621 to 1,708 |
|---|---|---|
| 1. needed parts in view at tasks, at least +10 points, lower end above +4 | 48.6 to 68.0%, **+19.4** (14.9 to 23.9): held | 44.0 to 66.5%, **+22.4** (18.1 to 26.7): held |
| 2. tasks with all parts in view that a note says, more | 162 to 276 of 504: held | 142 to 267 of 504: held |
| 3. notes at `open` messages, no more | 425 to 249: held | 495 to 441: held |
| 3. notes at `ordinary` messages, no more | 942 to 493: held | 923 to 599: held |
| 4. `open` messages with any note, at most 21 more | 111 to 115 of 252: held | 139 to 142 of 252: held |
| 5. notes at a task, at most 1,500 characters, on average at most 2.2 times | at most **1,970**; 1.41 times: **missed** | at most **1,975**; 1.53 times: **missed** |
| 6. time of the prompt hook | held | held |
| 7. off, or without a server, the same bytes as 0.33.0 | 1,218 of 1,218: held | 1,218 of 1,218: held |

Ranges: 95%, projects and conversations drawn again. Bar 6 was measured with the first set: with a server the median moved by -45 to -3 ms, without one or with one that hung or had just started by -46 to +18 ms, at about 620, 1,620 and 10,000 notes. Parts that no note says (92 of 1,686) are left out of bars 1 and 2; counted as missed, tasks with all parts in view go from 137 to 242 and from 122 to 236 of 504.

## Where it is weaker

- **Near the limit of all notes it gains little.** Each project alone in a store just above 4,000 tokens (66 to 83 notes, no bar): 57.1 to 63.2%, **+6.1** (2.0 to 10.2). 13 of the 42 projects had fewer parts in view than today. That is the smallest project for which the choice would matter with today's default.
- **Parts from the earlier of two conversations hardly gain, or lose.** 46.5 to 45.8% in the small store, 41.0 to 44.4% in the large one, 52.1 to 43.4% near the limit.
- **In the large store the server left many messages to the hook:** at 455 of the 1,734 messages that brought notes, 63 of 498 tasks among them. In the small store 45 of 1,631. The reason was not looked at again here. The 1,000 notes that make the store large have no known conversation.
- **It holds only for messages that come once the server has loaded.** Every message of the test waited for that. The first message of `claude -p` gets the hook's own choice.
- **What agents do with it is not shown here.** The one comparison so far found no clear gain ([eval/small](../../small/test/README.md)).

The full tables, each project and each time: [result/report.txt](result/report.txt).

## Seen afterwards

**This was looked at after the result was known. It changes nothing in the decision.**

- **At every task over the limit the server had not chosen.** These are 2 of 504 tasks in the small store, 4 in the large one and 2 near the limit. At each, the text is byte for byte what the hook shows with the choice off. The same holds for the few `open` messages and messages of sessions over 1,500 characters. So the text that broke the bar is what 0.33.0 shows there.
- **Why the hook shows so much there:** all 18 such messages (counted over the three stores) are taken for questions that several notes answer together (a count, a total, a list). Such a message ends with a question mark and has words like *altogether*, *each time*, *how many* or *list*. It gets up to 8 notes and 2,000 characters, and the server is not asked. The ones at tasks are long reports that end in a request, not counting questions. Of all 1,937 messages 43 are taken so, 18 of the 504 tasks.
- The bar was about what the reader gets, whoever chose it. It was fixed before, and the hook's own text counts.

A limit for the hook's own choice is built since, behind a switch that is off. That is another version, and [it gets its own test](../blind3/PLAN.md).

## How it was made

- Frozen before any text: [FROZEN.md](FROZEN.md) has the checksums of the build, the runner, the form and the desks.
- 49 desks of Claude Sonnet 5.6 (21 writers of conversations, 21 of later messages, 7 markers), each a session of its own in a fence ([desk.py](desk.py)). **None was thrown away.** Claude Code counted them at $18.09. One further start found its work there already and ended before any session.
- The conversations were read into notes by the build under test, 252 calls to Claude Haiku 5.5, $0.95.
- Load while the run was measured: 2.9 to 12.1.

**Published here:** all texts and marks ([material](material), with the checksums written as each desk ended), the notes that were marked (`result/to-mark-1.md` to `to-mark-7.md`), for each message and store the numbers of the notes without and with the choice, the characters and who chose ([result/record.jsonl](result/record.jsonl)), [the report](result/report.txt) and [the times](result/time.json). The stores are not here, and `run.py report` needs them. Bar 1's and bar 2's figures can be had from the record and the marks alone; they were counted that way once more and agree.
