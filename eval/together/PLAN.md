# All parts of one decision: what is tried, and the bars

Written before any measurement.

## Why

In [sde-bench with an agent](../sdebench/live/README.md) hippo-mem carried 40 of 81 decisions over, a plain file with every note 47. Looked at afterwards: where all of a bug's own notes stood before the agent unasked, 12 of 15 sessions solved it, otherwise 40 of 84. That is a lead, not a cause. A decision said in one conversation becomes several notes, and only those that share words with the prompt are shown.

**Note of 30 December 2026:** the plain file was not loaded in every session: the agent had to open it, and in 34 of 81 sessions it read none of the bug's notes. The 47 may be too low for a notes file.

**Question of this study**: how many of the parts that a task needs stand before the agent? Not whether it then does better; that takes a test with agents, which is only proposed here.

## Ways compared

- **A, companions**: when the prompt hook shows a note, notes from the same place come too: the same session, near in time, and about the same subject. Whole if they fit, else named.
- **B, a pointer**: one line with the numbers of the companions, which `recall "#12 #14"` gives at once. Costs little; nothing is in view until the agent asks.
- **C, one note**: `capture` keeps the parts of a decision together when it saves. Only if A and B do not do; it needs a model and changes what is stored.
- A with B for what does not fit.

What each is measured by: *parts in view* (a needed part stands whole in the hook's text) and, for B, *parts at hand* (in view, or named in the pointer). They are never added up as if they were the same.

## Material

1. **Development**: the 33 bugs of sde-bench, used and known. Which notes hold a part of the decision is marked by reading the notes against the benchmark's statement, before any reply is looked at. Prompt: the bug report as the sessions had it. Stores: the bug's own notes with the 316 of the other conversations, and the same with 1,000 unrelated ones. Also three bugs' conversations joined into one session, as a long session has many subjects. The first of these stores are rebuilt from the notes that were kept, as the stores themselves were deleted; the time of a note inside its session is therefore found by its words.
2. **What must stay as it is**: the prompts of [eval/find](../find/QUIET.md) and [eval/pair](../pair/PLAN.md), whose notes have no source.
3. **Blind**: new conversations on other subjects than small library functions, in another style, half of them with two to four decisions in one session, read by `capture` as it is. Written after the rule is committed. Prompts: tasks that need a decision; tasks about something never decided; ordinary messages.

## Bars, on the blind material

| | bar |
|---|---|
| 1. parts in view, mean over the tasks | at least 15 points more, lower end of the 95% range above +5 |
| 2. all parts in view | not fewer tasks |
| 3. a note shown before | never lost |
| 4. the hook speaks | at exactly the same prompts |
| 5. characters, all prompts | at most 25% more |
| 6. characters, at prompts whose answer is not stored | at most 15% more |
| 7. of the companions shown at tasks, in sessions with several decisions | at least 60% belong to the decision that is asked for |
| 8. notes without a source | the same bytes |
| 9. time of the hook, 10,000 notes | at most 3% more, upper end, measured at a load below 4 |

Pointers alone: bars 3, 4, 8, 9, and at most 6% more characters; reported as *at hand*, with no claim for *in view*.

One blind run. No bar is moved, misses are written down. At most 75 model calls, all for the blind material (300 stood here at first; that was more than is left of what was agreed for this work, and none had been made).

## The rule, fixed on the development material

Written before any blind material existed. Where two or more of the notes that the prompt hook shows whole came from the same conversation (not the running one), that conversation's other notes come along: those whose sentence vector has a cosine of 0.4 or more with one of the shown ones, the nearest first; three of them whole, each at most 600 characters and only in the room that is left, and up to six more by number in one line, `(3 more from it: recall "#331 #328 #329")`. `recall` takes several numbers. Not for prompts that ask for many memories at once. A note without a source never brings one and never comes.

| 33 bugs of sde-bench, known | own notes among 316 | and 1,000 more | three bugs in one session (27) |
|---|---:|---:|---:|
| parts in view, 0.29.0 | 41.1% | 32.9% | 42.5% |
| next-0.30 | 51.5% | 45.2% | 50.6% |
| **with the rule** | **74.1%** | **66.4%** | **71.8%** |
| parts in view or named | 84.5% | 77.1% | 86.0% |
| all parts in view, bugs | 8 to 18 | 8 to 15 | 7 to 14 |
| characters | 993 to 1,381 | 952 to 1,317 | 963 to 1,439 |

The stores were rebuilt from the notes in the record; 0.29.0 shows the same notes on them as it did in all 33 sessions' first run.

- **The conversation matters, not only that the notes are alike**: the three nearest notes from anywhere give 76.4% with 583 characters more, 55 of 94 of them the bug's own; from the same conversation 74.1% with 316, all 59 its own.
- **One note of a conversation is not enough**: with the companions of a single one, text at prompts without an answer grows by about 55% (at messages by 60%); with two, by 9% and 8%.
- In the long session 47 of 59 were the bug's own.
- 33 bug reports whose decision is not stored: 1 answer changes. 227 messages and questions about other projects: 6 change. No note was lost, and the hook spoke at the same prompts.

Seen before: the bugs, so nothing here is a result.

## The blind material

Five invented projects that are no libraries (a phone app, firmware, a data pipeline, a game, an office system), six working conversations each in a terse chat style; in three one thing is decided, in three two to four; 12 decisions a project. One call writes a project's conversations and its decisions with their parts; another, which sees only a line on what each decision is about, writes the later tasks, six tasks about things never decided, and ordinary messages. `capture` as it is reads each when it is over (`capture on`, the hooks, `capture run`; `capture past` was meant at first, but only a person may start that, and an agent runs this study). Which note holds which part is marked before the hook is run. All 30 conversations go into one store with the 316 notes of the other 140, once more with 1,000 notes without a source.

## First blind run: not passed

60 tasks, 30 messages about things never decided, 40 ordinary ones; 337 notes from 30 conversations (45 model calls), beside 316 others, and beside 1,000 more. 220 of the decisions' parts are held by a note.

| bar | small store (653) | large store (1,653) | |
|---|---:|---:|---|
| 1. parts in view, +15 points, lower end above +5 | 47.5% to 69.1%: +21.6 (+15.3 to +28.8) | 41.5% to 62.4%: +20.9 (+15.4 to +27.2) | held |
| 2. all parts in view, not fewer | 6 to 31 | 6 to 25 | held |
| 3. notes lost, 0 | 0 | 0 | held |
| 4. speaks at other prompts, 0 | 0 | 0 | held |
| 5. characters at all prompts, at most +25% | +41.2% | +31.6% | **missed** |
| 6. characters where the answer is not stored, at most +15% | +27.5% | +8.6% | **missed in the small store** |
| 7. companions of the decision asked for, several decisions, at least 60% | 49 of 98 (50%) | 50 of 91 (55%) | **missed** |

The pointer alone, worked out from the same run: at hand 72.9% and 66.1%, +6.7% and +5.0% characters (at most +6%): **missed in the small store**. How often an agent follows it is not known; in sde-bench it called `recall` in 41 of 99 sessions.

So this rule is not taken. What it lacks: a conversation with several decisions gives companions of the others, and three whole notes are much text. The material is known from here on.

## The second rule, fixed before its material

Where the hook shows whole two or more notes of one conversation **that were saved at most two places from one another**, up to **two** others of it come along, whole: those saved **at most three places** from one of these and with a cosine of **0.3** or more, the nearest in meaning first, each of at most 600 characters and only in the room that is left. **No pointer**: of the notes it named, 10 of 47 were of the decision asked for. So `recall` stays as it is.

On what is known by now, worked out without the hook:

| | parts in view | all | characters | where nothing is stored | of the decision |
|---|---:|---:|---:|---:|---:|
| first blind material, small store | 47% to 65% | 6 to 26 | +23% | +11% | 48 of 70 |
| the same, large | 42% to 57% | 6 to 21 | +16% | +2% | 38 of 55 |
| sde-bench, own among 316 | 51% to 67% | 8 to 15 | +21% | | |

The second blind run has the same bars, each to be held in both stores. New material: three other projects, 18 conversations of the same make, written after this was committed; at most 30 model calls. One run. If a bar is missed, the rule is not taken.

## Second blind run: bars 1 to 7 held in both stores

36 tasks, 18 messages about things never decided, 24 ordinary ones; 194 notes from 18 conversations (27 model calls, 72 in all), beside the 316 others, and beside 1,000 more. 144 parts.

| bar | small store (510) | large store (1,510) |
|---|---:|---:|
| 1. parts in view, +15 points, lower end above +5 | 51.9% to 70.5%: +18.6 (+10.7 to +25.7) | 50.2% to 67.9%: +17.6 (+10.8 to +24.2) |
| 2. all parts in view, not fewer | 2 to 18 | 2 to 17 |
| 3. notes lost, 0 | 0 | 0 |
| 4. speaks at other prompts, 0 | 0 | 0 |
| 5. characters at all prompts, at most +25% | +23.2% | +16.2% |
| 6. characters where the answer is not stored, at most +15% | +13.5% | +5.2% |
| 7. companions of the decision asked for, several decisions, at least 60% | 28 of 43 (65%) | 26 of 38 (68%) |

What gets worse, and what this does not show:

- **More text**: at the tasks 29% and 26%. Of the messages without a stored answer 7 of 42 and 4 of 42 got companions, which are of no use there; at those about things never decided alone the text grew by 20% in the small store, 5% in the large one.
- A third of what comes along where several things were decided is about another of them.
- Where no part was shown before (3 and 4 tasks), none is now: a companion needs two notes that were found.
- Where a conversation decided only one thing the gain is small: 57% to 65% and 54% to 60%, at 3 and 2 of 9 tasks. In the first material it was larger. Nine tasks are few.
- Whether an agent does better with it was not measured.
- The conversations are invented, in English, of 16 to 33 messages, and read by `capture`; the marks are by the agent that ran this, which is a model.

**Bar 8, notes without a source**: held. 3,640 prompts of eval/find and eval/pair, 2,057 of them answered: the same bytes.

**Bar 9, time**: held in one store, **missed by a hair in the other**. 29 December 2026, one run each, short prompts, 10,000 notes, against the build without companions; a copy of that build is the control.

| | rounds of 20 | median | 95% range | the copy |
|---|---:|---:|---|---|
| ten notes a conversation | 13 | +1.2% | -0.0 to +2.5% | +2.5% (+1.1 to +3.8) |
| all notes one conversation, the worst case | 2 | -3.9% | -7.6 to **+3.016%** | -1.7% (-5.7 to +2.6) |

By the plan a run stops where the load reaches 4, so the second is short and its range wide; it says little either way. The bar is an upper end of at most 3%, so it counts as missed, and it was not measured again until it fits. By the rule above, a missed bar means that the change is not taken; it is taken all the same, by the maintainer's decision, made with these figures known. As a substitute, processor instructions of the whole hook, which do not depend on the load, 9,992 notes, 30 questions, median of three: +0.03% (at most +1.35%) with ten notes a conversation, +0.83% (at most +1.47%) if all are one conversation; the old build against itself up to +1.11%. Companions came at one of the 30.

## What would come next

A small test with agents, since run ([sdebench/parts](../sdebench/parts/README.md): 52 of 81 against 46 of 81, no clear difference). As it was planned: the 27 bugs of sde-bench, three sessions each, with next-0.30 and with this, 162 sessions by the same runner. It needs Docker, and it would not be blind, as the rule was worked out on these bugs. By the counts above it can only show a large difference: 81 sessions a side found +45.7 points with a range of 35.
