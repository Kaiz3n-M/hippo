# A file that is newer than the note

In eval/pair the agent gave the outdated value of a note as current in 5 of 24 sessions, though a file of the repository said something else since October and the note was from May. Can hippo-mem say so beside the note, and stay silent when it is not sure? Written before anything was measured. No model call in the whole study.

## Why nothing was said in those five

The five notes ("Payout disputes go to Ilse Varga", "at most 4 GB per lesson upload") name no file, script, tool or version. `stale.rs` checks only such references, recorded when the note is saved, and for a note without any it keeps no row, not even the commit. `versions.rs` looks at versions only; people, prices, times and limits are "not looked at" (docs/how-it-works.md). `since.rs` compares notes with notes. In four of the five the agent called `recall`, in one it called nothing; in none did it open a file. So the remark has to stand beside the note in both places, hook and `recall`.

## The ways compared

Common to all: only files that git tracks here (regular files, no links), documents and settings (md, txt, rst, adoc, toml, yml, yaml, json, ini, cfg, conf, properties, and the like), at most 64 KB each, not in the folders that `versions.rs` skips, no lock file, no changelog. A file whose time in the git index is older than the note is out. Nothing is written.

- **A, the date.** The file that shares most words with the note has a commit after the note: "docs/x.md changed after this note".
- **B, the value.** A line about the same thing states another value of the same kind (number with unit, time, weekday, sum), and its file has a commit after the note.
- **C, the line's history.** `git log -p` since the note's date shows that a line which held the note's value was changed to another one, and the file still has the new line. The mark names file, line and new value. Silent if
  - the note's value still stands in a line that fits the note as well or better;
  - the note shares fewer than two words of substance with the line, its headings and its path, beside the value;
  - line, headings or path name an environment, a region or an edition that the note does not (staging, test, example ...), or the other way round;
  - the note speaks of the past or of a plan, or names the new value too;
  - the new value is long, reads as a secret or as an instruction, or git takes too long.

## Development material, all of it used up or invented

1. The 30 matters of eval/pair in three forms: 30 notes outdated by a file; 30 newer than the file and 30 that no file speaks of, plus the other notes of these stores, all of which hold.
2. The repositories of eval/staleness: 183 valid notes; the outdated ones for which no reference shows it.
3. Traps written by hand for this: notes that hold beside a file that changed (another environment, a plan, history, the same value in other words, a list that grew, a moved or reformatted line, an ignored file), and changed ones.
4. This repository's own history: sentences of its documents at older commits, as notes of that day. Those that still stand word for word hold.

The way with the most right marks among those within bars 1 and 2 goes into Rust. Rule changes on this material are allowed and told; afterwards the rule is frozen.

## Bars, for the development figures and for the blind run

| | |
|---|---|
| 1. notes that hold and are marked | at most 0.5%, on at least 300; each told apart |
| 2. marks on outdated notes with the right file and the right value | at least 95% |
| 3. outdated notes, with the new value in a file of the kinds above, that are marked | at least 50% |
| 4. output where there is no such mark | byte for byte as before |
| 5. prompt hook, over the mix of prompts | at most +3% in the median and the mean; prompts with a mark told apart |
| 6. a mark | at most 160 characters |

Bar 1 goes before bar 3: a wrong "outdated" is worse than none.

## The blind run, not before the coordinator agrees

New repositories and notes by a writer who has not seen this rule or the material, frozen with a sha256 before the build is run on them; labels (holds, outdated, by which file and value) come with the material, so scoring is by script and needs no model. One run, no bar moved.

## Development: way C, in Rust (`src/otherwise.rs`)

A and B are measured with the prototype (`ways.py`), C with the test `replay_newer`, which gives git all its time, and with the build itself (`run.py`): the same marks.

| | A, the date | B, the value | C, the line's history |
|---|---|---|---|
| notes that hold and are marked | 803 of 1,490 | 123 of 1,490 | **0 of 1,532** |
| outdated notes marked with the right file and value | 59 of 84 (file only) | 44 of 84 | **53 of 84 (63%)** |
| wrong marks on outdated notes | 4 | 1 | 0 |
| outdated notes said of another place or customer ("For Halvorsen, ..."), which then hold | 192 of 420 | 220 of 420 | 0 of 420 |

- The notes that hold: 270 of eval/pair, 183 of eval/staleness, 81 traps, 998 sentences of this repository's documents (956 for A and B, which saw the documents as they are; for C they were cut into sections, because two of them are longer than hippo-mem reads). On this material the rule was made, so these are no clean figures; the 420 have five fixed beginnings, all with a preposition, which is what the rule looks at.
- Of the five sessions the study began with, three notes are marked now. "Oriane Vask is responsible for publishing the monthly rating list" beside "Publisher of the list: ..." and "table cards and score slips are ordered from Quillby Press" beside "Print supplier: ..." share too few words.
- A second mark on `eval/staleness` is right too: "The Terraform version is pinned to 1.5", now 1.9.
- What else is missed: a value under other words, a time or a sum in a line of two equal ones, lists that grew, a first word that is a name of one word, values in code, changes that nobody committed.

Changed while developing: the note has to have 60% of its words of substance in the line, its headings and its path, not two; what follows "in", "at", "for", "on" has to be there in any case; names too; a line may not be about more than the note says; the same time in another unit is no change; a sentence in the past or with a date is left out. Way C became one `git log -p` for all notes of a reply.

**Time**, the 90 questions of eval/pair as prompts, a third of them on outdated notes, old and new build in turn (on a busy Mac; instructions do not depend on that, but leave out git's own):

| repository | instructions, median and mean | wall, median and mean | prompts with a mark |
|---|---|---|---|
| files with the time of their last commit | +0.2%, +0.5% | +2.4 ms, +9.5 ms of 137 | +44 ms |
| all files new, as after a clone | +0.4%, +0.6% | +20 ms, +21 ms of 158 | +28 ms |
| 28 more documents, all new, just under the limit | +3.8%, +4.4% | +29 ms, +24 ms of 118 | +42 ms |
| 321 more documents, all new: over the limit, silent | +0.1%, +0.1% | +0.7 ms, +1.1 ms of 140 | none |

The first version cost 4.3% there and 49% with 321 documents; hence the hand-written word splitting and the limits (256 KB changed on this disk since the note, 4 MB and 600 files in all, else silence).

| bar | development |
|---|---|
| 1. false marks | held: 0 of 1,532 |
| 2. marks that are right | held: 53 of 53 |
| 3. caught | held: 63% |
| 4. otherwise the same bytes | held where compared: 73 of 73 and 90 of 90 prompts without a mark |
| 5. time | **held only in the median, and only where files keep their time; missed in the mean (+7%) and after a clone (+13%)**. It is the git call: about 25 to 45 ms, when a line looks as if it said otherwise |
| 6. length | held: at most 110 characters |

## Decided after these figures

- Bar 5 stays as it is, for all prompts: a bar is not changed after the figures are seen. The question to git goes out of the prompt's way instead. If the bar still cannot be held, marks come in `recall` only.
- The blind material is written by somebody who has not seen the rule.

## git asked while nobody waits (`src/changed.rs`)

The hook at the start of a session and the one after a reply compare hippo's version, the commit, the time of git's index and the state of the notes with those of the last look. If one is new they start `hippo-mem look-again`, detached. It runs the same rule over all notes of the project (the newest 5,000, 30 seconds at most) and leaves the findings in `changed/<check sum>.json` in hippo's folder. The prompt hook reads only that file and the one document a finding is about.

- A finding counts while the note, its day and the document are what they were, by check sum. Else nothing is said until the next look.
- The file holds numbers, paths, places in a line and check sums; no word of a note or a document. Whether a line may be shown is asked again when it is shown. It is not in the repository nor in the database, may be deleted at any time, and goes with `uninstall --data`.
- One look at a time for a project (a lock the system lets go of); the file is replaced whole, so a second session reads the old one or the new one.
- `recall`, from an agent or the command line, reads the file too. It asks git itself while something is new since the last look, and about a note whose finding no longer counts.
- The former value is told only where it stands in the note word for word: 4 marks of the 2,506 notes lost their "not ...". Nobody waits for the look, so it reads all of the 4 MB, not only 256 KB of what is new on this disk.

The rule itself is as before: note by note and all at once it gives the same marks as the table above (0 of 1,532; 53 of 84; 53 of 53).

**When it is marked in the prompt hook**, 84 outdated notes of the development material, each brought up by its prompt (`blind.py` on that material; 10 small repositories):

| | marked |
|---|---|
| nobody has looked yet: the first prompt after an update that comes before any session start or reply | 0 of 84 |
| the very first session, prompt right behind the start hook, without a pause | 53 of 84 (63%) |
| later in that session | 53 of 84 (63%) |
| first prompt of the next session, nothing new in the repository | 53 of 84 (63%) |

So what `recall` marks the hook marks too, as soon as a look has ended: a median of 0.2 to 0.3 s after the start of the session, 1.1 s at most, on a busy Mac. In a store of 3,985 notes on this repository's documents it took 11 s; there the first prompt after a commit can come too early, and a finding whose document that commit changed is silent until the look has ended.

**What it costs**, instructions of the hook itself, the 90 questions of eval/pair, on a busy Mac (`cost.py --count`; the hook no longer starts git for this, so nothing is left out). Wall time, which bar 5 is about, is still to be measured on a quiet one:

| | median | mean | most |
|---|---|---|---|
| prompt, all 90 | +0.11% | +0.12% | +2.2% |
| prompt with a mark (17) | +0.33% | +0.42% | +2.2% |
| 321 more documents in the repository, all 90 | +0.10% | +0.18% | +1.6% |
| start of a session, nothing new | +1.1% | | |
| after a reply, nothing new | +2.7% (2 of 71 million) | | |

`recall` through the server, 119 of the prompts as queries, wall time beside the build without marks, on the same busy Mac: +2.7 ms in the median when a look has ended, about +150 to +230 ms (at most 520) when it has to ask git itself, which is until the first look after a commit or a new note has ended.

**The same bytes.** 3,640 prompts of the earlier studies, each on a fresh copy of its store, build without marks against this one: all the same. They run outside a repository, so they show that nothing else changed. In repositories: all 235 prompts of `blind.py` on the development material before anybody has looked, 163 of 163 without a mark after the look, and the 72 with one are the same but for the mark and the line that asks for a newer note.

## The blind run

The bars are those above, unchanged. Rule and runner are committed before the material is opened, and neither is changed for it.

Material: `build.sh <folder>` makes repositories with dated commits; `notes.jsonl` has a note a line with id, repo, text, saved_at, prompt, truth ("holds" or "outdated"), kind and, for outdated ones, file and value. The labels come with it, so scoring is by script. Its sha256, as `blind.py` prints it, is written here before the build is run on it.

`HIPPO_MODELS=... blind.py OLD NEW MATERIAL OUT --show`, once. Bars 1, 2, 3 and 6 are for `recall "#12"`, where every note is asked for; bar 4 for its prompts through the hook; how many outdated notes the hook marks at the first prompt and later is told beside them. What decides:

- A mark on a note that holds is false, whatever it names. A mark on an outdated note is right if it names the file of the label and its value shares a word or a number with the label's; one that shows no value is right by its file and counted apart.
- An outdated note whose value stands in no file of the kinds above is told apart by its kind, not taken out of bar 3 by hand: the figure over all is the one that counts.
- hippo's older marks (a file, script, tool or version that a note names) are not counted for or against.
- If the runner breaks on the format, the format is mended, not the rule; that is told.

Bar 5: `cost.py OLD NEW SITES MATTERS OUT --dated` and without `--dated`, on a quiet machine, wall time in the median and the mean over all prompts. If it is missed, the marks come in `recall` only.

The material, before any build was run on it: 400 notes (320 hold, 80 outdated) in 8 repositories, by `digest` in `blind.py` 74151072318951a3f0f0ba5141d28f9fd1f98ddd6c0da3c4d46bda8fb54ca6ef. Its writer calls one kind of near miss, `near-similar-line` (137 notes), uneven: it is told apart as well. The build: sha256 cc378386…, compared with p-parts' 0e51cd3a….

## Result of the blind run, 29 December 2026: bar 3 missed by far, the rule is not taken

| bar | blind |
|---|---|
| 1. notes that hold and are marked | 0 of 320, held |
| 2. marks that are right | 1 of 1; one mark shows nothing |
| 3. outdated notes that are marked | **1 of 80 (1.2%), at least 50% was needed: missed** |
| 4. otherwise the same bytes | held: 392 of 392 without a mark, 8 of 8 with one |
| 5. time | not measured, as bar 3 is missed |
| 6. length | 69 characters at most, held |

The 63% of the development material say nothing about notes as people speak: these notes were written the way a colleague talks ("four pounds twenty", "half three", "a day ahead"), the files say `4.50`, `03:00`, "two full days". The rule wants the note's words in the line. No false mark in 320 means little beside one mark in all.

The run went through once; its scoring stopped at a field name (the material says `now`, the runner read `value`, since the coordinator had described the format differently to the two sides). The saved answers were scored with that name read as the other and nothing else changed; the start-to-look times were lost with the stop.
