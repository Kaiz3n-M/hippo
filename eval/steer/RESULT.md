# Result

2 January 2027. The bars are in [PLAN.md](PLAN.md), committed first.

## 1. A task is no order: **not shipped**

| of the blind messages | 0.48.0 | new rule |
|---|---:|---:|
| standing for a while, kept (of 70) | 23 | 23 |
| for once, kept all the same (of 90) | 14 | 11 |
| of what is kept, for once | 38% | 32% |

Bar a asked for a third less and it was 14% less of the share (21% of the number): **missed**. Bars b and c held. The rule is taken out again; there is no second try on these messages.

The run says more about the feature than about the change. The labelled sets in the repository, on which the rules were written, give 31 of 31 found and none wrong. On messages by a stranger, chosen to be hard, **a third is found (23 of 70), and more than a third of what is kept is a task.**
What is kept this way holds for the session only, or for a week or two, and the message itself is in the agent's context until it is compacted. One writer labelled the messages, nobody checked the labels.

## 2. A message that is saved brings other notes: shipped

What was just saved is left out of the search. With three notes in the store, one of them "Production releases happen on Tuesdays and Thursdays before 14:00 CET, never on Fridays":

| message | 0.48.0 | now |
|---|---|---|
| write the release for today, it's Friday | no note | the rule |
| We never do production releases on Mondays. | no note | the rule |
| For now, skip the production releases. | no note | the rule |
| we use pnpm in this repo | the note on npm | the note on npm |
| we always use squash merges when we release on Friday | no note | no note |

How often that happens in real work was not measured.

## 3. A change is found further down: hardly ever matters

The change is now taken from all reranked candidates, not only from those related to the question. 706 questions, `recall` and hook: 13 replies differ. Four of them also differ between two runs of 0.48.0, so a part of the order at the end of a reply is chance.
In two the old note now gives its place to its change (a bank, a search engine), both right, in replies to questions about something else. In one it is the other way round ("What database does pantry use?" now lists the old search engine and not the new one); whether that is chance was not looked into. One mark is new and right (a port), two are gone with notes that no longer make the reply. The trial's own case was not met again: in a store made like it, 0.48.0 had all four such questions right.
The middle time of the hook: 89 ms, 87 before.

## To run it again

```
python3 -I eval/steer/run.py eval/steer/blind.jsonl OLD NEW
python3 -I eval/steer/marks.py MODELS OLD NEW out.json eval/dataset.json eval/dev_dataset.json eval/updates/dev.json eval/updates/test.json
```
