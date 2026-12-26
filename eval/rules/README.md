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
