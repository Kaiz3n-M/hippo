# Asking about a note when its file changes

**Not shipped: the blind run missed bars 1 and 2 (last section).** This folder is the record. `src/edit.rs` and the rest of its code are not here but on the branch `p-edit`, so the scripts need a build from there.

`eval/newer` (branch p-stale) let hippo-mem judge whether a note is outdated and caught 1 of 80 notes written as people talk. Here the agent judges. hippo-mem only notices the moment: the agent changes a line, and a note is about that line. "You changed docs/fees.md:12. Note #31 says '...': does it still hold? If not, replace it." A needless question costs a short line and says nothing false.

Written and committed before any code and any measurement. No model provider is asked anywhere in this phase.

## What there is already

After each command and edit Claude Code asks the running server (`src/look.rs`, the second look): it searches with the path and the **new** text, and a gate that was fitted on rules and commands says a note after about 6% of them. A note tied to a file (`paths`) comes without a search. Each note once for each context, five at most. It says: "If the edit goes against it, put it right now." For a note that the edit has just made outdated that is the wrong advice: how often it is given is counted here. The branch p-solved adds one more word at an edit, how a problem in this function was solved.

So the question goes into the same tool, one word of hippo-mem to an edit: the note tied to the file, then the question, then p-solved's, then the search. A note that was asked about is not told by the search later in the session, and is asked about once. It may have been shown before: that it was read does not say that it was checked.

## The ways compared

An edit is what the agent's `Edit` has: a path, old text, new text. Lines in both are taken out. Without a line that was removed or replaced there is no question; nor if only spaces, case or punctuation changed.

- **T, today**: the second look as it is.
- **A, together**: the encoders' search with path, nearest heading or key above, old lines and new lines in one text.
- **B, apart**: a search with the old lines (and path and heading), another with the new ones. A note counts by the old ones; what the new ones add is whether it fits them less.
- **C, read in pairs**: the first few of B, each read by the reranker with the old lines and with the new ones.

Each gives an order (is the right note first or second?) and a score, over which it asks. The score is set on this material, leaving out the repository it is tried on.

## Material, all of it for development

1. `newer-blind`: 8 repositories, 400 notes (80 outdated, 320 hold), now open. The store at a commit holds the notes saved before it. Each commit is a session, each hunk an edit. The commit that changed the fact is the last one after the note's day that brought the label's value into its file.
2. Ordinary commits of public history that is on this Mac: this repository and NousResearch/hermes-agent. For each a few dozen notes written by hand as a colleague would say them, from files at an old commit, before anything is run. Every question asked there is read and judged by hand. (The author knows the idea; so these are no blind figures.)

A question is **right** if the edit made the note outdated, for good or until it was changed back; else it is **needless**.

## Bars, for the development figures and for a later blind run

| | |
|---|---|
| 1. outdated notes that are asked about at the commit that changed the fact, among at most two named | at least 50% |
| 2. where the documents are full of what the notes are about (material 1): notes named that are needless | at most half of all named, and at most one for 10 edits |
| 3. ordinary commits (material 2): needless questions | after at most 3% of the edits and in at most 10% of the commits |
| 4. length | at most 400 characters for one note, 600 for two; at most 3 questions a session |
| 5. time, in the server that runs already | nothing to ask: at most 10 ms in the median, 50 ms in nine of ten; with a question: at most 100 ms in the median. Session start: at most +3% |
| 6. everything else | no question: the bytes of today. Nothing written to the store; no secret, no instruction-like note shown; silent while paused |

If bar 2 or 3 is missed at a score at which bar 1 holds, the way is not taken: bar 1 alone is easy.

**Not answered here**: whether an agent that is asked does replace the note, and whether questions distract it. That takes sessions with a model, later, if these bars hold.

Changes that came with `git pull` are looked at only if the edits hold up: the same search over the hunks between the last commit seen and this one, at session start, three questions at most.

## Results of the development phase

By `read.py` (what every way needs), `ways.py` (the ways and the gate) and `replay.py` (the build itself, called as the hook calls it; it is in commit "Ask about a note when the line it is about was changed", `blind.py` took its place). No model was asked. **These are development figures**: way, features and score were chosen while looking at this material. Only a blind run can say what it is worth.

**The right note, of 80** (by the nearest of the changed lines, moved files left out):

| | first | first or second |
|---|---|---|
| T, today's search (path and new text) | 15 | 24 |
| A, old and new together | 47 | 64 |
| new line with its place | 47 | 58 |
| B, old line with its place | 58 | 65 |
| B, old line alone | 61 | 66 |
| C, the first of B read in pairs with the old line | 61 | 64 |

So the old line says most. 13 of the 80 facts change by a file that is moved or rewritten under another name, which an edit does not show.

**When to ask.** A gate for each way, tried on the repository it was not fitted on. A, B and C each alone meet bars 1 to 3 at no score. B and C together do from -0.2 to 0.25; 0 is taken:

| at 0 | | bar |
|---|---|---|
| asked about at the commit that made it outdated | 41 of 80 (51%) | 50% |
| needless, material 1 | 8 of 59 named, after 8 of 116 edits | half; 1 in 10 |
| needless, ordinary commits | after 39 of 3,306 edits (1.2%), in 29 of 410 commits (7.1%) | 3%; 10% |

Bar 1 is met by one note. That is no margin for a blind run.

**The build** (`src/edit.rs`, weights from all of the material, so a little flattered): 43 of 80 (54%); needless 8 of 61 named, 8 of 116 edits; on ordinary commits after 33 of 3,373 edits (1.0%), in 23 of 410 commits (5.6%).

The needless ones in material 1: twice a value that came back to what the note says, five times a line in which something else changed (backups at another hour, still for 35 days), once a reworded line. On ordinary commits every question was read and all are counted as needless, though two are arguably right ("Forgetting something removes what it had replaced too", where that sentence of the documentation was changed; the way to run the tests, where a guide now says it); 7 of the 40 notes named are "the npm package is called hippo-memory" at the table row with the version, once for every release. A question that was answered with "still holds" is not remembered beyond the session.

**Characters**: one note 293 in the median, 355 at most; two 371, 422 at most; the program cuts the note to keep to 400 and 600. 25 characters for an ordinary commit, 144 where the documents are full of notes.

**Time: bar 5 is missed as measured here**, on a Mac with other work (load 7 to 15), the server at low priority with two threads:

| ordinary commits | before | with the question |
|---|---|---|
| no question, median | 0.4 ms | 50 ms (bar 10) |
| no question, nine of ten | 78 ms | 134 ms (bar 50) |
| a question, median | | 137 ms (bar 100) |
| added to an edit, median and nine of ten | | 0.5 and 94 ms |

The second look alone is over 50 ms here too, so the numbers for a quiet Mac have to come from a quiet Mac. The encoders take the most, 20 to 50 ms for a text here. A look at the words first, which costs nothing, stops half of the lines, and asking the encoders about three lines at most did not help. If it is still over the bar on a quiet Mac, the search could run after the hook has answered, and the question come with the next call.

**Everything else.** Where nothing was asked, both builds said the same in every case. Of notes the edit had just made outdated, the second look still told 6 with "put it right now" on material 1 before, 2 with the question in front of it. Tests cover: asked once, two at a time, three in a session, cut to length, no instruction-like note, no secret, no file outside the project.

**p-solved** comes after the question and before the search. Notes tagged `solved` are never asked about.

**Not built**: changes that came with `git pull`. It waits for a blind run that holds.

**Next**: material by somebody else after `FORMAT.md`, one run, the bars above. The build for it must be the one that exists now.

# After the hook has answered

Decided on these figures: bars, rule, features, weights and score stay as above (the material is spent for choosing). The hook answers at once, the search runs afterwards in the server, and the question comes with the session's next command or edit, or at the end of the reply at the latest.

**What was built** (`src/edit.rs`: `Later`, `work`, `due`). The hook reads the file as the edit left it and puts the edit in a queue; one thread searches, and has the engine only for the short steps between the models. What it finds is left in the session's folder: the note's number, the path and line, and marks (hashes) of the note, of what the line said and of what it says. No text of the edit or the note. The next hook of that session checks it again and asks.

| in between | |
|---|---|
| the change is undone, by an edit or a command | not asked, nor is the edit that undid it asked about |
| the line is changed once more by an edit | asked about the line as it stands now; if it is back at the start, not asked |
| the line is changed otherwise (a command, another program) | not asked while it reads differently |
| lines come or go above it | asked with the line's number now |
| the note is replaced, forgotten, expired or another project's | not asked |
| a note saved after the edit | never asked about for that edit |
| paused after the edit | silent, and asked when saving goes on; an edit made while paused is never asked about |
| two sessions | each has its own; a subagent's question goes to that subagent only |
| the call that comes next failed | the question waits for the one after |
| the session ends, or goes on later | nothing; what is older than an hour is dropped |
| the server ends | what was found is still asked at the end of the reply; a search in progress is lost |
| no server | no question, as there is no second look |

Not asked about at all: a file that git leaves out, a path that names something on the never-save list or reads as an instruction. The note told for the call itself, if there is one, comes beside the question.

`between.py BIN` goes through these with the build and its models: 18 cases, all right. Unit tests cover them too, the pause among them.

**One thing is lost by it.** The second look answers before the question is there, so on material 1 it again tells 6 notes with "put it right now" that the edit has just made outdated (2 when the question went first). The question follows with the next call.

**The same questions as before**: 43 of 80, 8 needless of 61 on the open material; on ordinary commits after 33 of 3,373 edits, in 23 of 410 commits.

**Too late, or never** (`late.py`): in 418 edits of the sde-bench sessions the next hook of the session came 0.26 s after the edit at the soonest, 1.7 s in the median. A search took 0.06 s in the median and 0.15 s at most (0.31 on ordinary commits). None would have been late; five times as slow, 0.9% would, and come one call later. None of the 418 was the last call of its session: agents there always ran a test after it. So how often the end of a reply has to ask is not known from this; it costs one more turn of the agent.

**Instructions** (`timing.py --count`, 600 ordinary edits, in millions): the hook takes 0.33 more than before for the same edit (0.32 to 0.35), where it took 2.2 in the median and 1,727 in nine of ten, as the second look's own search does. A call that brings a question takes 4.4. The search nobody waits for: 1.3 in the median, 2,300 in nine of ten, 6,400 at most.

**Time**, 160 ordinary edits at a load of 5 to 6, so not the official figure: nothing asked 0.6 ms in the median (bar 10) and 53.7 ms in nine of ten (bar 50), where the build without the question has 53 too; a call that brings a question 0.8 ms (bar 100); 0.1 ms added to the same edit. Every hook of an edit said the same as the build without the question. A quiet Mac decides: `timing.py NEW OLD RAW OPEN`, which starts below a load of 4 only. The nine-of-ten bar depends on the second look as it is, which the control shows.

**The blind run** goes by `blind.py`: `check`, `run` (answers are saved for each commit before anything is scored; it goes on where it was cut short), `score` (writes what has to be read by hand, then counts). Tried from one end to the other on the open material in the format of FORMAT.md, and cut in the middle.

## The blind run: fixed before it

Material: 400 notes (80 outdated, 320 that hold) in 8 repositories, written from FORMAT.md alone by somebody who has not seen the rule; sha256 of `notes.jsonl` 5f5785987de5b93b7244589101697c40f69ff58d8e41a9b08579c8e880c8687d, of `build.sh` b00a6ec3f656e60c0e02025eebaaffd544598ef20ededf0c2b28d17c309ea18e. Build: sha256 e93c48a803e0fbfe2011b57d860dd8adc3c94a8a04426e525947d7ab9451743b. One run. `to-read.json` is judged by somebody who wrote neither the program nor this plan, before anybody has seen a count.

## Result of the blind run, 30 December 2026: bars 1 and 2 missed, not shipped

| bar | blind |
|---|---|
| 1. asked about at the edit that made it untrue, at least 50% | **36 of 80 (45%): missed** (text 25 of 40, code 4 of 19, settings 5 of 17, rewritten or moved 2 of 4) |
| 2. needless: at most half of those named, one for 10 edits | **54 of 102, one for 4.3 edits: missed** |
| 3. ordinary commits | not measured by this material |
| 4. length | 375 characters at most: held |
| 5. time | not measured on a quiet machine, as the bars above are missed |

67 questions were not explained by the labels. An agent (a model) that wrote neither the program nor the material read them without having seen a count: 13 right, 54 not. Without that reading it was 35 of 80 and 67 of 102. One run. In code and settings, where a line holds little but a name and a number, the search finds too little.
