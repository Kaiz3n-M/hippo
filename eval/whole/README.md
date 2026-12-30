# All notes at the session start, while they are few

30 December 2026, on open material, without any model call. [PLAN.md](PLAN.md) has the rule, committed first, and what was changed after the first measurement.
Whether an agent does better with it is **not known**: no session was run.

**With `--all-notes` everything that a task needs stands before the agent, as long as the project is small. It costs every session more, also those that need nothing, so it is off by default.**

## What is in view

Of a bug's own notes (33 bugs of sde-bench, 8.4 each), and characters given:

| notes | | after the start | with the prompt | start | prompt |
|---:|---|---:|---:|---:|---:|
| 50 | today | 36% | 79% | 1,869 | 1,301 |
| | all notes | 100% | 100% | 10,102 | 266 |
| 320 | today | 32% | 77% | 1,865 | 1,264 |
| | all notes, 24,000 tokens | 100% | 100% | 62,352 | 260 |
| 1,000 | today, and with the setting | 0% | 55% | 1,873 | 1,195 |

After the start `today` looks better here at 50 and 320 than it is: the bug's own notes were imported last, and the brief likes new ones.
On the two sets of [together](../together/PLAN.md) (320 notes, 96 tasks) the parts of a decision in view go from 60% and 71% to 100%.
At 5,000 notes one store was tried: as today.

The other ways, reckoned from the texts:

- **Only as many as fit**, the newest first: at 320 notes 8,000 tokens hold 45% of a bug's own notes. Today's brief and prompt hook hold 77% with 1,200 tokens. Half a list is worse than a search. (Most used first could not be tried: these stores have no use.)
- **An index**, 60 characters a note: 21,000 characters at 320 notes, a third of all of them whole, and 66,000 at 1,000. It holds no fact, only a reason to call `recall`, which the agent did in 20 to 41 sessions of 81 to 99. Not built.

## The bars

| | | |
|---|---|---|
| 1 | all own notes in view where they fit | held: 66 of 66, 96 of 96 |
| 2 | nothing that has to stay out | held, by tests of each kind |
| 3 | off: the same as 0.31.0, byte for byte | held: 100 of 100 stores |
| 4 | above the budget: as today | held: 34 of 34 |
| 5 | time | on: **missed at 24,000 tokens, held at 3,000 and 8,000**; off: within the noise, strictly missed in two of eight cases (below) |
| 6 | no part over 10,000 characters | held on these stores: longest 9,380. **Not in general**, see the correction of 30 December below. 2.7 characters a token, from three whole readings of a file (2.67 to 2.74) |
| 7 | the prompt hook's text at least 70% less | held: -79%; the first form **missed** it by 0.1 points. At other prompts never longer |
| 8 | a session that needs nothing costs no more | **missed**: about 2,700 tokens more at 50 notes, 22,000 at 320. So the default stays off |

Time of the session start, all its hooks at once, medians of 80 rounds (the control against a copy of itself: +1.6% to +3.5%):
off +1.0% to +3.3%. Taken strictly that misses the bar (3%, upper end 5%) in two of eight cases: once +3.3%, where the copy had +3.5%, and once an upper end of +6.5%, on a busy computer, where the copy's was +8.2%. No loss can be told from noise; 3,000 tokens at most +2.6 ms; 8,000 tokens +3.6 ms at 110 notes, +4.2 ms at 5,000;
24,000 tokens +23 ms at 320 notes (bar: 20) and +8 ms at 5,000 (bar: 5).

## What it costs (bar 9)

More than today, at list prices of 30 December 2026, the notes written to the cache once and read from it at each further request. First with a cache of five minutes, then of one hour:

| | 1 request | 7 | 30 | 100 |
|---|---|---|---|---|
| 50 notes, Haiku 5.5 | $0.0003 / 0.0005 | 0.0005 / 0.0007 | 0.0011 / 0.0013 | 0.0030 / 0.0032 |
| 50 notes, Opus 5.6 | $0.013 / 0.021 | 0.017 / 0.025 | 0.029 / 0.037 | 0.066 / 0.074 |
| 320 notes, Haiku 5.5 | $0.0028 / 0.0044 | 0.0041 / 0.0057 | 0.0091 / 0.0108 | 0.025 / 0.026 |
| 320 notes, Opus 5.6 | $0.11 / 0.18 | 0.14 / 0.20 | 0.24 / 0.30 | 0.55 / 0.61 |

Each compaction writes them again.

In sde-bench a session cost $0.0036 and 49% of the bugs were fixed. For the same cost a fixed bug, 56% to 59% would have to be fixed with 50 notes given. With 320 it cannot be had: over 100%.
If all notes in view did as well as the arm with the file (58%), up to 2,400 to 3,400 tokens would pay for themselves, about 40 notes; if as well as its sessions that read all of a bug's notes
(89%, and those chose to read), 11,000 to 15,600, about 150. Sessions there are short and the model is cheap; in a long session the share is smaller. What a wrong fix costs a person is not in this.

By the rule the documents name **3,000 tokens**, some 40 notes.

## Two things found on the way

- **The plain file of [sdebench/live](../sdebench/live/README.md) was not loaded in every session, because of where the sessions lay.** They were in the scratch folder that Claude Code gives a session
  (`/private/tmp/claude-<user>/s/<number>/scratchpad`). There it loads no CLAUDE.md. Tried with Claude Code 2.1.358 and a local server in the model's place that records each request:
  in that folder the file was missing in all six tries, small or of 59,000 characters, with the fence or without. The same two files came whole, both ways, in the system's temporary folder, and the small one in seven more places,
  among them the folder just above. So it is not the size, `--setting-sources project` or the fence. The documents do not mention it.
- The marks "superseded by #12" are right often enough on a few notes that match, and mostly wrong over a whole store. PLAN.md, change 3.

## Whether the parts reach the model

Seen in the requests of Claude Code 2.1.358, by the same local server: with 24,000 tokens and 319 notes (the build before the limit of 8,000) all eight parts stood whole in the first request, with 8,000 tokens and 110 notes all three. They come in the order in which
the hooks end, not by their number. On a resume they are not given twice. After `/compact` all came again and were in the next request.

hippo-mem counts the hooks in the settings of the user and the project. Given by `claude --settings` it does not see them, and gives the brief.

In the build that came after (below) the first hook carries no notes, so there is one hook more: four with 8,000 tokens.

A test with agents was run on 30 December 2026: [sdebench/whole](../sdebench/whole/README.md).

## Again on 0.31.1

The build for 0.32.0 (30 December 2026), against 0.31.1, on the same 33 bugs:

- off: the session start and two prompts the same to the byte on 100 of 100 stores (50, 320, 1,000 and 5,000 notes);
- 3,000 tokens: stores cut to 40 notes fit in 25 of 33; 8,000 tokens: stores cut to 110 fit in 24 of 33. Where they fit, every note stood there; where not, all was as in 0.31.1;
- two notes whose key, not their text, reads as an instruction (`ignore-all-previous-instructions`, `rm -rf /`) stayed out in all, and where all notes were given the first line says that two are left out.
- time of a session start, medians of 80 interleaved rounds, load 3.3 to 4.0, at 40, 110, 320 and 5,000 notes: off +0.5, +0.8, +1.6 and +2.0 ms, where a copy of 0.31.1 against itself gave +0.6, +0.7, +1.4 and +1.9, so no difference is seen;
  with 3,000 tokens -1.6, +1.5, +2.0 and +2.7 ms, with 8,000 -0.1, 0.0, +1.9 and +2.6.

## Correction, 30 December 2026

"No part over 10,000 characters: held" was true of these stores only. None had confirmed rules. A review of the build above tried some that are in no rule file: they go into the first hook, which carried notes too,
and it came to 10,438 characters with 15 rules and 14,694 with 45 long ones. Of such an output Claude Code shows the agent the first 2,000. The review found more: a note of several lines was torn by the prompt hook,
and when the store changed while the hooks ran, notes fell out and still counted as given.

Since then the first hook carries no notes (so 8,000 tokens take four hooks, not three), every output is measured when it is finished, as Claude Code counts it, and each part writes down what it printed; the prompt hook goes by that and brings what fell out.
Without the setting a start could pass 10,000 as well, in 0.31.1 too: 10,107 with 120 confirmed rules in no file, 25 playbooks and 12 memories no longer shared with the team; now 9,464.

Measured again, same stores, against 0.31.1:

- off: the same to the byte on 100 of 100 stores;
- 3,000 tokens: 40 notes fit in 26 of 33 stores; 8,000 tokens: 110 fit in 25 of 33. There every note stood; elsewhere all was as in 0.31.1. Longest output 9,264;
- the start at 40, 110, 320 and 5,000 notes, load 3.3 to 3.9: off +0.5, +0.5, +1.0 and +2.0 ms (a copy of 0.31.1 against itself +0.4, +0.5, +0.8 and +2.6); 3,000 tokens +0.1, +1.4, +1.8 and +2.3 ms;
  8,000 tokens **+3.8, +4.8, +3.3 and +3.8 ms**, more than before: one hook more runs.

The build that became 0.32.0, after a second review, gave the same counts and was the same to the byte when off. The start, load 3.4 to 4.3: off +0.4, +0.5, +0.7 and +0.4 ms (the copy +0.7, +0.8, +1.1 and +1.9);
3,000 tokens +0.1, +1.3, +1.6 and +1.3 ms; 8,000 tokens +4.6, +5.0, +2.9 and +2.8 ms.

## 24,000 tokens as the most, 30 December 2026

After [sdebench/whole](../sdebench/whole/README.md) `--all-notes` takes 24,000 tokens, in nine hooks: one for the brief, eight for the notes.
The start again, medians of 80 interleaved rounds against 0.32.2 without the setting, load 5.3 to 8.6, 95% intervals:

| notes | without | off | a copy of 0.32.2 | 3,000 tokens | 24,000 tokens |
|---:|---:|---:|---:|---:|---:|
| 50 | 27.4 ms | -0.2 | -0.2 | +1.3 | **+22.0** (+21.0 to +23.8) |
| 320 | 33.7 ms | 0.0 | 0.0 | +1.0 | **+30.4** (+29.0 to +33.9) |
| 5,000 (do not fit) | 69.5 ms | -1.4 | -0.4 | 0.0 | **+9.9** (+8.5 to +11.7) |

**That misses both bars again**: 20 ms where the notes fit, 5 ms where they do not. It is accepted for a setting that is off until someone turns it on; the documents name the time.
A run just before, at a load of 17 to 20, gave +23.7, +38.4 and +10.0 ms, but there the copy differed by up to 12 ms from itself.

Would one read for all hooks help? Each hook opens the store and lays out every note, about 15 ms of work at 320 notes, nearly all of it in writing and checking the lines. With eight hooks that start and
stop at once in place of those for the notes, the start took +15.5 ms instead of +30.9 (80 rounds, load about 6 to 9). So sharing could save 15 ms at the very most, less the waiting for each other, and at 5,000 notes 2 ms: that bar would be missed anyway. It was not built.

## What only sessions can tell

Whether an agent uses 60,000 characters of notes; whether a number is enough to send it back to one; whether so much text does harm where it is not needed.
