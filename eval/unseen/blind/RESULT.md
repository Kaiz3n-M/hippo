# The blind run of the related notes: missed

30 December 2026. Rule, bars, format and runner were frozen before the texts existed ([PLAN.md](../PLAN.md)), in 4e53bc6, a commit on a working branch, not public. Build: sha256 `eeb7f23d…`, which is 0.32.2 with [build.patch](build.patch), held against 0.32.2 itself. One run, no second.

**Bars 1, 3 and 7 are missed, so it was left out of hippo-mem.** It brought 5 points more of the needed parts into view instead of 10, and about six in ten of the notes that it told at tasks were about something else.

| bar | small store, 649 notes | large, 1,649 |
|---|---|---|
| 1. parts in view, at least +10 points, lower end above +4 | 43.8 to 48.8%, **+5.1** (0.6 to 11.1): **missed** | 39.7 to 44.6%, **+4.9** (0.4 to 11.6): **missed** |
| 2. tasks with all parts, more | 24 to 30 of 72: held | 20 to 26 of 72: held |
| 3. told notes that belong, conversations with several decisions, at least 40% | 19 of 60, **32%** (12 to 53): **missed** | 20 of 55, **36%** (15 to 64): **missed** |
| 4. told where nothing was decided, at most 30% | 2 of 36: held | 1 of 36: held |
| 5. text | at most 826 characters of notes, 190 around: held | the same: held |
| 6. what is there today, the same bytes | 174 of 174: held | 174 of 174: held |
| 7. time | **missed**: first prompt 1 s after the server's start +82 ms, bar +70. The others held | **missed**: the same, +83 ms. The others held |

At 10,000 notes, where only time was measured, all parts of bar 7 held.
Ranges: 95%, projects and conversations drawn again.

**In sessions of several messages** (18 of six to eight messages, no bar): in the small store it spoke in 10, at 18 of 119 messages; four sessions once, four twice, two three times; 462 characters a session, at most 1,655. In the large one in 11, at 14 of 119; eight once, three twice; 351 characters, at most 942.

## Why so little

Looked at afterwards ([lost.py](lost.py)), so a lead and no finding. **It can only add to a conversation that the prompt hook has found, and mostly the hook had not found it.**

| 72 tasks | small | large |
|---|---:|---:|
| the prompt hook showed nothing at all | 23 | 22 |
| two or more notes of the right conversation, as the rule needs | 34 | 30 |
| parts that a note holds and that were not shown | 123 | 133 |
| of these: fewer than two notes of the right conversation shown | **108** | **119** |
| told by the rule | 11 | 10 |
| right conversation found, not told | 3 | 4 |
| another conversation chosen | 1 | 0 |

So a better choice within the conversation could win at most 4 parts more. In the development sets of together the hook had shown two or more notes of the right conversation at 76 and 71 of 95 tasks (80% and 75%), here at 47% and 42%. So those sets were easier at the step before this rule, and that was not looked at before the freeze.

## What was measured

- Six projects, 72 decisions with 251 parts; 222 of them are in a note after `capture` had read the 36 conversations (36 calls, none failed). The other 29 had never been saved and are left out of bars 1 and 2. With them counted as missed, today's way has 38.8% of the parts in view in the small store instead of 43.8%, and 35.1% in the large one instead of 39.7%.
- Three agents wrote and marked: A the conversations, B the later messages, C which note holds which part, each without the work that FORMAT.md keeps from it. All three are models. The texts were finished and their checksums taken before the first message was run.
- B noted that some tasks state the outcome that is wanted, and that some messages about things never decided lie near a settled area (kerbside: tonnage export, session timeout).
- C counted "the developer" for "organiser" in touchline/c2a and c6a, and calls the marks of kerbside/c1a, parts 1 and 2, and c2a, part 1, debatable. **With these five left out all figures of the bars stay as they are**: of those four tasks each had either all its parts in view or none ([side.py](side.py)).
- Time: all build locks held; begun at a load of 3.4, up to 5.9 during the large store. So not quite quiet, for both ways alike.
- **The first prompt is measured more kindly than users have it.** Claude Code 2.1.358 was started three times against a server on this computer. It opens a server with `server/discover` and, if that is answered at once, never sends `initialize`; the runner sends `initialize`, and only then the build makes its first search ahead.
  On development stores, on a busy Mac, that made some 80 ms at 10,000 notes, 0.25 s after the start, and 10 to 20 ms at 650 and 1,650.
- In the same check the message did arrive whole in place of `${prompt}`, with line breaks, quotes, `$`, backslashes and other scripts, and the note was in the first request. If the server is still connecting, Claude Code waits for it up to the hook's limit of one second, once; if it has failed, not at all. The prompt hook's notes come in either case.

## Five that belonged, five that did not

**24 told notes at tasks, small store, belonged; five drawn by a fixed seed**

- tidepool/c5c. Asked: "we're putting copper in Q1 from monday for velvet, two weeks. last time somebody forgot and the automation carried on as normal, did a water change that halved the concentration and dosed supplements on top. need the daemon to know a tank is being medicated an"
  Told: #295 The vet wants a medication treatment record kept for each tank.
- lychgate/c6b. Asked: "We are about to send this year's batch of renewal letters. Last year one went to a man who had been dead for eighteen months and his widow telephoned in tears, and two others went to addresses we already knew were wrong because post had been returned. Before I"
  Told: #97 Letter generation fails if no duty registrar's name is set.
- tidepool/c5c. Asked: "we're putting copper in Q1 from monday for velvet, two weeks. last time somebody forgot and the automation carried on as normal, did a water change that halved the concentration and dosed supplements on top. need the daemon to know a tank is being medicated an"
  Told: #297 Copper treatment is never allowed in a tank with any invertebrate on its stock list, with no override, not even by the vet.
- whiteout/c2a. Asked: "compressor 1 has 900 hours more than compressor 3 and short cycled four times last night. check the selection logic."
  Told: #169 Compressor unit 3 is the old diesel unit.
- cuecard/c6b. Asked: "The client sent a new cut of the bee film, four minutes shorter and with the intro moved. All our German cues are now in the wrong places."
  Told: #239 Retiming must never be applied on top of an old version; it creates a new project version and leaves the old one intact, because the client changes their mind constantly.

**42 told notes at tasks, small store, did not belong; five drawn by a fixed seed**

- tidepool/c1c. Asked: "vet asked whether the new seahorses in Q2 are done yet and could move to display. the dashboard just shows them as any other tank. can it tell me?"
  Told: #298 While a tank is under treatment, its UV steriliser and skimmer switch off automatically.
- lychgate/c4b. Asked: "The groundsman says there are already four caskets of ashes in plot A-9 and the diary has just let me book a fifth. Please fix that."
  Told: #260 Grass-cutting orders for the whole cemetery are generated every other Monday from April to September only, with none in the rest of the year.
- tidepool/c5b. Asked: "float switch stuck on tank 3 and the RO pump ran till the sump overflowed. salinity crashed a fair bit too. this mustn't be possible"
  Told: #272 The rounds list always puts quarantine tanks last, even when it is feeding time, because someone moved a net from Q2 into the seahorses.
- whiteout/c3b. Asked: "lift ops complain that chairs on the summit line were iced, wind was swinging toward the towers most of the night. guns kept running."
  Told: #102 All other slopes are queued after those routes, thinnest snow first.
- kerbside/c4a. Asked: "crew in the valley lose 4g for half the round. yesterday the app showed a spinner and they couldn't mark anything, ended up writing house numbers on a glove"
  Told: #322 Crews never load fly tips, not even one bag, because fly tips are evidence, so the fly tip report has no collected button and tells the crew to leave the tip where it is.

## In full

### Small store, 649 notes; 222 of 251 parts are in a note

| bar | | |
|---|---|---|
| 1. parts in view, at least +10 points, lower end above +4 | 43.8% to 48.8%, +5.1 (0.6 to 11.1) | **missed** |
| 2. tasks with all parts, more | 24 to 30 of 72 | held |
| 3. told notes of the decision asked for, several decisions, at least 40% | 19 of 60, 32% (11.6 to 52.8); all tasks 24 of 66 | **missed** |
| 4. told where nothing was decided, at most 30% | 2 of 36 | held |
| 5. text: 1,000 characters of notes, 250 around them, none twice | at most 826 and 190 | held |
| 6. session start and prompt hook, the same bytes | 174 of 174 the same | held |

Recorded without a bar. Sessions of several messages: told in 10 of 18, at 18 of 119 messages, times a session {0: 8, 1: 4, 2: 4, 3: 2}, at the first message 5; 462 characters a session, at most 1655. Told at 28 of 72 tasks and 3 of 48 ordinary messages.

### Large store, 1649 notes; 222 of 251 parts are in a note

| bar | | |
|---|---|---|
| 1. parts in view, at least +10 points, lower end above +4 | 39.7% to 44.6%, +4.9 (0.4 to 11.6) | **missed** |
| 2. tasks with all parts, more | 20 to 26 of 72 | held |
| 3. told notes of the decision asked for, several decisions, at least 40% | 20 of 55, 36% (14.9 to 63.6); all tasks 25 of 60 | **missed** |
| 4. told where nothing was decided, at most 30% | 1 of 36 | held |
| 5. text: 1,000 characters of notes, 250 around them, none twice | at most 826 and 190 | held |
| 6. session start and prompt hook, the same bytes | 174 of 174 the same | held |

Recorded without a bar. Sessions of several messages: told in 11 of 18, at 14 of 119 messages, times a session {0: 7, 1: 8, 2: 3}, at the first message 4; 351 characters a session, at most 942. Told at 25 of 72 tasks and 2 of 48 ordinary messages.

### Time

| bar | | |
|---|---|---|
| 7. 649 notes, load 3.8 to 4.0, something to look at: +40 ms, +80 at 95% | 94 to 123, +28; at 95% +32; 25 messages | held |
| 7. 649 notes, load 3.8 to 4.0, nothing: at most 3 ms apart | 98 to 97, -1.0; 25 messages | held |
| 7. 649 notes, load 3.8 to 4.0, nothing left by the prompt hook: silent, after 400 ms at the latest | 403 ms | held |
| 7. 649 notes, load 3.8 to 4.0, first prompt 0 s after the server: +70 ms | +43; 16 messages | held |
| 7. 649 notes, load 3.8 to 4.0, first prompt 0.25 s after the server: +70 ms | +47; 16 messages | held |
| 7. 649 notes, load 3.8 to 4.0, first prompt 1 s after the server: +70 ms | +82; 16 messages | **missed** |
| 7. 1649 notes, load 4.5 to 5.9, something to look at: +40 ms, +80 at 95% | 98 to 126, +28; at 95% +21; 25 messages | held |
| 7. 1649 notes, load 4.5 to 5.9, nothing: at most 3 ms apart | 101 to 102, +0.8; 25 messages | held |
| 7. 1649 notes, load 4.5 to 5.9, nothing left by the prompt hook: silent, after 400 ms at the latest | 401 ms | held |
| 7. 1649 notes, load 4.5 to 5.9, first prompt 0 s after the server: +70 ms | +48; 16 messages | held |
| 7. 1649 notes, load 4.5 to 5.9, first prompt 0.25 s after the server: +70 ms | +53; 16 messages | held |
| 7. 1649 notes, load 4.5 to 5.9, first prompt 1 s after the server: +70 ms | +83; 16 messages | **missed** |
| 7. 10000 notes, load 3.6 to 4.7, something to look at: +60 ms | 109 to 141, +32; at 95% +33; 25 messages | held |
| 7. 10000 notes, load 3.6 to 4.7, nothing: at most 3 ms apart | 115 to 115, +0.5; 25 messages | held |
| 7. 10000 notes, load 3.6 to 4.7, nothing left by the prompt hook: silent, after 400 ms at the latest | 403 ms | held |
| 7. 10000 notes, load 3.6 to 4.7, first prompt 0 s after the server: +130 ms | +111; 16 messages | held |
| 7. 10000 notes, load 3.6 to 4.7, first prompt 0.25 s after the server: +130 ms | +48; 16 messages | held |
| 7. 10000 notes, load 3.6 to 4.7, first prompt 1 s after the server: +130 ms | +95; 16 messages | held |

MISSED: 1 (parts in view, at least +10 points, lower end above +4), 3 (told notes of the decision asked for, several decisions, at least 40%), 7 (649 notes, load 3.8 to 4.0, first prompt 1 s after the server: +70 ms), 7 (1649 notes, load 4.5 to 5.9, first prompt 1 s after the server: +70 ms)

The record: [result/record.jsonl](result/record.jsonl) (numbers of the notes for each message), [result/time.json](result/time.json), [result/to-mark.md](result/to-mark.md) (the notes made from the conversations), [material](material). The stores are not here; `run.py report` needs them.
