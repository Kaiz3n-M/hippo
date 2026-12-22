# Value anchors: does hippo notice that a value changed?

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

## Third round: the last try

The second round, below, failed narrowly: 133 of 269 changed versions noticed
(49.4%), where 50% was asked. That stands. This is one more attempt, with its
sets used for development, and there is no fourth.

### The rule, written before the third version was built

One run on frozen code, on at least 15 repositories of mixed ecosystems, none
of them used before. The kinds are chosen before any result is seen. The
labellers see neither code nor this file, start after the code is frozen, and
report nothing but counts. Ship only if all hold:

1. At least 50% of the *version* facts whose version changed are marked with
   the right file and new version. The 95% interval is reported.
2. At most 1% of the facts still true at every later commit get a mark (at
   least 300 such facts).
3. At least 95% of the marks are right, each read by hand: file, name and
   version. A wrong name counts as wrong.
4. Added time, release build: saving a memory at most 50 ms with 600
   manifests; the prompt hook and the session start at most 0.5 s each in the
   worst case (300 changed memories, 600 manifests, or a git that hangs);
   `hippo tidy` at most 5 s with 300 changed memories.
5. No panic on random non-ASCII text, and on none of the hostile files a panic,
   more than 2 s or more than 200 MB, each measured in a process of its own.
6. The 8 search-quality gates give the same output as before.

If one fails, it is recorded and the feature is left out for good.

### Frozen before the sets existed

The code was committed together with this note, and the labellers were started
after that commit. Twenty repositories, 40 facts each, by four agents. The
kinds were fixed here; to avoid doubles, each agent takes only owners whose
name begins with its letters:

| agent | owners | kinds |
|---|---|---|
| a | A-F | Java with Maven, Go, TypeScript monorepo, Terraform or Helm, Python |
| b | G-L | .NET, PHP, Ruby, Java or Kotlin with Gradle, Python |
| c | M-R | Rust, Elixir or Erlang, Go, TypeScript, Java with Maven |
| d | S-Z, digits | TypeScript monorepo, Python, Terraform or Helm, PHP or Ruby, Go or Rust |

On the used-up sets this code catches 200 of 269 (second round) and 71 of 125
(first round and development), with 448 of 452 and 167 of 168 marks right by
the harness and none of 543 true facts marked. It was fitted to them, so this
is no evidence.

### Result: all six hold

Run once on the frozen code (200bd6a), 2026-12-22: 20 repositories, 800 facts,
three later commits each (`history-blind3.json`, sets a to d joined). A first
start stopped at the first checkout, before any fact was looked at, because
git had been kept from fetching big files; the code was not touched.

| rule | asked | result |
|---|---|---|
| 1. changed versions marked | at least 50% | **180 of 302, 59.6%** (54.0-65.0%) by the harness; 172, 57.0% (51.3-62.4%), when marks with the wrong file don't count |
| 2. facts still true at every commit, marked | at most 1% of 300 | 0 of 433 (0-0.9%) |
| 3. marks that are right | at least 95% | 345 of 360 by hand, **95.8%** (93.2-97.5%); 358 by the harness |
| 4. saving, 600 manifests | at most 50 ms more | 19 ms in the server (most: 40); 24 ms from the command line (95th percentile 45, slowest 1% about 60) |
| 4. prompt hook, session start | at most 0.5 s more | 0.05-0.15 s; 0.26-0.27 s when git hangs |
| 4. `hippo tidy`, 300 changed | at most 5 s | 0.3-0.4 s; 2.2 s when git hangs |
| 5. hostile files | no panic, 2 s, 200 MB | 33 files, alone and 30 at once: at most 0.23 s and 108 MB; 60,000 random texts without a panic |
| 6. search-quality gates | same output | same, all 8 |

Rule 3 is passed narrowly, and its interval reaches below 95%. Marks on one
fact at several commits are not independent, so the real intervals are wider.

**The 15 wrong marks**, on 8 facts. None has a wrong version for the file it
names; the file is not the one the memory is about:

- "Our devcontainer is based on the Go 1.22 image": `go.mod` (3);
- "The C# package targets .NET 5": the project file of its tests (3);
- "CI sets up Node 18 for the prettier check": another workflow (2). One of
  these is on a fact that was **still true** at that commit. It changed
  later, so rule 2, which counts facts true at every commit, does not see it;
- "uuid is still on 8 in the submission function": another function (2);
- "node-postgres (pg 8.11.5)": the code generator, not the server (2);
- "The server's production image is node:20-slim": a scanner's image (1);
- "the compiler release is set to 21 in pom.xml": the CI workflow (1);
- "supports Python 3.8 up to 3.11": the image, not the range (1).

In all but the first of the Node marks the version had changed in the right
place too. The harness calls one more mark wrong, and it is right: the label
has LiveView 1.2 from the lock file, `mix.exs` says 1.1.

**What it misses.** 122 facts: 94 had nothing recorded when they were saved,
28 were recorded but got no mark. By repository from 3 of 13 to 12 of 13.
Not one of the 31 changed facts that are no version was caught; that is on
purpose.

**How blind it was.** The labellers started after the freeze and reported
only counts. They and the author of the code are models of one family, each
label had one reader, and the marks were judged by the code's author. The
facts are one clear sentence each; what an agent saves in its work may be
harder. This was the third blind test: the first two gave 42% (all kinds of
values) and 49.4% (versions, 50% asked).

**An independent review** replayed the run, got the same 360 marks, and
judged 344 right where the author has 345: 95.6%. On the strictest reading,
where a mark is wrong unless it names the very file the memory means, 336 are
(93.3%), which would miss rule 3. It also counted what rule 2 leaves out. Of
the 433 facts true at every commit only 72 are versions. Over single checks,
one fact at one commit where it still held, there was 1 false mark in 1,604,
476 of them on versions. At the limit of what is read, 600 manifests of 13 KB,
it measured a save from the command line at 27 ms more in the median, 58 at
the 95th percentile, 107 at the slowest.

### After the test: two fixes

Both come from the wrong marks, so the numbers above stay those of 200bd6a.

1. A file with two versions of one thing was left out in silence, and another
   file taken for the only one. That is now a disagreement: nothing is
   recorded, and later no mark is given.
2. When several places changed, the mark named the first. It now names one
   whose path has a word of the memory, or adds "and N more files".

The three used sets were run again, only to see that nothing else moved:

| set | changed versions caught, before and after | marks, right by the harness, before and after |
|---|---|---|
| third | 180, 179 of 302 | 358 of 360, 357 of 358 |
| second | 200, 200 of 269 | 448 of 452, 448 of 452 |
| first and development | 71, 71 of 125 | 167 of 168, 167 of 168 |

On the third set the two marks on "CI sets up Node 18 for the prettier check"
are gone, the false one and one that had the right version for the wrong file,
and the two on the submission function's uuid name its own file. On the second
three marks on two facts name another of the files that changed. 100 marks now
say that there are more files. No fact true at every commit is marked.
The 8 search-quality gates give the same output, and the times are as before.

The sets' sha256:

```
a 013529a6d95ac7f306a9e9f691a7c118f74452887e011dbdab76b7ee8bdd1f1f
b 8fb01d1ee8e24ef7419a1be909e7b183a347fbdb6f853efa6867d320d0489c42
c 0a61e3216d3436f02d3ffaa03d1f2eaa5a2a98eae3e6e8b0394461b4a9754ab5
d 6757f0d431445fa7536dd74c0d76b4aaee42ada723388b1aa29ea0583dc37aaf
```

## Second round: versions only

A review of the first version found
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

### Result: rule 1 fails

Run once on the frozen code, 2026-12-22: 17 repositories, 680 facts, three
later commits each (`history-blind2.json`, sets a to d joined).

| rule | asked | result |
|---|---|---|
| 1. changed versions marked, right file and version | at least 50%, 80 facts | **133 of 269, 49.4%** (43.5-55.4%) by the harness; 131, 48.7%, by hand |
| 2. facts still true, marked | at most 1%, 300 facts | 0 of 340 (0-1.1%) |
| 3. marks that are right | at least 95% | 285 of 289 by hand, 98.6% (96.5-99.5%) |
| 4. fuzzing | no panic, 2 s, 200 MB | 60,000 random texts and files: no panic; 17 hostile files within the time. Memory was only seen on the four worst files of the review: too little to show |
| 5. prompt hook, worst case | at most 1 s more | 0.3 s more |
| 6. search-quality gates | same output | not run: rule 1 had failed |

135 facts were needed for rule 1. The harness counts one mark as wrong that
has the right version for its file; with it there would be 134.

By hand, four marks on two facts are wrong. "docker-compose runs PostgreSQL
13" was tied to the compose file of the dev container and not to the one in
`contrib/`, a folder that was skipped (two). "The Go module targets Go 1.22"
gave the right version but put the name of a Dockerfile's key beside `go.mod`
(two). Four more marks, on the Elixir and Erlang versions in
`.tool-versions`, spell the name as the Dockerfile does; counted as wrong too,
281 of 289 are right (97.2%) and 129 facts are caught (48.0%).

**How blind it was.** The code's author had not opened the sets, but the
labellers' reports named the repositories and some twenty facts whose labels
were in doubt, and three of the four arrived before the last changes to the
detection, the fourth before the freeze. The labels had one reader each. The labellers knew the projects.

**What it misses.** Of the 136 missed, 101 had nothing recorded when they were
saved and 35 were recorded but got no mark. By repository it goes from 1 of 13
(Terraform and Helm) and 3 of 19 (Maven) to 15 of 17 (Python with
`requirements.txt`). The likely causes, from reading the list and not from
tracing each one: versions in
Maven and Gradle properties and in platform files; several places of which
one still has the old version; CI that is not GitHub Actions; servers in
production, which it leaves alone on purpose; a package whose path changes
with its major version (`go-github/v62`); lock files, which it does not read.

**What it costs**, 300 memories whose version had changed, release build:

| | one manifest, 300 commits | 600 manifests | git hangs | without the feature |
|---|---|---|---|---|
| prompt hook | 0.34 s first, then 0.04 | 0.33 s first, then 0.03 | 0.35 s | 0.03-0.08 s |
| session start | 0.47 s | 0.48 s | 0.38 s | 0.03 s |
| listing all 300 | 0.42 s | 0.43 s | | |
| recall | 0.27 s | 0.26 s | | |
| `hippo tidy` | 20.4 s first, then 8.3 | 20.5 s first, then 9.7 | 5.4 s | 0.15-0.20 s |
| saving one memory | under 82 ms, with a commit | 547 ms | | |

git was limited to 0.4 s for each reply, so a reply that shows many changed
memories marks only the first few and the rest on later ones. git ran while
the engine was locked. Saving read every manifest again.

**For another try.** These 17 repositories are now for development. Precision
was not the problem in either round; what is missing is reach, above all
versions held in properties and variables.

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
- `history-test.json`: the nine test repositories of the first round.
- `history-blind2.json`, `history-blind3.json`: the second and third round.

`truth` holds one label for each commit in `later`: `same`, the new value, or
null (gone, or can't be told). To run a set, clone its repositories in one
folder, each under its `name`:

```sh
HIPPO_HISTORY=$PWD/eval/anchors/history-test.json HIPPO_REPOS=/path/to/clones \
  cargo test replay_history -- --ignored --nocapture
```
