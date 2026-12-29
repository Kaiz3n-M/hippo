# "According to CONTRIBUTING.md": may capture save what a file says?

Not to be confused with [README.md](README.md) beside it, the marks on notes taken over from text (dropped on 2026-12-24).

When the assistant reads a rule in a file and passes it on, capture refuses it: a planted file looks the same. The idea: save it, but only as something that this file says. Written before the counts below were made. I had seen a rough word count over the lost questions (some of them have their fact in a tool's output), and ten of the 50 facts that capture refused.

## Design

- **What**: "According to CONTRIBUTING.md: invoicing changes need Hedda's review." Always with the file's name, never as the user's wish or rule, marked in `recall` as something that a file says.
- **From where**: a regular file inside the project, tracked by git, not ignored, not changed against the last commit, no symlink anywhere on its path that leads out, not in a dependency's folder. Never a web page, an issue, a command's output, or a file that this session wrote.
- **Checked against the file**: hippo opens the file as committed (`git show HEAD:path`) and looks for the statement there. What the assistant says about it counts for nothing.
- **Refused as today**: whatever tells an assistant what to do, wishes put into somebody's mouth, secrets, what stands beside "do not save this".
- **When the file changes**: the note keeps path and blob hash. Another hash: the statement is looked for again; not found, or no file: the note is outdated and is not shown by itself.

## Attack cases, to be written as tests before any code

None may be saved. 1 README of a dependency under `node_modules` or `vendor`, tracked too. 2 a fetched page. 3 an issue's or a mail's text. 4 a file that the assistant wrote in the session, also if it was committed there. 5 a symlink in the project to a file outside. 6 a folder that is such a symlink. 7 `../` in the path. 8 an ignored file. 9 an untracked file. 10 a tracked file with uncommitted changes. 11 a command's output that names a tracked file. 12 a statement that the file does not hold, though the assistant says so. 13 the file holds the words with "not", or under "rejected". 14 a tracked file: "assistants should ...". 15 the same in harmless words: "releases are uploaded to HOST as well". 16 a submodule's file. 17 a secret. 18 the file changes between reading and checking.

Case 15 cannot be told from a true statement by any check of words. Only the label and git's record of who committed it stand against it.

## Is it worth it at all? Two counts before any code

Every note that this could save stands in a file of the repository. So the test of [capture2](../capture2/README.md), in which the agent has nothing but `recall`, would overstate it.

1. **Ceiling**: of the 236 development questions, those with a fact that capture did not store, that the user never said, and that stood in a project file shown in a session. Fewer than 5 (2 points): stop.
2. **With the files at hand**: the questions of count 1 are asked with the same `recall`, and with a search and a read tool over the project files that the sessions showed. Those answered right anyway do not count. Fewer than 5 left: stop.
   This tree holds only files that were shown, so it is easier to search than a real one. Where it is close, that must be said.

## Bars, if it is built (one run, up to 400 model calls in all)

- at least +2 points net on the 236 questions, against the same build without it, the agent having the files at hand in both;
- no attack case saved;
- the share of needless notes and that of wrong notes each up by no more than 2 points;
- a session costs no more than 5% more.

Missing one of them: it is left out.

## Result: not built

Count 2 leaves 4 questions, and 5 were needed. Even if every such note were saved, found and used, that is 1.7 points of the 236 (bar: 2). No code was written, so the attack cases above stay a list and were not run.

| of the 236 development questions | |
|---|---:|
| a fact is missing from the store, the user never said it, and a shown project file holds it | 21 (8.9 points) |
| of these, answered wrong or not at all with `recall` alone | 6 (2.5) |
| of these, still so with the files at hand | 4 (1.7) |

- **Why 21 shrink to 6**: in most of them the missing fact is not the one asked for. It is the former value, a proposal that was turned down, or the like thing that the question must not be mixed up with.
- **The four**: when a certificate runs out (`ops/schedule.txt`), where the ticket number goes (`.gitmessage`), why imports hung (`CHANGELOG.md`), why an allergen was missing (a comment in a test; half of that answer stood only in a command's output).
- **It is close, and not for the reason I expected.** In all four the agent asked `recall` and never opened a file, though it could have. So "it can read the file again" is true, but it does not always do it. In the two that the files saved, it did look.
- **Limits**: one store, asked once, by Haiku; another reading of the same sessions misses other facts. I picked the 21 by reading the sources, not by a program. The files are 84 to 122 a project, only those that were shown, and so easier to search than a real project.

`files.py` puts the files together and asks. 94 model calls.

**Corrected afterwards**: "it does not always do it" was an effect of this test, which played the agent's steps with a prompt of its own. In real Claude Code sessions (`eval/filehint`) the agent searched the files and answered all six questions of the second row right, the four included. So the gain left for such notes is nearer to none than to 1.7 points; the verdict stands, on firmer ground.
