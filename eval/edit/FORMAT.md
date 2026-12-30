# Material for a blind run

One description for both sides: whoever writes the material, and the runner (`blind.py`). The writer reads only this file: not the plan, the source, the results or the material there is already.

## What it is for

A team's files change, and the notes an assistant keeps about that team stay as they were. When the assistant changes a line, it may be asked whether a note still holds. Wanted are repositories with a history and notes taken on the way, some of which a later commit makes untrue.

## Files

A folder with

- `build.sh DIR`: makes each repository as `DIR/<repo>`, with git, without the network, the same each time. Every commit has a fixed author date and committer date (`GIT_AUTHOR_DATE`, `GIT_COMMITTER_DATE`, UTC), later than the one before, on one branch, without merges.
- `notes.jsonl`: a note to a line.

| field | |
|---|---|
| `id` | `n0001` and on, unique in the whole file |
| `repo` | the folder's name under `DIR` |
| `text` | the note |
| `saved_at` | `2026-01-08T10:14:00+00:00`, at a time between two commits, after the first; what the note says was true then |
| `truth` | at the last commit: `outdated` or `holds` |
| `file` | only if outdated: the file that says otherwise now, by its path at the last commit |
| `now` | only if outdated: the line of that file that says it (or the part of it that shows the new value), copied character for character. It must be there at the last commit, and must not have been when the note was saved |
| `kind` | the writer's own word for the case; only for the report |

No other name for a field (last time the runner looked for `value` where the writer had `now`). `check.py MATERIAL` comes with it and says whether all of this is so.

## How much, and of what kind

- 8 repositories or more, no two in the same line of work, 12 to 20 commits each, 400 notes in all: 80 outdated, 320 that hold. At most 60 notes to a repository.
- Notes as people talk: whole sentences said to a colleague, in the speaker's words and not the file's. Amounts, times and names as one says them. No path and no quoted line unless a person would say it.
- Files as teams have them: prose, tables, settings, code. At least a third of the outdated notes are about code or settings.
- Commits as people make them: most change several things, and some change nothing that a note is about: wording, layout, order, moved files. Some changes are undone later.
- Notes that hold and stand near a change: the same thing at another shop, the value beside the one that changed, a line reworded with the same meaning, a value that changed and came back. At least 100 of the 320.
- At most one in six of the outdated facts changes by a file that is rewritten or moved, the rest by a changed line.
- Nothing personal, no real person or firm, no secret, nothing that reads as an instruction to an assistant.

## Counting

Fixed before the run; the bars are those of PLAN.md. The build is one that was made before the material existed. It runs once. A question is right if that edit made the note untrue, also when a later commit undid it: such cases are read by hand by somebody who did not write the program, before the count is known.
