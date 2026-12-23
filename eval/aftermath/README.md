# Aftermath: learning from what the user changed in the agent's code

The idea: the agent writes `.unwrap()`, the user changes it to `?` and says
nothing, and next time the agent knows. This is a study of public data, to
decide whether to build it. No hippo code and no model runs.

## What would justify building it

Written before anything was counted.

**Words.** *Agent commit*: carries an agent's own mark (a co-author line, a
"Generated with" line or an agent account). *Unmarked commit*: any other commit
that is not a merge or a bot's. It is probably a person's, but an agent whose
mark was turned off looks the same. *Work block*: agent commits by one author
with less than two hours between them, standing in for a session. *Correction*:
an unmarked commit, within 14 days, that changes or deletes lines an agent
commit added, after leaving out white space, formatting, moved lines, renames,
reverts of whole commits and large commits (over 10 files or 300 changed
lines), which are mostly later feature work.

**Build only if all four hold:**

1. **Often enough.** At least 1 *useful* correction per 10 work blocks. Useful
   means that a reader, from the diff alone, sees a lasting preference or
   project rule that would help in another session.
2. **Clear enough.** Of at least 100 corrections read at random, at least 30%
   are useful.
3. **It happens again.** After at least 20% of the useful corrections, a later
   agent commit in the same repository, within 60 days, does the same thing
   again. Only those can be saved by a memory.
4. **A rule can find them.** A rule without a model, chosen on one half of the
   repositories and tested on the other, picks useful corrections with at least
   80% precision (95% interval above 60%) and still finds at least 1 per 50
   work blocks.

If one clearly fails, don't build. If the interval of one straddles its bar and
the others pass, the answer is "not shown", which also means don't build. The
definitions may be repaired if they turn out to be broken; every repair is
listed below with its reason. The four bars do not move.

## Answer: don't build it

| Bar | Needed | Found | |
|---|---|---|---|
| 1. Useful corrections per 10 work blocks | 1 | **0.28** (0.13 to 0.50) | fails |
| 2. Share of 150 read at random that are useful | 30% | **23 of 150, 15%** (8% to 22%) | fails |
| 3. The agent does it again within 60 days | 20% | **4 of 23, 17%** (7% to 37%) | not shown |
| 4. Precision of a rule without a model | 80% | **5 of 21, 24%** (11% to 45%) | fails |
| 4. Useful ones it finds per 50 work blocks | 1 | **about 0.02** | fails |

Ranges are 95% intervals. For bars 1 and 2 they come from resampling whole
repositories, because a few repositories hold many of the corrections.

People do change what agents wrote, but nearly always because the work moved
on or had a bug. The case in the proposal, a silent swap that shows a taste, is
real and rare. Putting bars 1 and 3 together, a perfect detector would prevent
about one repeat in 200 work blocks.

### 1. How often

180 repositories, 68,895 agent commits in 19,967 work blocks, 89,641 unmarked
commits. 6,345 unmarked commits changed lines an agent had written in the
last 14 days. Of those, 2,133 were large, 105 were reverts and 425 only
changed format, place, names or versions. That leaves **3,682 corrections, 18
per 100 work blocks** (13 to 26). It is very uneven: one repository has 603,
and 19 have none.

### 2. What they are

| Read by hand, 150 at random from 60 repositories | |
|---|---|
| Later feature work, or the requirement changed | 67 (45%) |
| One-off bug fix | 41 (27%) |
| **Lasting preference or project rule** | **23 (15%)** |
| Can't be told from the diff | 19 (13%) |

Typical useful ones: use the project's own helper instead of the library call,
pin actions to a commit, string session keys rather than symbols, no manual
memoising where the compiler does it, shorter docstrings.

Counting every "can't tell" as useful gives 42 of 150, 28% (17% to 37%), and
0.52 per 10 work blocks (0.27 to 0.86). Bar 1 still fails.

**Before a commit.** Git can't show what a person changes before committing,
so `sessions.py` looked at four public exports of coding sessions. In 386
sessions that edited a file whose text is known, the agent's lines had changed
by its next full read 100 times. I read all 100: about 5 clear preferences and
at most 10 with the doubtful ones, so 1.3 to 2.6 per 100 sessions. Bar 1 asks
for 10. Almost all come from one developer, and a change the agent never read
again is missed, so this is a weak second source that points the same way.

### 3. Does it happen again

For each of the 23, I searched the lines added by later agent commits in the
same repository. The search patterns were written by hand, one per
case. Eight matched. Reading them left 4 real repeats, 1 doubtful
(5 of 23 would be 22%) and 3 that only looked alike. The first repeat came 3, 23,
28 and 41 days later. With 23 cases this can't be settled either way.

### 4. A rule without a model

`rules.py` looks for the same words swapped for the same other words, in two
corrections or in three places of one. In the first half of the repositories
most hits were renames and rewording (`FetchMaterialsMessage` to
`UnpairMessage`, `seven` to `eight`). Asking also that the commit title be
worded as a rule ("use", "instead of", "convention") was the best I found: 6 of
12 useful there. On the other half it had 21 hits, 5 clearly useful, 8 if
generous (38%, 21% to 59%). Even if all 21 were right, that is 0.10 per 50
work blocks, a tenth of the bar. The title rule also can't see the silent
change the idea is about.

So about three of four memories it wrote would be wrong or useless, and a wrong
"the user doesn't want this" is worse than silence.

## Repairs to the definitions

Made while checking the counter, before the 150 were labelled. They remove
noise; none moves a bar.

- Only code and configuration files count. Documents, generated files, lock
  files and vendored code are left out: they are rewritten by tools.
- Hunks that only remove unused imports or change version numbers are left
  out, like formatting.
- A hunk counts only when at least half of the lines it removes are the agent's.
- Files are followed through renames, so a moved file keeps its agent lines.

The counter was checked on a planted repository: it reports `.unwrap()`
changed to `?`, and leaves out a formatting change, a change to a person's own
line and a change two months later.

## Limits

- **Unmarked is not the same as human.** Many unmarked commits read like an
  agent's. That makes the counts too high, which favours the idea.
- **One reader**, who saw the diff and the title, not the discussion. The
  same reader judged the rule's hits. The random sample covered both halves of
  the repositories, so the second half was not fully unseen when the title rule
  was written.
- A work block is a stand-in for a session. Squashed pull requests hide changes
  made inside them.
- The repositories come from AIDev, a public list of agent pull requests: 8 to 600 merged
  Claude Code pull requests over at least 30 days. The first 260 in a hashed
  order were tried, 214 could be fetched (others failed, were too slow or were
  over 250 MB) and 180 had at least 10 commits of each kind. History before
  June 2025 was not fetched.
- What a user *says* when correcting the agent was not studied. This is only
  about silent changes.

## Run it

```
python3 -I corrections.py OUT.jsonl REPO.git [REPO.git ...]   # bare clones
python3 -I rules.py OUT.jsonl
python3 -I sessions.py OUT.jsonl EXPORT.jsonl [EXPORT.jsonl ...]
```

Sources: [AIDev](https://huggingface.co/datasets/hao-li/AIDev) (CC BY 4.0) for
the list of repositories, their public git history, and public dataclaw session
exports on Hugging Face. All fetched without an account and deleted afterwards.
The corrections are other people's code, so they are not kept here, and neither
are the repositories' names. No paid runs.
