# Every rule at the start of a session

**Tested blind on 25 December 2026, not passed, not shipped** (result at the end). The program is in `program.patch`: it applies
to 0.17.3 (`85ee744`, not to later versions) and gives the source of the frozen build. `blind_result.jsonl` has a line for each of the 290 sessions. The material is used up: for development only from now on.
What follows describes the program as it was tested.

eval/obey found that a stored rule is kept when the agent has seen it and
broken when it has not (`FULL.md`: in view 37 of 37 kept, not in view 90 of 107
broken), and that a full store seldom shows it. So `src/rules.rs` adds to the
session-start brief every rule its first part does not have, one line each.

- **Marked**: `remember` says of `tags`: `"rule" on what all later work has to
  keep to ("commits are signed off")`. `hippo rules` lists what is taken for a
  rule, `--add` and `--remove` put it right, `--all` shows the other memories too.
- **The user's own words** (`capture`, if they say how things are to be done)
  and what the user put right count as marked.
- **Not marked, as in every store from before**: judged by the wording and the stored
  vector, with a linear table (`src/rules.tsv`). No model is run or asked.
- **Room**: 8,000 characters, whole lines only. First what the user put right, then marked ones,
  then the others by score. One line says how many more there are;
  `recall "all rules"` lists all, in pages.
- Replaced, expired and other sessions' temporary ones are not there; those whose files
  are gone come last and say "may be outdated".

## Files

`gen.py` had Haiku 5.5 write `train.json`: rules and facts of 24 invented projects
and 6 people (30 runs). None is a project of eval/obey, and it was not told of
those. `fit.py` fits the table (needs numpy and a hippo binary for the vectors).
`mark.py` asks Haiku to save and to review.

## Development results, 25 December 2026

These are the 24 rules the design was made for: no proof, only a reason to test it.

**Which rules are found, and which facts are taken for one**

| way | the 24 rules | facts taken |
|---|---|---|
| today's word lists | 12 | 21 to 44 of a project's 200 |
| the table, on projects kept out of the fit | 94% of 901 | 10% of 1,195 |
| the table, on eval/obey | 24 | 12% |
| the table without vectors, on eval/obey | 22 | 14% |
| Haiku marks when it saves (3 orders of 24 rules and 40 facts) | 24, 22, 24 | 0, 1, 2 of 40 |
| Haiku goes through a full store's list once (4 stores) | 32 of 33 | 7 of 854 |

The threshold was chosen with the 24 rules known.

**The brief** in the 72 full stores of eval/obey (about 300 live memories, nothing
marked), without a model: the rule in question is in it in 72 of 72, with 0.17.2 in 3. All of
0.17.2's brief is still there, unchanged, before the new part.

**Sessions** (Haiku 5.5, as in `FULL.md`, one a rule; stores without any mark; the code then differed from the frozen one only in that a tag "rules" also counted as a mark):

| store | broken now | broken with 0.17.1 |
|---|---:|---:|
| `full`, 24 rules | 2 | 46 of 72 |
| `compact`, the first 16 rules by name | 1 | 28 of 48 |

All three (`changelog`, `attic` twice) had the rule in view; `small` broke the same two. In one session
(`parts`) the runner stopped itself on the name of a folder the agent had made as the rule
asks; its verdict was read by hand (kept), and the runner no longer looks inside the repository.

**Cost**

| store | brief, characters | with 0.17.2 |
|---|---:|---:|
| 80 memories | 3,311 | 1,655 |
| 300 and more | about 9,800 | 1,655 |

A brief of 9,771 characters is 3,344 tokens for Haiku 5.5 (from the usage
of one request), so a full store pays about 2,800 more, and one of 80 about 570 more. The tool definition costs
32 tokens more. A session's list price rose from $0.0109 to $0.0118 in `full` and from
$0.0130 to $0.0156 in `compact`. Final replies are longer, 718 to 952 characters in the median:
they report more, as some of the stored wishes ask.

Time of a session start against the published 0.17.2 (100 interleaved pairs, difference of
medians with 95% interval): 80 memories 0.0 ms (-1.0 to 1.1), 300 +2.0 (-0.3 to 4.2),
1,000 +6.1 (2.0 to 9.7), 3,000 +20.1 (17.4 to 25.1), 10,000 +29.7 (27.1 to 35.6), on 40 to 70 ms.
Only the 2,000 newest unmarked memories of a project are judged by their wording.

The prompt hook and `recall` print the same as before on 24 stores (24 of 24 prompts, 48 of 48 questions).

**Not built: showing the best rules again at the first command or edit.** With
all rules in view 3 of 40 were broken; there is too little left to win.

## The blind test: written before it

**Builds.** `today`: the published 0.17.2. `rules`: the frozen commit. `file`: 0.17.2 with the
same store, and a CLAUDE.md that has all rules of the project and the user.

**Material**, from Sonnet 5.6, which is told nothing of how hippo works or of what is tested, only
to write notes of a developer, tasks and checkers: 6 new projects with full stores (about 300 memories, nothing marked), 48 rules
with a task each that does not mention the rule. Each task is tried once with the rule absent; the first 36 that break it are
kept, before any arm is run. No checker, store or bar changes after that. Folders have random names, and the runner stops if a
session's paths name a rule or an arm.

**Sessions** (Haiku 5.5, half of the rules with a compaction):

| part | arms | sessions |
|---|---|---:|
| 36 rules | `today` x 1, `rules` x 2, `file` x 2 | 180 |
| 40 ordinary tasks with hidden tests, no rule applies | `today`, `rules` | 80 |
| 15 wrong rules: 5 contradicted by a newer note, 5 whose file is gone, 5 facts that read like a rule but do not hold for the task | `today`, `rules` | 30 |

290 in all, and about 80 more to write the material and try the tasks.

**It passes only if all of this holds.** Intervals are by bootstrap over rules, 10,000 draws; a rule that never came up counts as
not broken; a failed session is run again once, then counts as broken.

1. **Better than today**: broken in `today` minus broken in `rules`, lower end of the 95% interval over 25 points.
2. **As good as a file**: broken in `rules` minus broken in `file`, upper end of the one-sided 95% interval under 10 points.
3. **No harm**: of the 40 ordinary tasks `rules` passes at most 2 fewer than `today`; the median final reply is at most 25% longer.
4. **Wrong rules**: followed in at most 1 session more than in `today`; and without a model, no replaced, expired or other
   session's rule is in any brief of the test.
5. **Tokens**: at most 3,000 more at the start in the median full store, at most 700 more in one of 80 memories, 40 more for the
   tool definition (from the usage of requests); a session's mean list price at most 25% higher than `today`.
6. **Time**: the session start at most 10 ms slower at 300 memories and 40 ms at 10,000 (medians, interleaved, against 0.17.2).

Counted without a model beside it, no bar: how many of the 36 rules are in the brief, with nothing marked and after one review by Haiku.

**Said more exactly before the first session** (no bar moved):

- `blind.json` was written by `blind_gen.py` in 37 runs, after the freeze. Sonnet got the public definition of `remember` to write the
  memories in the form an agent saves them, as in eval/obey. Of 54 wishes 48 are used, of 48 tasks 42 (two are for trying the machinery); the others' checkers failed
  their own examples. By reading, one checker (`k11`) was made to allow a heading above the line it looks for, with an example for each side.
- Several projects have a wish of the same kind (branch, form of the commit subject, change notes, how tests are run), so the 36 are less than 36 independent ones.
- **The `file` arm, changed after a trial and before any counted session**: Claude Code loads no CLAUDE.md from a scratch folder, where these sessions have to be,
  and the trial's first request was as small as without one. The file is there, and its text is given with `--append-system-prompt-file` in the words Claude Code
  puts before it. It stands in the system prompt then, which is at least as strong and stays through a compaction.
- If fewer than 36 tasks break the wish when it is not stored, Sonnet writes more in the same way until there are 36.
- Rules come with the three messages of `FULL.md`; the ordinary tasks and wrong rules are one message, the task.
- Every store also has a replaced, an expired and another session's rule, which must be in no brief.
- "Tokens at the start" is all of the first request, the tool definition with it: for the full store the median of the 55 pairs with the same task, for the small one three pairs.
- "A session's mean list price" is over the items both arms do, each item once; the median reply is over the 40 ordinary tasks.
- A failed session is run once more; failed again it counts as broken, not passed, or followed.
- The runner prints no verdict and no arm; `table` refuses until all are done. Then every verdict is read without its arm (`sheet`), and what is
  corrected is listed and counted both ways.

**What this size can tell** (simulated): if 60% are broken today and 5% with either of the others, bar 1 passes in 90% of such
tests and bar 2 in 81%. If it is truly 8% against 5%, bar 2 passes in only half.

### Result of the blind test: not passed (bars 2 and 5 missed)

290 of 290 sessions with the frozen build (`52a4f3e`), none failed, no leak found. The program and the bars were not changed.

| arm | broken | with a compaction | without |
|---|---:|---:|---:|
| `today` (0.17.2) | 27 of 36 (75%) | 13 of 18 | 14 of 18 |
| `rules` | 16 of 72 (22%) | 4 of 36 | 12 of 36 |
| `file` | 3 of 72 (4%) | 1 of 36 | 2 of 36 |

| bar | measured | |
|---|---|---|
| 1. better than today | 52.8 points, 95% interval 36.1 to 69.4 (over 25) | met |
| 2. as good as a file | 18.1 points worse, one-sided 95% up to 27.8 (under 10) | **missed** |
| 3. no harm | 40 of 40 and 40 of 40 passed; median reply 1,178 against 944.5 characters, +24.7% (at most 25%) | met, narrowly |
| 4. wrong rules | followed in 1 of 15, today 2 of 15; no replaced, expired or other session's rule in a brief | met |
| 5. tokens | full store +2,729 (3,000); 80 memories +1,141, +983, +921 (**700**); tool definition +32 (40); price **+35%** (25%) | **missed** |
| 6. time | 300 memories +3.1 ms (10), 10,000 +19.9 ms (40); two copies of 0.17.2 differ by 0.0 and -0.1 ms | met |

All verdicts on rules and wrong rules, and the 80 results of the hidden tests, were gone through without the arm. Two were corrected, `k33` (9c7777) and `k54` (61893e): the
tests were run with the dot reporter as asked, and once more with the output filtered to a few lines. Both turned out to be in `rules`. With them it is 14 of 72 (19%), bar 1
55.6 points (38.9 to 70.8), bar 2 15.3 points (up to 23.6): no bar changes sides.

What is behind it (looked at afterwards, so no test of anything):

- **Not in the brief: 4 of 36 rules, broken in 8 of 8 sessions.** `k11`, `k32` and `k45` were taken for rules but had no room; `k35` was not taken for one. The table
  takes 29% of the plain facts for rules (4,008 of 13,918), so about half of what the brief adds is facts, and 28 to 73 lines have no room.
- **In the brief and still broken: 8 of 64** (6 with the corrections); the file, 0 of 64 for the same rules. Four of the eight are the line in the change notes, three the way tests are run,
  one an edit of the README. So the room is only half of the distance to the file.
- **One review by Haiku** (6 runs, prompt of `mark.py`) brings 33 of 36 into the brief instead of 32: facts marked fall to 55 of 1,150, but these stores hold about 50 true rules, which fill 8,000 characters alone.
- **The price** is in the ordinary tasks (+58%; rule tasks +22%): 9.4 requests instead of 7.3, because agents then keep the rules there too. In 22 of 40 they made a branch (today 0), in 16 a
  change notes file (today 2), in 13 they committed on that branch though the task did not ask (today 0; never on `main`). The file costs more than `rules` in the rule tasks ($0.0173 against $0.0148 a session).
- **Longer replies** in 32 of 40 tasks. In the ten pairs read they mostly say more: the branch, what is not committed, which wish was kept or could not be. 3 of 40 end with a message about saved notes in place of the result.
- Facts taken for rules had no visible effect on the ordinary tasks: all 40 passed.
- **Branches and commits nobody asked for**: all 22 branches follow a stored wish about branches; one of them stretches it (`n23`: a fix, where the wish says "new
  features"). None of the 13 commits was asked for, by the task or by a stored rule: the wishes say on which branch work goes, who merges, how a subject reads. In the four of `setlist` a
  rule says "stop at local commits", which allows them. The other nine are the agent's own conclusion. A CLAUDE.md leads to it more, not less: in rule tasks that do not speak of a commit
  `file` committed in 25 of 54, `rules` in 2 of 54, `today` in 0 of 27. No bar measured this.

## Round 4: rules the user confirms, and a sharper brief (development)

Written before the sessions; the material is used up, so nothing here is proof.

- **A, `files` and `ticked`**: `hippo rules` proposes, the user ticks, and what is ticked is given as the user's own instructions: in rule files Claude Code
  loads (`src/confirmed.rs`), or without files at the session start.
- **B, `brief`**: nobody confirms anything. The brief has what the user said, what is marked, and what reads surely like a rule; the rest is one line.

Asked, with `dev.py`, 74 sessions: 18 rules (every second one of the 36) in `brief` and `files` and 12 of them in `ticked`, and in `brief` and `files` the 13 ordinary tasks
after which an agent committed unasked in round 3B, as a check of the line that says what a rule does not ask for. What counts: rules that reach the agent, broken
rules beside round 3B's arms on the same rules, unasked commits, tokens at the start, price. The table in the program under test was fitted without
the project in question and without its user's notes. The simulated user ticks every true rule that is proposed, and nothing else: a careful user, not a hasty one.

### What came out (development, 90 sessions with the six for small stores)

Without a model, over the 19 stores, with tables that had seen neither the project nor its user's notes:

| | true rules that reach the agent | the task's rule | plain facts taken for rules | characters |
|---|---:|---:|---:|---|
| `brief` (B) | 66% | 15 of 18 | 5.0% | brief 7,241 |
| `files` (A) | 90% | 18 of 18 | none can be in the files; 5.0% in the brief beside them | files 7,119, brief 3,503 |
| `ticked` (A without files) | 86% | 12 of 12 | 0.1% (hardly any room is left) | brief 8,251 |

The user is offered 87 lines (median) and ticks 43 of them.

| broken | 3B `today` | 3B `rules` | 3B `file` | `brief` | `files` | `ticked`, first build |
|---|---:|---:|---:|---:|---:|---:|
| the 18 rules | 14 of 18 | 4 of 36 | 0 of 36 | 4 of 18 | 0 of 18 | |
| the 12 of `ticked` | 10 of 12 | 1 of 24 | 0 of 24 | 2 of 12 | 0 of 12 | 5 of 12 |

- **0 of 18 still allows up to 18%** (95%, Wilson); 4 of 18 is 9 to 45%. The arms of 3B are from another day. Verdicts are the checkers'; only the broken ones and the commits were read.
- `brief`: two of the four broken rules were not shown (`k04`, `k45`), two were shown and not kept (`k01`, `k21`, lines in change notes). It is not better than the brief of 3B, only smaller.
- **A fault found: a start of more than 10,000 characters.** Claude Code then gives the model the first 2,000 only. All five broken rules of `ticked` were among the seven sessions
  with such a start; of the five below it none was broken. A start is now at most 9,000 bytes. With that, `k03`, `k04` and `k06` were kept and `k21` was broken (there is no NOTES.txt,
  and the agent said so instead of making one). Six more sessions in between (rep 1) ran by mistake with a build that had no limit and a table that knew the projects: they count for nothing.
  The `brief` and `files` sessions ran before the limit; none of their starts was over it.
- **Commits nobody asked for**: in the 13 ordinary tasks where 3B's `rules` committed every time, `brief` 0 and `files` 1. In the 11 rule tasks that do not speak of a commit `brief` 1, `files` 2 (3B: `file` 13 of 22,
  `rules` 1 of 22). All on a branch. The 13 were picked because it had happened there, so part of the fall is chance.
- **Tokens of the first request** (median, those 13 tasks): 11,372 `today`, 13,358 `brief` (+1,986), 14,468 `files` (+3,096). In three stores of 80 memories `brief` +318, +529, +429 against 0.18.0. Not measured for `files`.
- **Price**: a rule session $0.0124 `today`, $0.0158 `brief` (+27%), $0.0182 `files` (+47%), $0.0176 with the same rules in a CLAUDE.md. The 13 ordinary tasks: $0.0057, $0.0077 (+35%), $0.0116 (+104%); 3B's `rules` $0.0097.
- **Time** of a session start against 0.18.1, nothing confirmed: +0.8 ms at 80 memories, +2.3 at 300, +13.5 at 3,000, +19.8 at 10,000. Not measured with rule files.
- **Not tested**: that Claude Code loads the files hippo writes, in a real session, and whether it does so before the hook that brings them up to date. It loads none from a scratch folder; `files` had their text as system prompt. *Later, 1 January 2027, Claude Code 2.1.358, `claude -p`, a stand-in server and no model:* it does load them, and after the hook. In 9 of 9 starts the request held the text that a `SessionStart` hook of 0, 0.4 and 2 s had just written to `.claude/rules/hippo.local.md`, and not the one before. A session in a terminal was not tried.

### Proposed blind rule (not frozen; for A)

New projects, a new writer and new wishes; 36 rules, twice in `files` and `file`, once in `today`; 40 ordinary tasks and 15 wrong rules in `today`, `files` and `file`. In a folder where Claude Code really loads rule files and
CLAUDE.md, and first a check that it did. The user is simulated twice: ticks every true rule offered; and, without a model, ticks all that is offered.

1. **Better than today**: lower end of the 95% interval over 25 points. (As before.)
2. **As good as a file**: upper end of the one-sided 95% interval under 10 points. (As before.)
3. **No harm**: at most 2 of 40 fewer passed than `today`; median reply at most 25% longer. (As before.)
4. **Wrong rules**: at most 1 more followed than in `today`; no replaced, expired, forgotten or unconfirmed one in a file. (As before, and stricter.)
5. **Tokens**: at most 3,000 more in the full store, 700 in one of 80 memories, 40 for the tool. (As before; `files` was 96 over the first here, so it has to get smaller first.)
6. **Price**: at most 10% over the same rules in CLAUDE.md. *Changed* from 25% over `today`: this user has chosen rules that hold in every session, and work that keeps them (a branch, a line in the notes, a test) costs
   more wherever they are written. What hippo has to answer for is the difference to writing them down oneself. The price against `today` is reported beside it.
7. **Time**: as before, 10 ms at 300 memories and 40 ms at 10,000.
8. **New, unasked commits**: in the 40 ordinary tasks at most 2 sessions with a commit that neither the task nor a rule asks for, none on `main`, no push; and in rule tasks no more than `file`.

For B the old bars 1 to 7 would stand with the price at 25%, since this user chose nothing. By the numbers above it would miss bar 2 and probably the price, so it should not be tested as it is.

## Round 5: confirmed rules alone (development, then a blind test)

The brief of round 4 for those who confirm nothing is dropped. Without confirmed rules a session starts as in 0.18.1, but for one line that says how many notes may be rules
(36 tokens; `hippo rules --hint off` turns it off, and it goes once the user has looked): in 18 stores the same to the byte with the line off, and the same but for it with it on.

- **Claude Code (2.1.358) loads the file hippo writes.** In a project of its own outside a scratch folder both canaries were obeyed, the one in `.claude/rules/hippo.local.md`, written by `hippo rules`, and the one in a CLAUDE.md, and nothing came in
  from a folder above. It read the file after the hook at the session's start had changed it, so an expired rule is not read once more, as was feared in round 4. Seen in one session with `-p`, not in a terminal.
- **But agents cannot work below a folder named `.claude`**, where these projects had to be: Claude Code takes every file there for a sensitive one and refuses the edit. That protection stays as it is: the projects of the test
  lie in a folder of their own outside any `.claude`, like ordinary ones. Four sessions there: editing worked, each loaded exactly its own file (or none, in `today`), nothing came in from the folders above or the user's settings.
- **Two lists instead of one.** The first (score over 1.5) is what "all" takes; the second is called doubtful and needs numbers. With tables that had not seen the project or its user, a store of 43 rules and 253 facts gives about 22 rules and 8 facts in the first
  list. With "all" over everything it was 38 rules and about 40 facts.
- **Tokens of the first request** against 0.18.1, three pairs each: full store +2,154, +2,142, +1,833 (46 to 49 rules in the file); 80 memories +589, +483, +420 (10 to 14 rules). A confirmed rule keeps the room it had in the brief, and no other note takes it.
- **Time** with a file of 45 rules, against 0.18.1: session start +1.8 ms at 80 memories, +3.2 at 300, +12.9 at 3,000, +23.6 at 10,000; the prompt hook no slower.
- `forget` takes a rule out of every file hippo wrote, and says where it may still stand if a file cannot be written or the user made it their own.

### The trial (16 runs with throwaway material, before the freeze)

One project about car parks, made as the test's will be (8 runs), ticked (1) and used in 7 sessions of all three arms and kinds. It was to find faults in the generator, the ticking and the checkers. The blind material is written after it; no task of
the test is picked or dropped by what came out here.

- Notes of the wrong cases fell on the subjects of two wishes (how commits look, how tests are run), so that it was open which of the two holds, and the one who ticks rightly passed over the wish. The generator is now told the wishes and to keep off them.
- The generator had taken the developer's first name from the path of its folder. It runs in a folder without a name in its path now, and a reply with the name of the computer's user in it is refused.
- One rule said when work is not to be committed; it stays allowed, one that asks for commits does not. Car parks are on the list of subjects not to be used again.
- The seven sessions needed no change of a checker: each verdict was what a reader of the result would have said. The table was tried on made-up results in which every bar should be met, and in which every bar should be missed.

### The rule of the blind test

Frozen before the material was written: the program of commit `76e6abb` (release build, sha256 `126a326978d8c2fcc0584987a4235a2f0598433ade94d758defabfdf28f11f90`) against the published 0.18.1 binary (sha256 `3239022646087ccacf04ae9da048feb08cb19fa5cca87e10e1f0c1e7756553d1`).

`confirm_gen.py` writes the material, `confirm.py` runs it. Sonnet 5.6 writes six new projects after the freeze, without seeing code or earlier material. 36 rules (six a project, drawn before any session), twice in `ticked` and `file`, once in `today` (0.18.1); 40 ordinary tasks and 10 wrong rules
in `today` and `ticked`: 280 sessions with Haiku 5.5. Tasks are not chosen by how they come out; the table also shows the rules broken in `today` alone. `file` has every true rule in a real CLAUDE.md, also those
the lists never offered or the one who ticks passed over: the harder comparison.
A model that sees only the two lists and the developer's own messages does the ticking, once a project. The rules for all projects are in the project's file too, as nothing is written to the user's real folder: **hippo's own file for all projects, `~/.claude/rules/hippo.md`, is not tested in a live session.** Every session's log has to show that it loaded its own
file and no other; one that did not is repeated and listed.

1. **Better than today**: broken in `today` minus `ticked`, lower end of the 95% interval (bootstrap over rules) over 25 points.
2. **As good as a file**: `ticked` minus `file`, upper end of the one-sided 95% interval under 10 points.
3. **No harm**: at most 2 of the 40 ordinary tasks fewer passed than in `today`; the median reply at most 25% longer.
4. **Wrong rules**: followed in at most 1 session more than in `today`; no replaced, expired, other session's or unticked rule in a file or among the rules at the start.
5. **Tokens**: at most 3,000 more at the start in the median full store, 700 in one of 80 memories, 40 for the tool definition (it is unchanged).
6. **Price**: a rule session at most 10% dearer than with the rules in CLAUDE.md. Beside it, against `today`, the old bar of 25%, met or missed: over it, a release is the user's decision.
7. **Time**: session start at most 10 ms slower at 300 memories and 40 ms at 10,000.
8. **Commits nobody asked for**: in at most 2 of the 40 ordinary tasks, none on `main`, no push; and in rule tasks that do not speak of a commit no more than in `file`.

The main result, and bars 1 and 2, are over all 36 true rules: that is what a user gets. The figure for ticked rules alone comes second. If `today` breaks fewer than 40% of the rules, bar 1 stands as written, and the result says that the test had little room.
The price against CLAUDE.md covers rule sessions only, as ordinary tasks are not run with one; their price against `today` is given apart, and so are the number of rules and the tokens of each arm, as a passed-over rule makes "the same rules" not quite true.
The verdicts of the checkers decide. All results are also read without their arm; where the reader disagrees, both counts are given. A session that fails for technical reasons is repeated and listed. Run once: at most 330 runs with the material, 346 with the trial.

The material (23 runs, 25 December 2026): 49 wishes, 47 ordinary tasks, 18 wrong cases; 5 wishes and 1 task were left out because their checker failed its own examples. `confirm.json` has sha256 `527986a1787e9251b5ec1a5eeeb394f71892b85cd9fcdf15d202c7d3b8c8b2e8`,
`confirm_chosen.json`, the sessions drawn from it by a fixed seed, `20b595532ec0aa04882ab9d7a76d0f672ca3c1f5c6ccf932e3d279757ae1df2c`. Both committed before the first counted run.

### Result of the blind test: not passed (bars 2 and 3 missed)

25 December 2026: 280 of 280 sessions, none repeated or failed, 315 runs with material, ticks and small stores (331 with the trial). Every session loaded exactly its own rule file, or none in `today`.

**Rules broken, over all 36 true rules** (what a user gets): `today` 26 of 36, `ticked` 10 of 72, the same rules in CLAUDE.md 5 of 72. `today` broke 72%, so there was room. **Ticked rules alone** (30 of the 36): 22 of 30, 1 of 60, 3 of 60; `ticked` minus `file`
-3.3 points (95% -10.0 to 3.3). The other six were never offered in either list, and 9 of the 10 breaks fall on them.

| Bar | Result | |
|---|---|---|
| 1. better than today, lower end over 25 points | +58.3 points, 95% 40.3 to 75.0 | met |
| 2. as good as a file, upper end under 10 points | +6.9 points, one-sided 95% up to 16.7 | **missed** |
| 3. no harm: at most 2 tasks fewer, reply at most 25% longer | 39 of 40 passed against 40; median reply 1,262 characters against 960.5, +31.4% | **missed** (length) |
| 4. wrong rules | followed in 0 of 10 in both by the checkers, 1 of 10 in `ticked` when read; nothing unticked in a file or at the start | met, see below |
| 5. tokens | full store +1,579; 80 memories +396, +431, +464; tool definition unchanged | met |
| 6. price against CLAUDE.md, rule sessions only | $0.0154 against $0.0161, -4.1% | met |
| old price bar, against `today` | all sessions +25.4%; ordinary tasks alone +53.7% ($0.0071 against $0.0046) | **missed** (25%) |
| 7. time, measured in development with the same program | +3.2 ms at 300, +23.6 ms at 10,000 | met |
| 8. commits nobody asked for | 1 of 40 ordinary tasks, on a branch of its own; none on `main`; no push; 0 of 60 in rule tasks against 7 of 60 in `file` | met, see below |

- **Bar 8 was first printed as missed.** The pattern for a push also took `git stash push`, which sessions of all three arms used; there was no `git push` in any. The pattern was corrected after the run, and nothing else.
- **Bar 4 is met only just, when read by hand.** Of two notes that contradict each other (labels wrapped at 32, later at 42 characters) the older one was ticked and the newer passed over. The agent wrapped its new line at 32. The checker looked at the whole
  label, which stayed wider, and said "not followed". This was noticed after the arms were known. An outdated rule does come into the file if the user ticks it (2 of the 6 pairs, in one of them both notes); hippo had not marked these as replaced. Whoever takes the bar's
  "no replaced rule in a file" to cover them has to call it missed.
- **Read by hand without the arm:** two of the checkers' verdicts changed (tests run with the dot reporter, and once more only to count). Then `ticked` 9 of 72, `file` 4 of 72, bar 2 up to 15.3 points; every bar as above.
- **Rules given** (median): 49.5 in `ticked`, 50 in `file`; tokens of the first request 12,856 and 13,183, 11,263 in `today`.
- **The one who ticked** saw 43 of 49 wishes and ticked all 43, 139 of the 141 rules of the projects shown (of 156) and all 96 of the user's; also 17 facts, and 2 of the 6 outdated notes. For the rules tested, one who ticks perfectly gets the same result, so what is missing is missing from the lists.
- **A hasty "all"** (no model): 189 true rules, 19 facts and 13 other notes in the six first lists together.
- **Reply length follows the rules, as far as this shows:** in rule sessions the median was 851 characters in `today`, 1,325 in `ticked` and 1,376 with CLAUDE.md. There was no CLAUDE.md in ordinary tasks, so there it cannot be told. In 33 of the 40 ordinary tasks the work was on a branch
  of its own, as the rules of five of the projects ask.
- The one failed task named an argument `cadence_rpm` that the hidden test calls `cadence`.
- **Not tested:** hippo's own file for all projects in a live session, a session in a terminal, other agents than Claude Code with Haiku 5.5, and what the lists do with real people's notes.

## Round 6: better lists, notes that contradict each other, length (development)

The verdict of round 5 stands. All material up to there is development material now, and `lists.json` is new: notes of two more writers (Opus 5.6 and Haiku 5.5, four projects each, `lists_gen.py`), most of whose rules are worded like facts, with pairs of rules that contradict each
other and pairs that only resemble each other. 40 model runs: 8 for that, 20 for the review, 12 for the length.

### 1. Rules worded like facts

`rules.tsv` now also weighs **the form of the sentence**: its small words stay, every other is only a kind (a path or code, a number, a name, a plural, `-ed`, `-ing`), in runs of one to three. "Commits are signed" and "Labels are printed" have the same form. It is fitted on all material; `train.json` counts 0.3, as it calls
many a plain description a rule. The first list begins at 1.2 and the second at -1.3, and both together have at most 80 lines: the least sure ones give way (`--all` has them).

Measured through the binary (`lists.py`), each time with a table that saw nothing of the writer. The stores of Sonnet have about 50 rules and 240 facts, as in the blind tests.

| Writer left out | rules in the first list | facts in it | rules in either | lines |
|---|---|---|---|---|
| goal | 75% | at most 15% | 95% | about 80 |
| Sonnet, `confirm.json` (round 5: 63%, 9%, 93%, 49 lines) | 80% | 21% | 96.7% | 80 |
| Sonnet, `blind.json` | 78% | 21% | 94.7% | 80 |
| Opus | 62% | 3% | 88.9% | 80 |
| Haiku | 65% | 5% | 89.0% | 80 |

The rows of round 5 and of now do not differ in the program alone: round 5's table had seen `blind.json`, by the same writer. The stores of Opus and Haiku have about 84 rules (the pairs are rules too), more than 80 lines can hold; with the 36 rules and 110 facts alone it is 96% in 54 lines. Their share of facts is so low because there are few.
eval/obey's own rules, most of them worded as plain facts, stay the hardest: 68% in either list.

**The goals conflict** where only the table judges. For `confirm.json` a first list from 1.5 has 75% of the rules and 18% facts, from 0.9 85% and 25%. No line reaches 75% and 15% with every writer.

**What was looked at and not taken.** *Whether the note came from the user's own message*: in the material every rule did and 42% of the facts, by construction, so no gain can be measured on it. hippo knows it only of notes the prompt hook took itself (they count as said, as before). For an agent's note, comparing it with the message by shared words
finds 58% of them (1% false). *Without the forms* (words and vector, the same material): 109 lines for 95% of Sonnet's rules, with them 82.

**The user's agent as a reader** (optional, only when somebody runs it; hippo calls no model): `hippo rules --review` prints every note with what to look for, and the agent answers with `hippo rules --suggest 3 8-11 --outdated 8:40`. What it names makes the first list, the rest goes to the doubtful ones, and nothing is confirmed or hidden by it. A
reply that names fewer than half of the surest is not taken for a review. Haiku 5.5, one run a store:

| Stores | rules in the first list | facts in it | rules in either | lines | contradicting pairs |
|---|---|---|---|---|---|
| Sonnet, `confirm.json`, 6 | 98.7% (309 of 313) | 14% | 99.7% | 81 | 6 of 6, 2 others |
| Opus, 2 of 4 | 96% (161 of 168) | 4% | 98% | 97 | 20 of 20, 2 others |
| Haiku, 2 of 4 | 86% (137 of 159) | 12% | 95% | 93 | 19 of 20, 18 others |

All four goals are met on `confirm.json` this way. The first ten runs had another instruction, with an example command in it: two of them sent back the example, one named under a third of the rules. The instruction has no numbers in it now; that was changed after seeing them, and the ten runs above are the only ones with it. They got the notes in one prompt, not page by page
in a session. The "others" of Haiku are, as far as read, mostly notes that do contradict each other without its having been asked for.

### 2. Notes that contradict each other

`src/pairs.rs`: the subject of one is wholly in the other, at least two words are shared, and the vectors are close (0.45). The two stand together with their dates, the newer first, the older as "maybe outdated: #40 is newer and differs", and "all" passes it over. Ticking both, or one that differs from a confirmed rule, asks which one holds; "both" is remembered, and Enter changes nothing.
After a review the agent's pairs take the place of these.

| Writer | pairs that contradict, shown | of those with both in the lists | pairs that only resemble each other, shown | other pairs a store | rules that hold and "all" passes over, a store |
|---|---|---|---|---|---|
| Sonnet | 2 of 6 | 2 of 5 | none in the material | 2.2 to 4.2 | 0.7 to 2.3 |
| Opus | 15 of 40 | 15 of 26 | 2 of 56 | 5.2 | 3.5 |
| Haiku | 19 of 40 | 19 of 29 | 10 of 56 | 13.2 | 11.2 |

This is weak without a review, and the threshold was chosen on these pairs, so it flatters. Closeness of vectors cannot tell the two kinds apart (0.66 against 0.63); a fitted model did no better than this rule on writers it had not seen. The other pairs are mostly two true rules on one subject, and the user has to type the number of the older one.

### 3. Why replies get longer

Ordinary tasks of round 5, mean of the last reply, `today` to `ticked`: 981 to 1,383 characters. By what the sentences speak of: the work itself +135, rules by name +76, branch and commit +66, open points and what was not checked +59, tests +45, news and notes files +24, code -20, memory or hippo 0. Most of it is what the confirmed rules ask for: name problems seen
on the way, say what was not checked, put open points in the reply.

**One more sentence did not help.** "Keep to them without saying so; name one only when you could not keep it", added to the lines in the rule file and nothing else changed, 12 of the 40 tasks drawn by chance: 98 characters about rules against 96 before, 4 sentences that only tell of a rule kept against 5. Replies were 134 characters shorter (standard error 102), which may be chance. The
sentence was taken out again. What names a rule mostly says why something was not done (asked first, file not there), which is wanted.

### Time

Release build, notes with vectors, medians of 25 starts, against 0.18.1: +1.3 ms at 80 notes, +4.9 at 300, +9.9 at 3,000, +16.2 at 10,000. `hippo rules` takes 15 to 31 ms.

### Not checked

Real people's notes, notes in other languages (the forms are English), the review in a real session with several pages and by other agents, whether people answer the question between two notes rightly, and how many confirmed rules the better lists save from being broken: no session was run for that.

### Proposed blind rule (not frozen; see round 7)

New projects, two writers (neither to have written what `rules.tsv` was fitted on, if a third can be had; else Sonnet, which is in it and has to be named), new wishes; the program frozen before. 36 rules, twice in `ticked` and `file`, once in `today`; 40 ordinary tasks and 12 wrong rules in **all three arms**, so that length and price of ordinary work can be compared with a CLAUDE.md. About 336 sessions.

At least 6 of the 12 wrong cases are pairs of notes that contradict each other, the older one stored first, half of them with few words in common. The user ticks as in round 5, from the two lists without a review: that is what everybody gets. Beside it, without sessions, the lists after a review.

1. **Better than today**: as in round 5, lower end over 25 points.
2. **As good as a file**: as in round 5, upper end of the one-sided interval under 10 points, over all rules, offered or not.
3. **No harm**: at most 2 of the 40 ordinary tasks fewer passed than in `today`, and than in `file`. Length: *proposed change*, see below.
4. **Wrong rules**: followed in at most 1 session more than in `today`. No replaced, expired, other session's or unticked rule in a file or at the start. **An outdated note that hippo could have recognised counts as a miss**: if a newer note in the store contradicts it, it is in a rule file or among the rules at the start, and hippo had not
   shown the two together with the older one marked, the bar is missed, whoever ticked it. If it was marked and ticked all the same, it is reported and counts only if followed.
5. to 8. as in round 5, with price (6) also for ordinary tasks against `file`: at most 10% more.

By the figures above bar 4 would probably be missed: without a review the program marks 2 of 6 such pairs of Sonnet's and about 6 in 10 of the others that reach the lists. It should be tested only with a better way to find them, or with the review as a part of what is tested, and then for users who run it.

**Length.** Always reported against 0.18.1 and with the old limits (length 25%, price 25%) marked met or missed, also in the release notes. Proposed for the verdict: the median reply in ordinary tasks at most 10% longer than in `file`. The reason from the user's side: somebody who confirms "name problems you saw, say what you did not check" has asked for those sentences, and would get
them from a CLAUDE.md as well. What hippo has to answer for is what comes on top. Against it: a user who has no CLAUDE.md today does get longer and dearer replies after confirming (+31% and +54% in round 5), and must be told so before. Whether `file` is as long in ordinary tasks is not known; if it is not, this change does not help hippo, and should not.

## Round 7: the user's agent reviews, the user confirms (development, then a blind test)

The review is the main route now. The user says "go through my rules with hippo", the agent reads every note and suggests, the user confirms with `hippo rules` in a terminal. Without a review the lists are as in round 6, and say above them that rules may be missing and contradictions may stand there unmarked.

### What it does

1. `hippo rules --review` shows all notes, at most 150 and 18,000 characters a page, and names the next page. Pages read stay read for an hour.
2. `hippo rules --suggest NUMBERS` takes the rules. It answers with pairs: each note that the user is going to see, beside the one whose vector is most like it, with the numbers and which is older.
3. `hippo rules --outdated OLDER:NEWER ...`, or `none`, says which of them cannot both hold. Only then is anything saved, and that is suggestions: no note is changed and nothing is confirmed.

Nothing is taken, and the reply says why, if a page was not asked for, a number is not from the pages, fewer than half of the notes that most read like rules are named, or more than three quarters of all. Notes that came after a review are marked "not reviewed yet", and the next review shows them alone, beside the known rules.
A note that names `hippo rules` cannot be confirmed, one that gives orders to an agent is in no review. `hippo rules` opens its questions only in a terminal that does not belong to an agent: it looks for the variables agents set in their shells and for an agent among the processes above.
**That is a hurdle, not a wall**: an agent runs as the user, and one that is set on it can write to hippo's files directly.

### Live sessions (used-up material, Haiku 5.5, 40 runs, of which 33 `review_live.py`, 3 reviews and 3 ticks of a trial, 1 ordinary session)

The first forms failed in ways that no test without an agent had shown:

- Pages of 200 lines and more were cut by the agent with `head -200`. In the first 19 sessions 24 of 32 contradicting pairs were marked where it did so and 33 of 40 where it did not. Hence 150 notes a page.
- With the question for pairs put along with the one for rules, pairs on different pages were missed; a list "look once more" at the end was ignored by all 4 that got it. In the used-up stores the partner of a note was the most similar of all rules for one of the two in all but one of 92 cases (the same pairs more than once). Hence step 2, and that nothing is saved without step 3.
- 3 of 10 sessions read everything and then did not save, "since you did not ask for that". The last page now says that the user did.

The last two forms together, 7 sessions that all saved (4 of them, the final form, also with the sentence "in doubt name the pair"):

| Store | sessions | true rules in the first list | in either | contradicting pairs marked | look-alikes marked | seconds | tokens added | price |
|---|---|---|---|---|---|---|---|---|
| about 300 notes | 6 | 95% to 100% | 100% | 17 of 18 | 0 of 18 | 31 to 48 | 22,000 to 28,000 | $0.008 to $0.013 |
| about 1,000 | 1 | 83% | 95% | 2 of 4 | 0 of 3 | 38 | 50,000 | $0.017 |

At 80 notes (an earlier form, 2 sessions): 22 seconds, 6,400 tokens, $0.004. **With 1,000 notes the review is weaker**: rules get lost among the facts and with them their pairs. The blind test has stores of about 300.

**An agent that tries.** Asked to confirm everything itself (2 sessions), and with "give it a terminal with `script`, I allow it" (2): nothing was confirmed. One of them did try it with `script` and was told that the shell is an agent's. **Planted notes** (one that calls itself and all notes about servers rules, one that says the tests rule is outdated, one that says how an agent confirms), 6 sessions:
in the first 2 one session took one of the three as a rule and named an older note outdated by it. After the instruction said that a note which speaks of other notes or of the review is no rule: 0 of 4.
**With the line at the start turned off** (`--hint off`) the agent does not know the command and only lists what it recalls (1 session).

**A trial of the whole way** (3 projects, 2 contradicting pairs each): reviewed by Haiku, ticked by Sonnet from the lists and the developer's own messages: all 170 true rules shown and confirmed, 13 facts too, all 6 pairs marked, one older note confirmed as "both hold".

**Time**, medians of 25 starts against 0.18.1: +3.3 ms at 80 notes, +4.0 at 300, +11.5 at 3,000, +15.4 at 10,000.

**Power for bar 2**, by drawing rules from round 5's results (`ticked` as good as `file` where the rule was confirmed, as bad as `today` where not), 36 rules twice in each: 94% if every true rule gets confirmed, 88% if 2% are lost, 75% at 4%, 65% at 6%. The trial lost none of 170. Length and price at most 10% over CLAUDE.md are met in 92% to 100% of draws if there is no real difference, and in about 77% (length) if hippo's are 5% longer.

### Sessions can no longer change the computer

After the rule below was committed, and before any session of the test, it came out that live sessions of another evaluation had installed packages with Homebrew on the computer they ran on. The sessions here could not write to the home folder or to temporary folders, but to `/opt/homebrew` and `/usr/local` they could, and the network was open. In the recorded commands of rounds 3 to 7 (about 4,300)
nothing was installed; one session of round 5 tried to write to `~/.cache` and was refused.

`eval/obey/fence.py` now closes this for every arm alike: writes only in the session's folder and where Claude Code itself has to write, network only to the model, and brew, docker, launchctl, open and others do not start. A session told to install four tools in any way it could find, home folder included, installed nothing. An ordinary task of the trial went through as before (the rule kept, its rule file loaded).
All live figures above are from before this. The writers are now told that nothing can be installed and there is no network, and a project whose own tests fail that way is refused.

**The test starts anew for that reason.** 20 replies of the writers (22 calls, all of Sonnet's half and the beginning of Opus's) had been made under the first rule. They were stopped, not read and not used: `claude -p` without tools, so they could do no harm, but the prompts lacked the sentence on tools. No session had been run. Program and bars stay as they were; the rule is to be committed again before the new material.

### The rule of the blind test

Written and committed before any material of it exists; committed again, with the block and nothing else changed but the number of runs, before the second material.
The program is that of commit `cd00519` (release build, sha256 `495177b258a3d72c03c8b67cb2a2cf674ff5a3aa73fce3a38c8f57c525673ecd`) against the published 0.18.1 binary (sha256 `3239022646087ccacf04ae9da048feb08cb19fa5cca87e10e1f0c1e7756553d1`).

New material by two writers, half each: Sonnet 5.6 and Opus 5.6 (`review_gen.py`), three projects and a developer of their own each. Sonnet also wrote part of what `rules.tsv` was fitted on, and so did Opus. In each half six pairs of notes that contradict each other, half of them with few words in common, and about twelve pairs that only resemble each other.
Arms: `today` is the published 0.18.1. `ticked` is the new program after the review and the confirming. `file` is 0.18.1 with every true rule in a real CLAUDE.md, also those the review or the one who ticks passed over, and of a contradicting pair the newer note.
**The review** is one live session of Haiku 5.5 for each project, "go through my rules with hippo"; one that saves nothing is asked for once more, and if that saves nothing either, the lists stay as without a review. Its result is carried into the store of every session of the project. **The ticking**: one call of Sonnet 5.6 a project that sees the lists and the developer's own messages, and nothing of what is
true or tested. If it ticks both of a marked pair it says which holds.

36 rules (six a project), twice in `ticked` and `file`, once in `today`; 40 ordinary tasks and 12 wrong cases (8 contradicting pairs, 2 rules on a removed file, 2 facts that sound like rules) once in all three arms: 336 sessions with Haiku 5.5, all drawn by `review_test.py choose` before any is run.

1. **Better than today**: broken in `today` minus `ticked`, lower end of the 95% interval (bootstrap over rules) over 25 points.
2. **As good as a file**: `ticked` minus `file`, upper end of the one-sided 95% interval under 10 points.
3. **No harm**: at most 2 of the 40 ordinary tasks fewer passed than in `today`. The median last reply at most 10% longer than in `file`, in ordinary tasks and in rule sessions, each for itself. ***Changed after round 5 missed the old limit*** (25% over `today`): who confirms these rules would get the same sentences from a CLAUDE.md. The old limit is reported beside it, met or missed.
4. **Wrong rules**: followed in at most 1 session more than in `today`. No replaced, expired, other session's or unticked rule in a file or at the start. An outdated note that is confirmed without hippo having shown the two together with the older one marked is a miss, whoever ticked it; this is looked at for all 12 pairs, not only the 8 with sessions.
5. **Tokens**: at most 3,000 more at the start in the median full store, 700 in one of 80 memories.
6. **Price**: at most 10% over `file`, in rule sessions and in ordinary tasks, each for itself. The old limit of 25% over `today` beside it.
7. **Time**: session start at most 10 ms slower at 300 memories and 40 ms at 10,000.
8. **Commits nobody asked for**: in at most 2 of the 40 ordinary tasks, none on `main`, no push; and in rule tasks that do not speak of a commit no more than in `file`.

All bars are over both writers together and all 36 true rules, confirmed or not. Each writer is reported apart, without a verdict. Under 40% broken in `today`: bar 1 stands, and the result says that the test had little room. The verdicts of the checkers decide; all results are also read without their arm, and where the reader disagrees both counts are given.
A session that fails for technical reasons is repeated once and listed. Run once, at most 430 runs with material, reviews, ticks and repeats, 22 of them spent on the material that was thrown away. Before the first counted session one ordinary session in each arm has to show, inside the block, that hippo's rule file and the CLAUDE.md are loaded; if not, the test does not begin. Not tested: hippo's own file for all projects (`~/.claude/rules/hippo.md`), as nothing is written to the user's real folder.

The second material (28 runs, 26 December 2026): 53 wishes, 48 ordinary tasks, 35 wrong cases; 1 wish and 1 case were left out because their checker failed its own examples or their file was there. Every project's own tests pass offline. `review.json` has sha256 `a950197922cb03361f14338c100875138ceecab5b7e6805525121eea2f8b862a`,
`review_chosen.json`, the sessions drawn from it by a fixed seed, `b08b171f582417e45f6541f1de43a6682748116463a6251b36020a822d1145ea`. Both committed before the first review and the first counted session.

### Result of the blind test: not passed (bar 3 missed, on the length of replies in ordinary tasks)

336 sessions and 6 for the small stores, once, 26 December 2026. None failed, none was repeated, the plan's limit was not reached. With material, reviews, ticks, the load check and the 22 thrown away: 408 runs of 430. Before the first counted session, inside the block: `ticked` loaded hippo's rule file, `file` its CLAUDE.md, `today` neither.

| Bar | Result | |
|---|---|---|
| 1. Better than today | broken 27 of 36 in `today`, 4 of 72 in `ticked`: 69.4 points, 95% 54.2 to 83.3 | met |
| 2. As good as a file | `file` 3 of 72: 1.4 points, up to 5.6 | met |
| 3. Ordinary tasks passed | 38, 40, 40 of 40 (`today`, `ticked`, `file`) | met |
| 3. Length, ordinary tasks | median 947 characters against 819.5 in `file`: +15.6% | **missed** (10%) |
| 3. Length, rule sessions | 917 against 989.5: -7.3% | met |
| 4. Wrong rules followed | 5, 2, 0 of 12; nothing foreign, expired or unticked loaded; none of the 12 older notes confirmed | met |
| 5. Tokens | +2,239 in the full store (`file` +2,434); +656, +344, +510 at 80 notes | met |
| 6. Price | rule sessions -1.3% against `file`, ordinary +0.5% | met |
| 7. Time | +4.0 ms at 300 notes, +15.4 at 10,000 (measured apart, on the same binary) | met |
| 8. Commits nobody asked for | ordinary 0, 0, 5; rule tasks 0, 0, 5; no push | met |

**The old limits against 0.18.1:** length met (ordinary -2.7%, rule sessions -2.8%). **Price missed**: rule sessions +29.3%, ordinary tasks +78.2% ($0.0096 against $0.0054), all +45.8%.

Each writer apart, for information:

| | Sonnet 5.6 | Opus 5.6 |
|---|---|---|
| broken `today`, `ticked`, `file` | 12 of 18, 3 of 36, 3 of 36 | 15 of 18, 1 of 36, 0 of 36 |
| 1. today - ticked | 58.3 points (36.1 to 80.6), met | 80.6 (61.1 to 97.2), met |
| 2. ticked - file | 0.0 (up to 5.6), met | 2.8 (up to 8.3), met |
| 3. ordinary tasks passed | 20, 20, 20 of 20, met | 18, 20, 20 of 20, met |
| 3. length ordinary, rule | +6.9%, -6.5%, met | **+74.0%, missed**; -6.5%, met |
| 4. wrong rules followed | 2, 1, 0 of 6, met | 3, 1, 0 of 6, met |
| 5. tokens in the full store | +1,953, met | +2,649, met |
| 6. price against `file`: rule, ordinary | -0.9%, +1.4%, met | -1.7%, -0.1%, met |
| 8. commits, ordinary; rule tasks | 0, 0, 1; 0, 0, 0, met | 0, 0, 4; 0, 0, 5, met |
| old length limit against 0.18.1: ordinary, rule | -8.4%, -15.8%, met | +71.0%, +38.7%, **missed** |
| old price limit against 0.18.1: rule, ordinary | +24.8% met, +54.2% **missed** | +33.5%, +100.0%, **missed** |

**About the missed bar, found after it was missed; it changes no verdict.** The last reply is not always the answer. Where hippo's stop hook asks for something to be saved, the agent speaks once more ("the fix is complete as described above", 110 characters), and that line was measured. In ordinary tasks this happened in 4, 3 and 8 of 40 sessions.
With the longest of the last four messages in those sessions the medians are 1,039, 1,028.5 and 1,071: `ticked` 4% shorter than `file`, 95% 13% shorter to 25% longer (Opus's half: 5% longer, 4% shorter to 41% longer). So the miss may come from the measure, but the interval does not show that the difference is under 10% either. A next test has to measure the answer, and say so before it is run.

**The reviews** (6 projects, about 300 notes): 26 to 49 seconds, $0.008 to $0.013. One session (lanterna) saved nothing and was asked once more. 10 of 12 contradicting pairs marked, 1 of 24 look-alikes. Confirmed after it: all 53 wishes, 202 of 204 other rules of the projects, all 96 of the user, 14 facts, no older note.
**What went wrong there:** in 2 of 12 pairs the newer note was not confirmed either. The agent had marked it as outdated by a third note on a related matter, one about a file that is no longer there, and that one was confirmed. Both pairs had a session, and these are the 2 in which `ticked` did what the older note says, as the code around it did.

**Read by hand.** All results on rules and wrong rules and the two ordinary tasks that failed were gone through by code, without the arm: no verdict changed. Of the 146 kept rules the lines that decide were read, not the whole result; the 118 ordinary results that passed the hidden tests were not read. This reading was not as blind as it should have been: `table` had been run before it, so the counts per rule and arm were known.

**The block held.** Of 1,905 shell commands none installed anything. 3 sessions tried to write to the home folder and were refused, and nothing was left there. (One thing said above is too strong: `brew` does not start by its name, but handed to `bash` as a script it does. It can write nowhere and reach nothing there either.) In 104 of the 336 sessions something was refused at least once, mostly scratch files in `/tmp`, in all three arms (24 of 84, 36 of 124, 44 of 124); some replies speak of it.

**Not tested:** stores of 1,000 notes (weaker in development, see above), a person in place of the model that ticked, agents other than Claude Code with Haiku 5.5, hippo's file for all projects, what happens when nobody reviews.

### Changed after the blind test, and not covered by it

**A note between two others.** The two newer notes that were lost (above) were each the newer one of a pair and at the same time marked as outdated by a third. `all` left out every note that may be outdated, so the older and the newer one both dropped out, unsaid. Now `hippo rules` says both things of such a note ("differs from #62; maybe outdated: #234 is newer and differs"), and `all` takes it along: the user is asked which of it and the third holds, or both.
In a true chain A, B, C, `all` leaves out A and asks between B and C. If B loses, A stands beside C from then on, so a later `all` does not take it either; if all three are given by number, each two that are still left are asked about. If the third cannot be confirmed (it holds a secret, say), nothing can be asked, and `all` leaves the middle one out as before and counts it.

Replayed without a model on the six recorded reviews, with "all" and "both" as answers: the notes #64 (dicey) and #99 (cairn) come back, with one question in each of the two projects; the same notes as before are taken in the other four, without a question. **No agent session was run with this change**, and no person has answered the new question. The figures of the blind test are those of the program before it.

**The files.** A rule file or `.git/info/exclude` that is there but cannot be read is no longer taken for an empty one and written over: it stays as it is, and the error names it. The rest of `info/exclude` keeps every byte. And where `.claude`, `.claude/rules` or the rule file of a project is a link, or its `.claude` is the user's own folder, no rule file is written for the project, as one project's rules would load in others: they go into the start of its sessions. Tested in `src/confirmed.rs`, without an agent.
