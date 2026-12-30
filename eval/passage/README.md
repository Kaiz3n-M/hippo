# The passage around a note's source: the result

Question, material, counting and stop mark: [RULE.md](RULE.md), committed before anything was measured; the marks ([said.txt](said.txt)) before any passage was cut. hippo-mem 0.31.0, 129 tasks, no model of a provider. `run.py score`, `run.py cost`.

**The stop mark (under half) was not reached: the idea is not dropped by its rule. But what was found speaks for "show the conversation", not for "a passage around the source".**

79 of the 129 tasks lack a part of the decision; 13 of them show no note of the conversation at all. Missing parts held, mean over tasks (95% interval):

| passage of 2,000 characters | all 79 tasks | 14 with a conversation over 3,000 characters |
|---|--:|--:|
| of any shown note of the conversation, place of the decision | 80% (71 to 88) | 70% (49 to 89) |
| the same, or the whole recap at the end | 81% (72 to 89) | 80% (58 to 98) |
| of the **first** shown note alone | 70% (60 to 80) | **24%** (8 to 42) |
| one passage **anywhere** in the conversation (chance) | 64% (56 to 73) | 43% (31 to 54) |
| 1,000 characters, any shown note / first note | 71% / 41% | 50% / 5% |
| 4,000 characters, any shown note / first note | 84% / 82% | 86% / 83% |

- **It is mostly length, not place.** In the 12 long conversations of which something was shown, the passages of all shown notes (3 to 6) make up 88% of the conversation together, 4,300 characters. Whoever reads them all has read the conversation.
- **One number is not enough.** An agent will ask for one note, probably the first. In long conversations that passage holds a quarter of what is missing, less than a passage at a random place: the note that fits a bug report best is often the one about the incident at the start, and the rules come later.
- Parts that no note holds at all are rare here (9 of 139) and 8 of the 9 were in a passage. No long conversation had one, so where the gain would be greatest there is no figure.
- **Needless text**: 81% of the first note's passage (83% in long ones) lies outside of the messages that state a missing part.
- Quotes stored with a note were found in the conversation every time (1,287 of 1,287). Where only the session is known, the message that shares most words is as good (median 22 characters off).

## What a passage shows that a note leaves out

- **Proposals that were turned down.** In 64 passages of the long conversations, 85 times one is in it. In 82 the refusal is there too; 3 times the passage ends before it, and then it reads like a decision. A cut should end at the end of an exchange.
- With planted things, 0.31.0's `sessions show` (which gives the same text) **hides** the password, the `<private>` part and the pasted instruction to an agent, and **shows** what was said after "don't save this" and the message with a word on the never list. `capture` never sends the message with the word; the other it sends with the order to leave it out. A note that was forgotten is still there in the words of the session.
- So a passage would bring back, unasked and before the agent, what somebody asked not to be kept. `sessions` shows it only when a person or agent searches the past.

## Limits

All material was known. The conversations are short (577 to 9,621 characters) and hold no output of tools; a real session is often many times longer, and there the passage is a far smaller part of it: the 24% is nearer to that than the 80%. The marks were made by one reader who knew the question. Nothing here says that an agent would ask, or do better with it.

**If it is ever built**: whole exchanges instead of characters, around all shown notes of the session at once; first a test on long sessions with one number asked. As a cheap step, the note's session is already named in `recall "#12"`, and `sessions show` prints it.
