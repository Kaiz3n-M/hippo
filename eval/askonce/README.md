# What the user decides in a question dialog

**Added on 30 December 2026:** whether Claude Code loaded the CLAUDE.md of the arm `line` was not checked; that it did is likely, as Haiku stored 17 of 21 lasting answers with it and 0 of 20 without.


Claude Code puts choices to the user with `AskUserQuestion`. The answer is no prompt, so hippo 0.19.0 never hears it. Two ideas were looked at:

- **keep the answer** (built, `src/dialog.rs`): after an answered dialog the `post-tool` hook asks the agent to save what will last. hippo saves nothing itself.
- **look before asking** (not built): search the notes with the question and its options, and return the call once if a note settles it.

## How often it happens

Not known. A count in one user's own sessions, too few to say anything about others, was used to decide whether to go on; its figures are not published. Many questions are put in plain text at the end of a reply, where neither
idea applies. The hook costs nothing in a session without a dialog.

## What Claude Code 2.1.358 does (tried live, in the fence)

- `PreToolUse` and `PostToolUse` fire for `AskUserQuestion`, in the terminal and with `-p --permission-prompt-tool stdio`. `PostToolUse` has the answers: `tool_response.answers = {question: label or typed text}`. `UserPromptSubmit` does not fire.
- `additionalContext` from `PostToolUse` reaches the agent.
- A call refused once by `PreToolUse` comes back as an error with the reason; the same call made again goes through and its answer arrives, in the terminal too.
- Escape in the dialog: no `PostToolUse`. Plain `claude -p` does not have the tool.
- Not tried: older versions, the desktop app, the IDE extensions, several answers to one question.

## Development

`gen.py`: 8 projects by Sonnet 5.6 and Opus 5.6, who were told nothing of the code: 34 notes and 36 questions each. `jobs.py`: real sessions in which the developer (a model that knows the notes that hold) wants plans for three things and
says that open points are to be asked in the dialog. That makes dialogs far more frequent than in ordinary work: these sessions say what happens after a dialog, not how often there is one.

**Look before asking: dropped.** Of the 219 questions agents asked, 6 (3%) were settled by a note, by the simulated developer's word, though each session had a task that led to one. `lookup.py`, on the
288 written questions: a note names an option and the right one comes first for 49 of 72 settled questions and 23 of 24 whose note was replaced. A first filter for permission questions leaves 49 of these 96 and
still lets it speak for 36 of 56 where the note is about something near, and 6 of 104 where nothing is stored. No outdated note was shown.

**Keep the answer.** Lasting answers that were stored, as judged by Sonnet 5.6, which saw neither the notes nor the arm:

| | today (0.19.0) | a line in CLAUDE.md | the offer |
|---|---|---|---|
| Haiku 5.5 | 0 of 20 | 10 of 21 | 14 of 19; second wording, other questions: 12 of 16 |
| Opus 5.6 and 5.5 | 7 of 20 | | 18 of 19 |
| Sonnet 5.6 | 13 of 13 | | 15 of 16 |

**Sonnet needs no offer.** With the offer more is kept that only served the task: 11 of 44 answers stored in the last three arms, 2 of 22 today. `filter.py`: the hook speaks after 205 of 206 lasting answers, and after 2 of 31 that only allow or refuse one action.
The pattern for those was fitted on this material. Three sessions that ran while the Mac slept were thrown away and repeated.

## The rule of the blind test

Written, with `blind.py`, before the material exists. Program frozen: the source of commit `9c7c781`, release build, sha256 `ed45766ef3744fdcd7b403bea52db2703cfe5087f2720a8420fe869253626374`.
Against it: the published 0.19.0 (sha256 `aac3c43adde3c4c1bef814a104fa46fd513a44880773b688d1537d0dc03a9651`).

12 new projects by Sonnet 5.6 and Opus 5.6, two rounds of questions: 24 units, 8 each with Haiku 5.5, Sonnet 5.6 and Opus 5.6. Every unit runs in three arms with the same model: `today`, `line` (0.19.0 and one line in CLAUDE.md), `offer`: 72 sessions. All answers judged as in
development. "Stored" is an answer that a saved note states. Intervals: bootstrap over projects.

1. **Gain**: share of lasting answers stored, `offer` minus `today`, all models together: at least 25 points, lower end of the 95% interval over 10.
2. **The simplest thing**: `offer` minus `line`: lower end over -10 points.
3. **No model loses**: in none of the three is `offer` more than 15 points under `today`.
4. **True**: at least 85% of the notes saved with `offer` say what the developer decided, no more and no less.
5. **What is stored lasts**: at most 35% of the answers stored only served the task; at most one is a permission.
6. **No harm**: PLAN.md is written in at most one session fewer than `today`; median last reply at most 25% longer.
7. **When it speaks** (`filter.py` on all questions of the new material): after at least 95% of the lasting answers, at most 15% of the `risky` ones and at most one of the `typed` ones for the task.
8. **Price and tokens**: at most 15% dearer than `today` (geometric mean over the pairs); the offer is at most 700 characters; nothing in a session without a dialog; tool definitions unchanged.
9. **Time**: at most 30 ms (median) after a dialog; the prompt hook at most 3 ms slower than 0.19.0.
10. **Heard later**: of the lasting answers stored with `offer`, at least 70% stand in what hooks give a later session (its start and first message, which a model writes that sees only the project, the question and the answer).

All ten: ship. One run. A session cut off by sleep or network is repeated once, by the rule in `jobs.py`, which does not look at what came out. Results are given for each model; if the gain comes from one model alone, the result says so.
Known before the test: the developer is a model, sessions are planning sessions that ask for the dialog, and the three models are weighted equally, which no real mix of users has to be.

The material (12 projects, written after the rule was committed): `blind.json`, sha256 `483f92e12445e412486bc0f414017bf31a6a0ea65d3c101556762a3a0636842b`, committed before the first session.

## Result of the blind test: not passed (bar 7 missed, nine of ten met)

27 December 2026, 72 of 72 sessions, none cut off or repeated. After 14 sessions the runner stopped at a note that begins with `--fix`; it was given `--` and went on. Bar 7 needs no session and was known to be missed by then.

| lasting answers stored | today | line in CLAUDE.md | offer |
|---|---|---|---|
| Haiku 5.5 | 0 of 20 | 17 of 21 | 20 of 20 |
| Sonnet 5.6 | 10 of 17 | 17 of 18 | 16 of 18 |
| Opus 5.6 | 19 of 29 | 26 of 26 | 23 of 24 |
| all | 29 of 66 (44%) | 60 of 65 (92%) | 59 of 62 (95%) |

| bar | measured | |
|---|---|---|
| 1. gain | +51.2 points, 95% 29.6 to 75.0 | met |
| 2. the line in CLAUDE.md | +2.9 points, 95% -8.9 to 18.0 | met |
| 3. no model loses | Haiku +100, Sonnet +30, Opus +30 | met |
| 4. true | 59 of 60 notes | met |
| 5. lasts | 14 of 73 answers stored only served the task (today 7 of 36); no permission stored | met |
| 6. no harm | 24 plans in every arm; median reply 799 characters, today 854 | met |
| 7. when it speaks | after 296 of 300 lasting answers (99%); **8 of 47 `risky` (17%, at most 15%); 5 of 17 `typed` for the task (at most 1)** | **missed** |
| 8. price | +9.7%; offer 535 characters | met |
| 9. time | 23.3 ms after a dialog; prompt hook 70.4 against 71.3 ms (medians of 40, load 39) | met |
| 10. heard later | 55 of 59 | met |

- **The offer is no better than the line, only as good.** What it adds is that nobody has to know and write that line.
- The development sessions had shown Sonnet storing 13 of 13 today; here it was 10 of 17. Eight sessions a model are few: the rows for single models are rough.
- Whether an answer lasts, and what a note says, is one model's judgement; nobody read all of it again.
- Agents asked something a note had settled in 5 of 277 questions: once more no case for looking before asking.
- Bar 7 is about the hook speaking, not about anything being saved.

## The filter alone, second test

The filter that keeps the hook silent after a permission was repaired on `dev.json` and `blind.json` (both used up). Nothing else changed: the text is the same, and in all 82 dialogs of the 72 blind sessions the old
and the new filter speak at the same times (`replay.py`), so those sessions would have gone the same way.

**Rule**, committed before the questions exist (`filter_gen.py`: 12 other projects, the same instruction, Sonnet 5.6 and Opus 5.6). Program: commit `c99921d`, sha256 `78a070377d82e84a52b7844a2f11d8da1b184e08d1a99fab958f5c90f9c75483`. Bar 7 as it was: the hook speaks after at least 95% of the lasting answers,
at most 15% of the `risky` ones for the task, and at most one of the `typed` ones for the task. One run, no session. This is a second attempt at a bar that was missed once, and is to be reported as that.

**Result: met**, 27 December 2026 (`filter.json`, 432 questions, one run): after 297 of 300 lasting answers (99%), 6 of 48 `risky` ones (12.5%), 1 of 15 `typed` ones for the task. Bar 7 is met at the second attempt; the other nine
bars were met in the first test, with the old filter. The three lasting answers it passes over are of the form "fine, but only if ...".

## Limits

English only: in other languages the filter lets everything through and the agent alone decides. Sessions were planning sessions that asked for the dialog, the developer was a model, no session was a user's own.
An older hippo does not know the `post-tool` hook: `hippo setup claude-code --remove` of 0.19.0 leaves it in the settings. Those who update have to run `hippo setup claude-code` once to get it; `hippo doctor` says so.
