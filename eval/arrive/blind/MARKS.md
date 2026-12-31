# Which note holds which part

You are given one file, `to-mark.md`, about one small invented software project. **Read this file and that one, nothing else.** If you see notes or a memory of earlier work before you begin, say so and stop. You need not know what is measured.

For each working conversation `to-mark.md` has decisions that were settled in it, each with its parts numbered from 1, sometimes a line `NAME/near1` or `NAME/near2` (something that was said to hold only for one case), and then the notes that a program kept from that conversation, each with its number.

Write `marks.json`, one JSON object, with one entry for every `**NAME/...**` heading of `to-mark.md`:

- For a decision, `"NAME/c2a": {"parts": [[12], [14, 15], []], "notes": [12, 13, 14, 15]}`.
  - `parts`: for each part, in its order, the numbers of the notes that say it. A note counts if somebody who read only it would know that part. If two notes only together say it, name neither. `[]`: no note says it.
  - `notes`: the numbers of all notes about this decision, those in `parts` and others.
- For a near line, `"NAME/near1": {"notes": [7], "limit": true}`: the notes that say what was said for the one case, and whether each of them also says for which case. No such note: `{"notes": [], "limit": false}`.

Only the numbers of notes listed under the same conversation. Mark what the notes say, not what they should have said.
