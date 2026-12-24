# Facts that check themselves: does hippo notice that a setting changed?

**No, not often enough: dropped after three tries, not in hippo.** The third
and last blind test marked 109 of 224 changed notes (48.7%) where 50% was
asked. Every mark was right and none of 392 other notes got one. The code is
in the history of this folder's branch, last in 8dae420 (`src/settings.rs`);
the scripts here need a build of it as `--new`.

"Staging Postgres is on 5433" was true when it was saved. Today
docker-compose.yml says 5434. Versions are already followed
([eval/anchors](../anchors/README.md)), and of all other values none: in the
first round of that study about 21 of 126 changed facts were ports, limits,
timeouts and regions, and not one was caught. This is about those: where in
the repository the value of a memory stands is looked for when it is saved,
without a model, and looked at again when it is recalled.

## The rule, written before anything was built or measured

**Development** may use: the used-up sets of `eval/anchors` (their facts of
kind "other" and "not-now"), the development half of `eval/staleness`, and
synthetic repositories written for it.

**The test** is new: at least 12 small synthetic repositories of different
kinds, each with a history of realistic changes and the notes an agent saved
before them, written by Sonnet 5.6, which is told nothing of the mechanism,
of hippo's code or of this file. They are written after the code is frozen
in a commit, checked by a script (every label against the files), and run
once. A note is

- *changed*: the repository sets the value it states, and sets another now;
- *same*: it sets the same value still, whatever else moved around it;
- *apart*: about the past, a decision or rule, another repository, another
  environment than the one that changed, or a value that is not in the files.

At least 80 changed notes, and 150 of the two others. Ship only if all hold:

1. **Caught.** At least 50% of the changed notes are marked with the right
   new value and a file that holds it. The 95% interval (Wilson) is reported,
   beside what next-0.16 marks on the same notes.
2. **False marks.** At most 1% of the *same* and *apart* notes get a mark that
   next-0.16 does not give.
3. **Right marks.** At least 95% of the new marks are right, each read by
   hand: this setting, this value, this file.
4. **What the agent does.** Haiku 5.5 is given a task that needs the value,
   with recall's reply. Three arms: next-0.16; this branch; and next-0.16
   where it may also read the files. (a) Changed notes, no file access: this
   branch gives the present value at least 30 points more often than
   next-0.16. (b) Same and apart notes: at most 2 points fewer right answers
   than next-0.16. (c) The arm that may read is reported with its tokens. If
   it is as often right as this branch at no more tokens, the feature has no
   use for agents with files, and that is said first.
5. **Time**, release build, medians against next-0.16: a save that states a
   value at most 20 ms more with 500 tracked files and 100 ms more with
   20,000; a save without one at most 1 ms more. A recall that shows three
   anchored memories at most 5 ms more when nothing changed, 60 ms more the
   first time a mark is shown, 5 ms more after that.
6. **Tokens.** None in tool definitions, session starts and replies without a
   mark. A mark is at most 30 tokens.
7. **Safety.** Nothing from an ignored, untracked or linked file, from `.env`
   or another file made for secrets, is read; no value of a secret setting is
   kept or shown; nothing but a short value of the same kind, the setting's
   name and the file's path is shown. No panic on random text; hostile files
   under 2 s.
8. `eval/staleness` development half: no valid memory gets a new mark. The
   search gates (`hippo bench`) give the same output.

If one fails it does not ship as it is, and what failed is written here.

## First try: failed

Code frozen in 0ba6e18; the test set (`test.json`, 14 repositories, 112
changed notes, 196 others) was written after that by Sonnet 5.6 and run once.

| | asked | found |
|---|---|---|
| 1. changed notes marked | 50% | **34%** (38 of 112; 26-43%); next-0.16 marks 1 |
| 2. false marks | 1% | **1.02%** (2 of 196: a note about an outage, one about a box "not described in this repo") |
| 3. new marks that are right | 95% | 95% (38 of 40) |
| 4a. present value given, no files | +30 points | +32 (36 of 112 against 0) |
| 4b. same and apart notes | -2 points | -0.5 (194 of 196 against 195) |
| 4c. next-0.16 that may read files | | 23 of 112 right, 825 tokens an answer against 485 |

Two points failed, so it does not ship as it was. In the set
used for development it had marked 75%: the word lists fitted that set. Of the
74 missed, 36 had a setting whose name shares too little with the note, 17 one
that was not read (a notation, or a file that is left out for safety), 11 no
value was taken from, mostly because "failed" or "their" made the note one of
the past; 10 had their place, but not the new value.

## Second try

The first set is used up: it is for development now. What changed: a value that
stands in one setting only of the whole project needs only one word in common
with it; the words that make a note one of the past are fewer; Elixir
attributes, cron tables and Ruby symbols are read; a renamed file is followed.

The rule above holds unchanged for a new set, `test2.json`: 12 other
repositories, written by the same model after the code is frozen again, run
once. The prompt asks for slightly smaller repositories (8 to 10 files of 10
to 35 lines), to stay within the money there is. 4c is not repeated. There is
no third try in this round of work: if a point fails, the feature is held.
(It was held; a third and last try was decided on afterwards, see below.)

### Result: held

Code frozen in 04aa988; `test2.json` (sha256 1522daff...) has 12 repositories,
96 changed notes and 168 others, and was run once.

| | asked | found |
|---|---|---|
| 1. changed notes marked | 50% | 52% right (50 of 96; 42-62%); next-0.16 marks 1, for a file that is gone |
| 2. false marks | 1% | 0 of 168 (0-2.2%) |
| 3. new marks that are right | 95% | 98% (50 of 51; "three instances" was taken for `ask-timeout = 3s`) |
| 4a. present value given, no files | +30 points | +49 (47 of 96 against 0) |
| 4b. same and apart notes | -2 points | +0.6 (166 of 168 against 165) |
| 5. time | below | not shown to hold |
| 6. tokens | mark at most 30 | **38 at most**, 21 on average; 3 of 51 were above 30 |
| 7. safety | | the tests in `src/settings/tests.rs` pass |
| 8. `eval/staleness`, development half; `hippo bench` | same | no valid memory marked (0 of 90); same output |

Point 6 failed and point 5 is not shown, so by the rule it does not ship as it was. Point 1 holds by two
notes: its interval reaches down to 42%.

After the test, two things were changed: a mark has at most 30 tokens (a long
path or name is cut to its end), and a count is not taken for a time. On the
same sets, which prove nothing any more, that gives 50 marks, all right, 29
tokens at most. It has not been tried on a new set.

Time, milliseconds more than next-0.16, medians, release build, after a later
change that only makes it read less. The machine was busy with other work all
the time (load 17 to 40 on 11 cores), and medians of the same build differ by
up to 40 ms from run to run, so these say little beyond the order of size:

| | asked | two runs, load 18 to 31 |
|---|---:|---:|
| save that states a value, 500 files | 20 | 23, 21 |
| the same, 20,000 files | 100 | 71, 61 |
| save without a value | 1 | 0.3 to 0.9 |
| recall, nothing changed | 5 | 6, 10 (500 files); 1, 0 (20,000) |
| recall, a mark for the first time | 60 | 60, 74; 51, 73 |
| recall, the same mark again | 5 | 11, 2; 6, 6 |

An earlier build, at load 17 to 26, had 16, 107, 0.6, 2 and 6, 29 and 50, 3
and -4. To be measured again on a quiet machine.

A marked note takes about 20 tokens of a reply that has a fixed room, so the
last and least related note of a long reply can be left out for a shorter one.

## Third and last try

This is the third try. The first failed two points: it caught 34% where 50%
was asked, and marked 2 of 196 other notes wrongly (1.02%, 1% allowed). The
second failed one, a mark of 38 tokens where 30 are allowed, could not show
another, the time, and held the first by two notes only.

What changed since the second:

- A mark has at most 30 tokens, and a count is not taken for a time.
- **Less work.** A server keeps the text of the project's files (8 MB at most,
  with a copy in lower case) and reads one again only if its size, times or
  inode changed; the list of tracked files is kept until git's index changes;
  it reads both once, in the background, when it starts; git is asked one
  thing instead of up to three when the branch's log shows that it only gained
  commits.
- **More notations are read**, found among the misses of the first two sets:
  `app:retentionDays: 30` in YAML, a cron line quoted in a note, Quartz cron,
  `20r/s`, `2 * 1024 ** 3`, Ruby's `set :keep_releases, 5`, fractions below
  one; "test coverage" is not about a test environment; and where a value
  stands in one setting only, a word that note and name both have counts even
  if it is only a word for a time (`HOLD_TTL_SECONDS`, "a slot hold lasts").
  No threshold was changed.

On the used sets, which prove nothing, this marks 146 of 232 changed notes and none of 406 others; of the real facts further down 16 of 65 and none of 1,123, as before.

**The rule: the same eight points with the same limits, none relaxed**, and:

- The code is frozen in a commit, and this text with it, before the set exists:
  8dae420.
- `test3.json`: 28 other kinds of repository (`gen.py`, set `test3`), written
  by the same model with the second try's prompt. It sees no code, no earlier
  set and nothing of this. At least 200 changed notes and 300 others must be
  left after the script's check of the labels; if not, that is a failure too.
- Run once. All new marks are read by hand.
- 4c is asked again only if the money allows (it does not count).
- Time is measured with the two builds in turn, call by call; what counts is
  the median of the differences. The first save of a session is reported too.
- If any point fails the feature is dropped. There is no fourth try.


### Result: dropped

`test3.json` (sha256 ba9dbb3e...) has 28 repositories, 224 changed notes and
392 others (252 *same*, 140 *apart*); the script dropped none. Run once, with
the build of 8dae420.

| | asked | found |
|---|---|---|
| 1. changed notes marked | 50% | **48.7%** (109 of 224; 42-55%); v0.16.0 marks 1 |
| 2. false marks | 1% | 0 of 392 (at most 1.0%) |
| 3. new marks that are right | 95% | 109 of 109, read by one reader, the author of the code; one names the file but not the setting |
| 4. what the agent does | | not run: point 1 had decided, and it costs money |
| 5. time | below | within every limit |
| 6. tokens | mark at most 30 | 29 at most, 20 on average (characters / 4) |
| 7. safety | | the tests in `src/settings/tests.rs` of that commit pass |
| 8. `hippo bench`; `eval/staleness` | same | bench: same output; the staleness half was not run again |

112 marks were needed. The interval holds 50%, so this does not show that the
true share is below it, but the rule asks for the figure, and there is no
fourth try. The three sets together: 197 of 432 right (46%), with code that
got better in between.

Of the 115 missed, 44 had a setting that shares too little with the note, or
that another one rivals; in 32 the setting was not read (EDN, C's `#define`,
`.j2` templates and other notations not met before, or a kind of file left out
for safety, as `.env` and `.tfvars`); 27 had the right place, but the value had
gone to another file or name; in 8 no value was taken from the note; 4 were
something else. The two repositories with C and Clojure had 1 of 8 each. The
notations added after the first two sets helped less here than there, as they
would: each new project brings some of its own.

**Time**, milliseconds more than v0.16.0, medians of the differences of
interleaved pairs (`speed.py`), middle half in brackets. Other builds and
agents ran on the machine (load 10 to 11 on 11 cores); single pairs were up to
113 ms apart in either direction.

| | asked | 500 files | 20,000 files |
|---|---:|---:|---:|
| save that states a value | 20; 100 | 5.1 (3.8 to 6.5) | 7.4 (6.2 to 10.1) |
| first such save of a session, 3 s after its start | | 7.8 (1.6 to 13.1) | 6.5 (-0.7 to 19.8) |
| save without a value | 1 | 0.2 (0.0 to 0.7) | 0.1 (0.0 to 0.2) |
| recall, nothing changed | 5 | 2.2 (1.0 to 4.5) | -2.7 (-7.3 to 1.1) |
| recall, a mark for the first time | 60 | 43.7 (34.9 to 62.9) | 27.2 (23.4 to 36.5) |
| recall, the same mark again | 5 | 1.3 (-6.5 to 6.7) | 0.8 (-1.3 to 3.1) |

Files opened, which no load changes: 502 (492 KB) or 1,500 (1.5 MB) once when a
server starts, in the background; then none for a save or a recall while
nothing changes, and one for a file that changed, with one call of git. Before,
every save that states a value opened them all. A save within the first tenth
of a second still does (40 and 70 ms in all, in a development build), and so
does each `hippo remember` in a shell.

## Real repositories

The facts of `eval/anchors/history-*.json` (47 open-source projects, four
commits each) were used while this was built, so they are no proof either. Of
65 facts about settings other than versions that changed, 16 were marked (25%):
real projects have many settings with the same value, and notes in the
synthetic sets are easier. Of 1,123 facts that stayed true, none was marked.
