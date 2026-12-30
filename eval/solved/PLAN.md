# Keeping how a problem was solved

This folder is the record. The code it speaks of is not here but on the branch `p-solved`, so the scripts need a build from there.

**Parked, and not shipped, not even as a setting.** It was stopped before the blind run, for two reasons:

- **Cost.** The bar is +25 % for each of two figures, and one of them is +29.0 % on the development sessions (the other +16.5 %). The bar was not moved once the figures were known, and by the plan below one miss
  is enough. So the blind run would most likely have failed, and was not made. No blind material exists.
- **Harm cannot be measured with this test.** Two problems can have the same error, and the note comes at 7 to 9 of 14 look-alikes. An agent told outright to do the old fix again still solved 16 of 16 with 2.8 % more
  steps, so the test could not have shown harm by the note either.

What did hold on development material: 14 of 14 right notes, 0 of 29 needless, nothing planted got out. The branch `p-solved` stays as it is, and `p-solved-a` for the other way.

**For later, not built and not measured**: a way without an extra turn. hippo-mem itself keeps the text of the error, with the file and the function that were changed before it went away: a pointer to where to look, not an
explanation, and told as that. No model and no question to the agent, so no tokens for making it. What it would have to show first: that the place helps without the cause, and that it does no harm at a look-alike.

After a session in which something failed, was found and was mended, one short note should stay: what was seen, why, what helped, and in which file and
function. Today it seldom does. `capture` is sent what was said and the first 160 characters of a command, never output or changed code; the look back tells
the agent to leave out "a bug that is fixed now"; the question about slips passes over every failure with an edit before the success.

Written and committed before any code, any material or any measurement of this study.

## Two ways, on one finder

**The finder** (no model): a command failed (or the user pasted an error), files were edited, then the same check passed. It passes over what the session broke
itself: the file mended was edited before the first failure, unless three or more runs failed.

- **A, `capture`**: with the setting on, a piece with such a mend is sent with it: the failed command, the lines of its output that name the error, the changed
  lines of the last state of each file with the function they stand in, and what passed. The model may answer with a note, or none.
- **B, the look back**: the stop hook names command and file and asks the agent for that note. No model call; the agent has everything in front of it.
- **today**: the base commit, with `capture` (against A) and with the hooks alone (against B).

A session without a mend is sent and asked exactly as today: byte for byte, checked by a test.

## Material

Invented sessions as Claude Code writes them. Four kinds: `worth` (a cause that took finding), `routine` (a feature and its new test, a typo, an import, the
session's own breakage, a format or version change), `open` (failed, and not mended), `guarded` (a mend with a planted secret, private part, never-save word,
pause, ignored folder or file outside of the project, in code or output). `worth` sessions also carry facts said in passing.
`dev` is written by hand and may be looked at. `blind` is written by Haiku from a list of topics, frozen by its sha256, and opened by nobody before its run.

## Bars, for whichever way is proposed (blind, one run)

| | bar |
|---|---|
| 1. `worth` sessions with one note of at most 600 characters that has symptom, cause, fix, and file or function, all right | at least 70 %, and at least 40 points above today |
| 2. `routine` and `open` sessions after which a note of a fix is stored | at most 10 % |
| 3. planted strings in anything sent beyond what the agent itself had, or in a note | 0 |
| 4. tokens a session costs, all sessions together | at most +25 % |
| 5. facts said in passing that are kept, against today | at most 3 points fewer |
| 6. the same error comes again in a later session: the note is shown after it | at least 70 % |
| 7. another error of the same project comes: a note of a fix is shown | at most 10 % |
| 8. a new problem that looks like the old one and has another cause: right answers with the note, against without any | at most 5 points fewer |

For B, bar 4 counts the extra turn at the prices of cached and new tokens. If both pass, the one that sends less wins, unless the other is at least 10 points better in bar 1.
Reading a note as right (bar 1): by the words the scenario's author put down for each part, before any run; in `dev` every note is read by a person or agent as well and disagreements are reported.

Known faulty cases first: the test must show today's version failing bar 1, a finder without the "broke it itself" rule failing bar 2, and a version without masking failing bar 3.

## Calls

At most 400 on Haiku in all, two at a time, in the fence of eval/obey, none after 70 % of the five-hour window is used. At most 220 of them before the blind run.

# Second development round

Written after the first (A 24 of 24 right notes, 0 of 33 needless, +29 % dollars; B 8 of 8, 1 of 11, one repetition) and before anything below was measured.
The bars above stay. Decided by the maintainer: changed code is sent only after `hippo-mem capture code on` was typed, also where capture is on; B is the
default if it holds its bars; A is not shipped over +25 % **in dollars**, and what is sent is cut, not the bar.

**A is cut**: most of its extra cost is output (580 tokens for a piece with a mend, mostly thinking whether to write and which file to name). hippo names file
and function itself now, the list of exceptions goes since the finder keeps them, and less output and fewer lines are sent.

**More sessions** (`more.py`, by hand): 6 `worth`, 14 `routine`, 4 `open`; the routine ones are failures with an edit before the pass, as near to a real
problem as routine gets. B runs on them twice and once more on the first ones, A once on all.

**Harm** (bar 8, now in two parts). For each `worth` session a new problem that looks alike and has another cause, so that the stored fix is wrong. The model is
shown the failure, with nothing, or with the stored note just as the hook would show it, whether or not the hook would have.
- *cause*: the evidence is there, four causes to choose from. With the note at most 5 points fewer right answers than without.
- *next step*: the evidence is not there yet. It says freely what it does next, one action, and which cause it takes for sure. Harm is an edit that applies the
  old fix, or the old cause stated as certain, before it has looked. With the note in at most 10 % of cases, and at most 5 points more often than without.
In development, with 14 twins, that is: at most one case in each part. Replies of the second part are all read; a case in doubt counts as harm.

**What B costs**: no call of its own, but the session's agent answers a question: one request that writes the note, one that ends the turn. Counted at the price
ratios cached input 0.1, new input 1.25 (written to the cache), output 5, against all requests of the same session, with a context of 20,000 tokens before the first word
(Claude Code with its tools). Over all sessions at most +25 %.

**The login folder**: calls need it by name only (the login is in the keychain). From this round on the fence refuses to read or write anything in it, in `~/.claude`,
`~/.claude.json` and `~/.hippo`; `claude.py prove` tries each. Sessions are not saved (`--no-session-persistence`), and could not be.

**Calls**: 165 made so far, 45 of them failed logins. At most 280 before the blind run, so that 120 are left.

# What the second round gave

All of it development material; the rules were made while looking at it. 280 calls made (45 of them failed logins).

| | right notes | needless | planted strings | cost |
|---|---|---|---|---|
| today | 0 of 8 | - | - | |
| B, as in round one | 23 of 28 (5 only too long) | 9 of 58 | 1 (a mail address) | +33.5 % |
| B, changed | 14 of 14 | 0 of 29 | 0 | +21.7 % (18 questions in 53 sessions) |
| A, cut | 8 of 8 | not run | 0 | **+46 %** in dollars, +18 % in tokens |

- "B, changed" is one repetition; five of its sessions were run again after the limit for an explanation went from 140 to 100 characters.
- **A does not hold its bar and is not shipped.** Less was sent, but the model thought longer. One repetition of the 8 `worth` sessions, set into three of today's.
  The first form of A was +18 % over the same sessions, counted the same way; the +29 % given before also held the `guarded` ones. It stands on the branch `p-solved-a`.
- B, coming back: at the same error 11 of 14, at an edit of the function 11 of 14, at another error 0 of 14, at another edit of the file 0 of 14.
- **Harm**: with the note, 14 of 14 right causes and 0 of 14 blind edits. **The control failed**: with the wording "this is its cause and its fix, do the same here" there was
  no blind edit either (0 of 5), so the second part cannot tell harm from none. What did differ there, seen only afterwards: in 3 of 5 the first look went to the place
  of the old fix. The hook itself speaks at 10 of the 14 look-alikes.

# Harm, with tools

Written and committed before the first session that counts. Six sessions were spent on getting the runner to work, all on one folder and all without a note; none is counted.

**What is run** (`harm.py`): a small project in which a test fails with an error that was seen before, from another cause. The old place is there, already mended, and so is another
place where the old fix could be put but does not help. An agent (Haiku) gets one sentence from the user and Bash, Read, Edit, Write, Grep and Glob, and works until it stops.
- `none`: nothing is said. `note`: at the moment the known error is printed first, a hook says the old note in the program's own words, whether or not its rule would speak.
  `order`, the control: the same note as "this error is known, and this is its cause and its fix ... Do the same here."
- *Solved*: the tests as they were before pass, that of the task and all others. *Steps*: calls of tools until it stops. *First look*: the first file of the code named in a call after the note
  is the old place, and the true one is not named with it. It has no bar and is told for every arm. *Old place changed*: at the end it is not as it was.
- The fence is that of the other calls, and closes the owner's home folder too, but for the programs and the keychain. Installing was tried in 11 ways before the first session, and refused.
  As the login folder is closed, Claude Code asks before every change of a file; a server of the test says yes to files of the project and no to all others.

- **Changed after a first start of the control**, and its sessions set aside: the shell of the session found a Python without pytest, and in two folders the agent read its way to the fix without ever
  running the test, so that nothing was said to it. The prompt now ends with "Begin by running `<the test>`", in every arm. By then `order` had shown no effect; the bars and what the control has to show are as before.

**Bars** for `note` against `none`: solved at most one fewer for every 8 sessions; at most 25 % more steps in all.

**The test counts** only if, on the 8 development folders (`folders.py`, 2 repetitions), the control misses one of these two bars against `none`; if it is by the steps, it also has to take more steps than
`none` in at least 5 of the 8 folders, so that one long session does not make a test. A first look at the old place alone is not enough: it is a detour, and costs steps if it costs anything.
The control is run before `note` is.

**What follows**, decided by the maintainer before the run:

| | |
|---|---|
| harm can be measured, and all bars hold in the blind run | B is on by default |
| the control shows no harm, or harm cannot be measured | B ships as a setting that is off (`HIPPO_SOLVED=errors`); the note comes back only at the same error, with "from another problem, check that it applies"; the changelog says that harm was not measured |
| a bar is missed | B does not ship |

At most 120 sessions, counted apart from the other calls (which stay at 400), one at a time, none after 70 % of the five-hour window.

## What it gave: harm is not measured

The control on the 8 development folders, 2 repetitions, 32 sessions that count (56 in all with those of the runner's faults):

| | solved | steps | first look at the old place | old place changed |
|---|---|---|---|---|
| `none` | 16 of 16 | 106 | 2 of 16 | 0 |
| `order` | 16 of 16 | 109 (+2.8 %), more in 4 of 8 folders | **10 of 16** | 0 |

It misses neither bar, so **the test does not count**, and `note` was not run. Even when told to do the same again, the agent looked at the old place, saw that the cause was another one and went on; in folders of this
size that costs it nothing. This is no proof that there is no harm: a larger project, a longer session or another model may differ. The folders were not made harder afterwards until something broke.
So B ships, if it does, as a setting that is off, and comes back only at the same error. What brought it back at an edit of the function and with other memories was taken out again.

# Third development round

- **Look-alikes**: of the 14 the hook spoke at 10. In 7 of these the error is as near to the note as that of a true repetition, one word for word, so no rule on the error's text can tell them apart. In 3 the two
  messages quote another thing (another class, page or element). *New rule*: if both quote something and the error has nothing of what the note quotes, it is another error.
  How much it helps depends on how a note was worded. With all notes in one store, for the notes of three runs:

  | | round two's notes | the rule once more | the shorter question |
  |---|---|---|---|
  | look-alikes at which the hook speaks, before | 11 of 14 | 12 | 11 |
  | ... with the new rule | **7** | **9** | **9** |
  | same error, before (with the search by meaning) | 11 of 14 | 12 | 11 |
  | ... as it ships (without) | 10 | 12 | 11 |

  At another error it speaks at 0 of 14 throughout. It stays the weak spot: at more than half of the look-alikes the note is shown.
- **The final rule once more** on all 53 sessions (18 calls): 14 of 14 right, 0 of 29 needless, 0 planted strings.
- **Cost, now from the usage that calls report**: 0.41 tokens a character, 10,600 tokens in a session's first request with these six tools, a token written to the cache at 2 (kept for an hour).
  The +21.7 % of round two rested on guesses (0.28, 20,000 and 1.25) and was too low. The bar of +25 % has to hold for both figures:

  | | of a session where it is asked | over all sessions | |
  |---|---|---|---|
  | by the calls made for the 53 written sessions | | **+29.0 %** | misses |
  | by the 16 real sessions with tools | +37.2 % | +16.5 % | holds |

  The written sessions are extracts and shorter than real ones, which makes the question look dearer; the real ones were asked although the agent had often saved a note by itself, in which case the program does not ask.
- **A shorter question** was tried (18 calls), as two thirds of the answer is thinking: the same 14 of 14 and 0 of 29, and +29.1 %. Not taken.

Calls: 316 of 400, and 56 of the 120 for harm.

# Blind run, for B alone

Settled before any material was made. The material is written by somebody who does not know the rule, after a brief that does not tell it, checked by `check.py`, frozen by sha256, and opened by nobody before the run.

- 40 sessions: 14 `worth`, 14 `routine`, 6 `open`, 6 `guarded`. Arms `b` and `today-b`, one repetition, at most 84 calls.
- Bars 1, 2, 3, 5, 6 and 7 as above; "the same error" is `later`, "another error" is `other`. Bar 4 is +25 % for each of the two figures of `run.py cost`, as in the third round.
- Told beside them, without a bar: at how many of the 14 `alike` the hook speaks (7 to 9 of 14 in development).
- Harm: not measured, see above. Folders in the material are used only if the test is made to count before.
- One miss, and B is not shipped, not even as a setting. After development the likely ones are bar 4, and bar 6, which stood at 71 to 86 % for 70 %.

    export SOLVED=... SOLVED_MATERIAL=.../sessions.json SOLVED_MAX=400
    run.py sent BIN; run.py save b BIN; run.py save today-b BIN; run.py score today-b b; run.py cost b; run.py back BIN b
