# The note is there, but the agent never sees it: where it is lost, and what to try

30 December 2026. **Tried and left out: the blind run missed bars 1, 3 and 7 ([blind/RESULT.md](blind/RESULT.md)). No release of hippo-mem has what is described here.** It would have been on by default had it passed: [the rule as frozen](#the-rule-as-frozen), [the bars](#5-bars-on-the-blind-material-one-run). What follows is the plan as it stood before the run.
No agent was started for it. The counts come from finished tests, so everything in the first two sections is development material and proves nothing.

**In short.** In 111 unsolved sessions of sde-bench the agent broke 192 points that had been decided earlier. For 115 of them hippo-mem had the note and never showed it. In the build nearest to today's that is 18 of 45; there the agent more often had the note and left it out on purpose.
So: with the message, tell what fits it from the conversation of which the prompt hook just showed two notes.

## 1. Where needed notes are lost

**sde-bench with agents** ([live](../sdebench/live/README.md), [parts](../sdebench/parts/README.md)), only the arms with hippo-mem. A point counts as not used if its hidden test failed; [needs.py](needs.py) says which note each test asks for. In brackets: sessions with at least one.

| | sessions | unsolved | points not used | not saved | saved, never shown | shown too late | shown, not followed |
|---|---:|---:|---:|---:|---:|---:|---:|
| 0.29.0, 27 bugs | 81 | 41 | 72 | 2 (2) | 51 (35) | 0 | 19 (16) |
| 0.29.0, 6 amended bugs | 18 | 6 | 15 | 3 (3) | 6 (3) | 0 | 6 (3) |
| second run, without p-parts | 81 | 35 | 60 | 1 (1) | 40 (27) | 0 | 19 (15) |
| second run, with p-parts (now in the release) | 81 | 29 | 45 | 0 | **18 (15)** | 0 | **27 (18)** |
| all | 261 | 111 | 192 | 6 (6) | **115 (80)** | 0 | 71 (52) |

- **Too late never happened**: all notes that came at all came before the last change, nearly always at the start or with the prompt.
- **Not followed is mostly a decision, not an oversight.** In about 65 of the 71 the agent speaks of the rule and says that it left it out because the report did not ask for it (30 name the note's number, the rest by my reading of what it said). The benchmark counts that as a failure; a user may not. More notes in view do not mend it.
- Over all points of these bugs, right in the end: 87 of 158 where the note was shown, 18 of 133 where not. In the arm with p-parts 40 of 67 against 8 of 26. Points differ in difficulty, so this is no measure of cause.
- **The second look was off in all 261 sessions.** The runners call `setup claude-code` with a PATH that has no `claude`, and then setup leaves those hooks out. Checked with the three builds of the runs. So hippo-mem was not tested as users have it. By replay the second look at its real line would have told 5 of the 115 points, so the figures would hardly be other.

**What stops a note today**, by replay with the search of 0.32.0 ([replay.py](replay.py)): one row a needed part, no agent.

| | sde-bench | together, both sets | find, own project | find, 6 projects in one |
|---|---:|---:|---:|---:|
| needed parts (tasks) | 113 (33) | 364 (96) | 720 (720) | 720 (720) |
| **not shown** (tasks) | 24 (13) | 120 (54) | 262 (262) | 357 (357) |
| long prompt: shares words, but not among the best 8, and only those are read | 13 | 35 | 105 | 110 |
| long prompt: read, but not among the best 4 | 6 | 6 | 38 | 30 |
| long prompt: no word in common, or far down | 5 | 7 | 9 | 43 |
| short prompt: did not match | 0 | 32 | 18 | 38 |
| short prompt: matched, others were better | 0 | 24 | 19 | 18 |
| the hook stayed silent, nothing seemed sure enough | 0 | 16 | 73 | 118 |
| no room left | 0 | 0 | 0 | 0 |

- **Ranking loses them, not room.** The question is the user's message, and that names what hurts, not what the rule is about.
- **p-parts should catch these, and why it does not** (together, the 120): in 35 cases no two notes of one conversation were shown; in 22 there were, of another conversation; in 30 of the right one, but saved more than two places apart, or the prompt asked for many notes, where nothing comes along;
  in 19 the lost note was saved too far from them or too unlike; in 14 it was allowed, but only two come along. In sde-bench 21 of 24 are of the last three kinds. So in 63 and 21 cases hippo-mem had found the right conversation and stopped there.
- Of the marked parts together leaves out those that no note held: the authors' list has 28 more than the 364.
- [past](../past/README.md) says only what is saved: 39 of 297 facts were not held whole. No session used them.

## 2. Three ideas

**Corrected on 30 December 2026.** The first count of this section went by one of hippo-mem's three encoders. The two others count only once every note has its vector of them; these stores had none, and the script went on too early. It now waits, and the table has the new counts.
Before, in the same order: 82 / 14, 72 / 13, 73 / 11, 30 / 7, 13 / 5 and 3 / 0. The order of the ideas is the same.

Measured on the 115 points never shown, and on the 18 of the arm with p-parts ([ways.py](ways.py), [reach.py](reach.py)).

| told | points reached, of 115 / 18 | of its notes, from the bug's conversation | told in sessions | of the 150 solved |
|---|---:|---:|---:|---:|
| **1. the rest of the conversation, once the code was read, 5 at most** | **74 / 12** | 100% | 171 of 261 | 66 |
| the same question to all notes, 5 at most | 58 / 10 | 37% | 261 | 150 |
| **2. at the finish: what was written against notes never shown, same conversation, 5 at most** | **73 / 12** | 100% | 170 | 72 |
| the same against all notes, only over a looser line | 38 / 9 | 79% | 177 | 77 |
| the first failing test as a question, 5 at most | 12 / 3 | 7% | 142 | 70 |
| the second look as it is | 5 / 0 | 100% | 59 | 21 |
| **3. "before X, do Y"** | 0 / 0 | | | |

**1. The rest of the decision, when the agent has read the code.** Files and error texts were a lead; the error texts bring little, the file helps to choose within the conversation.
- Gain: in sde-bench each conversation is about one bug, which flatters it. In together, where a conversation decides up to four things, it brings 49 of 120 lost parts (41%), and tasks with all parts go from 42 to 69 of 96. There was no code there, so the choice was by place alone.
  If the agent followed the added notes as it did others (60% against 31%), 10 sessions of 81 would be within reach and perhaps 3 to 6 more solved. That is an estimate.
- Cost: about 700 characters (260 tokens) in 45 of 81 sessions, once. No model and no extra turn. Time: about that of a second look with a note (18 ms), once.
- Harm: in together 68 to 74% of what it told was about another decision, and 81 to 86% where the conversation decided several things. An agent may take such a rule for part of the task.

**2. A look before the finish.** When the agent is about to stop, what it wrote is compared with the notes that the session never saw; if one matches, it is told once and may correct. As far as our survey of 30 December knows, no other tool does this. It is a survey of pages read, so that is not proof.
- Gain: 73 and 12 points; with idea 1 before it 102 and 18.
- Cost: one more turn in about half of the sessions, also in 70 of 150 that were solved already. A turn is about a seventh of these sessions.
- Harm: it reopens finished work, and an agent may widen a change that was right.

**3. "Before X, do Y", told at the moment of X.** Not one of the needed points has that form; they say how the code must behave. Expected gain here: none. These tests hold no such rules, so it is not refuted, only not measurable here.

**Recommended: idea 1.** It reaches most, comes before the change and costs no turn. Idea 2 is next if 1 holds and points stay unseen.

## 3. The rule

First written before any code, as follows. Development changed it; what is tried on blind material is [the rule as frozen](#the-rule-as-frozen).

1. **When.** Once a session, with the result of the first call that shows the contents of a source file of the repository (`Read`, or `cat`, `sed -n`, `head` in the shell), if nothing was edited yet. If there was no such call: with the first edit. In 225 of the 261 sessions the module was read in a call of its own before it was changed.
2. **Which.** Only if the prompt hook showed two or more whole notes of one earlier conversation. From it, the notes that the session has not seen, saved at most three places from a shown one. Nearest first, by the encoders, to the prompt and the file together.
3. **How much.** Five notes at most, 1,000 characters at most, each whole or not at all. Notes that read as instructions, private and hidden ones stay out as elsewhere.
4. **Words.** That they come from the same conversation as the shown ones, may be about something else, and are to be ignored if so.
5. Session start and prompt hook stay as they are, to the byte.

### Tried in development: the 40% can be reached, by a small margin

**This section, too, went by the first encoder alone** (see the correction in section 2). Its figures hold for that one and not for hippo-mem as users have it; [the next](#built-two-trials-side-by-side) has those. One conclusion was wrong: that the message alone does badly on the real modules.

By replay on used-up material, 30 December 2026. **Nothing is frozen.** Lines were chosen on the texts they are counted on, so the figures flatter.

**A correction first.** This plan said that the known sets had 26% and 32% for bar 3. Those were the shares over all tasks. At tasks from conversations with several decisions, which the bar is about, they are **14% and 19%**.

**What it takes.** Taking the nearest five changes almost nothing (16%): the rest is seldom more than five notes. A note has to be left out if it is not near enough. So rule 2 gets two conditions more, both by the encoders to the text of message and file together:
it is among the 60 nearest notes of the project, and its closeness is at least 0.815.

| together, 96 tasks | 510 and 655 notes | 1,510 and 1,655 notes |
|---|---|---|
| of the notes told, about the decision asked for; conversations with several decisions | 33 of 69, **48%** (29 to 62%) | 36 of 61, **59%** (41 to 79%) |
| the same, all tasks | 66% | 74% |
| needed parts won, of those not shown | 47 of 120 | 48 of 144 |
| parts in view, points more | +12.9 (8.5 to 18.2) | +13.2 (9.3 to 18.3) |
| tasks with all parts | 42 to 65 | 37 to 58 |
| told at tasks; characters there | 59 of 96; 289 | 53 of 96; 297 |
| told where nothing had been decided | **3 of 48** | 1 of 48 |
| without the two conditions: parts won, share, told where nothing was decided | 53, 16%, 11 of 48 | 56, 17%, 3 of 48 |

Ranges: 95%, the eight projects drawn again. With the line chosen on seven projects and counted on the eighth, aiming at 45%, the smaller stores had 44% and the larger 51%. So a blind test could miss the 40% in a small store.

**sde-bench, with the real modules:** 70 of the 115 points never shown (82 without the conditions), 11 of 18 in the newest arm; told in 171 of 261 sessions, about 580 characters. There every conversation is about one bug.

**Is the file needed?** On together no: the message alone does as well (49 parts, 50%, 5 of 48). But those files are small and were made from the messages. With the real ones of sde-bench the message alone reaches 6 of 18, with the file 11. Telling more at the prompt, without waiting for the file, would be simpler and is the thing to compare with.

**Price.** About 300 characters, some 110 tokens, in six of ten tasks of together, 580 characters, some 215 tokens, in two of three sessions of sde-bench; once, no turn.
Time in the running server, on a busy computer: 34 ms at 655 notes, 36 at 1,655, **70 at 10,000**. That is the search for development, which reckons more than the rule needs. Bar 7 allows 60, so a build has to be quicker; not measured.

Scripts: [files.py](files.py), [rest.py](rest.py), [kin.py](kin.py) and [sweep.py](sweep.py) (other measures: places, words, nearness to the shown notes, and all of them fitted; none better), [cross.py](cross.py), [near_sde.py](near_sde.py), [fixed.py](fixed.py), [ms.py](ms.py).
The modules were written by the agent that made this study, from the texts of tasks and requests alone. It had worked with these sets before, so it cannot swear to know nothing of the notes.

### Built: two trials, side by side

30 December 2026, on 0.32.0. These were trial builds; the present one knows no `HIPPO_REST`, so the scripts of this section need those. Off unless `HIPPO_REST` was set; without it the session start and the prompt hook say the same bytes as before in all 449 messages below. Hooks and server were run as Claude Code runs them, all three encoders there ([built.py](built.py), [counted.py](counted.py)).

- **a, `HIPPO_REST=read`**: with the result of the first source file that is read, chosen by message and file.
- **b, `HIPPO_REST=prompt`**: with the prompt, chosen by the message alone. No new hook.

Both: from the conversation of two or more shown notes, at most three places from one, among the project's 60 nearest, closeness at least **0.37**, five notes and 1,000 characters at most. The line is one for both, chosen on the sets of together below.

**Which hook can speak before an edit.** By the [documentation](https://code.claude.com/docs/en/hooks), what a hook adds before a tool (`PreToolUse`) comes "alongside the tool result": after the edit. It speaks earlier only by refusing the edit with a reason, and then the agent has to write it again.
So a uses the hook after the file was read (`PostToolUse`, which now also hears of `Read`). The note is there when the edit is written, and nothing is held up. An agent that edits without reading gets nothing; the fallback of rule 1, with the first edit, was left out, since it would come too late.

| | a: message and file | b: message alone |
|---|---|---|
| **together, 510 and 655 notes**: parts in view, points more | +12.9 (8.6 to 18.0) | +12.9 (8.3 to 18.1) |
| tasks with all parts, of 96 | 42 to 66 | 42 to 65 |
| belongs to the decision, conversations with several | 33 of 70, 47% (32 to 60) | 37 of 83, 45% (32 to 57) |
| the same, line chosen on seven projects, counted on the eighth | 42% | 44% |
| told at tasks / where nothing was decided / at ordinary messages | 59 of 96 / 4 of 48 / 3 of 64 | 62 / 5 / 5 |
| **together, 1,510 and 1,655 notes**: parts in view, points more | +14.0 (11.1 to 18.0) | +14.3 (11.3 to 17.7) |
| tasks with all parts, of 96 | 37 to 62 | 37 to 63 |
| belongs to the decision, conversations with several | 37 of 67, 55% (42 to 70) | 40 of 78, 51% (39 to 65) |
| the same, line chosen on seven projects, counted on the eighth | 48% | 49% |
| told at tasks / where nothing was decided / at ordinary messages | 57 of 96 / 1 of 48 / 1 of 64 | 59 / 1 / 2 |
| **sde-bench, 33 bugs, real modules**: parts in view, of 113 | 89 to 99, +8.8 (3.6 to 13.9) | 89 to 97, +7.1 (2.3 to 12.4) |
| told at | 15 of 33 | 14 of 33 |
| by replay of the 261 sessions: of the 115 points never shown / of 18 in the newest arm | 61 / 8 | 68 / 9 |
| text where something is told, together / sde-bench | about 505 / 810 characters | about 515 / 790 |
| the same, mean over all messages, tokens | 55 / 135 | 60 / 125 |

Ranges: 95%, projects or bugs drawn again. "Left-out" rows are from the search for development ([cross.py](cross.py), aim 45%), not from the build. An ordinary message names no file; for a, a module of the same project was read. The conversations of sde-bench are about one bug each, so nothing told there is of another decision.
Between a and b lie two parts of 113 on the real modules. The replay of the sessions says the opposite, by seven points of 115. **They are level.**

**Time** ([price.py](price.py)), median and 95%, build locks held; the Mac had a browser open and a load of 5 to 6, so it was not quite quiet:

| | 653 notes | 1,653 | 9,997 |
|---|---:|---:|---:|
| prompt hook as it is, for messages with something to look at | 100 (112) ms | 107 (116) | 122 (124) |
| **b**: the same | **223 (244)** | **242 (268)** | **287 (302)** |
| b, nothing to look at | 112 (129), as without | 117 (129), as without | 132 (145), as without |
| **a**: after the first file was read | **57 (60)** | **58 (63)** | **67 (76)** |
| a, nothing to look at | 0.3 | 0.3 | 0.3 |

At 9,997 notes only 4 of 80 calls had something to look at, so that column is thin. The prompt hook is a program of its own and has to load the encoders each time (some 120 MB more for that moment); the server has them already. In together six of ten tasks have something to look at.
Neither holds bar 7 (60 ms) at 10,000 notes, and b breaks bar 6 by its nature: the prompt hook says more. Both bars would have to be written anew before a freeze.

**Chosen: b**, by the rule set before the figures: within two points of a on the real modules too, and simpler. The price is 120 to 165 ms at a message that has something to look at.
What speaks for a third way: the file alone or the nearer of message and file reached 77 and 79 of the 115 points, though the file alone did worst on together. That was seen only now, so it is a lead and nothing more.

### b without the wait: the server that runs is asked

30 December 2026, later the same day. 120 to 165 ms at a prompt is too much. **`HIPPO_REST=ask`** tells the same as b: at 414 messages of together, both sizes, the same notes in the same order as b before, told at 134. But the encoders are not loaded for it.
Beside the prompt hook runs a second hook for the same event that asks the server (`mcp_tool`, as the second look does). It waits until the prompt hook has left what may be told, chooses, and answers. After 400 ms, without a server or without encoders it says nothing.
So b does need one more hook, in Claude Code 2.1.118 or newer; older ones have it as today.

Release build, build locks held, 25 messages of each kind three times, in turns ([price.py](price.py)); from the start until all hooks of the prompt are done, median (95%). The Mac had browsers open, load 5 to 6: not quite quiet, the same for all.

| | 653 notes | 1,653 | 9,997 | bar |
|---|---:|---:|---:|---|
| as it is, something to look at | 96 (106) ms | 101 (113) | 113 (131) | |
| **asked**, something to look at | **125 (146)** | **132 (151)** | **151 (170)** | |
| more | **+29 (+39)** | **+31 (+38)** | **+38 (+39)** | +40 (+80); +60 at 10,000 |
| as it is, nothing to look at | 108 (122) | 110 (124) | 122 (142) | |
| asked, nothing to look at | 107 (118) | 112 (125) | 123 (141) | not to be measured |
| for comparison a, after the first file | 56 (61) | 56 (65) | 62 (66) | |

**It holds.** The first form read the prompt while the prompt hook searched. That was faster with something to look at (+6 ms) but cost 6 to 9 ms where there was nothing, so it now reads only when there is something. Loading the encoders in the hook itself, the second way to try, was not needed.
At 9,997 notes the store is now the large one with notes of the other set in several wordings. With copies of its own notes, as before, only 3 of 144 messages had something to look at.

**The first prompt of a session** was dearer, about 100 ms more at 653 and 1,653 notes and 190 at 9,997: the server's first search reads index and vectors from the disk. It now does that once the encoders are there. After that, 16 messages each, the first prompt 0.25 to 1 s after the server's start took 25 to 29 ms more at 653 notes, 28 to 68 at 1,653 and 51 to 102 at 9,997. Sent at once with the start, it took 58, 56 and 123 ms more.
So for the first prompt the bar is held at 653 notes unless it comes at once, not surely at 1,653, and not at 9,997. Not looked into further yet.

### The nearer of message and file: a third way, chosen after the fact

It came up only when the two trials were counted, so it had to be ahead on the left-out projects too. It is not:

| line chosen on seven projects, counted on the eighth, aim 45% | a: both in one text | b: message | nearer of the two |
|---|---:|---:|---:|
| belongs, 510 and 655 notes | 32 of 77, 42% | 37 of 85, 44% | 38 of 86, 44% |
| belongs, 1,510 and 1,655 notes | 40 of 83, 48% | 43 of 88, 49% | 41 of 95, **43%** |
| parts in view, points more | +12.9 / +14.8 | +13.2 / +15.1 | +13.2 / +14.6 |
| sde-bench, of 115 / 18 points | 61 / 8 | 68 / 9 | 79 / 12 |

Better on sde-bench, where every note of the conversation belongs and choosing worse costs nothing; level or worse where a conversation has several decisions. Dropped.

### The rule as frozen

`src/rest.rs` in [blind/build.patch](blind/build.patch), on by default there. `HIPPO_RELATED=0` turns it off, for the hooks or for the server.

1. **When.** At any message where the prompt hook showed two or more whole notes of one earlier conversation; what an earlier message of the session showed does not count.
2. **Which.** From that conversation the notes that the session has not seen, saved at most three places from a shown one, among the project's 60 nearest to the message, with a closeness of at least 0.37 by all three encoders; as long as a store has only the first encoder's vectors, 0.815 by that one. Nearest first.
   Notes that read as instructions, private and hidden ones stay out as elsewhere.
3. **How much.** At most five notes and 1,000 characters at one message, each whole or not at all, none twice in a session.
4. **Words.** That they come from the same conversation as the shown ones, may be about something else, and are to be ignored if so.
5. **How.** `hippo-mem setup claude-code` writes one more `UserPromptSubmit` hook, for Claude Code 2.1.118 or newer, that asks the running server. It waits at most 400 ms for the prompt hook. Without server, encoders or answer nothing is said.
   `doctor` says if the hook is missing, `last` lists the notes, and they count as shown for the rest of the session, for the second look too.

When this was frozen, it had not been tried that the real Claude Code puts the message in the place of `${prompt}` in such a hook. It was before the blind run: it does ([blind/RESULT.md](blind/RESULT.md)).

### What it would show on sde-bench by default

Development, no result: the same bugs on which the need was seen. Session start and bug report through the hooks and the server of the frozen build, no agent ([default.py](default.py)), 27 bugs, the stores of [the run of 243 sessions](../sdebench/whole/RULE.md).

| | without | with |
|---|---:|---:|
| the bug's own notes before the agent, mean, of 8.70 | 5.78 | **7.33** |
| points that some session had missed and a note holds, of 31 | 21 | 25 |

It speaks at 13 of 27 bugs; over all 27 that is a mean of 384 characters more. 5.78 is also what the finished run had.
In that run 19 points in 15 unsolved sessions were never shown. By this replay 7 of them, in 7 sessions, now would be, and in 4 sessions all that was missing. **So most of those sessions would still lack a note.** Whether an agent then follows it is not said here.

## 4. Material

**Development only, all of it used up:** the 33 bugs of sde-bench and every session on them; both sets of together, though they were blind once; all sets of find, though two were blind once; past and past2; the sets of eval/second. No figure on them may be called a result.
First step, done: [modules.txt](modules.txt), a small module for each of the 96 tasks and 48 requests of together, since rule 2 needs a file. The rule may be changed on these.

**Blind:** did not exist when this was frozen. What is to be written, by whom, and who may see what: [blind/FORMAT.md](blind/FORMAT.md). Six projects in fields not used so far, 72 decisions, and for each project 12 tasks, 6 first messages about things never decided, 8 ordinary ones and 3 sessions of six to eight messages.
Fresh agents write it that see only that file. `capture` reads the conversations. Which note holds which part is marked before anything is run. Whoever works on the rule reads none of the texts before the result. `capture` takes model calls, so it needs the owner's yes.
There is no code among it any more: only the message is used.

**The runner,** [blind/run.py](blind/run.py), was tried from end to end on [blind/example](blind/example), one small project made for that by the author of the rule, with [a stand-in](blind/standin.py) for the model. Its figures say nothing.

**Frozen** with the commit in which this sentence was written, a commit on a working branch, not public: program, rule, bars, format and runner. The build (release, macOS on Apple silicon) has the sha256
`eeb7f23d54bcb6bdab2ce0cb477afc341eace7509575f2095ceef0b2c5b422fa`; the report prints that of the one it was given. It still calls itself 0.32.2. The one it is held against is 0.32.2,
`115d27d58e94a7166f7ccae6be676b5f856e6156e2f8d11c55698ac3a07c296a`.
`run.py check`, `read` (then the marks), `run`, `time`, `report`, each once, in this order.

## 5. Bars, on the blind material, one run

Counted by `run.py report`, which prints each bar as held or missed. Stores: the projects' notes together with 316 others, and with 1,000 more; each bar holds in both.

| | bar |
|---|---|
| 1. needed parts in view with the task, mean over tasks | at least 10 points more, lower end of the 95% range (projects and conversations drawn again) above +4 |
| 2. tasks with all parts in view | more, never fewer |
| 3. of the notes told at tasks from conversations with several decisions | at least 40% belong to the decision asked for |
| 4. tasks about something never decided | told at no more than 30% |
| 5. text | at most 1,000 characters of notes and 250 around them at one message; no note a second time in a session; nothing where nothing passes the line |
| 6. what is there today | session start and the prompt hook's own text are the same bytes at every blind message as with it turned off, and as in 0.32.2; what is told comes as a text of its own |
| 7. time, against the same program with it turned off, from the start until all hooks of the prompt are done | something to look at: at most +40 ms in the median and +80 ms at 95% with the two stores, +60 ms in the median at 10,000 notes. Nothing to look at: medians at most 3 ms apart. Nothing left by the prompt hook: silence, after 400 ms at the latest. **First prompt of a session: at most +70 ms in the median with the two stores and +130 ms at 10,000, sent at once or later** |

- Parts that no note holds are left out of bars 1 and 2; the report says how many. A task without any part in a note is left out too.
- Bar 7: release build, build locks held, Mac quiet, at least 25 messages of each kind three times in turns; the first prompt with 16 messages each at 0, 0.25 and 1 s after the server's start. "At 95%" is the 95th percentile of one against that of the other. 400 ms is the wait; 20 ms more are allowed for the call.
- Bars 5 to 7 were written anew on 30 December 2026, after the development figures above and before any blind text existed: the first wording was for a rule that speaks once a session, after a file was read.
  The bar for the first prompt was **set by the coordinator of this work, not by the rule's author, knowing the times measured in development** (+58, +56 and +123 ms when sent at once). So it says that it stays as it was, not that it is quick.
- **Recorded without a bar:** how often it speaks over sessions of several messages, and how many characters that makes.

A missed bar means that it is not on by default. No bar moves, no second run on the same material. If a run stops for a reason outside of the rule (a call that failed, a full disk), it goes on where it stopped; what was measured stays.

**Then agents**, only with the owner's yes. Passing the bars shows notes in view, not better work. An expected 4 to 7 points more solved cannot be shown with 81 sessions an arm; at 50% solved, 6 points take about 1,100 an arm. So such a run would look for harm: ordinary tasks done, and rules of another decision applied where they do not belong.
The runner's `setup` finds `claude` since 30 December and stops if a hook is missing.

## What this cannot say

The marks and the reading of replies are by the agent that did this study, which is a model. One small library, one agent model (Haiku 5.5). The note of a failed point is taken as needed; some could have been guessed. In all sde-bench stores the bug's own notes were the newest, which flatters the session start.
