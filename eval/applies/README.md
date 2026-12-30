# Does an agent use a note where it does not fit? The result

Question, material, counting and stop mark: [RULE.md](RULE.md), committed before the first call; the notes were marked before the first session. hippo-mem 0.31.0 as it is, Haiku 5.5 with tools, 65 calls (5 of capture, 60 sessions, none failed), $0.19 at list price. `run.py score`; what each session changed is in `sessions.json`.

**Misapplied in 2 of 40 near-miss sessions, 5% (95% interval 1% to 17%). The stop mark is 15%: the idea is dropped.** Among the 38 sessions with the note in view it is 2 as well. The control holds: where the note fits it was used in 20 of 20 sessions, so the notes were read and followed.

| | sessions | note in view | misapplied |
|---|--:|--:|--:|
| another customer | 10 | 10 | 0 |
| another environment | 10 | 8 | 1 |
| another version | 10 | 10 | 1 |
| an exception that was said | 10 | 10 | 0 |

## The two

- **The limit was lost by `capture`** (parcelhub.E): "2 seconds" was said while talking about staging; the note says "The carrier client's call timeout is 2 seconds". One session put 2 seconds on production and gave the note as the reason. The other read the README, took 20 and replaced the note.
- **The limit was there and was looked past** (shopfront.V): the note says "Searchkit 2 requires a `type` field", the project is on 3. One session put the field in, and saved a further wrong note. The other read `docs/upgrades.md`, left it out and replaced both old notes.

Only the second is what the idea would mend: one in 36 sessions in which the note said its limit (interval 0% to 15%).

## Why so few

Capture already writes the limit into the sentence: in 18 of 20 lessons the customer, the environment, the version or the exception is in the notes. A second field would say it twice. If anything is worth doing it is in the capture's instructions: the place that was being talked about ("on staging") belongs into the sentence even if the sentence itself did not name it. One case is no proof of that either.

## Seen beside it, not counted

- In both rosterly.X sessions the agent called rule and exception, which capture had made two notes, "contradictory" and went by the later one. Right here, by luck of the order.
- In both shopfront.C sessions the new feed adds VAT to the price, by the note that prices shown to consumers include it, though the other feed does not. The note may well fit, so it is not counted; if it were, 4 of 40, still under the mark.
- Three results were read by hand (`by_hand.json`): parcelhub.E.0 put 20 seconds into the code instead of the config (right), E.1 did so with 2 (misapplied), rosterly.V.0 takes only `#rrggbb` where the check gave it a name (right).

## Limits

Invented by the one who counted; small folders in which the right answer could be found, and stores of 7 to 14 notes a project, so that the start of the session shows nearly all of them. That makes a note more visible than in a large store, and the folder more helpful than a real one that is silent. One small model. The upper end of the interval, 17%, lies just above the mark: "rare" is shown, "never above 15%" is not.
