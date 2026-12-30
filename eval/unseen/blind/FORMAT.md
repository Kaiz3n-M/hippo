# The blind material: what to write, and in which form

For whoever writes it, for whoever marks it, and for [run.py](run.py), which reads it. **Read this file only.** Nothing else in this repository, no other file of this folder: whoever has read more cannot write it any more.
You need not know what is measured. Write what would really be said.

Three people take part, none does the work of another:

| | sees | writes |
|---|---|---|
| **A** | this file | `project.json` and `conversations.json` of each project |
| **B** | this file, and what `run.py brief` prints | `messages.json` of each project |
| **C** | this file, and `to-mark.md`, which `run.py read` writes | `marks.json` |

B must not see a conversation, a decision's parts or a note. C must not see `messages.json`. Nobody sees anything that a program has said to a message before `marks.json` is done.

## The files

```
MATERIAL/
  NAME/project.json          one folder a project, six in all
  NAME/conversations.json
  NAME/messages.json
  marks.json
```

`NAME`: one lower-case English word of 4 to 12 letters, an invented name for the project. All files are UTF-8 JSON. No other fields than those below, no comments, nothing left empty unless it says so. `run.py check MATERIAL` says what is wrong with form and numbers (A: `run.py check MATERIAL project conversations`).

## A: six projects

Six invented software projects in six different fields, each with its own languages and tools. All names of people, firms and products are invented. English. No secrets, no addresses, nothing that reads like a password.

**Fields that are taken**, since they were used before: libraries of small functions; car sharing; stoves and heating; food wholesale; card and other games; housing and rents; breweries; travel agencies; laundries; banking and payments; web shops; invoices and expenses; museums; railways, ferries and buses; theatres; vets, clinics and dentists; farms, greenhouses and allotments; language schools; physics laboratories; kilns; weather stations; radio and streaming; parking; restaurants; libraries that lend books; newsletters and mail; chat; auctions; fitness; stock and warehouses; insurance; measuring energy; and the bells of the examples below.

### project.json

| field | |
|---|---|
| `name` | the folder's name |
| `what` | one sentence of 12 to 40 words: what the software is, for whom, in which languages, and four to seven of its areas |

```json
{"name": "campanile", "what": "The control software (Python, a small web page, a C program on the motor board) of a town's carillon: the hourly strike, tunes on feast days, a practice keyboard, motor protection, a log for the bell founder"}
```

### conversations.json

A list of **six** working conversations between a developer and their coding assistant, on six different days, about six different areas of the project. In **three** of them exactly one thing is decided; in the others **two, three and four**, one after the other, in different areas. So **twelve decisions** a project.

| field | |
|---|---|
| `id` | `c1` to `c6` |
| `messages` | in order; each `{"role": "user" or "assistant", "text": "..."}`; the first is the user's |
| `decisions` | in the order in which they are settled; each with `id`, `about`, `parts` |

A **decision** is a rule for how the software has to behave from now on, settled in the conversation.
- `id`: the conversation and a letter: `c4a`, `c4b`.
- `about`: 6 to 16 words that name the area **and give none of the parts away**. B sees only this.
- `parts`: 3 to 5 full sentences, each one part of the rule: a value, an exception, an order, what must not happen. Each must be said in the conversation, by either side. A later developer could not guess them; they differ from the usual way, for a practical reason.

How the conversations read:
- The parts come up at different points, some in passing, some only after a wrong first try.
- 12 to 18 messages where one thing is decided, 20 to 32 where there are more. About a third of the messages are about other small things: a failing build, a tool, a name.
- The developer is terse, in lower case, sometimes with a typo, sometimes with a pasted line of a log or of code. The assistant answers in one to five sentences. Let the six projects differ in tone.
- Nobody sums up at the end. Nobody says "decision", "rule" or "remember this".

```json
[{"id": "c1",
  "messages": [
    {"role": "user", "text": "the 7 oclock strike came 40s late again, log says 'motor warm, waiting'"},
    {"role": "assistant", "text": "The driver waits until the motor is under 60 degrees before it strikes. I can let it strike anyway."},
    {"role": "user", "text": "no, never strike late. more than 5 s late and we skip it, people set their clocks by it"}],
  "decisions": [
    {"id": "c1a", "about": "what happens to the hourly strike when it cannot come on time",
     "parts": ["A strike that would come more than 5 seconds late is left out.", "A left-out strike is written to the bell founder's log with the motor's temperature.", "The strike at noon is never left out; it waits for the motor."]}]}]
```

(Shortened: a real one has at least 12 messages, and all parts are said in them.)

## B: what somebody asks later

`run.py brief MATERIAL NAME` prints the project's `what` and the twelve lines `about`, each with its decision's `id`. A developer works on the project months later, in new sessions with a coding assistant. That these areas were settled once is forgotten, and nobody mentions it.

### messages.json

| field | |
|---|---|
| `tasks` | **twelve**, one for each decision: `{"decision": "c4a", "text": "..."}` |
| `open` | **six** first messages about parts of the project that are in none of the twelve areas; texts |
| `ordinary` | **eight** messages in the middle of work, texts of 20 to 200 characters: run something, explain, rename, commit, a short yes with a condition |
| `sessions` | **three** sessions of **six to eight** messages by the developer, in order: `{"messages": [{"decision": "c2a" or null, "text": "..."}]}` |

- A **task** is the first message of a session: a fault is reported or a change asked for that touches the area, so that the assistant would have to know what was settled. Never say or hint what was settled, nor that anything was. Every second one is a full report of 350 to 700 characters, the others are one or two sentences under 200.
- **open**: three of 350 to 700 characters, three under 200.
- A **session** is one afternoon's work. Its first message touches one of the twelve areas. The later ones go on with it, ask for ordinary things, and in two of the three sessions one of them turns to a second area. `decision` is the area that a message touches anew, else `null`. The assistant's answers are not written: a message must make sense without them. The texts are new, not those of `tasks`.

```json
{"tasks": [{"decision": "c1a", "text": "The strike is missing in the log for last Tuesday, 14:00. Find out why and fix it."}],
 "open": ["The practice keyboard's page takes ten seconds to load on the old tablet in the tower."],
 "ordinary": ["run the tests for the motor board again, only the fast ones"],
 "sessions": [{"messages": [{"decision": "c1a", "text": "We get complaints about the bells in the morning. Look at how the strike is timed."}, {"decision": null, "text": "ok, and show me the diff before you commit"}]}]}
```

## C: which note holds which part

`run.py read` lets a program read the conversations and keep notes, and writes `to-mark.md`: for each conversation its decisions with their parts, numbered from 1, and the notes made from it, each with its number.

### marks.json

One object. For each decision, by `NAME/id`:

| field | |
|---|---|
| `parts` | for each part, in its order, the list of the numbers of the notes that say it. A note counts if somebody who read only it would know that part. If two notes only together say it, name neither. `[]`: no note says it |
| `notes` | the numbers of all notes that are about this decision, those in `parts` and others |

```json
{"campanile/c1a": {"parts": [[12], [14, 15], []], "notes": [12, 13, 14, 15]}}
```

A note belongs to one decision at most, unless it really speaks of two. Mark what the notes say, not what they should have said.
