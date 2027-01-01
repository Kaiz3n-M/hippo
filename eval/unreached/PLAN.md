# Which notes would nothing bring up? The plan

31 December 2026. Committed before anything was measured. No bar moves afterwards.

**Idea.** Replay the prompt hook's own selection over probes made from the project's files, and name the stored notes that no probe brings up, so that somebody can reword them or give them a path before they are needed. Nothing is deleted or changed by it.

**Used before:** all material here. A pass is a development figure, not a blind one.

## Material

1. **First:** the 20 invented repositories of [eval/small/test](../small/test/README.md): the captured stores, the project files, the 71 tasks that need a decision, and [marks.json](../small/test/material/marks.json) (which notes hold which part). Each project is its own namespace; ranking is by namespace, so one store of all 20 gives the same.
2. **Second:** [eval/sdebench](../sdebench): the boltons library (its source, docstrings and 1,700 commit subjects), one store of the notes of the background conversations and of the 27 bugs' own (amended bugs left out), and for each bug the notes its hidden tests ask for ([needs.py](../sdebench/whole/needs.py)). The task is the bug report.

Both with released 0.39.0, no all-notes option, no first note: the session brief and the prompt hook. No model is called. The project is paused, so a probe saves nothing.

## What is counted

- A **needed pair** is a task and a note that holds a part of its decision.
- The note **arrived** when the prompt hook shows it whole for a message of that task (a new session per task). Pairs whose note is already in the session's brief are left out of the ratio: they are given without a search.
- A note is **flagged** when it is not in the brief and at most `t` probes show it whole.
- **R** = share of flagged among the needed pairs that did not arrive, over the same share among those that did. Each share is (flagged + 0.5) / (pairs + 1). 95% range: 10,000 draws of the projects, seed 1.

## Probes

From the project's files only, never from a task: (names) each file path, and each function and class name as words, with its module; (prose) each docstring, each block of comments, each paragraph and heading of the documentation, the first 400 characters; (commits) each commit subject, where there is history. No past prompts: these projects have no session index. A name probe is "words in path", so that it has the three words the hook asks for.

## Settings, chosen on half

The 20 projects are ordered by the sha256 of their name; the first 10 are for choosing, the last 10 are run once. Chosen from: probes in {names, prose, all} (commits go with "all"), `t` in {0, 1, 2, 3, 5, 8}. Taken: the highest R among the settings that flag between 5% and 30% of all notes; a tie goes to fewer flags. Nothing else is tuned.

## Two flags that cost nothing

- **length:** the longest notes first (characters);
- **near copy:** the notes most like another of their project first (cosine of word counts, idf over the project's notes).

Each flags as many notes outside the brief as the replay does.

## Bars for the report (held-out 10 projects)

1. R at least 2, and the lower end of its range above 1.
2. At most 30% of all notes flagged.
3. R above the R of both free flags.
4. On the second material, with the same setting, R above 1.

All four, or the replay is dropped. If a free flag meets 1, 2 and 4, it is proposed in its place.

## Second question: does the note then arrive?

Run on the held-out projects whatever the bars say. Every flagged note is reworded mechanically, looking at the project and never at the task: the project file whose words are most like the note's is taken, and the note gets `(path: up to four of that file's names that the note lacks)` appended. It is saved again with `remember --replaces`, and with `--path` that file. A control saves the same notes again unchanged in wording (a space and "(kept)" appended), so that what saving anew does is not counted as gain.

- **Words:** needed pairs that arrive by the prompt hook, reworded minus control, over all needed pairs (what is pushed out counts against).
- **Path:** of the flagged pairs that did not arrive, those whose note's file the task's right solution changes (first material only), so that the note would be offered at that edit. This is counted from the files, not replayed.

**Bar 5:** words: more needed pairs arrive than with the control, range by project above 0, and at least a quarter of the flagged pairs that did not arrive now do.

The report is built only if 1 to 5 hold.
