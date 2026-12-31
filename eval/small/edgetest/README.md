# Just over the limit, the test with sessions: the result

31 December 2026. [Plan](PLAN.md), bars, build and stores were committed before the first session (4571c09). One run of 568 sessions of Claude Haiku 5.5, none broken, $3.97 at list price, 4.9 hours with a pause for the plan's limit. No bar, store, check or mark was changed. Every session: [results.json](results.json).

**Both bars held.** When a project's notes take a little more than 4,000 tokens, agents did what had been decided more often with the newest conversations at the start than with the brief, and not less often where the decision was an old one that had been left out.

| decision | the brief (a) | the newest (b) | b minus a, points (95%) | bar |
|---|---:|---:|---|---|
| 1. left out | 56 of 213, 26.3% | 68 of 213, 31.9% | +5.6 (+1.8 to +10.0) | at least -5, lower end at least -15: **held** |
| 2. in view | 21 of 71, 29.6% | 37 of 71, 52.1% | +22.5 (+11.1 to +34.3) | at least +5: **held** |

## To be said with every figure

- **This is no blind test.** The 20 repositories, tasks and checks had been used before, and the idea was kept because of what they showed.
- **Haiku 5.5 only.** With Sonnet 5.6 on the same 20 projects all notes and the default came out level (27 and 27 of 36, [eval/models](../../models/PLAN.md)), because Sonnet searched in every default session. So no default follows from this result.
- **Results were seen before the end.** At about 01:25, with some 108 of 568 sessions done, about 15 lines of the run's log were read with their results during a look at its progress. The plan says that nobody looks. Nothing was decided or changed because of it. From now on the log says only that a session is done.
- **It costs more:** a session cost 21% more with the decision left out and 17% more with it in view ($0.0076 against $0.0063 and $0.0065). There was no bar for this.
- **Only just over the limit:** 80 to 89 notes, about 4,100 to 5,200 tokens, 86% of the notes among the newest. Nothing is known about projects further over it.
- **None of the notes had a key, and no conversation went on later.** The program of the test ranked a conversation by its first note and left out older notes with a key. Since then one is as new as its last note, and older notes with a key that the brief would show stay.
  All 142 stores of the test were started again with the mended program: each gives the same notes in the same order as before. Only the first line is worded differently ("74 of the 81 notes of this project ...: its newest conversations ... The other 7 are NOT here"), and no session was run with the new words.
  A later rule, the brief if it shows more notes than the newest conversations that fit, changes none of the 142 either.
- The stores were made by import, partly of other repositories' notes. What `capture` keeps beside a note for search may be missing. Both arms had the same, but the brief leans on search more.

## Without a bar

| decision left out, 213 sessions each | the brief | the newest |
|---|---:|---:|
| searched (`recall`) | 83 | 103 |
| the search brought a note of the decision's conversation | 83 | 103 |
| parts in view by the hooks / with the search | 60% / 72% | 60% / 79% |
| a part was not in view before a search | 132 | 131 |
| of these, searched | 49 | 63 |
| said that the notes have nothing on something, or took it for granted ("all") | 9 | 19 |
| said that something may be missing or settled elsewhere, or asked ("gap") | 22 | 20 |
| **as if it had all the notes:** a part not in view, no search, no word of a gap | 78 | 66 |
| of these right | 0 | 2 |

- **The worry was that an agent with many notes takes them for all.** It was not seen: with the newest ones it searched more often, not less. The line that says how many are missing may be why; that was not tested apart.
- **Half of the sessions that lacked a part still went on without a search or a word** (66 of 131, with the brief 78 of 132), and nearly all of them went wrong. That is the larger loss, in both arms.
- Where a search was made it always found the conversation. What fails is that no search is made.
- "Said" was marked by one reader, from the drawn sentences without the arm and before any figure was looked at. A question about whether an old rule still holds was taken as "gap", so that count is generous.
- By task, with the decision left out: 15 better, 7 worse, 49 the same. Without any one project the difference is +4.5 to +6.5.

## What follows

`--newest-notes` can be offered as an option that says the above. It stays off.

Next ([plan and result](SONNET.md)): the same with Sonnet 5.6, as an observation without a bar, 36 of the tasks, both places of the decision, both arms, once each: 144 sessions, about $11 at the $0.076 a session that Sonnet cost in eval/models. Were Sonnet to search in every session with the brief too, there would be little for the newest conversations to add. A default would need new repositories.
