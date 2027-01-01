# Which notes would nothing bring up? The result

31 December 2026, released 0.39.0, no model. [The plan](PLAN.md) and its bars were committed before; no bar moved. Runner: [reach.py](reach.py), figures: [results.json](results.json).

**Dropped. On the held-out half the notes that tasks needed and did not get were flagged hardly more often than those that did arrive: 1.2 times (95%: 0.26 to 5.7). The bar was twice, with the range above 1.** Nothing was built.

| bar | held-out 10 projects | |
|---|---|---|
| 1. R at least 2, range above 1 | R 1.20 (0.26 to 5.74): flagged 12 of 34 missed pairs, 9 of 31 arrived | **missed** |
| 2. at most 30% of notes flagged | 72 of 335, 21% | held |
| 3. R above both free flags | length 0.91, near copy 0.30 | held |
| 4. second material, R above 1 | boltons, 551 notes: 7.4, on 3 of 17 against 0 of 18, 31 notes flagged | held, on very few pairs |
| 5. reworded notes arrive | 34 of 65 needed pairs against 31 with the control, +4.6 points (0.0 to 8.6); of 12 flagged pairs that had not arrived, 1 did; by path 0 of 12 | **missed** |

The setting came from the other half: all probes, flagged when at most one shows it. There it gave R 2.89 (1.21 to 19.9) and did not carry over.

**Why.** A note is rarely out of reach. With 36 to 93 probes a project, only 51 of the 691 notes (7%) of the 20 projects were neither in the session brief nor shown by any probe. A task misses a note because its own message does not lead there, which says little about the note. Neither length nor a near copy says it either, so no simple flag is proposed in its place.

## Looked at after the run, no bar (`reach.py after`)

- **Only notes that no probe shows** (`t` = 0): held out, 5 of 34 missed against 0 of 31 arrived, R 10 (1.8 to 20). On the choosing half the same setting gave 1.41, and it was not chosen. Over all 20 projects: 8 of 57 against 5 of 83. It would name about one missed note in seven. Perhaps something is there; these projects cannot show it.
- **The rewording was weak.** For most flagged notes that had been missed, the file most like the note was the README, which has no names to add and is not what anyone edits. With code files only: 38 of 65 against 31, +10.8 points (-4.8 to 21.3); of the 12 flagged missed, 6 arrived by the words and 5 had the path of a file that the right solution changes. So a path guessed from the code may help a missed note; that is a finding about rewording, not about finding the notes that need it, and it was chosen after seeing the run.

## Limits

- Invented small projects that had all been used before. All of them fit the 4,000 tokens at which `setup` has every note given at the session start, where nothing is out of reach and such a report has no use. The replay ran without that.
- No commit history in the first material; no past prompts in either.
- The second material is one library; its notes come from the store of all bugs together, which no session of the sde-bench runs had.
- "Arrived" is the prompt hook's answer to the task's messages in a replay. What an agent would `recall` is not counted.
- The path was counted from the files a right solution changes, not replayed through the edit hooks.
