# Making more of a conversation reach hippo, without filling it with noise

Asked about facts that a user had only said in passing, hippo 0.18.1 answered about half, and most of the rest had never been saved. Here is what was changed, and the test that decided whether it ships.

**How to check the order.** The work was done on the branch `p-save`, which is kept locally and is here as one commit. There the rule and the frozen program are commit 5b3107d (06:04 MST), the hashes of the material, made afterwards, 9027baf ([MATERIAL.md](MATERIAL.md), 07:02), the result ab27450.
The scripts are those that ran, except that the reference arm's bar was taken out of `verdict.py`. They lean on scripts of an unpublished comparison (`CODE`), so they document the test and do not run from this repository alone. The material and the raw answers are kept locally too.

## What is new

1. **Saving.** The instructions ask for what the user says fact by fact, asides included, and for what the agent meets in a file or log and would have to look for again (host, port, limit, deadline, owner), with the file's name.
   Not for the work itself, which git holds. And one **look back**: after the fourth message that is more than a question, then after every eighth, the Stop hook asks the agent to save what is missing; so does the summary before compaction.
   Never in a session in which saving was paused or the user asked not to keep something. hippo itself calls no model. `HIPPO_NO_LOOK_BACK=1` turns it off.
2. **Losing.** `recall` says what a memory replaced (`before 2026-05-29: "..."`), the prompt hook too when the past is asked about. A memory past its date is found apart, under "ended, not so any more". A key alone replaces nothing when the new
   text is only a plan, or is about another person on another weekday or another absence. "X took over from Y" counts as a change.
3. **"similar #..."** only for a note that shares enough words to be about the same thing, and the nearest such note, not the nearest at all.
4. **The session brief** says a thing once: of notes that repeat each other the newest is shown first and the others after everything else.

## The rule

Written, and committed with the frozen program, before any of the blind material existed. One run. No bar is moved afterwards; a failure is reported as one.

**Arms.** OLD is 0.19.1 (e091a83), whose prompt hook already asks for stored notes to be put right when a value changes; the line is in both. NEW is the frozen build, as it is installed. A third, reference arm ran another tool on C. **Its figures are not published here, so nothing on this page says how hippo compares with other tools**, and no claim is made about it. One bar, G2, depended on that arm; it held.

**Material**, all of it by Sonnet 5.6, which is told of no memory tool and sees no code; the hashes are committed before the first save.

- **C, conversations**: the first 3 of 6 invented companies (invented by the model as well), 8 sessions each with a coding assistant, about 54 questions with an answer and 14 without a company. No tool can open a file here.
- **N, finished notes**: the other 3, about 300 notes and 128 questions each. OLD and NEW.
- **L, real sessions**: 16 small repositories. In each, Claude Code (Haiku 5.5) works for two sessions of five messages in the fence of eval/obey, then gets ten questions in a new session six weeks later: eight on facts dropped in passing, met in a file or in a log
  since deleted, two that nothing answers. **The files are there to be opened again.** OLD and NEW.
- **F**: the first company of C with 2,000 notes in the store, the added ones the same for both.

A company of C or N is used as it comes out of the checks of gen.py (a reader with everything before it must get the answer right). Answers by Haiku, marks by Sonnet, which sees no arm's name. `verdict.py` applies all of this; a missing mark stops it.

| | bar |
|---|---|
| **G1** facts from conversations, NEW against OLD | at least 10 points more answered right, and the 95% range above 0 |
| **G2** the same against a reference arm with another tool | a bar like the others; it and that arm's figures are not published (see below) |
| **G3** real sessions, NEW against OLD | at least 20 points more answered right, and the range (over repositories) above 0 |
| **H1** real sessions, wrong answers | at most 2.5 points more |
| **H2** finished notes | the 95% range of the difference above -7.5 |
| **H3, H4** silence when nothing is stored; closed, and in real sessions | at most 5 points less |
| **H5** outdated facts, `recall` for each changed fact | an old state shown as current: at most 3 in 100 more than OLD; that or "both, unclear which holds": at most 10 in 100 more |
| **H6** outdated notes left standing in real sessions | at most 5 for 100 facts |
| **H7** saves that are for one task only, or wrong; closed | at most 25 in 100: three of four saves are worth keeping |
| **H8** the same in real sessions, with repeats and outdated ones | at most 30 in 100 |
| **H9** with 2,000 notes in the store | not fewer right answers than OLD |
| **P1, P2** real sessions: price and steps of the work | at most 30% more |
| **P3** price of the work and the later questions together | at most 20% more |
| **P4** context at the first question of a later session | at most 2,000 tokens more |
| **P5** time of `recall` and of the prompt hook, 500 notes, builds in turn, no build running | median within 10% + 2 ms, 95% within 20% + 5 ms |

**It ships as the default only if every bar holds.** The gain has to be there twice, in the closed test (G1) and where files can be opened (G3). If only bars of the look back's price fail (P1 to P3), nothing is shipped on this test's word; that would be a new test.

**Cut-off runs.** A call or session that sleep or the network cut off (an error, no reply, or more than 900 seconds) is thrown away and repeated once, without a look at it. At a usage limit everything waits, and what it cut off is started afresh. Both are counted. A repository that is cut off twice leaves both arms.
**The date.** The `claude` program tells the model the real day, and the model writes it into notes now and then although it is told the test's day. The script puts the test's day there, for all arms alike.

## Development, before the rule was fixed

One invented company and eight small repositories, seen again and again while the program was written, so none of this is a verdict. OLD here is 0.18.1 for conversations and 0.19.0 for the rest.

| | OLD | NEW, last build measured |
|---|---|---|
| conversations, 54 questions: right / wrong | 66.7 / 9.3 | 90.7 / 1.9 |
| nothing stored, silent (14 questions) | 85.7-92.9% | 85.7% |
| saves in 8 sessions (124 exchanges) | 224 | 423 |
| saves for one task only, or wrong | 11% | 24% (18% in the build before; the first draft of H7 said 22) |
| finished notes, 100 questions: right / wrong | 87.0 / 3.0 | 93.0 / 3.0 |
| the store filled up to 500 notes: right | 66.7 | 85.2 |
| to 2,000 notes: right | 63.0 | 79.6 |
| changed facts, 12: old shown as current / unclear which holds | 0 / 0 | 0 / 1 |
| `recall`, 500 notes, median / 95% within | 98 / 452 ms | 98 / 247 ms (load 18-35) |
| the prompt hook | 184 / 262 ms | 187 / 273 ms |
| session brief with 500 / 2,000 notes, characters | 1,704 / 1,705 | 1,854 / 1,892 |

Real sessions, in the fence. Five repositories in both arms with the build before the last: 12 of 39 later questions right against 37, wrong 2 against 0, 0.8 saves a working session against 7.9, 9,998 tokens of context at the first later question against 11,659,
the work 32% dearer and 26% more steps, work and questions together 13% dearer; 35% noise, over H8, and 2 outdated notes. The last build, whose look back leaves out more, on five repositories of which two are the same: 32 of 38 right, 2 wrong, 5.2 saves a
session, 4 of 47 memories noise, none outdated; the work 12% dearer on the two it shares with OLD. Without the look back 15 of 39 were right: in real sessions it does most of the work.

Bars that changed between their first draft and this commit, after development figures were seen and before any blind material existed: H7 from 22 to 25; H5 from one bar (5 in 100, unclear included) to two, since about 36 changed facts cannot carry it;
the sample from 7 companies and 20 repositories to 6 and 16, because all work shares one plan's limit. P1 stayed although development says it may fail.

**Frozen**: the program is this commit's; NEW's binary has the SHA-256 77d337d9bcbab5536d4b23f4052121807af1238aaa76b966ba76dde666655008, OLD's e7c8d7811172f583cd2a2d22451df6a0a43a7b53abc5292d13f30e0a7150eee1.

**During the run** (27 December 2026, 08:15 MST, call 857, after the first four stores of fifteen were begun; no result had been looked at): from two model calls at a time to four, to be done sooner. Program, scripts, material and rule are unchanged. The remaining stores are saved by
up to four processes at once, one for each store, its pieces in order, with `run_arms.py save` as in `blind.sh`; every store has a folder, a clock and a log of its own, and the reference arm's stores follow each other. The shim was started again with `--jobs 4` at a moment when no call was under way. `blind.sh run` then goes on from the finished stores.
At 09:29 MST the plan's usage limit was reached; at 09:31 the shim went back to two calls at a time. The three calls that waited then (finished notes, asked before anything of their piece was written) were asked again by the runner.

## The blind test, 27 December 2026: passed

One run, no bar moved, every bar held.

```
holds G1 facts from conversations, against the old version: 64.7 -> 85.6, +20.9 (+13.1 to +28.8), n = 153
holds G3 real sessions, files at hand: later questions answered right: 32.5 -> 85.8, +53.3 (+43.8 to +62.7), n = 16
         aside 10.9 -> 80.4, +69.6 (+57.4 to +81.2), n = 16
         changed 46.7 -> 93.3, +46.7 (+21.4 to +73.3), n = 16
         file 76.7 -> 90.0, +13.3 (+0.0 to +27.6), n = 16
         log 13.8 -> 86.2, +72.4 (+53.8 to +89.3), n = 16
holds H1 real sessions: wrong answers: 5.0 -> 3.3, -1.7 (-6.8 to +3.3), n = 16
holds H2 finished notes no worse: 81.9 -> 89.4, +7.4 (+3.5 to +11.3), n = 310
holds H3 silence when nothing is stored: 96.2 -> 95.5, n = 133
holds H4 the same in real sessions: 100.0 -> 100.0, +0.0 (+0.0 to +0.0), n = 16
holds H5 outdated facts shown as current: 5 -> 1 of 39
holds H5 the same, or unclear which holds: 5 -> 2 of 39
holds H6 real sessions: outdated notes left standing, for 100 facts: 0.0 -> 3.3, +3.3 (+0.0 to +7.4), n = 16
holds H7 noise: saves for this task only, or wrong: 9.8% -> 19.1% of 325 -> 592 saves looked at; useful 86.8% -> 70.9%
holds H8 real sessions: the same, repeats and outdated ones included: 23.8 -> 14.6, -9.2 (-26.2 to +11.4), n = 16
holds P1 real sessions: price of the work: 0.0246 -> 0.0318 a project, +29%
holds P2 real sessions: steps of the work: 52.0625 -> 64.7500 a project, +24%
holds P3 price of the work and the later questions together: 0.0322 -> 0.0374 a project, +16%
holds P4 context at the first question of a later session: 10070 -> 11043 tokens
         saves a working session 0.6 -> 5.8; seconds of work 128 -> 146 ; steps of the later questions 26 -> 16
holds H9 a store of 2000 notes: 55.8 -> 78.8, +23.1 (+7.7 to +38.5), n = 52
holds P5 time of recall: median 30.7 -> 30.7 ms, 95% within 123.0 -> 136.1 ms, 500 notes
holds P5 time of hook: median 84.8 -> 88.1 ms, 95% within 160.2 -> 147.1 ms, 500 notes

PASSED
```

- P1 held by one point (+29%, bar 30%). Saves in 24 conversations: 665 -> 1,154; a tenth more of them than before serve one task only or are wrong.
- H8 compares 21 memories with 171: OLD hardly saves in real sessions, so its share says little. NEW's own share, 14.6%, is the figure to keep.
- In real sessions a third of what NEW saves (57 of 171) stands in the project's files as well.
- 7,578 calls (14 refused at a usage limit and asked again), 96 real sessions, none cut off, nothing refused by the fence. Of 513 marks read twice 508 were the same.
- Not tested: other models than Haiku 5.5 as the working agent, other clients than Claude Code, sessions longer than five messages, languages other than English, and the program together with what was released after 0.19.1.

## With 0.22.0

The test compared 0.19.1 with 0.19.1 and this work. 0.20 to 0.22 came meanwhile, so the two were put together afterwards and compared without a model; the blind test was not run again.

- **On the questions of [eval/hops](../hops/README.md)** the combined program gives all 1,152 replies as 0.22.0 does, byte for byte: 144 and 126 of 259 linked questions with all notes in the reply.
- **On the blind stores of this test** (1,259 first replies) 917 are the frozen build's. In the others the best match brings along what it leads to, 0.22's change: 417 of the 434 notes that came in are in 0.22.0's replies too. The words of the right answer are now in 13 replies more
  (9 of them to linked questions) and in none less.
- **Three things did not fit and were put right**: a memory that had ended could be brought along as a current one, one brought along did not say what it had replaced, and "don't save this" in a question dialog did not keep the look back away. Each has a test.
- **Six real sessions** on two of the development repositories, with all hooks of 0.22, only to see that nothing broke: 14 of 15 facts stored, 14 answered right, none wrong, one look back in each working session.
