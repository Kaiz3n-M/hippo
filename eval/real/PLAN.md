# Where does hippo-mem still fail in real sessions?

A diagnosis; nothing is built from it here. Written before any session was run.

Why: the 236 questions of [capture2](../capture2/README.md) were asked with memory search as the only tool. The studies `eval/source` and `eval/filehint` showed that a real session also searches the project's files, and then answers questions that the test counts as lost.

## Material

Used-up material, so no claim may come of it: the five development projects, the store that capture filled from their ten sessions each (`capture@ac`: 0.25.1 with the repairs that went into 0.27.0), and a folder with the files that those sessions showed. A file is put together as it stood last: an edit takes out what it replaced, and a setting shown again with another value counts as changed.

**Sample**: 120 of the 236 answerable questions, `random.Random(20261228).sample` over their ids in order. Sonnet answers the first 30 of that list.

## Sessions

`claude -p` with its usual system prompt, Read and Grep, in that folder, told only the date. One question a session, a fresh copy of the store each time.

- **memory**: hippo-mem 0.27.0 as `setup` installs it: the server with its tools, and the hooks at start, prompt and stop
- **none**: the same without hippo-mem

120 questions x 2 arms with Haiku, 30 x 2 with Sonnet: 300 sessions. At most 400 model calls with the marking. A session that ends in an error is run again and counted. If the plan's limit is reported as near (80 %), I stop and report what there is.

## What is counted

1. Right, wrong, not known, per arm and model, by the judge of capture2 (Sonnet, not told the arm). Shares with 95 % intervals (Wilson); the difference with a paired bootstrap over questions.
2. **By where the answer stands**: a shown project file, the store, both, neither. A fact is in the store if the judge of capture2's `cover` found it; in a file if I find it there when I read it for a failure.
3. **Every question that the memory arm does not answer right** gets one cause, the first that fits, by my reading of the whole session:
   - *question unclear*, or the mark is wrong: a person could not know what is meant, or the answer is right after all
   - *not stored*: no note holds what the answer needs
   - *stored, not shown*: a note holds it, and neither a hook nor a tool's reply had it
   - *outdated shown*: the former value was shown, the present one was not
   - *wrong note shown*: a note says something false, and the answer follows it
   - *shown, ignored*: the note was shown and the answer does not use it, or uses another
   For each also: was it in a file, and did the session look there?
4. **Harm**: questions right without hippo-mem and not right with it.
5. The judge: 30 answers drawn by seed 30, marked by me before I look at its marks.
6. Cost and turns per question, both arms.

At the end the two or three largest causes, each with one remedy and the most it could win: its number of questions of 120, with the interval.

## Limits known beforehand

Haiku mostly. Invented projects whose files are short and few, so easier to search than real ones; and only files that a session once showed, which favours the arm without memory. Questions were written from what was said, which favours memory. Questions that nothing answers are not asked, so invented answers to those are not measured.
