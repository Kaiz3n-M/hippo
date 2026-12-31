# The second blind test of the server's choice: should it be on by default?

**This is the second and last test of the same choice. It is judged alone, and no figure of it is pooled with the first test's.** The first one, with six projects, missed bar 1 by its lower end: 17 points gained in both stores, but with a range from 3.8 and 2.4 points, where more than 4 was asked ([its record](../blind/RESULT.md)). So the choice came out turned off (`--first-note`).

**Why a second one.** The projects differ from each other far more than we had thought, from -6 to +49 points. With six of them, a choice that truly gains 17 points passes bar 1 in about one of three tests ([power.py](../blind/power.py)). That test could hardly decide. This one can.

A test that is repeated until it passes proves nothing. Therefore, fixed before any text is written:

- **There is no third test of this version of the choice.** If a bar is missed here, it stays off by default.
- **The choice is the one of the first test**, commit f3aad25, unchanged. The build is newer (93fd0c7, sha256 `b968533c5693ec11416e8fc29dc1214eeb317a1785c4e157b404bf4d727e8f60`). Turned on, it differs from the first test's (`14486050…`) only in how soon its encoders are loaded. The evidence: both give the same notes, byte for byte, at all 560 messages of the first test. Besides, the choice now has to be turned on by name, and what a review found in the setting, in `doctor` and in the folder of the sockets is mended. What the first record says about the parts that are still missing (the line, notes without a known conversation, the earlier of two conversations) is not put in before this test. A changed choice is another one and needs a test of its own.
- **New projects only.** This test is judged alone. The first one's texts are not in it, and its figures are not pooled with these, not even beside the result.
- **Nobody looks at what came out before all seven sets are run.** `run` doesn't say it, and `report` refuses.

## How many projects

Tests drawn from the first one, projects and conversations again, the gain moved to a true one; how often bar 1 holds in both stores (1,000 tests each):

| projects | true gain 10 points | 14 | 17 |
|---:|---:|---:|---:|
| 6, the first test | 6% | 17% | 32% |
| 36 | 31% | 84% | 98% |
| **42** | **36%** | **87%** | **99%** |
| 48 | 35% | 88% | 99% |
| 42 with half the tasks | 20% | 68% | 94% |

**42 projects**, so that a true gain of 14 points passes in at least 85% of such tests. Fewer messages for each don't do. If the truth is just 10 points, it will probably fail; that is wanted. The table is about bar 1 only, and rests on how much six projects differ.

The 42 come in **seven sets of six, each in stores of its own**, so that a store holds about 680 and 1,680 notes, as in the first test. All 42 in one store would be another test. The 316 and the 1,000 notes of others are the same as then. As then, the 1,000 have no known conversation, and the server leaves some messages in the large store to the hook because of that.

### A third store, without a bar

New setups will give all notes at the start while they fit 4,000 tokens, so this choice matters above that. The two stores are far above it (about 26,000 and 68,000 tokens of notes). To see what happens near the limit, each project also stands **alone in a store of its own, filled up to just above 4,000 tokens**: its own notes and so many of the 316 others, whole conversations in a drawn order, that they just no longer fit by hippo-mem's own count (in the trial 36 own notes and 46 others). Every message goes through it once without and once with the choice.

**Fixed before anything is measured: this store can neither rescue nor sink the result.** It has no bar, whatever comes out there. A missed bar in the two stores is not made up for by it, and if all bars hold there, a bad figure here does not take that back. It is reported beside them.

What it can't show: the notes that fill it up are about other projects. They are easier to tell from a project's own than more notes about the same project would be, so a real project of this size is harder. It is also no test of the limit itself, or of agents.

### What every message waits for

**As in the first test, every message waits until the server has loaded.** So the result is about such messages; one that is sent at the same moment as the session starts, as `claude -p` does, gets the hook's own choice as today, whatever comes out here ([when the server can choose](../blind/RESULT.md#when-the-server-can-choose)).

280 messages a store in each set, 1,960 in all. In the third kind of store the same again. 504 tasks, 252 `open`, 336 `ordinary`, 126 sessions.

## The bars

Those of the [first test](../PLAN.md), each over all seven sets together, in each of the two stores, the one of about 680 notes and the one of about 1,680. "Today" is 0.33.0.

1. Needed parts in view at tasks: at least +10 points, lower end of the 95% range (projects, and conversations in them, drawn again) above +4.
2. Tasks with all parts in view: more. **Counted as in the first test, over the parts that a note says**: a task whose other part is in no note can hold it too. The stricter count, where such a part counts as missed, is reported beside it and has no say. (In the first test: 17 to 27 and 12 to 23 by this count, 10 to 15 and 6 to 15 by the stricter one.)
3. Notes at `open` and at `ordinary` messages: no more than today, each counted apart, in total.
4. `open` messages that get any note: at most 21 of 252 more than today (3 of 36, as before).
5. Text at a task: at most 1,500 characters of notes, on average at most 2.2 times today's.
6. Time of the prompt hook: median at most +20 ms at about 680 and 1,680 notes and +30 at 10,000, 95% at most +60. Without a server, with one that hangs or was started just before: at most +30. **Measured with the first set only**: it depends on the number of notes, not on what they say.
7. Turned off, or turned on without a server: the same bytes as today, at every message.

**All bars held: on by default in the next release. One missed: it stays off.** Beside the bars, and without a say: each project alone, decisions over two conversations, long and short reports, notes that say what was replaced, sessions, how often the server chose.

## How it is made

1. **Writers A, 21**, two projects each: name and field from [FIELDS.md](FIELDS.md), and [FORMAT.md](FORMAT.md). `check` is run for them on their own two until the form is right; it now says everything about one project, too. Then each looks over its work once more. **Writers B, 21**, two projects each, no one who was A. **C, one for each set**, who was neither.
2. **No desk sees this project's notes, memory or an earlier result.** In the first test an index of the notes was in view of the writers. Now each desk is a session of its own, started by [desk.py](desk.py): with a new, empty config folder, automatic memory off, no servers, skills, hooks or shell, and in a fence (`sandbox-exec`) in which it can read its own folder but not the home folder, this repository or the other desks. It has FORMAT.md and what its row there allows, nothing else. `desk.py prove` tries the fence, `desk.py look` shows all that such a session is given before its first message. Afterwards each session's record is searched for files outside its folder and for names it can't know. A desk where one comes up is thrown away and made anew.
3. For each set: `check SET project conversations`, then B, `check SET whole`, checksums of the texts, `read` (36 calls to a small model, about 0.14 dollars in the first test), C, checksum of the marks, `run`. A set's texts may be mended for a fault that `check` names, and only before its `read`. After it nothing is changed or left out: a part that no note says is left out of bars 1 and 2 as before, a decision with a fault stays.
4. After set 1's `run`, `time`. After all seven, `report`, once.
5. The computer has to be quiet: `run` waits before each case until the load is under 8, for half an hour at most. A program that breaks off goes on after the last finished case. No case is run again because of what came out.
6. The result is published with all texts and marks, whatever it is.

What changed in the runner since the first test: it turns the choice on by name, as that is no longer the default; `check` looks at each project in full, whatever their number; `report` goes over seven sets, with bar 4 in proportion, and says the stricter count for bar 2 beside it; the store of 10,000 notes is made for set 1 only. The third store is new. In FORMAT.md: names and fields are given, the fields of the first test are taken, and a writer who sees notes about this project stops. The marking and the bars are computed by the same lines as before.

[FROZEN.md](FROZEN.md) has the checksums of the build, the runner and the form.
