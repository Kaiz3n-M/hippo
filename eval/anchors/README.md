# Value anchors: does hippo notice that a value changed?

"The API listens on port 8000" stays in memory after the config moved to 8081.
The idea: when a memory is saved, find the value it states in the project's
tracked config or code and keep the place (file, key, value); when that key
later holds another value, mark the memory with both. No model.

## The rule, written before anything was measured

Ship only if all of these hold, with the code frozen before step 1:

1. **Changed values are caught.** On a new set of memories written from old
   commits of at least 6 public repositories of different kinds (none used
   during development), by an agent that has not seen the detector, checked
   against later commits: at least 40% of the memories whose stated value
   changed are marked with the right file and new value, and the lower end of
   the 95% interval (Wilson) is at least 25%. At least 50 such memories.
2. **Almost no false marks.** On the same set, at most 1% of the memories
   that are still true at every later commit get a mark at any of them (at
   least 150 such memories), and at least 95% of all marks are right.
3. **Nothing new on the existing sets.** Not one valid memory of
   `eval/staleness` (90 development, 93 held-out) gets a mark it did not have.
4. **The held-out half of `eval/staleness`** is run once, after 1 and 2.
   Whatever comes out is reported. It must gain at least 2 of its 11
   changed values; with fewer, the feature stays out.
5. **Speed**, release build, medians: saving a memory that states a value
   costs at most 10 ms more in an ordinary repository and 50 ms more in one
   with 25,000 tracked files or more; a hook or recall that shows three
   anchored memories costs at most 2 ms more. A mark's first showing may run
   git (at most 30 ms).
6. The 8 search-quality gates give the same output as before.

If one fails, the feature is left out and recorded under "Tried, measured,
not shipped".

The 12 repositories of the blind sets were split before their facts were
written: `gotify_server`, `spring-petclinic_spring-petclinic-microservices`
and `koel_koel` are for a look at how the detector does on facts it was not
built with, and may be learnt from; the other nine are the test of step 1 and
2, opened once.

The test file (nine repositories, 360 memories) was hashed before the detector
ran on it: sha256 `dca8ccf76b8f16dfcb746053008b63c7649b4ecb1105527c4233e0735be4ddd1`.
The code it is run with is the commit that adds this line.

## Second round: versions only

A review of the first version (branch-local commit `f230b19` and before) found
that it could crash on non-ASCII text, stored whole config values, and took
27 s on a hostile file; and that all it caught on the blind set were versions.
So everything but versions was taken out and the rest rewritten. The first
round's sets, and both halves of `eval/staleness`, are used up: they are now
for development.

### The rule, written before the new version was measured

New repositories, chosen and labelled by agents that see neither hippo's code
nor this file. Each fact is labelled "version" or "other" by them before they
look at a later commit. The code is frozen first. Ship only if all hold:

1. At least 50% of the *version* facts whose version changed are marked with
   the right file and new version (at least 80 such facts).
2. At most 1% of the facts (of any kind) that are still true at every later
   commit get a mark at any of them (at least 300 such facts).
3. At least 95% of all marks are right, each read by hand: right file, right
   key, right new version.
4. Fuzzing with non-ASCII text and hostile files: no panic, no file set that
   takes more than 2 s or 200 MB to read.
5. The prompt hook takes at most 1 s more in the worst case: 300 memories
   whose version changed, 600 config files, or a git that hangs.
6. The 8 search-quality gates give the same output as before.

If one fails, the feature is left out and recorded under "Tried, measured,
not shipped".

### Frozen before measuring

The code was committed together with this note; nobody who wrote it had read
the sets. Their sha256:

```
a 28d2a999fecda0b1f0481d4bf68285565de550441766fb5aa0b783582070cb4f
b 0a9f16d450bcd346822fa19446260e18c4c66aaab5c7896076e289b72e55df26
c b043394ad6c31cfc3872966de97fc401f9b3492d3fc3d05463fcfceb577b82b4
d 1539d811d2521e5f7e12b686aff0b66addf469539b4ade21db1844fc4cbb6c32
```

Sets a, b and c turned out to hold 291 still-true facts, fewer than the rule
asks for, so set d was labelled as well. It has one repository that is also in
b (woodpecker); that copy is left out, which leaves 17 repositories.

## First round, all kinds of values

Run once on the frozen code, 2026-12-22. The harness only looks for the new
value in the mark, so every mark was then read by hand.

| rule | asked | result |
|---|---|---|
| 1. changed values marked, right file and value | at least 40%, interval from 25% | 53 of 126, 42% (34-51%) |
| 2. true memories marked | at most 1% | 0 of 217 (0-1.7%) |
| 2. marks that are right | at least 95% | 121 of 126, 96% (91-98%) |
| 3. valid memories of `eval/staleness` marked | none new | 0 of 90, 0 of 93 |
| 4. held-out staleness, changed values gained | at least 2 of 11 | 5 of 11 |
| 5. saving: ordinary repository, 32,000 files | 10 ms, 50 ms | 1-2 ms, 6 ms |
| 5. checking three memories | 2 ms | 0.6 ms |
| 5. first showing of a mark | 30 ms | 22-28 ms (a bare `git` call takes 19-23 here) |
| 6. search-quality gates | same output | same |

The first rule is passed narrowly, and the interval reaches below 40%.

By hand: the harness counted a Python image (`3.13.7`, where the label gives
the whole tag) as wrong, and it is right; it counted a mark on "Python 3.9 is
the oldest version Ruff targets" as right, but that names `.python-version`,
not Ruff's setting. The four other wrong marks: Sidekiq's upper bound `'< 9'`
taken for its version (two), and one version of a CI matrix looked for in the
coverage workflow (two). All five are on memories that were outdated.

**What it misses.** All 53 are versions. About 21 of the 126 changed facts
were of another kind (timeouts, upload limits, a port, a region, page sizes),
and none was caught. In 63 of the 73 misses nothing was recorded when the
memory was saved.

After the run, a bare upper bound is no longer read as a value. That removed
the two Sidekiq marks and changed nothing else on this set (121 of 124 right).
The numbers above are from before that change.

The facts were written by agents of the same model family as the author of
the detector, and are one clear sentence each. Memories written by a working
agent may be harder.

## Files

- `history-dev.json`: 124 facts of six repositories, written with the
  detector: 55 of 58 changed values caught, 0 of 60 true memories marked.
- `history-look.json`: the three repositories learnt from: 27 of 38, 0 of 73.
- `history-test.json`: the nine test repositories.

`truth` holds one label for each commit in `later`: `same`, the new value, or
null (gone, or can't be told). To run a set, clone its repositories in one
folder, each under its `name`:

```sh
HIPPO_HISTORY=$PWD/eval/anchors/history-test.json HIPPO_REPOS=/path/to/clones \
  cargo test replay_history -- --ignored --nocapture
```
