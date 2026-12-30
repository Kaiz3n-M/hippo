# The passage around a note's source: is it worth building? The rule

Written before any hook was run and any passage marked for this. No model, no product code.

**Idea.** `recall "#12"` gives a note, the words it rests on and its session. It could also give about 2,000 characters of that session around them. **Question.** Where a part of a decision does not stand before the agent, does the passage around a note that does stand there hold it?

## Material, all known

- The 33 bugs of sde-bench (39 conversations of 577 to 9,621 characters) with the stores rebuilt for eval/together: a bug's own notes among 316 others.
- The 96 tasks of eval/together's two materials (60 and 36; 48 conversations of 1,346 to 3,001 characters), small stores.

**A passage of 2,000 characters is nearly the whole of a conversation of 2,000.** So most of this material must say yes, whatever the idea is worth. What decides is the tasks whose conversation is **longer than 3,000 characters**; all of these are sde-bench's. Even they are short against real sessions, and have no output of tools between the words. A yes here is therefore weak, a no is strong.

## What is counted

1. **Shown**: what the prompt hook of 0.31.0 shows whole for the task's prompt, on a fresh copy of the store.
2. **Missing parts**: the parts of the decision, as the benchmark (sde-bench) or the material (`parts`) states them, that no shown note holds. Which note holds which part is marked already (`parts.py`, `marks.py`). Parts that no note holds at all are missing too; they are added here by reading.
3. **Where a missing part is said**: for each, the words in the conversation that state it, copied out by reading, before any passage is computed. More than one stretch if it takes more than one. A part that is said nowhere counts as not held.
4. **Source of a note**: the stored quote, where there is one. The rebuilt stores of sde-bench have none; there it is the middle of the message that shares most words with the note. On eval/together both ways are compared, to see how far the second is off.
5. **Passage**: the conversation as lines `user: ...` and `assistant: ...`, 2,000 characters with the source in the middle, moved inwards at an end.
6. **Held**: all the words of (3) are in the passage of at least one shown note of that conversation. No shown note, no passage: not held.

**Figure**: for each task with a missing part the share of its missing parts that are held; the mean over tasks, a 95% interval by resampling them.

Beside it, without a bar: the same for the passage of the **first** shown note alone, as an agent will hardly ask for all; for 1,000 and 4,000 characters; for a passage **anywhere** in the same conversation (mean over all places), which is what chance gives; and parts not stored at all apart from those stored and not shown.

## Stop mark

**Under half, in all tasks or in those with a conversation over 3,000 characters: the idea is dropped.** Half or more says only that it is not dead: not that an agent would ask, nor that it would do better.

## What else is told

- **Needless text**: of the passage of the first shown note, the share of characters outside of the messages that state a missing part.
- **What a passage shows that a note leaves out**: read in all passages of the long conversations: proposals and values that were turned down or replaced in the same conversation, and whether the passage says so. And, as this material has none: a transcript with planted things (a password, a `<private>` part, "don't save this", a planted instruction in a pasted page, words the user forbade with `never`, a note that was forgotten), printed by `hippo-mem sessions show` of 0.31.0, the existing way to a transcript, and compared with what `capture` would be sent.

## Settled with the marks, before any passage was computed

- Most long conversations end in a recap by the assistant that says nearly everything again. The marks (`said.txt`) name the user's own words first; where the assistant repeats the point in a sentence of its own, that place counts too, for the short conversations. For the long ones only the place of the decision is marked, and the whole recap is counted **as a second reading beside it**: a part is then also held if the passage holds the entire last message of the assistant. The stop mark goes by the more favourable of the two, so that a "no" is not made by the marking.
- 13 of the 79 tasks with a missing part show no note of the conversation at all: no number to ask with, held 0. The figure is also told without them.
- 9 parts are stored in no note.
