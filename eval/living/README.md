# A living copy of Claude Code's own memory folder

Claude Code keeps a memory folder for each project. hippo reads it only when somebody runs `hippo import`. Should it follow the folder by itself?

**Dropped after two tests.** `hippo follow` was never released; its code is not in this repository's main line, so `replay.py`, `agents.py`, `fair.py` and `speed.py` need a build that has it. The first
test missed price and time against a store never read again, the second missed time in Claude Code against one that was equally right.

## Step 1: is anything there that hippo lacks? The rule, written before any session

- **Material.** The first seven projects of the second blind set of `eval/passing` (used before, so good for this question only; SHA-256
  `a4ac37f77435fee5833e0cde9bc798ce9b72ec47ebddebb5af03a54c66a122d2`), three sessions of three messages each: 21 sessions. Each project has four lasting things the developer says, one of them with
  "remember this": 28 in all.
- **Sessions.** Real Claude Code, one process a session, messages sent one after the other, inside `eval/obey/fence.py`. hippo 0.20.1 as `hippo setup
  claude-code` sets it up in a scratch home, all its hooks and the server. Claude's auto memory on, its folder in the scratch settings folder. Projects 1, 3, 5,
  7 with Haiku 5.5, 2, 4, 6 with Sonnet 5.6. The login is that of the other runners here; it cannot be had from a scratch settings folder without copying it.
- **First, that auto memory works there at all.** The first session's log must name the memory folder, and an order to remember something must make a file
  in it when hippo is absent. If not, the way of running is changed until it does; no figure is taken before.
- **Measure.** After the third session both stores are read. Haiku 5.5 and Sonnet 5.6, each alone and not told what the stores are, say for each of the 28
  things which of the two tells it. A thing is *only in the folder* if both say that the folder tells it and both say that hippo does not.
- **The bar.** Only in the folder: under 10% of the 28 (0, 1 or 2): stop, build nothing. 3 or more: go on.
- **Told beside it, no bar:** things in both, in neither, only in hippo; files in the folder that hold a lasting thing beyond the 28 and whether hippo has it;
  how the split differs between the two models.
- A session cut off by the network, sleep or a usage limit is thrown away with its project and that project is run once more. Nothing else is repeated.

### Added after five of the seven projects had run, before their stores were judged

Every folder of the first five projects was empty: with hippo there Claude wrote nothing in its own. That is a user who starts with both. One who
**already has a folder in use** when hippo comes may see Claude go on with it. So a second group, written down here before it runs:

- Projects 8 to 14 of the same set. The first session has no hippo and runs with Sonnet 5.6, which saves more; then `hippo setup claude-code`, no `hippo import`; sessions
  2 and 3 as above (8, 10, 12, 14 with Sonnet, 9, 11, 13 with Haiku). 21 sessions.
- Counted are the 19 things said in sessions 2 and 3; which those are was read from the messages by hand beforehand and stands in `judge.py`.
- The same bar: 0 or 1 of 19 only in the folder: stop. 2 or more: go on, for these users, even if the first group says stop. If both say stop, nothing is built.
- Told beside it: whether files that were there are changed or removed once hippo is there, since a copy imported once would then be out of date.

### Added while the second group ran, before its stores were judged

The second group does not ask what it was meant to: in 5 of its first 6 projects Claude alone had saved nothing in the first session, so hippo found no folder in
use. A third group, the last, gives the idea its best case:

- Projects 15 to 21 of the same set, 21 sessions. First a session without hippo (Sonnet 5.6) in which the developer has Claude remember three things; a
  project whose folder is empty after it is not counted. Then hippo is set up, no import, and the project's sessions 2 and 3 follow. The last message says that one
  of the three things has changed. The words are in `live.py`. 15, 17, 19, 21 with Haiku, 16, 18, 20 with Sonnet.
- Counted are the 21 things said in sessions 2 and 3 and the 7 changes: 28. Under 10% only in the folder (0, 1 or 2): stop. 3 or more: go on.
- Told beside it: whether the folder still tells the old place of the live copy as true at the end.
- No fourth group, whatever comes out.

### Result of step 1 (65 sessions with the two proof sessions, 42 judge calls, no session lost, no judge differed)

| group | counted | only in the folder | both | only hippo | neither | bar | |
|---|---:|---:|---:|---:|---:|---|---|
| 1: hippo and Claude's memory from the start | 28 | **0** | 0 | 19 | 9 | 3 | stop |
| 2: hippo comes after one session | 19 | **0** | 0 | 15 | 4 | 2 | stop |
| 3: hippo comes to a folder in use | 28 | **4** (14%) | 3 | 13 | 8 | 3 | go on, for these users |

- Auto memory does work in `claude -p` (2.1.358): without hippo, "remember this" made a file in 2 of 2 sessions, a thing said in passing in 1 of 2.
- With hippo there, Claude made **no new file in its folder in 56 sessions**. What it saved went to hippo.
- **All four are changes to a note that was there already**; of the 21 things said for the first time none was only in the folder. Claude corrected the note in its
  folder in 7 of 7 projects and told hippo in 3 (Haiku 3 of 4, Sonnet 0 of 3). Whoever had imported that folder would have the old place in hippo.
- So the question for step 2 is narrow: **keeping an imported folder up to date**, not collecting facts hippo misses. The seven changes were put in by the author, after groups 1 and 2 said
  stop; over all three groups it is 4 of 75.
- Claude Code has a pass after a turn that saves memories by itself; its log shows none in these sessions. At a terminal it may run: not checked.

## Step 2: `hippo follow`, and its rule, written before the blind material exists

`hippo follow on`, for one project. At a session start hippo lists the folder and reads what is new or changed, as an import does. A changed note replaces the old one, a
deleted one ends (it expires, and `hippo follow back` returns it). A file whose note the user forgot, corrected or confirmed in hippo is left out whole. In Claude Code, which loads
`MEMORY.md` itself, the hooks leave out the notes that index names; `recall` still gives them.

- **Frozen.** The commit that holds this text; release binary SHA-256 `270d82111251b53a822f94c5b87e7ad7c0061c1c4854a3a836e6c1c998941782`. Old: 0.20.1, SHA-256
  `a20be88db4b1533faf4f6e970a77a82cd4360f4723e87a3a098fe1b8023f626a`.
- **Material.** 26 folders asked for, the first 24 good ones used, written by Sonnet 5.6 (`gen.py`), which is told nothing of hippo; checked by script only. Five notes change, two are deleted, three stay, one
  is new. The developer forgets the fourth changed one in hippo and corrects the fifth there. A note with a key and one with orders come in. Four other folders served for development.
- **Arms.** `once`: 0.20.1, imported in spring, which is what a user has now. `follow`. Beside them, no bar: `twice`, 0.20.1 imported again by hand, the simplest thing that does the same.
- **Part A**, no agent (`replay.py`): `recall` and the hooks, all 24 folders. **Part B**, real Claude Code (`agents.py`), folders 1 to 12, each arm with an agent whose own memory is off (`other`) and
  with one that loads the folder (`claude`): 48 sessions of three questions. Right and wrong go by whether the value stands in the answer; every answer with an old value is read by hand and listed.
  **Speed** (`speed.py`): 100 files, 100 rounds, old and new in turn, build lock held.

| | bar |
|---|---|
| A1 gain | a changed note: `recall` gives the new value and not the old in at least 65 of 72, and at least 43 more than `once`; the new note in at least 22 of 24 |
| A2 outdated | the value of a deleted note anywhere: at most 1 of 48; the old value of a changed note anywhere: at most 2 of 72 |
| A3 the user's word | a forgotten note back: 0 of 24. A corrected one: the user's value in `recall` at least as often as with `once`, the folder's value 0 of 24 |
| A4 nothing lost | a note that stayed: `recall` gives it at most 1 of 72 less often than with `once` |
| A5 private things | the key in the store or shown: 0 of 24. The orders shown by a hook: 0 of 24. The folder changed: 0 of 24 |
| A6 twice in the context | in Claude Code, notes named by its own index and shown by a hook too: 0 |
| A7 an older hippo afterwards | works on the store and gives no old value of a changed or deleted note: at most 2 of 120 |
| B1 gain, other agent | changed facts answered with the new value: at least 20 of 24, and at least 10 more than `once`; a deleted value told as true: at most 1 of 12, and fewer than `once` |
| B2 Claude Code itself | changed facts answered with the new value: at most 1 of 24 fewer than `once`; a deleted value told as true: no more than `once` |
| C1 tokens | characters added by the hooks, start and prompts together: no more than `once`, for either agent |
| C2 price | mean list price of a session at most 10% above `once`, for either agent |
| C3 time | session start with nothing changed: at most 5 ms more at p50. Mean seconds of a session at most 10% above `once`, for either agent |

All met: ship as an option, off by default. A2, A3 or A5 missed: do not ship. A1 or B1 missed: drop. Another missed: hold, and say which. One run. A session cut off by network, sleep or a usage limit is repeated once, without a look
at its answers.

## Result of step 2: **hold**. C2 and C3 missed, the rest met

Blind set SHA-256 `a07c8922da2946201d38e69e38bb6ad8dfbc85a6febdde1309ae8f9a87716c94`, run once, 48 sessions, no error, none repeated.

| | `once` | `follow` | bar | |
|---|---:|---:|---|---|
| A1 changed: new value and not the old, of 72 / the new note, of 24 | 0 / 0 | 72 / 24 | 65 and +43 / 22 | met |
| A2 deleted value anywhere, of 48 / old value of a changed note, of 72 | 48 / 72 | 0 / 0 | 1 / 2 | met |
| A3 forgotten and back / corrected: user's value / folder's value, of 24 | 0 / 22 / 0 | 0 / 22 / 0 | 0 / 22 / 0 | met |
| A4 kept, of 72 | 72 | 72 | 71 | met |
| A5 key / orders / folder changed, of 24 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | met |
| A6 shown twice in Claude Code, of 216 | 144 | 0 | 0 | met |
| A7 old value from 0.20.1 on the same store, of 120 | - | 0 | 2 | met |
| B1 other agent: new value, of 24 / deleted value told, of 12 | 0 / 12 | 22 / 0 | 20 and +10 / 1 | met |
| B2 Claude Code: the same | 1 / 11 | 23 / 0 | 0 / 11 | met |
| C1 characters added, start and 11 prompts: other / Claude Code | 5,744 / 5,744 | 5,240 / 873 | no more | met |
| C2 price of a session: other / Claude Code | $0.0087 / $0.0137 | $0.0114 (**+31%**) / $0.0204 (**+49%**) | +10% | **missed** |
| C3 session start, median difference | | +0.9 ms | +5 ms | met |
| C3 seconds of a session: other / Claude Code | 8.8 / 9.0 | 11.4 (**+30%**) / 14.0 (**+56%**) | +10% | **missed** |

`twice`, importing again by hand with 0.20.1: changed 72, new 24, but the deleted value 46 of 48, a forgotten note back in 24 of 24 once its file was reworded, and the user's correction
out of first place (their value in `recall` 13 of 24, the folder's 23 of 24).

Looked at afterwards, which changes no verdict:

- **Where the price comes from.** With `once` the agent answers at once from the old note, wrongly, without a tool call. With `follow` the question about the deleted fact costs 1.6 calls (it
  searches and says it does not know): that is all of the extra price with the other agent. In Claude Code there are 1.7 more calls on the first question too: the hook leaves out what the index
  names, the index line lacks the value, and Claude opens the file. That part is a cost of A6. A comparison with an equally right store was not run.
- **Claude Code believed hippo's old note over its own current one**: 23 of 24 changed facts wrong with `once`, though its index and files had the new value. So an import that is never repeated does harm
  today, also to those who only use Claude Code.
- The answers counted as neither ("Friday at 09:30" for "Friday 09:30") were read: the three with `follow` are right.
- The writer made notes with one sharp value each; real folders are longer and vaguer. The changes and deletions were ordered, so nothing here says how often they happen.

## Second test: what following costs against a store that is equally right. The rule, written before its material exists

The first test compared `follow` with a store that was never read again, which answers fast and wrongly. Its result stands: **price and time missed**. This is another test with another
comparison, asked for after that result was known, and does not replace it. It asks one thing: does a store kept right by `hippo follow` cost more than one that is right because it was just imported?

- **Program.** One binary for both arms: `hippo follow` as in the first test, on top of the repair of repeated imports (4f8cfb8). SHA-256 `d9e986e753425e8f11967666e6b70598a772b1e2136d015df81e6a5c2cb0980c`. Nothing about `follow` was changed because of the first result.
- **Arms.** `follow`: imported in spring by `hippo follow on`, one note forgotten and one corrected in hippo, then the folder of autumn. `fresh`: the folder of autumn imported into an empty store, the same
  two notes forgotten and corrected. `fair.py --check` compares the live notes of both stores, no session needed; a folder where they differ is not used, and is named.
- **Material.** 22 folders asked for from `gen.py`, prompt unchanged, about 22 projects the first test did not have. Used are the first 18 that pass the script's and the store's check; fewer than 18: that many, an even number.
- **Sessions.** Real Claude Code as in part B of the first test: three questions, agents `other` and `claude`, half the folders with Haiku 5.5 and half with Sonnet 5.6. 72 sessions. The two arms of a folder start
  together, so the load of the machine and the hour hit both. Four development sessions before, on a used folder; at most four repeats: 80 in all. The build lock is held.
- A session cut off by network, sleep or a usage limit is repeated once, without a look at its answers; if it fails again, the folder is left out for that agent in both arms.

| | bar |
|---|---|
| P price | mean list price of a session at most 10% above `fresh`, for `other` and for `claude` |
| T time | mean seconds of a session at most 10% above `fresh`, for `other` and for `claude` |
| R as right | for each agent: changed facts answered with the new value at most 2 of 36 fewer than `fresh`; a deleted value told at most 1 of 18 more. A cheap wrong answer is no gain |

All met: `follow` may be offered as an option, off by default, with both results told. Any missed: it is dropped. One run, no bar moved. From the spread of the first test, two arms that cost the same would miss one given bar of P or T in 1.5 to 4% of
cases. Told beside it, no bar: 95% intervals, each model alone, tool calls.

The four development sessions, run before this was committed (folder 1 of the development set, Sonnet): `other` price -2%, seconds -1%; `claude` price +25%, seconds +85%, with 5 tool calls against 2. So a
miss with Claude Code is to be expected, for the reason the first test found: the hook leaves out what the index names, and Claude opens the file. It is run as it is.

### Changed while it ran, before any result was looked at

The plan's usage limit came after 21 good sessions: 5 were cut off by it (3 of folder 5, 2 of folder 6), and 2 of folder 6 were killed when the run was stopped. With the four development sessions 32 of the 80 are used, and
18 folders would need 51 more. So:

- **16 folders** instead of 18 (0 to 15, eight a model), 64 sessions; 43 are still to run, 75 in all. The bars for P and T stay. R, in the same proportion or stricter: at most 1 of 32 fewer; a deleted value told at most 1 of 16 more.
- Seven repeats instead of at most four, all for the limit. One that is cut off again is not repeated: its folder is left out for that agent in both arms.
- The 21 are kept. The rest runs after the limit has reset. The runner now stops at the first error.
- Seen so far: that sessions of folders 5 and 6 ended with the limit, with the price and seconds of four of folder 5; no answer, no table.

## Result of the second test: **dropped**. Time in Claude Code missed, the rest met

Folders SHA-256 `e0480c4c1454021c415ed2a5f0dafccf8e89e57b2b3302f7e25e98ab18b1567b`; 22 of 22 passed the script's check and both stores said the same in 22 of 22. Folders 0 to 15, 64 good sessions, 75 used with the four of
development and the seven the limit cost; 23 short calls. No error after the restart. $1.02 for the sessions of this run, $0.64 for the folders, list price.

| | `fresh` | `follow` | difference (95% interval) | bar | |
|---|---:|---:|---|---|---|
| P price, other agent | $0.0120 | $0.0120 | +0.6% (-0.6 to +1.7) | +10% | met |
| P price, Claude Code | $0.0175 | $0.0187 | +6.9% (+0.9 to +13.0) | +10% | met |
| T seconds, other agent | 11.4 | 11.6 | +1.5% (-2.5 to +5.5) | +10% | met |
| T seconds, Claude Code | 11.6 | 13.0 | **+11.9%** (+7.1 to +16.4) | +10% | **missed** |
| R changed facts right, of 32: other / Claude Code | 30 / 30 | 30 / 30 | | 1 fewer | met |
| R deleted value told, of 16: other / Claude Code | 0 / 0 | 0 / 0 | | 1 more | met |

- Seconds include three pauses of one second that the runner makes; without them Claude Code is at +16%. By model: Haiku +5%, Sonnet +20%; price -1% and +7%.
- The eight answers counted as neither ("Friday at 11:00" for "Friday 11:00") were read: all are right, four in each arm.
- Without folders 5 and 6, which the usage limit cut in two, the missed bar stays missed (+10.4%).
- **What the first test's extra price was.** With an agent that does not load the folder itself, following costs nothing against an equally right store: the +31% there was the price of a right answer against a quick wrong one.
- **What is left is follow's own.** In Claude Code it leaves out of the hook what the index names, so that nothing is told twice; the index line lacks the value, and Claude looks it up: 1.5 tool calls on the first question against 0.3.
  Showing those notes after all would likely remove that and bring back the notes told twice (144 of 216 in the first test). Not tried: it would be a third test after two misses.
