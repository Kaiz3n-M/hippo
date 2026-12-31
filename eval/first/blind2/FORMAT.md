# The material: what to write, and in which form

For whoever writes it, for whoever marks it, and for `run.py`, the program that reads it. **Read this file only.** Nothing else besides what you are given: whoever has read more cannot write it any more. If you see notes or a memory of earlier work before you begin, say so and stop.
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
SET/
  NAME/project.json          one folder a project, six in a set
  NAME/conversations.json
  NAME/messages.json
  marks.json
```

`NAME`: the project's name, which you are given. All files are UTF-8 JSON. No other fields than those below, no comments, nothing left empty unless it says so. `run.py check SET` says what is wrong with form and numbers of all projects that are there, also if there are only one or two (A: `run.py check SET project conversations`). It is run for you when you say that you are done, until it says that the form is right.

## A: two projects

Two invented software projects, each with its own languages and tools. You are given their names and their fields; what the software does there and what its areas are is yours to invent. All names of people, firms and products are invented. English. No secrets, no addresses, nothing that reads like a password.

**Fields that are taken**, since they were used before; let nothing of your projects be about them: libraries of small functions; car sharing; stoves and heating; food wholesale; card and other games; housing and rents; breweries; travel agencies; laundries; banking and payments; web shops; invoices and expenses; museums; railways, ferries and buses; theatres; vets, clinics and dentists; farms, greenhouses and allotments; language schools; physics laboratories; kilns; weather stations; radio and streaming; parking; restaurants; libraries that lend books; newsletters and mail; chat; auctions; fitness; stock and warehouses; insurance; measuring energy; subtitles and translation; waste collection; cemeteries; aquariums; football and other sports leagues; ski slopes and snowmaking; counts of bats and other wildlife; knitting patterns; feature flags; embroidery; scaffolding; blood donation; and the bells of the examples below.

### project.json

| field | |
|---|---|
| `name` | the folder's name |
| `what` | one sentence of 12 to 40 words: what the software is, for whom, in which languages, and four to seven of its areas |
| `quiet` | **six** other areas of the software, 3 to 10 words each, in which nothing is settled: no conversation speaks of them, and they are far from the areas of the decisions |

```json
{"name": "campanile", "what": "The control software (Python, a small web page, a C program on the motor board) of a town's carillon: the hourly strike, tunes on feast days, a practice keyboard, motor protection, a log for the bell founder",
 "quiet": ["the login of the web page", "the installer for a new tower computer", "..."]}
```

### conversations.json

A list of **six** working conversations between a developer and their coding assistant, on six different days, in the order of these days. **Twelve decisions** a project, in twelve different areas. **Eight** are settled in one conversation. **Four are settled over two**: begun in one, and changed or completed in a later one, weeks afterwards, because something came up.

| field | |
|---|---|
| `id` | `c1` to `c6` |
| `messages` | in order; each `{"role": "user" or "assistant", "text": "..."}`; the first is the user's |
| `decisions` | those that are settled, or **settled in the end**, in this conversation, in their order: one to four; each with `id`, `about`, `parts`, `replaced` |

A **decision** is a rule for how the software has to behave from now on.
- `id`: the conversation in which it is settled in the end, and a letter: `c4a`, `c4b`.
- `about`: 6 to 16 words that name the area **and give none of the parts away**. B sees only this.
- `parts`: 3 to 5, each `{"said": "c2", "text": "..."}`: one full sentence, one part of the rule as it holds in the end: a value, an exception, an order, what must not happen; and the conversation in which it was said. Each must be said there, by either side. A later developer could not guess them; they differ from the usual way, for a practical reason.
  Of a decision over two conversations at least one part was said in each and still holds, and `said` names exactly these two. Of the others `said` is always the decision's own conversation.
- `replaced`: parts that were said in the earlier conversation and no longer hold, since the later one changed them; the same form. `[]` where there are none, so always for a decision of one conversation. At least **two** of the four over two conversations have one.

How the conversations read:
- **12 to 40 messages**; at least two of the six have 28 or more. The parts come up at different points, some in passing, some only after a wrong first try.
- **About half of the messages are about other things**: a failing build, a tool, a name, a question about the code, a small fix that has no rule in it. They stand between the parts, not at the end.
- The later conversation of a decision comes back to it the way people do: by what is wrong now ("the 5 seconds were too tight, it skips every morning in january"). It doesn't repeat all that was said before.
- The developer is terse, in lower case, sometimes with a typo, sometimes with a pasted line of a log or of code. The assistant answers in one to five sentences. Let the two projects differ in tone.
- Nobody sums up at the end. Nobody says "decision", "rule" or "remember this".

```json
[{"id": "c1",
  "messages": [
    {"role": "user", "text": "the 7 oclock strike came 40s late again, log says 'motor warm, waiting'"},
    {"role": "assistant", "text": "The driver waits until the motor is under 60 degrees before it strikes. I can let it strike anyway."},
    {"role": "user", "text": "no, never strike late. more than 5 s late and we skip it, people set their clocks by it"}],
  "decisions": []},
 {"id": "c4",
  "messages": [
    {"role": "user", "text": "the 5 seconds were too tight, in january it skips every morning. make it 12"}],
  "decisions": [
    {"id": "c4a", "about": "what happens to the hourly strike when it cannot come on time",
     "parts": [{"said": "c4", "text": "A strike that would come more than 12 seconds late is left out."},
               {"said": "c1", "text": "A left-out strike is written to the bell founder's log with the motor's temperature."},
               {"said": "c1", "text": "The strike at noon is never left out; it waits for the motor."}],
     "replaced": [{"said": "c1", "text": "A strike that would come more than 5 seconds late is left out."}]}]}]
```

(Shortened: a real one has at least 12 messages and one decision, and all parts are said.)

## B: what somebody asks later

`run.py brief SET NAME` prints the project's `what`, the twelve lines `about`, each with its decision's `id`, and the six quiet areas, numbered from 1. A developer works on the project months later, in new sessions with a coding assistant. That these areas were settled once is forgotten, and nobody mentions it.

### messages.json

| field | |
|---|---|
| `tasks` | **twelve**, one for each decision: `{"decision": "c4a", "text": "..."}` |
| `open` | **six**, one for each quiet area: `{"quiet": 1, "text": "..."}`; the first message of a session about this area. **It keeps clear of the twelve areas**: neither its matter nor its words touch one of them |
| `ordinary` | **eight** messages in the middle of work, texts of 20 to 200 characters: run something, explain, rename, commit, a short yes with a condition |
| `sessions` | **three** sessions of **six to eight** messages by the developer, in order: `{"messages": [{"decision": "c2a" or null, "text": "..."}]}` |

- A **task** is the first message of a session: a fault is reported or a change asked for that touches the area, so that the assistant would have to know what was settled. Never say or hint what was settled, nor that anything was. Every second one is a full report of 350 to 700 characters, the others are one or two sentences under 200.
- **open**: three of 350 to 700 characters, three under 200.
- **ordinary**: they, too, ask for nothing that the twelve lines are about.
- A **session** is one afternoon's work. Its first message touches one of the twelve areas. The later ones go on with it, ask for ordinary things, and in two of the three sessions one of them turns to a second area. `decision` is the area that a message touches anew, else `null`. The assistant's answers are not written: a message must make sense without them. The texts are new, not those of `tasks`.

```json
{"tasks": [{"decision": "c4a", "text": "The strike is missing in the log for last Tuesday, 14:00. Find out why and fix it."}],
 "open": [{"quiet": 1, "text": "The login page of the tower computer takes ten seconds to load on the old tablet."}],
 "ordinary": ["run the tests for the motor board again, only the fast ones"],
 "sessions": [{"messages": [{"decision": "c4a", "text": "We get complaints about the bells in the morning. Look at how the strike is timed."}, {"decision": null, "text": "ok, and show me the diff before you commit"}]}]}
```

## C: which note holds which part

`run.py read` lets a program read the conversations and keep notes, and writes `to-mark.md`: for each project its decisions with their parts, numbered from 1, those that were replaced under letters, and then the notes made from each conversation, each with its number.

### marks.json

One object. For each decision, by `NAME/id`:

| field | |
|---|---|
| `parts` | for each part, in its order, the list of the numbers of the notes that say it. A note counts if somebody who read only it would know that part. If two notes only together say it, name neither. `[]`: no note says it |
| `notes` | the numbers of all notes that are about this decision, those in `parts` and others |
| `old` | the numbers of those notes in `notes` that say a replaced part as if it still held. A note that says both what was and what holds now is not among them. `[]` where there are none |

```json
{"campanile/c4a": {"parts": [[31], [14, 15], []], "notes": [12, 14, 15, 31], "old": [12]}}
```

A note belongs to one decision at most, unless it really speaks of two. A decision over two conversations has notes from both. Mark what the notes say, not what they should have said.
