# "Let's carry on": does the last session's own words help when the user asks to go on?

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
