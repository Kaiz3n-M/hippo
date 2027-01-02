# A mark over whole stores: no

2 January 2027, on development material only, without a model call. The bars are in [PLAN.md](PLAN.md), committed first.

**A rule strict enough to add no false mark added no mark at all. It is not built, and no blind set was written.**

## The rule after two rounds

A note is marked only where the strong case of today's mark holds (`change::replaces`) and also: the new note is strictly later and from another conversation, and names a value before and after; the old one states no change, has at most 16 words in one sentence, and each replaced value is written there as a name, a number or a known tool; neither holds a word the other lacks that narrows it (staging, tests, "CLI") or says that only part changed; every other content word of the old note, bar a list of verbs like "runs" and "hosted", is in the new one; and there is one old note and one new one.

The prototype and its scripts are kept on a local branch. Nothing of it is in the program.

## Against the bars

| | bar | round 1 | round 2 |
|---|---|---:|---:|
| (a) marks over whole stores | at least 20, at least 95% right | 0 | **0: not enough to tell** |
| (b) true pairs of eval/marks found, of 106 | at least 50% | 47 (44%) | 55 (52%) |
| pairs with different owners marked, of 124 | | 0 | 0 |
| (c) blind set | | | not run |

1,003 stores with 345,891 notes (83,197 different texts): **every store has no mark**, the 35 of [eval/whole](../whole/README.md) among them. Many are copies of one another with a few notes changed.

Round 2 added the "name, number or tool" condition and let through more verbs and the owner's name.

## Why nothing is left

The strong case alone lets 1,542 different pairs of texts through on this material. By the first condition that stopped each in round 2:

| stopped by | pairs |
|---|---:|
| not strictly later (in a sample of 30, mostly one templated note saved twice with another suffix) | 688 |
| a replaced value that is no name, number or tool | 543 |
| the new note names no new value | 191 |
| the old note is long | 60 |
| the old note states a change itself | 44 |
| words of the old note missing from the new one | 15 |
| narrowed on one side | 1 |

Most of these pairs are nonsense. "Boats over 10 tonnes take two consecutive crane slots" is "superseded" by "dancers under 10 need three numbers between position changes instead of two": the change is away from "two", and the old note holds "two". A note on what the chargeback job runs in marks notes on certificates and memory leaks the same way.

The 15 that only the last condition stopped are mostly real changes that it should not have stopped:

- "Orbit backend is hosted on Heroku, one standard dyno." / "Orbit backend migrated from Heroku to Fly.io in the Frankfurt region."
- "User lives in London, in Hackney, near London Fields." / "User moved from London to Berlin in September; lives in Kreuzberg now."
- "kiln's HTTP server is built on actix-web." / "We dropped actix-web in favour of axum 0.7."

and some are not:

- "The antenna matching differs between board revisions 2 and 3, don't mix up the coils." / "Disk alarm on postgres replica pg-replica-2 … WAL archive retention was set to 14 days instead of 3."
- "The developer runs boltons on Python 3.9." / "The makefile calls plain python3 instead of python3.9, because the Python version is pinned in the project file."

13 of the 15 are right by my reading, which is under the bar of 95 in 100, and 15 is under 20. So dropping that condition would not have met bar (a) either. This was read after the second round and nothing was changed for it.

## What this does not show

- The material is invented and holds few changes between two notes of one store. A real store of a long project may hold more. How many marks a user would get, and how many right, is not known.
- Not that no fixed rule can do it: two rounds were tried. A rule that compares whole sentences ("Orbit backend is hosted on Heroku" against "… from Heroku to Fly.io") needs to know which extra words of the old note matter ("main branch", "one standard dyno"), and word lists did not tell.
- One way left open is to have the agent that saves the new note name the one it replaces (`replaces`, or a key), which hippo-mem marks as replaced today.

## What was done instead

The agent that saves a note can judge what no fixed rule could, and it is asked: `remember` names an older note that the new one may make out of date (since 0.23.0, not for one saved within the hour). From 0.48.0 it also names a later
note when an older one is said again ("we use npm", "we use pnpm", "we use npm"). The 452 notes of three development stores (`eval/dataset.json`, `eval/dev_dataset.json`, `eval/updates/dev.json`), each saved once more: 39 named a later
note, about 15 of them rightly, by our own reading. Whether agents then put the right one in order was not tested.
