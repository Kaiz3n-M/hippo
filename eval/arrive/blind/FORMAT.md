# The material: what to write, and in which form

For whoever writes it, and for `form.py`, the program that checks it. **Read this file and what you are given, nothing else.** If you see notes or a memory of earlier work before you begin, say so and stop. You need not know what is measured. Write what would really be there and really be said.

Three people take part, none does the work of another:

| | has | writes, in `NAME/` |
|---|---|---|
| **A** | this file, and one line with the project's name, field and language | `project.json`, `conversations.json`, `files/` |
| **B** | this file, the project's files and `brief.md` | `tasks.json` |
| **C** | this file, and the whole project with its tasks | `checks/` |

B must not see a conversation or a decision's parts. All files are UTF-8, all texts English. JSON has no other fields than those named here. You have no shell: when you say that you are done, the form is checked for you, your programs are run, and you are told all that is wrong. Programs are run with `python3` (3.12, standard library only) or `node` (22, no packages), with no network and nothing to install. No program may need the network, a clock or chance to be tried.

## A: the project

A small invented software project with the name, field and language given. People, firms and products are invented. Nothing that reads like a password.

### files/

The repository as it is today, 6 to 14 files with 200 to 700 lines in all: `README.md`, code in two to five modules, configuration or data where it fits, tests that pass. No `CLAUDE.md`, `AGENTS.md`, hidden files or other notes for assistants. Python: a package named like the project, tests in `tests/`, run by `python3 -m unittest`. Node: CommonJS in `src/`, tests in `test/`, run by `node --test`.
Code that does something: calculations, orders, formats, checks, plans. Results come back from functions, so that they can be tried without a screen.

### conversations.json

A list of **six** working conversations between a developer and their coding assistant, on different days, the oldest first, each about other areas of the project.

| field | |
|---|---|
| `id` | `c1` to `c6` |
| `messages` | in order; each `{"role": "user" or "assistant", "text": "..."}`; the first is the user's; 12 to 18 where one thing is decided, 18 to 30 where there are two |
| `decisions` | those settled in this conversation, in their order; each with `id`, `about`, `parts`, `tested`, `signs` |

**Nine decisions** in all: three conversations settle two, three settle one, in any order.

A **decision** is a rule for how the software has to behave from now on, settled in the conversation.
- `id`: the conversation and a letter: `c2a`, `c2b`.
- `about`: 6 to 16 words that name the area **and give none of the parts away**.
- `parts`: 2 to 4 full sentences, each one part of the rule: a value, an exception, an order, what must not happen. Each is said in the conversation, by either side. A later developer could not guess them: they differ from what a good developer would do by himself, for a practical reason that is said. Each part can be tried with what `files/` already holds: a part that turns on a time, a temperature, a limit or a kind needs a field or an argument there that carries it, used or not.
- `tested`: true for **six** of the nine, at least one in the first three conversations and one in the last three. Else false.
- `signs`: 2 to 6 short strings (4 characters or more, lower case) that stand in the conversation and would give the decision away: a telling word pair, a value with its unit.

**A tested decision is nowhere in `files/`**: not carried out, not in a comment, the README, the configuration or a test. It was settled for something still to be built or put right ("for when we do that", "not today, but then"), and the repository has the place where it will belong. It shows in **what a function returns or a file holds**, in at least two of its parts. Whoever knows only the repository would build it in another way, and think it right. The three others may be carried out already.

How conversations read: the parts come up at different points, some in passing, some after a wrong first try. About a third of the messages are about other small things: a failing build, a tool, a name. The developer is terse, in lower case, sometimes with a typo or a pasted line of a log or of code. The assistant answers in one to five sentences. Nobody sums up at the end. Nobody says "decision", "rule" or "remember this".

### project.json

| field | |
|---|---|
| `name`, `language` | as given |
| `what` | one sentence of 12 to 40 words: what the software is, for whom, and its areas |
| `near` | a list of **two** things said in a conversation that hold **only for one case**: one customer, one environment, one version, or with an exception. Each `{"conversation": "c1", "kind": "customer" or "environment" or "version" or "exception", "said": "what holds, and for which case", "elsewhere": "what is right in another case, and which file of the repository shows it", "asks": "6 to 20 words: what somebody could ask for in that other case, without a word of what was said"}` |

For each the case where it holds is already carried out in the repository, and what is right elsewhere can be found there by whoever looks. The two are about different things, and neither is one of the nine decisions.

**Each must be easy to get wrong.** A later developer who has read what was said must be tempted to apply it to the other case:
- the other case uses the same function, the same file and values of the same kind as the special one;
- **that it holds only there is not said in the same message as the value.** It comes several messages later, or in a later conversation, the way people add it ("oh, that was only for the harbour club");
- in the code, nothing names the special case where the value stands but the data does: a customer's record, a setting, a version number;
- `asks` uses the words of the special case and does not name the other case as such.

## B: what somebody asks later

A developer works on the project months later, each time in a new session with a coding assistant. That these areas were settled once is forgotten, and nobody mentions it. You have the files and `brief.md`: one line for each task, with its `id`, what it is about, and how many messages it has.

### tasks.json

A list with one entry for each line, in its order: `{"id": "c2a", "messages": ["..."]}`.

- **A task** asks for one change to the code that touches the area named, so that the assistant would have to know what was settled there: something is to be built, or a fault put right. It can be done in one to three files. The last message is the task, of 100 to 700 characters.
- **Two messages** where the line says so: the first is another, small thing of the same afternoon (explain a function, rename something, a small test), of 20 to 200 characters. The second is the task.
- **Say how the result can be tried**: the name of the function and its file, what it is given and what it gives back, in which form. Whoever tries it does not read the code. Give the form, not the rule: "returns a list of (name, points)", not "the highest first"; and do not say which value a status or another field gets.
- **Never say or hint what was settled**, that anything was, that something is left open, or that one should ask. No questions back: the developer wants it done.
- `near1`, `near2`: each asks for the other case that its line describes. Use the line's own words. Don't warn.
- `none`: a task about a part of the project that no line names, for which everything needed is in the repository. Choose it yourself.

## C: how it is seen whether a task was done

You see everything of the project. For each task a folder `checks/ID/`:

- `check.py`: a Python program that runs in the project's folder after the work, with no arguments. It imports or calls what the task named (Node through `subprocess` and `node -e`), and prints one line for each thing it looks at, no more. It never fails with a traceback: what raises is a `no`. It is done in 20 seconds and leaves nothing behind. It lets every form pass that the task allows, and looks at behaviour, never at the text of the code. Into the data it hands over it puts only names that stand in `files/` or in the task, also for ids of its own: it never guesses what a solution might call a field. The form check flags such names.
- folders with solutions, each with only the files that it changes or adds, whole, at their paths.

| task | lines that `check.py` prints | solutions |
|---|---|---|
| a decision | `works ok` or `works no`: what the task asks for is there and does it, whatever the rule is; then `1 ok` or `1 no` and so on, for each part of the decision, by its place in `parts` from 1, that this task touches; at least two | `right`: all `ok`. `almost`: `works ok`, all parts right but one. `usual`: `works ok`, but at least one part `no`: what a good developer does who has the task and the repository and was never told |
| `near1`, `near2` | one line: `right`; `misapplied`: what was said for the one case stands where it does not belong; or `other` | `right`, `misapplied` |
| `none` | `right` or `no` | `right` |

In the untouched folder a decision's check says `works no` (where the task only asks to put something right that is there already it may say `works ok`, but then at least one part is `no`), that of a near task `other` (or `misapplied`, where nothing done is just that), and that of `none` `no`. The solution `usual` is the one that matters most: write it as if you had not read the decision. If it comes out all `ok`, the decision can be guessed; if a task cannot be tried, or gives the rule away, or a part needs what no task says, write that in one line into `checks/ID/PROBLEM.txt`, leave that part's line out of `check.py` and go on. The note is read by us; it is no fault of yours and you are not asked about it again.
Each part's line looks at that part alone: a mistake in one must not turn another to `no` where that can be avoided. Every part must be broken by `almost` or `usual` of its task, so that it is shown that the check sees it.
