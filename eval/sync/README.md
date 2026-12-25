# Your own memory on all your machines

**Not in hippo: dropped after its third run.** This is the record; the program code it names was left out of the repository, so the
scripts here do not run against a released hippo.

`hippo sync on <folder>` keeps the user's own (`global`) memories the same on
every machine, through a folder that something else already syncs. This file
holds the pass/fail rule, written and committed before anything was measured,
and then the results.

## What is tested

- **Statement**: a global memory's key and text. The same statement on two
  machines is one memory. Cues, tags and `avoid` belong to it and may differ
  for a while.
- **Forget beats everything said before the machine heard of it.** A statement
  forgotten on one machine goes everywhere, also where it was said on its own.
  It lives again only if it is said on a machine that had already heard that
  it was forgotten. Another wording, or an edit made apart, is another
  statement and stays.
  Forgetting a memory also forgets the texts it had replaced, as `forget`
  always did; those live again only if said on a machine that had heard they
  were replaced or forgotten. (This sentence was added while building, on
  development seeds, before the run that counts.)
- **Edits made apart**: both values stay, on every machine, marked as saved
  apart, until one is saved again under the key (or replaces the other).

## The rule

Every point must hold; a miss is written down, not argued away. Bars are for
one run of the finished program, seeds chosen before (`20261224` onwards).

1. **Simulation, zero failures.** At least 3,000 runs of the release binary as
   separate processes: 3 machines, each with its own HOME, HIPPO_HOME and its
   own copy of the folder; 15 to 40 steps each of save, save under a key,
   replace, forget by id, tidy, sync, and delivery of files that is late,
   lost, doubled under conflict-copy names, cut short, out of order (an old
   version after a newer one) or damaged; clocks up to 400 days apart; one
   machine without any delivery for most of the run; in a part of the runs a
   database put back from a backup, or one database copied to two machines.
   In the end every file is delivered and each machine syncs until nothing
   changes, at most 6 rounds. Then, judged by a log the driver keeps itself
   of who had heard of what:
   - a. all machines list the same global memories (key, text, tags, date);
   - b. no forgotten statement is live unless it was said again after hearing
     of it, and none is left in the text of any machine's own file;
   - c. every statement said is live, or was forgotten or replaced by someone,
     and what replaced it is live or was itself replaced or forgotten;
   - d. no command fails or prints a panic;
   - e. two values given to one key by machines that had not heard of each
     other are both live and marked, unless one was replaced or forgotten.
2. **Nothing that should not be there.** In the same runs every machine also
   holds project, session and dated memories and a secret in global memory:
   none of them in what the files say, in any run; and no memory text readable
   in the raw bytes of the folder. No file outside `hippo-memory/` in the
   folder is made or changed.
3. **Hostile files.** 2,000 generated files, both random or damaged ones
   and well-encrypted ones with malformed content (huge numbers, wrong types,
   odd ids, links, a pipe, a folder, a file over the size limit): no panic, no
   memory lost, nothing written elsewhere, `sync` ends within 5 s each. Files
   not made with the key change nothing.
4. **Off means off.** With sync never turned on, a scripted session (hooks,
   MCP calls, CLI) gives the same bytes from this build and the one before it:
   replies, tool definitions, and the database's schema and rows (vectors of
   chance columns `rev` and `epoch` left out).
5. **Latency.** Prompt hook with 1,000 global memories, 60 interleaved pairs,
   sync on against the build before: median at most 2 ms more, with nothing
   new and with a changed file of another machine waiting. Session start with
   nothing new: at most 5 ms more.
6. **Upgrade and back.** A store made by 0.16.0 is opened here, synced, opened
   by 0.16.0 again (list, save, forget, recall), then here again: every memory
   not forgotten is there each time, what 0.16.0 saved and forgot reaches the
   other machine, nothing forgotten returns.
7. **Two servers.** Two `hippo serve` processes and the CLI on one machine
   save, forget and sync at the same time, 50 rounds: no error, no lost
   memory, the machine's file equals the database at the end, and another
   machine reads the same.

Ship if all seven hold. Hold if only 5 misses. Otherwise not in this form.
No model is called for any of it.

## First run (commit 40ee3a2, 2026-12-24): point 1 missed

| Point | Bar | Result |
|---|---|---|
| 1 | 0 failures in 3,000 or more runs, at most 6 rounds | **missed**: 1 of 3,500 runs (seeds 20261224 to 20264723) failed 1c; at most 3 rounds |
| 2 | nothing hidden or readable in the folder | met in all 3,500 |
| 3 | 2,000 hostile files, 5 s each | met; 20 files at a time, slowest `sync` 0.05 s |
| 4 | byte-identical when off | met: 29 replies, 31 schema objects, 10 tables |
| 5 | prompt +2 ms, session start +5 ms | met: medians +0.2 ms with nothing new, +1.2 ms with a changed file, session start -0.1 ms |
| 6 | 0.16.0 and back | met |
| 7 | two servers and the CLI | met: 200 saved, 68 forgotten, 132 the same everywhere |

Session start with a changed file waiting has no bar; it took 38 ms more.

Seed 20262621: a memory that was live was lost on all machines, though it had
been said again after hearing that another machine once replaced it. By the
rule this form does not ship.

### Why, and what was changed

One machine had replaced the memory before sync was on, so the others only
heard of it as history, which loses to a live copy (`Past` in
`src/sync/file.rs`). Saying the live copy again changed nothing in the
database, so nobody was told; when the first machine later forgot its history,
the live copy went with it. Now a statement carries how far such history got
(`heard`), and saying it again counts from there. The unit test
`what_was_said_again_outlives_another_machines_history` fails without this.

Development runs after that (4,000, seeds 2000 to 5999) found one more, 1a:
two machines of which one was set up from a copy of the other's hippo folder
write one file, and could write over each other for ever, each giving its own
account of what replaced a memory before sync was on. The memories themselves
agreed. The first account now stays; the unit test is
`two_machines_that_write_one_file_settle`.

The next round (seeds 10000 on) found a third, 1b, three times in 2,400: when
two machines replace each other's values, hippo itself brings one back so
that not both are gone, and that counted like the user saying it again. So it
outlasted a machine that forgot it at the same time. What hippo brings back is
now a stage of its own (`Back`): forgetting ends it, unless the user has said
it again (unit test
`what_hippo_brings_back_goes_when_forgotten_and_stays_when_said`). From here
the driver also has a dense mode (`SIM_DENSE=1`): four or five texts in all,
so that machines contradict each other all the time.

### Terms of a second run

Written before it. Same rule and bars, all seven points again, on the fixed
program; the first result stays above. As the first run found one failure in
3,500, the second simulation is 10,000 runs on seeds nothing has seen,
30000000 to 30009999, and 3,000 more in dense mode, 40000000 to 40002999:
zero failures in both. There is no third: if it misses, sync does not ship in
this form.

## Second run (commit bd618e2, 2026-12-24): points 1 and 5 missed

| Point | Bar | Result |
|---|---|---|
| 1 | 0 failures, at most 6 rounds | **missed**: 1 of 10,000 runs failed 1c (seed 30008538); dense mode 0 of 3,000; at most 3 rounds |
| 2 | nothing hidden or readable in the folder | met in all 13,000 |
| 3 | 2,000 hostile files, 5 s each | met; 20 files at a time, slowest `sync` 0.04 s |
| 4 | byte-identical when off | met: 29 replies, 31 schema objects, 10 tables |
| 5 | prompt +2 ms, session start +5 ms | **missed**: prompt with a changed file waiting +4.6 ms (median of the pairs' differences; +3.9 ms between the medians). Prompt with nothing new -0.8 ms, session start +0.4 ms |
| 6 | 0.16.0 and back | met |
| 7 | two servers and the CLI | met: 200 saved, 68 forgotten, 132 the same everywhere |

By the terms above, sync does not ship in this form.

**The failure in point 1.** The driver gives one step in twenty of a synced
machine to 0.16.0. Here 0.16.0 was told again a memory it already had. It
answers "already known" and writes nothing, so the later hippo cannot know of
it, and when another machine forgot the history that memory was in, it went
everywhere. The program cannot mend this for a version already released. Only
a different promise could, one that leaves out what an older version was told
again; that would need a new rule and a run of its own.

**The miss in point 5.** Another program was loading the machine (load about
20, the baseline hook at 79 ms instead of 50). Three repeats afterwards, for
diagnosis only, gave +1.7, +1.9 and +1.9 ms with a changed file waiting and
+0.8, +1.3 and +2.0 ms with nothing new. So part of it may be the load, but
one or two milliseconds seem to be real, and close to the bar. The hook does
not sync; where they come from was not found.

Session start with a changed file waiting, which has no bar, took 42 ms more.
Development runs on the final program, before this: 5,000 and 3,000 dense, no
failure.

## Development after the second run: where the milliseconds go

Not a counted run; nothing above changes, and sync still does not ship in this
form. Measured with `prompt.py`: arms in a random order each round, on a
machine other work kept at a load of 9 to 24.

**Prompt hook: no cost found.** 250 rounds, 1,000 global memories, ms of wall
time, difference from the build before pair by pair:

| | median | quartiles | 95% interval of the median | instructions |
|---|---|---|---|---|
| build before, against itself | -1.0 | -7.7 to +6.1 | -2.1 to +0.8 | 515.3 M |
| this build, sync never on | -1.3 | -8.6 to +5.8 | -2.6 to +0.2 | 516.3 M |
| build before, on a synced database | +0.2 | -6.6 to +5.7 | -1.4 to +1.5 | 516.2 M |
| this build, sync on, nothing new | -1.5 | -9.7 to +4.5 | -2.9 to -0.2 | 515.9 M |
| this build, sync on, changed file waiting | -0.9 | -8.2 to +5.9 | -2.7 to +0.2 | 516.8 M |

Instructions differ from the build before (515.5 M) by 0.3% at most. The
method of point 5, 60 pairs in turn, was also repeated 20 times with the build
before against itself: its medians ran from -5.5 to +7.0 ms. With sync on
(nothing new) they ran from -4.2 to +2.5; over all 1,200 pairs sync on was not
slower. So +4.6 ms lies within what this method gives for no difference at
such a load, and the sentence above that one or two milliseconds seem to be
real is not borne out. A bar of 2 ms needs more pairs or a quiet machine. The
recorded miss stays a miss.

**Session start with a changed file: +45 ms, now +18 ms.** About 32 ms went
into writing this machine's file, of which some 20 into the first random
number of `aws-lc`, which gathers its own from the processor's timing in every
new process. Nonces and keys now come from the operating system's generator
(`getrandom`, in the program already); the cipher and the form of the file
are as before. Two runs of 25 rounds each: +44.7 and +45.7 ms before, +19.6
and +17.1 after. What is left is reading, comparing and writing 1,000
memories.

## Third rule: a narrower promise, and the last try

**In force since 2026-12-25, for the frozen commit 2c97d49** (its program is
that of 10a4a5b). Written here before anything was measured under it.

Who agreed to what: an independent reviewer read three states, d3c8eff, 0961347
and a401138. After the last one the reviewer asked for two changes before a
freeze: the loss when a new key is taken, and the event that never happened.
Those, and everything else changed since a401138, were read and agreed by the
coordinating session, which also agreed to the freeze. The independent reviewer
has not read them again.

### What is promised, before and now

- **Before** (both runs above): sync is reliable whatever version of hippo
  writes to a synced store. The simulation gave one step in twenty of a
  machine that syncs to 0.16.0.
- **Now**: sync is reliable only when every machine that shares the folder,
  and every hippo that writes to a synced store, runs the version that has
  sync or a later one. `hippo sync on`, the message on joining from another
  machine, and docs/cli.md say so.

**Why it was changed: the wider promise failed, twice.** The first run missed
point 1 for a fault in the program, since mended. The second missed it because
0.16.0 was told again what it knew and left no trace of that; no later version
can mend it. (The second run also missed point 5.) The promise was made
narrower after those failures and because of them, so passing this rule does
not make the first two runs passes, and it says nothing about stores an older
hippo also writes to.

Four limits belong to the promise, and docs/cli.md says each:

- **An older hippo's `forget` does not hold.** To the database it is a plain
  deletion, the same as an accident or another program's. After the review of
  0961347 only what a hippo with sync forgets counts as forgotten; everything
  else that goes comes back, and `hippo sync` says how many. We looked for a
  sure sign of an older `forget` and there is none. So point 6 asks for less
  than it did, on purpose: before, the forgetting of 0.16.0 had to reach the
  other machine.
- **Copied machines and old backups.** Two machines set up as copies of each
  other write to one file. If the service keeps only one of two versions, and a backup of the
  database is put back on one of them, what that one had saved since and no
  other machine had read can be lost. Where it keeps the second as a conflict
  copy, that is read, also when the other one has made a new key, if it is
  there before the new key is given.
- **A file that comes after the new key** and was written with the old one, by
  a machine that is gone, opens only with the old key. hippo does not keep
  that one: it names the files it cannot read before the key goes, and shows
  the key. With it, `hippo sync on <folder> --key` reads them later.
- **While sync is off** on a machine, what is both saved and forgotten there
  is not known to the others, as from before sync was first on.

### The rule

All of it with the frozen commit: `git archive` of it, built with `cargo build
--release` and a target folder of its own (in a shared one cargo can take an
earlier build for this one), and the same with `strict.sh` given its hash. No other change to
the program or the drivers after that. Numbers of runs are exact, not "at
least". A run that ends in a timeout or an error of the driver counts as
failed. The points:

1. **Simulation, zero failures**, with the new version only: exactly 10,000
   runs from seed 60000000 and exactly 3,000 in dense mode (few texts) from
   seed 70000000, at most 6 rounds. 1a to 1e as in the first rule, with three
   changes, all made during development:
   - *1a also compares cues*, and nothing is left out of it.
   - *1b, forgotten with what replaced it.* A text that was replaced and then
     deleted from the history must not be live, **unless** two machines that
     had not heard of each other replaced each other's (a by b here, b by a
     there, directly or over others). Then 1c wants one of them live. Said one
     after the other on machines that knew, 1b holds as before.
   - *1b, off.* What was saved and forgotten while sync was off is treated as
     from before sync was on.
   And in each of these, in the runs that count:
   - f. *No older hippo took part*: no machine says that one did, except
     those on which another program deleted rows (l).
   - g. *Rows are lost* on one machine, a fifth, half or all of its global
     memories, in half the cases with a part of what sync remembers, and
     sometimes so that ids are given out again: after its next sync that
     machine lists exactly what it did before, and nothing goes elsewhere.
   - h. *A slow folder*: while one process syncs through it others save,
     forget and replace on the same machine; none fails, and when all have
     ended the file says what the database does, with nothing run after them.
   - i. *The folder is late*: a machine is turned on before the folder has
     arrived and makes a key of its own. It says that no other machine is
     there, and all holds once it has the right key.
   - j. *One machine masks more* (a quarter of the runs; `strict.sh`): the word
     is in no live memory in the end and never in that machine's file, and
     what is left of each text is live unless somebody replaced or forgot
     it. (Once forgotten it may be live again, if the full text was said
     elsewhere: so 1b, and "said last" of 1c, are not asked of these texts.)
   - k. *A new key* is made on one machine. The others get it at once or go on
     with the old one for a while, and in three cases of ten a backup from
     before it is put back on the first. When a machine takes the new key, what
     any file in its folder said under the old one is known there at once, also
     if its own file is damaged then; if sync was off, or the folder has moved,
     when that file came; and if, of two copies of a machine, the other has the
     new key, its file has taken the place of this one's, which is a conflict
     copy, and the database is an older backup.
   - l. *Another program deletes rows*, one to three, all, or some in two to
     four steps with a sync after each: after each sync the machine lists
     exactly what it did before, and says that another program wrote there.
   - m. *Files not downloaded yet*, another machine's and sometimes its own:
     commands go on without them and say so, and never write over its own.
   - n. *Cues given again*: where each who gave them knew of those before, the
     last ones are there on every machine. (Nothing in hippo edits tags; they
     differ when one thing is saved apart, and 1a compares them.)
   - o. *Off and on again*, with things done between, with and without giving
     the key it had, in four cases of ten with every other file damaged
     meanwhile; and *the folder moved*, with its files or empty: sync goes on,
     and its file is gone from where it was.
   - p. *A command is killed* while it saves or syncs: what it saved is there,
     and what it left in the folder is cleared after ten minutes.
   - q. *A memory moved to a project*: `hippo project move` refuses, says so,
     and the memory stays on every machine.
   - r. *Servers*: each machine has one in 12 runs of 100, that stays open
     through all of this and takes most of its saves and forgets.

   **Each kind of event** (the list EVENTS in `sim.py`) must have happened at
   least once per hundred runs: 100 times, 30 in dense mode. If one did not,
   the point is missed. It is counted when its effect was seen, not when it was
   tried: a row changed, a file differed and a command then read it, a process
   was still running or was really killed, the new key met something only the
   old one opened. Without `SLOW_LIB` or `STRICT` the driver does not run.

   *Beside it, not counted:* exactly 3,000 runs from seed 80000000 and 1,000
   dense from seed 90000000 in which 0.16.0 and 0.17.0 do one step in twenty of
   a machine that syncs. Their failures are published in the same table, with
   how many machines noticed the older hippo: this is what breaks when the
   promise is not kept. (There an older hippo's `forget` not holding is
   expected, and counted as what the user would see: a failure.)
2. **Nothing that should not be there**, as in the first rule, in the runs of
   point 1.
3. **Hostile files**, as in the first rule: exactly 2,000. And `rest.py damage`:
   10 of 10, 60 in six steps, 100 and all of 300 memories deleted by another
   program come back and leave the other machine alone, and 260 forgotten by
   hippo go everywhere.
4. **Off means off**, as in the first rule.
5. **Latency**, with `prompt.py`: 1,000 global memories, arms in a new random
   order each round, wall time, differences from the build before within a
   round, and the 95% interval of their median.
   - *Control.* The build before is also measured against itself. If that
     interval is not within 1 ms of zero (2 ms at session start) the noise is
     too large to tell, and the program shows nothing else. That is not a
     pass. It may be measured again on a quieter machine, three times in all,
     each reported. The control alone decides whether to repeat, never the
     arms with sync. If it cannot be told in three, the point is missed.
   - *Prompt hook*, exactly 2,000 rounds: the upper end of the interval is at
     most 2 ms, with nothing new and with a changed file waiting.
   - *Session start*, exactly 600 rounds: the upper end is at most 5 ms with
     nothing new, and at most 30 ms with a changed file waiting. This last bar
     is new and was set knowing +17 to +23 ms from development.
   An interval that reaches over a bar misses it, also when its median does not.
6. **Upgrade and back**, once with 0.16.0 and once with 0.17.0: a store made by
   the old one is opened here, synced, opened by the old one again (list, save,
   replace, forget, recall), then here again. Every memory is there each time,
   what the old one saved and replaced reaches the other machine, and what it
   forgot is back, with `hippo sync` saying so and that an older hippo wrote
   there, on that machine only. Forgotten again here, it goes everywhere.
7. **Two servers**, as in the first rule. And `rest.py slow`: beside a folder
   that takes 2.5 s for each file it opens, no save fails or takes 2 s.

Ship if all seven hold. If any misses, sync is dropped: **this is the last try
of this design**, and there is no fourth run and no narrower promise after it.

### Third run (commit 2c97d49, 2026-12-25): points 1 and 5 missed

| Point | Needed | Got | |
|---|---|---|---|
| 1 | 0 failures in 10,000 runs and 3,000 dense, at most 6 rounds, each event at least 100 and 30 times | 1 of 10,000 failed (seed 60005402, an error of the driver); 0 of 3,000 dense; at most 3 rounds; events enough | **missed** |
| 2 | nothing hidden or readable in the folder | nothing found in the 12,999 runs that ended; the failed one was not judged at its end | held in those |
| 3 | 2,000 hostile files, 5 s each; `damage` | 20 files at a time, slowest `sync` 0.03 s; 300 deleted and back, 260 forgotten and gone | held |
| 4 | the same when off | 29 replies, 31 schema objects, 10 tables | held |
| 5 | control within 1 ms (session start 2 ms) | -0.03 to +0.17 (-0.25 to -0.01), at the first attempt | valid |
| | prompt hook, upper end at most 2 ms | nothing new +1.81 to **+2.09**; changed file +1.78 to **+2.00** (just over, before rounding) | **missed** |
| | session start, nothing new, at most 5 ms | +0.20 to +0.53 | held |
| | session start, changed file, at most 30 ms | +30.20 to **+34.06** | **missed** |
| 6 | 0.16.0 and 0.17.0 and back | both, 34 memories at the end | held |
| 7 | two servers and the CLI; `slow` | 200 saved, 68 forgotten, 132 the same everywhere; longest save 0.08 s | held |

**By the rule above, sync is dropped.** There is no fourth run.

*Point 1.* The driver had cut a file it delivered to 0 bytes. Later in the same
run it was to flip one bit in every file, and there was none to flip: its own
code stopped (`damaged` in `sim.py`). No check of hippo had failed until then,
and the run did not go on to the others, so it says nothing for or against
hippo. The rule, written before, counts an error of the driver as a failed run.
The driver was not mended and the seed not run again.

*Point 5.* This miss is hippo's, whatever one thinks of point 1. The control
was good, so by the rule it was measured once. Medians: prompt +1.93 ms with
nothing new and +1.89 with a changed file; session start +0.40 and +31.92.
Development had shown no cost for the prompt hook (upper end +0.26, 300 rounds)
and +18.9 at most for a session's start with a changed file, on programs before
the last changes; latency was not measured again after them, which we had
called unnecessary. Where the difference comes from was not looked for.

The least frequent events, ordinary (100 needed): killed before it saved 344,
new key after off 436, new key and own file damaged 467, new key and folder
moved 470, backup back 545. Dense (30 needed): killed before it saved 90, new
key and a conflict copy 111, new key after off 116, new key and own file damaged
126, own file not downloaded 127.

*Not counted, with 0.16.0 and 0.17.0 doing one step in twenty:*

| Runs | Steps by them | Failed | Machines that noticed |
|---|---|---|---|
| 3,000 from 80000000 | 2,107 | 118, all 1b: forgotten and live | 1,106 of 9,000 |
| 1,000 dense from 90000000 | 659 | 14, all 1b: forgotten and live | 303 of 3,000 |

### An older hippo, noticed

Triggers in a synced database count every write to its memories, whichever
program makes it; a hippo with sync also counts its own, by triggers of its
connection. Where the two differ, something else wrote. This sees an older
hippo that saves, changes or forgets. It does not see one that only reads or
is told again what it knows, the case that failed the second run, and the docs
say so. Each file also names the version that wrote it.

### After the review of d3c8eff

An independent reviewer read the encryption and the file handling. The
encryption was found sound. Nine faults were found elsewhere, each reproduced
by a test that failed before it was mended:

1. Rows missing from one database counted as forgotten and went everywhere.
   Now only what hippo deleted does (triggers write it down); lost rows come
   back. (At first rows another program deleted still counted as forgotten if
   they were at most ten or a third. The second review showed what that let
   through: 10 of 10, 100 of 300, 60 in tens. Nothing of it is left.) There is
   no guard on the receiving side: what arrives as forgotten was forgotten with
   hippo, and a large tidy must get through.
2. A text masked on arrival counted as forgotten. Now the masked one replaces
   it. The machine that had the full text keeps it in its history only.
3. Sync could stop without a word. It says why, once a day.
4. The key could not be replaced. `hippo sync key --new` does, and what was
   forgotten stays known.
5. Many junk files hid a machine's. Machines' names are read first.
6. File names were printed as they are.
7. Tags for a memory already here were not searched for secrets, and written
   again at each sync.
8. A counter could pass its own limit.
9. The folder was written under the database's write lock: a save beside it
   waited 4.8 s, and now 0.06 s.

A tenth was found while mending the second: a text said again in full on one
machine was lost if its masked form had once been forgotten on another.

An eleventh by the enlarged simulation, once in 3,000 development runs (seed
4706): after a new key and then a backup from before it, a machine could not
read its own file, took it for damaged and wrote over what only that file had.
It now leaves such a file and takes a new name, and `off` and a change of
folder read the file before they take it away.

Five more development runs (seeds 10031, 10473, 100635, 100765, 101548) failed
for the driver's own sake, the last three after a first, too narrow correction.
Machine a and its clone write to files of the same name. The driver put back an
old backup of a, and before hippo ran there again it wrote the clone's older
file over a's newer one, the only copy left of a memory. Nothing hippo
does could bring that back. A service that finds two versions of one file
keeps the second as a conflict copy, and at that one place the driver now does
too. Everywhere else a clone's file still replaces the other's. What remains:
with a service that keeps no conflict copies, a backup put back on one of two
such machines can lose what it saved since and no other machine had read.

A twelfth, older than the review, once in 4,000 (seed 403894, not at each
repeat): two machines replaced each other's value, and each then deleted the
old one from its history. Each deletion reached the other machine, and both
values were gone though nobody forgot either. One now stays, or both, marked,
as after any two edits made apart. Check 1b asked for the opposite of 1c there,
and no longer applies to texts that replaced each other.

Seed 700956 (dense, once in 3,000) was the driver's again: a machine that takes
a new key first hears the others with the old one, and the driver did not write
down that it had. Now it does, when the machine has a file of its own to
replace, which is when hippo does it.

A thirteenth in the mode with an older hippo, 19 of 600: a machine and its clone
write one file, only one of them had noticed the older hippo, and each wrote
over the other's file at every sync. They now agree on the later time.

### After the second review, of 0961347

Reproduced by failing tests and mended:

- Deletions by another program, see 1 above.
- `off` and then `on`, or `on` with a moved folder, refused the machine's own
  key when every other file was damaged or had an older key. It goes on now.
  A machine with no key yet is still refused.
- The file a machine left behind (the eleventh fault) kept what was forgotten
  until somebody deleted it. Once its machine can read it and has written all
  of it to its own file, it deletes it.
- A machine whose own file was damaged left it and took a new name. It knows
  the last file it wrote by its nonce and tag, and writes over that one.
- What a killed process left (`.tmp`) stayed. Each machine clears its own after
  ten minutes, which the name now tells.
- docs/cli.md said that `hippo export` shows a text from the history. It does
  not.

In the driver: the exemption from 1b covered every ring of replacements, also
those made in full knowledge. Its first way of marking files as not downloaded
did nothing (it caught `lstat`, and the program calls `fstatat`); a run that
sometimes failed showed it. That and the slow folder are now checked to have
had their effect each time.

### After the third review, of a401138

**A real loss.** A machine that joined with a new key first heard the others
with its old one only if its own file still opened with that. If the file was
damaged, or the file of a copy of the machine had taken its place, what only
the old key opened was read by nobody and the old key was overwritten. The same
happened, and the review had not seen it, when sync was off or the folder had
moved and the first was gone. Both reproductions and these two failed as tests
first. Now a machine always hears all its old key opens, in the first folder
and in the new one, before the key goes. It says when it waits for a download,
names the files neither key opens and a first folder it cannot read, and shows
the old key then, which it does not keep. A first folder that is gone, a link,
a file, unreadable or slow does not stop `hippo sync on`; a file the service
never delivers holds it up, as it did before, now before the key goes.

`hippo sync` advised to delete files that do not open, which could destroy the
last copy. It now says not to. It calls a conflict copy one that can be deleted
only when it has read every line of it.

**The simulation had looked away there.** In an earlier round (seed 700956) we
had made the driver expect just what the program did: the old key is heard when
there is a file of its own to replace. Now it asks for all of it, at once,
after each new key.

**Events that had not happened.** Every event was counted when it was tried.
Two of them never took place, or next to never, in the runs we had reported:
*moved to a project*, because `hippo project move` refuses global memories
(now that refusal is what is tested, and 1a and 1c leave nothing out), and
*undo of a tidy*, which came 0 times in 200 runs because there was no tidy to
undo; `tidy` itself merged something 6 times in 200. The others did happen, less often than their counts said. All are now
counted by their effect, and the rare ones were made more frequent.

**What the undo then showed**: after two tidies, or when the memory had been
saved again, `tidy --undo` left the same memory there twice on that machine (5
of 1,000 runs). 0.17.0 does that too, without sync. It brings it back once now.

The exemption of 1f held for a whole run if another program had written to one
machine; it holds for that machine only.

The code for a global memory that is replaced on one machine by something that
is not synced (`kept_out`) stays. `move` refuses, a dated memory cannot replace
a permanent one, and the command line and the MCP server do not save a text too
long to sync. An edit in `hippo ui` has no such limit: over 200,000 bytes the
new text stays on that machine, and the others keep the old one. The simulation
does not do that.

### Where development stood before the second review, not a result

All on seeds that the counted runs will not use. After the thirteenth: 1,500
ordinary and 1,000 dense runs, none failed; 1,200 with 0.16.0 and 0.17.0 taking
part (874 steps by them), none failed. Before it, with the same program but for
that: 4,000 ordinary and 3,000 dense, none failed. Before that, faults showed up
about once in 3,000 runs, so 13,000 unseen ones can still find another. The
failure of the second run (0.16.0, told again what it knew) did not come up in
these 1,200 and is not mended: it stays outside the promise.

Prompt hook, 300 rounds: control -0.69 to +0.95 ms, nothing new -0.63 to +0.76,
changed file -1.63 to +0.19. Session start, 150 rounds: control -1.18 to +0.56,
nothing new -0.58 to +0.77, changed file +19.5 to +23.3.

### Where development stood before the third review, not a result

On seeds the counted runs will not use, all with one program: 7,000 ordinary
and 3,500 dense runs, none failed, every kind of event above its least number
(by the count of that time, which the third review showed to be of tries).
The same driver on 0961347 failed 42 of 150, on what the second review had
found. With 0.16.0 and 0.17.0 taking part, 6 of 300 failed, each with a text
forgotten and live: an older `forget` does not hold. `rest.py` upgrade,
damage, hostile, servers, off and slow passed.

Prompt hook, 300 rounds: control -0.39 to +0.47 ms, nothing new -0.31 to +0.24,
changed file -0.34 to +0.26. Session start, 150 rounds: control -0.17 to +0.09,
nothing new +0.17 to +0.59, changed file +18.1 to +18.9.

### Where development stands after the third review, not a result

On seeds the counted runs will not use, all with the program of 10a4a5b: 7,000
ordinary and 3,500 dense runs, none failed, every kind of event above its least
number, now counted by effect. A new key was taken with something to hear that
only the old one opened: 333 times with the machine's own file damaged, 364
with it replaced by a copy's, 336 after sync had been off, 392 with the folder
moved, and 360 times it was in a conflict copy (dense: 132, 200, 165, 156 and
171). A new key was made 3,328 times in all, and the refused move to a project
came 2,527 times. In 200 runs of an almost final driver with a401138, 31 failed:
30 on what only the old key opened. With 0.16.0 and 0.17.0 taking part (186
steps by them), 9 of 300 failed, each with a text forgotten and live, as an
older `forget` does not hold. `rest.py` hostile, off, upgrade, servers, slow and
damage passed. Latency was not measured again: the prompt hook runs nothing
that changed, and a session's start only a rewritten sum of what a sync did.
