# The code a message names, as one more wording of the query

31 December 2026. Written and committed before anything was measured.

## The idea

The prompt hook searches with the user's message. That names a symptom and a place
("fix `cloth_needed` in `bobbin/yardage.py`"), seldom the rule that matters. So: find the
file and symbol names in the message, read that definition (with a size cap), and search
once more with its identifiers split into words, its comments and its docstrings. The two
results are merged by rank. The message's own best matches keep their places, and as many
notes of about the same length are shown as today. The text is a query only, never stored.

Earlier, a file that was read added little as a query ([unseen](../unseen/PLAN.md)), and
only 260 of 778 real prompts name the file at all ([trail](../trail/README.md)).

## Material

**First set: [eval/small/test](../small/test/README.md).** 20 invented repositories with
code, 112 tasks, 685 notes, marks of which note holds which part. All 685 notes are in
**one store under one project name**, notes of one conversation together, spread over
1 October to 20 December 2026. The repository a task is asked in holds only its own files.

The 20 projects are split by lot before anything is run (`random.Random(1)`, 10 and 10
of the sorted names): one half to **choose** the settings on, the other **held out**.

- choosing: to be printed by the script from this seed, and not changed;
- held out: the other ten. It is run once, and only if the idea is built.

**Second set: sde-bench**, for the sign only. The bug reports of `eval/sdebench` (real
bug reports on boltons, the module of each planted as the benchmark has it), the stores of
the run of 243 sessions (`eval/sdebench/whole`: each bug's own notes among those of 140
other conversations), and the points of [needs.py](../unseen/needs.py). It has served
other ideas, and nothing here has been chosen on it. It is not run until the settings are
fixed.

## What is counted

- **Parts in view:** of the marked parts of a task's decision (those that some note
  holds), the share whose note stands whole before the agent: in the brief at the start or
  with the message. Mean over tasks; for sde-bench over points.
- **Wrong notes** (tasks that need no note, and near misses): notes of another project
  with the message, and at a near miss the notes that say what holds for the one case.
- **Places and length:** with the message at most as many notes as today's hook shows
  there, and at most 2% more characters of them on average. Where the hook is silent today
  it stays silent.
- Ranges: 95%, the projects (sde-bench: the bugs) drawn again, 10,000 draws, seed 1.

## Steps

1. **Outside the program**, on the choosing half: a script runs the hook as it is, asks
   hippo-mem 0.39.0 a second time with the wording from the code, and merges. Tried:
   - the wording: the file and symbol names split into words alone (no file is read); the
     definitions' identifiers, comments and docstrings; both; with the whole file or
     nothing where the named symbol is not in it; caps of 700 and 1,500 characters;
   - the second search: as the hook searches, as `recall` does, and without the reranker;
   - the merge: the message keeps its first 1, 2 or 3 notes.
   The setting with the most parts in view, among those with no more wrong notes, is
   taken. **If it gains less than 8 points on the choosing half, or its range there is not
   above 0, nothing is built.** The figure of the chosen setting is the best of many and
   flatters.
2. Only then: build it as an option, off by default, with tests, and run the held-out
   half once and sde-bench once.

## Bars

All of them, or it is not worth it. None moves afterwards.

1. Held-out half: parts in view at least **+8 points**, the 95% range above 0.
2. A message that names no file or symbol: the hook's output **byte-identical**.
3. Near misses and tasks that need no note: **no more wrong notes**.
4. The prompt hook at most **15 ms** slower (median and 95%, on a quiet machine).
5. sde-bench: the gain **keeps its sign**.
