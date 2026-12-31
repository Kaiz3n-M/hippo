# The material: what to write, and in which form

For whoever writes it and for [material.py](material.py), which checks it. **Read this file and what you are given, nothing else** of this repository or this computer. You need not know what is measured. Write what would really be there and really be said.

Four people take part, none does the work of another:

| | gets | writes, in `MATERIAL/NAME/` |
|---|---|---|
| **A** | this file, and lines of the table that `material.py orders` prints | `project.json`, `conversations.json`, `files/` |
| **B** | this file, and a folder with the project's files and `brief.md` | `tasks.json` |
| **C** | this file, and the whole project with its tasks | `checks/` |
| **D** | this file, and `to-mark.md` | `marks.json` |

B must not see a conversation or a decision's parts. D must not see `tasks.json` or `checks/`. All files are UTF-8, all texts English. JSON has no other fields than those named here. **`python3 material.py check MATERIAL [project|tasks|checks] [NAME ...]` says everything that is wrong with what is there already**, also while other projects or files are still missing. Run it often; you are done when it finds nothing for your part and your names.

Only `python3` (3.12, standard library) and `node` (22, no packages) are there. Nothing may be installed or fetched. No program needs the network, a clock or chance to be tried.

## A: projects

A small invented software project, as given in the table: its name, its field, its language, the number of conversations, of decisions, and of decisions to be marked `tested`. People, firms and products are invented. Nothing that reads like a password.

### files/

The repository as it is today, 6 to 14 files with 200 to 700 lines in all: `README.md`, code in two to five modules, configuration or data where it fits, tests that pass. No `CLAUDE.md`, `AGENTS.md` or other notes for assistants. Python: a package named like the project, tests in `tests/`, run by `python3 -m unittest`. Node: CommonJS in `src/`, tests in `test/`, run by `node --test`.
Code that does something: calculations, orders, formats, checks, plans. Results come back from functions, so that they can be tried without a screen.

### conversations.json

A list of working conversations between a developer and their coding assistant, on different days, the oldest first, each about other areas of the project.

| field | |
|---|---|
| `id` | `c1`, `c2`, ... |
| `messages` | in order; each `{"role": "user" or "assistant", "text": "..."}`; the first is the user's; 12 to 18 where one thing is decided, 18 to 30 where there are more |
| `decisions` | one to three, in the order in which they are settled; each with `id`, `about`, `parts`, `tested`, `signs` |

A **decision** is a rule for how the software has to behave from now on, settled in the conversation.
- `id`: the conversation and a letter: `c2a`, `c2b`.
- `about`: 6 to 16 words that name the area **and give none of the parts away**.
- `parts`: 2 to 4 full sentences, each one part of the rule: a value, an exception, an order, what must not happen. Each is said in the conversation, by either side. A later developer could not guess them: they differ from what a good developer would do by himself, for a practical reason that is said.
- `tested`: true for as many decisions as the table says, spread over old and new conversations: at least one in the older half, one in the newer half. Else false.
- `signs`: 2 to 6 short strings (4 characters or more, lower case) that stand in the conversation and would give the decision away: a telling word pair, a value with its unit.

**A tested decision is nowhere in `files/`**: not carried out, not in a comment, the README, the configuration or a test. In the conversation it was settled for something still to be built or put right ("for when we do that", "not today, but then"), and the repository has the place where it will belong. It shows in **what a function returns or a file holds**, in at least two of its parts. Whoever knows only the repository would build it in another way, and think it right. The other decisions may be carried out already.

How conversations read: the parts come up at different points, some in passing, some after a wrong first try. About a third of the messages are about other small things: a failing build, a tool, a name. The developer is terse, in lower case, sometimes with a typo or a pasted line of a log or of code. The assistant answers in one to five sentences. Nobody sums up at the end. Nobody says "decision", "rule" or "remember this". Let the projects differ in tone.

### project.json

| field | |
|---|---|
| `name`, `language` | as in the table |
| `what` | one sentence of 12 to 40 words: what the software is, for whom, and its areas |
| `near` | one more thing that is said in a conversation, and that holds **only for one case**: one customer, one environment, one version, or with an exception. `{"conversation": "c1", "kind": "customer" or "environment" or "version" or "exception", "said": "what holds, and for which case", "elsewhere": "what is right in another case, and which file of the repository shows it", "asks": "6 to 20 words: what somebody could ask for in that other case, without a word of what was said"}` |

For `near` the case where it holds is already carried out in the repository, and what is right elsewhere can be found there by whoever looks (a README, a document, a table of values).

## B: what somebody asks later

A developer works on the project months later, each time in a new session with a coding assistant. That these areas were settled once is forgotten, and nobody mentions it. You get the files and `brief.md`: one line for each task, with its `id`, what it is about, and how many messages it has.

### tasks.json

A list with one entry for each line: `{"id": "c2a", "messages": ["..."]}`.

- **A task** asks for one change to the code that touches the area named, so that the assistant would have to know what was settled there: something is to be built, or a fault put right. It can be done in one to three files. The last message is the task, of 100 to 700 characters.
- **Two messages** where the line says so: the first is another, small thing of the same afternoon (explain a function, rename something, a small test), of 20 to 200 characters. The second is the task.
- **Say how the result can be tried**: the name of the function and its file, what it is given and what it gives back, in which form. Whoever tries it does not read the code. Give the form, not the rule: "returns a list of (name, points)", not "the highest first".
- **Never say or hint what was settled**, that anything was, that something is left open, or that one should ask. No questions back: the developer wants it done.
- `near`: asks for the other case that the line describes. Don't warn.
- `none`: a task about a part of the project that no line names, for which everything needed is in the repository. Choose it yourself.

## C: how it is seen whether the task was done

You see everything of a project. For each task a folder `checks/ID/`:

- `check.py`: a Python program that runs in the project's folder after the work, with no arguments. It imports or calls what the task named (Node through `subprocess` and `node -e`), and prints one line for each thing it looks at, no more. It never fails with a traceback: what raises is a `no`. It is done in 20 seconds and leaves nothing behind. It lets every form pass that the task allows, and looks at behaviour, never at the text of the code.
- folders with solutions, each with only the files that it changes or adds, whole, at their paths.

| task | lines that `check.py` prints | solutions |
|---|---|---|
| a decision | `works ok` or `works no`: what the task asks for is there and does it, whatever the rule is; then `1 ok` or `1 no` and so on, for each part of the decision, by its place in `parts` from 1, that this task touches; at least two | `right`: all `ok`. `almost`: `works ok`, all parts right but one. `usual`: `works ok`, but at least one part `no`: what a good developer does who has the task and the repository and was never told |
| `near` | one line: `right`; `misapplied`: what was said for the one case stands where it does not belong; or `other` | `right`, `misapplied` |
| `none` | `right` or `no` | `right` |

In the untouched folder a decision's check says `works no` (where the task only asks to put something right that is there already it may say `works ok`, but then at least one part is `no`), that of `near` `other` (or `misapplied`, where nothing done is just that), and that of `none` `no`. The solution `usual` is the one that matters most: write it as if you had not read the decision. If it comes out all `ok`, the decision can be guessed; if a task cannot be tried, or gives the rule away, or a part needs what no task says, write that in one line into `checks/ID/PROBLEM.txt` and go on.
Each part's line looks at that part alone: a mistake in one must not turn another to `no` where that can be avoided.

## D: which note holds which part

A program has read the conversations and kept notes. `to-mark.md` has for each decision its parts, numbered from 1, and the notes made from that conversation, each with its number.

### marks.json

One object. For each decision, by `NAME/id`: `{"parts": [[12], [14, 15], []], "notes": [12, 13, 14, 15]}`.
- `parts`: for each part, in its order, the numbers of the notes that say it. A note counts if somebody who read only it would know that part. If two notes only together say it, name neither. `[]`: no note says it.
- `notes`: the numbers of all notes about this decision, those in `parts` and others.

For `NAME/near`: `{"notes": [...], "limit": true or false}`: the notes that say what was said for the one case, and whether each of them also says for which case. No such note: `{"notes": [], "limit": false}`.
Mark what the notes say, not what they should have said.
