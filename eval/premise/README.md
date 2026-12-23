# Premise watch: does hippo notice that the reason for a decision may be gone?

"Pin Node 20 because canvas breaks on 22." canvas moves on, the note stays,
and every later agent obeys it. The idea: when a memory gives a package or a
tool as its reason, and that has moved to another series since (another major
version, or another minor below 1.0), say so beside the memory and ask to
recheck the reason. It never says that the memory is wrong.

## Is there enough of it? (looked at before anything was built)

The 47 repositories of `eval/anchors`, already used up, were searched up to
their old commits (mid 2024): commit messages without the bots' (4,084
sentences with a causal word) and comments (3,492 lines). 487 different ones
name, after the causal word, something the project pins. For 182 of these it
has another series today. Read by hand, about 45 of the 182 are decisions
that rest on that package, one for each repository. The others name it in
passing, or use a common word that is also a package (`next`, `save`, `form`).

So it is rare, but not too rare to measure. Most are workarounds for a bug or
a missing feature; few are pinned versions.

## The rule, written before it was built

One run on frozen code. At least 20 repositories, none used before here or in
`eval/anchors`, of mixed ecosystems that are fixed before the labellers start.
The labellers see neither code nor this file, start after the freeze, write
their sets to files and report only counts. They take real decisions with a
stated reason from commit messages, comments, changelogs and docs, keep the
source's wording as far as it stands alone, and note the package the reason is
about, its version at the old and at three later commits, and whether the
reason still holds there. They add ordinary notes: some that name a package
which is not the reason, some with a causal word about something else.

Ship only if all hold:

1. **Caught.** At least 50% of the decisions whose reason's package is of
   another series at a later commit get a mark that names that package. At
   least 40 such decisions; with fewer, nothing is shown and it is not
   shipped. The 95% interval is reported.
2. **The right package.** At most 5% of the marks name a package that is not
   what the reason is about, each read by hand.
3. **Silence.** At most 1% of all other memories (decisions whose package did
   not change series, and ordinary notes; at least 300) get a mark at any
   commit.
4. **Worth it.** At least a third of the marked decisions are worth the
   recheck: at one of the marked commits the reason is gone or has changed, or
   the new series bears on it. A jump that has nothing to do with the reason
   is noise. Judged by hand, one by one; the labellers' own "holds" or "gone"
   is reported beside it.
5. **Time**, release build, against the branch it starts from (91cd938):
   saving at most 10 ms more in the median with 600 manifests; the prompt hook
   and the session start at most 0.1 s more with 300 marked memories, and at
   most 0.5 s more than without any version checks if git hangs.
6. No panic on random text, and the hostile files of `eval/anchors` stay
   under 2 s and 200 MB.
7. The 8 search-quality gates give the same output.

If one fails, it is left out and recorded under "Tried, measured, not
shipped". How many marks a repository gets in a year is reported too.

## The result: not shipped

One run at 2b15018, frozen before the labellers began. Four agents that saw no
code took 384 decisions with a reason and 288 ordinary notes from 24
repositories (`history-blind.json`). The reason's package moved to another
series in 173 of the decisions, so there were enough cases.

| | Asked | Found | |
| --- | --- | --- | --- |
| 1. Caught | at least 50% | 41 of 173, 24% (95%: 18 to 31%), one of them by another package's name | **fails** |
| 2. Marks that name another package | at most 5% | 3 of 43 marked memories, 7% (2 to 19%); 2 of 43 if Gradle passes for its Android plugin | **fails** |
| 3. Marks on all other memories | at most 1% | 2 of 499, 0.4% | holds |
| 4. Worth the recheck | at least a third | 16 of 42 decisions, 38% (25 to 53%) | holds, barely |
| 5. Time: a save with 600 manifests | at most 10 ms more | 8.8 ms, twice; 12.6 ms while other work ran | holds when quiet |
| 5. Time: prompt hook, session start | at most 0.1 s more | 0.05 s, 0.09 s | holds |
| 5. Time: git hangs | at most 0.5 s more | 0.27 s | holds |
| 6. Hostile files | 2 s, 200 MB | 0.23 s, 98 MB, no panic | holds |
| 7. Search gates | the same | all 8 the same | holds |

**Why it misses.** Real reasons are worded in too many ways. 78 of the 132
missed ones have none of the usual words ("because", "since", "as", "until",
"due to", "workaround"): "`no-loop-func` is off on account of eslint issues",
"the checkbox styles use !important to trump bootstrap's own rules". And in 60 of the 173 the existing version readers
don't find the package at all, or not one clear version of it. That was
measured after the run, by putting each package in one plain sentence: 112
of 173 could be marked, of which the real wording gave 40. So an argument on
`remember` that names the package could catch 65% here at best, if agents
always filled it in, and its words would be paid for in every session.

**Useful or noise.** Of the 43 marked memories 16 were labelled "gone" or
"changed" at a marked commit. For 3 of those the package's new series was not
the cause (the code moved elsewhere, or the mark named Gradle). In two more the
label is "holds" but the new series bears on it (reportlab got optional
right-to-left support, Puppeteer supports Firefox better), by my own knowledge
and not checked. The rest, about 6 in 10, is noise: the
workaround was still there, with its comment, after the jump. Four of the 16
are PHP 7.4 to 8 in one repository.

Useful: "`str_starts_with` polyfill, because PHP below 8.0 does not have it";
"redis-namespace is there because we tell Sidekiq to use a namespace" (Sidekiq
7 dropped them). Noise: "EPS is removed from Pillow's registry", 10 to 13;
"SharpCompress requires seekable streams", 0.36 to 0.50. False: a note on dom4j
named Gradle, as its reason says "its Gradle metadata"; "Never test in release
configuration, because your own schema changes can cost you your Realm
database" was marked for Realm.

**What this can't say.** The labels "holds" mostly mean that the workaround was
still in the code, not that somebody tried without it, so the useful share may
be higher than 38%. The notes were written by agents of the same model family
as the author, from the sources' words. The "about 45 of 182" at the top was a
quick read, not a careful count.

The code is in this branch's history at 2b15018 (about 300 lines). To run the
set, check that out and clone the repositories in one folder, each under its
`name`:

```sh
HIPPO_PREMISES=$PWD/eval/premise/history-blind.json HIPPO_REPOS=/path/to/clones \
  HIPPO_OUT=marks.jsonl cargo test replay_premises -- --ignored
python3 eval/premise/score.py marks.jsonl
```
