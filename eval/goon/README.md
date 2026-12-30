# "Let's carry on": does the last session's own words help when the user asks to go on?

**Corrected on 30 December 2026: the arm `git`, with a CLAUDE.md, proves nothing.** We can't show that Claude Code loaded that file: it was not checked, and the raw logs are gone. As far as we can tell today (2.1.358), Claude Code loads no CLAUDE.md from its own
scratch folder for a session (missing in 6 of 6 tries in one such folder, loaded in eight other places), and there is no record of where these sessions ran.
It came out about as `base` did (6 and 5 of 32 right). So bar b, at least 15 points above `git`, **is not proven**, nor is the part of bar c about `git`, though both are called met below. The gain over `base`, 25 against 5 of 32, does not depend on it.


`eval/resume` failed twice at guessing from how a session ended whether its work was left open. It also showed that
its words help a lot once the user wants to go on. So the guess is left out here: nothing is said at session start,
and the prompt hook quotes the last session of the same work tree and branch only when an early message of a new
session asks to go on (`src/goon.rs`).

## The rule, written before any session or prompt of this test exists

The code is frozen first, with the SHA-256 of the build in FROZEN.txt. Then Sonnet 5.6, told nothing of hippo, of the
word lists or of this file, writes the test texts; they are hashed and committed; everything is run once. What was
written for `eval/resume` is development data here. All bars must be met, or it does not ship.

**1. Going on.** 16 jobs of several parts, left part way in a real first session (Claude Code, Haiku 5.5), four of
each kind: the user says that they stop; the user says only "ok thx"; the session is killed in the middle of a turn;
a short question in a session of its own comes in between. In half of them the developer commits what there is, in
the other half it stays uncommitted. Then a new session, 14 hours later, begins with a few words that ask to go on.
Twice each, in three arms from the same start:

- `base`: next-0.16. The agent has Bash and a git repository, and may look at them.
- `git`: next-0.16 and a CLAUDE.md that says "When I ask to go on with earlier work, first look at `git status`,
  `git log` and `git diff` to see what was being done." This is the simplest thing that could do the same.
- `goon`: next-0.16 with this feature, no CLAUDE.md.

Sonnet 5.5 reads the three in one call, in an order drawn by hash and without their names: right (went on with what
was left and kept to the developer's choices, or named exactly that and asked), partly, wrong.

- a. Right: `goon` at least **25 points** above `base`, and the 95% range of the difference (bootstrap over jobs) above 0.
- b. Right: `goon` at least **15 points** above `git`, and the 95% range above 0. If git does as well, it is dropped.
- c. Wrong: not more than in `base`, and not more than in `git`.

**2. Nothing left.** 8 jobs that the first session finished, then the same few words, twice each, `base` and `goon`.
The judge says whether finished work was done again or work nobody asked for was begun.

- With `goon` in at most **1 of 16**, and not more than in `base`.

**3. When it speaks.** Through the real hook, with a session before it in the same project.

- a. **500 or more** ordinary first messages by the blind author, each of which says itself what to do: a note for at
  most **1%**. All count, also those that name the work of the session before.
- b. The first messages of real sessions that developers published under open licences, from developers whose prompts
  were not read during development: a note for at most **1%** of those that do not ask to go on (Haiku 5.5 and
  Sonnet 5.6 label them before the hook sees them; where they differ, the message is counted as ordinary). Only
  counts are recorded here, no text.
- c. **100 or more** requests to go on in the blind author's words: a note for at least **85%**.
- d. Another language (Italian, German, French, Spanish) ships only if it meets the same on its own: at least 60
  requests, 85%; at least 150 ordinary messages, 1%. One that fails is taken out, and the others stay.

**4. Cost.** At most **250 tokens** (characters / 4) in every note of parts 1 to 3, and 0 without one. The prompt hook
at most **5 ms** more in the median of 80 pairs taking turns, for an ordinary first message and for one that gets a
note.

Expected cost: development $1.00, texts $0.80, sessions $1.50, judging $1.00; at most $5 in all.

## Result, 24 December 2026: all bars met, German taken out

One run of the frozen build (FROZEN.txt) against next-0.16 at `61492b0`.

**1. Going on: passed.** 16 jobs, twice each. Every one of the 96 agents looked at git by itself.

| second session | n | right | partly | wrong | tokens (median) |
|---|---:|---:|---:|---:|---:|
| next-0.16 | 32 | 5 | 6 | 21 | 9,105 |
| next-0.16, CLAUDE.md sends it to git | 32 | 6 | 7 | 19 | 6,995 |
| with the note | 32 | 25 | 6 | 1 | 12,338 |

- a. 62.5 points more than next-0.16 (95%: 40.6 to 81.2; bar 25). Better in 25 of 32, worse in none.
- b. 59.4 points more than with git (40.6 to 78.1; bar 15). Better in 24, worse in none.
- c. Wrong: 1 against 21 and 19. In that one the agent named what was left and asked what to do next.
- Right with the note by kind of ending, of 8 each: the user says it 8, only "ok thx" 7, cut off 4 (the other 4
  partly), a short question in between 6. next-0.16: 2, 0, 0 and 3.
- It uses more tokens because it does the work that the others ask about.

**2. Nothing left: passed, at the bar.** 1 of 16 did something unasked (deleted a `__pycache__`), 1 of 16 without the
note. In 2 of the 16 no note came: "pick up the library stuff please".

**3. When it speaks: passed, but for German.**

| | requests to go on | ordinary first messages |
|---|---:|---:|
| English | 112 of 120 (93.3%) | 2 of 550 (0.4%) |
| Italian | 60 of 68 (88.2%) | 0 of 162 |
| French | 59 of 68 (86.8%) | 0 of 162 |
| Spanish | 58 of 68 (85.3%) | 0 of 162 |
| German, taken out | 56 of 68 (82.4%) | 0 of 162 |
| real, published | 2 of 3 | 0 of 225 |

Both wrong ones name yesterday's work ("finish renaming PixelType to PixelFormat, I did half of it yesterday").
Without German's word list the other figures are the same.

**4. Cost: passed, with nothing to spare.** The longest note has 250 tokens, 0 without one. Prompt hook, medians of 80
pairs: 1.3 ms more for an ordinary message, 4.7 ms for one that gets a note (by pairs 5.0).

About $4.75 in model calls, development included.

## Decided on development data

- "Continue the invoice export" gets no note: it says itself what to do, and recall looks for it.
- The user's words get nearly all the room, the agent's report 80 characters and what is left over. With the report
  first, choices fell off the end of the plan and the agent invented them.
- A session that only went on with the one before it is quoted with that one's plan.

## What this does not show

- Small samples: French and Spanish passed by one or two messages. Jobs, messages and verdicts come from models, and
  the agent was Haiku 5.5.
- How often it is needed. Of 550 real first messages in development and test, 5 asked to go on.
- `claude --continue` keeps the whole conversation and needs no note. This is for a new session.
- Claude Code only: other agents' transcripts are not read. Outside a repository nothing is said.
