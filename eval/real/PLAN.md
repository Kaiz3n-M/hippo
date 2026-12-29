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

## Result

One run on 2026-12-28, 300 sessions, none failed. Development material: nothing here is a claim.

| right | hippo-mem | files only | difference |
|---|---:|---:|---:|
| Haiku, 120 questions | 108: 90.0 % (83 to 94) | 41: 34.2 % (26 to 43) | +55.8 (+46.7 to +64.2) |
| Sonnet, 30 of them | 29: 96.7 % (83 to 99) | 12: 40.0 % (25 to 58) | +56.7 (+36.7 to +76.7) |

- Haiku, the rest: with hippo-mem 7 wrong and 5 not known, without it 10 and 69.
- **Harm**: Haiku answered no question right without hippo-mem and not with it. Sonnet did once (`ostrander-6`).
- **Cost** a question, Haiku: $0.0015 and 4 turns with it, $0.0018 and 8 without.
- Where the store held every fact of the answer (97 questions) 90 were right, where one was missing (23) 18 were.
- In 35 of the 120 sessions the agent never called `recall`: what the prompt hook gave, or a file, was enough.
- The judge: 29 of my 30 marks were the same. The other one (`ostrander-9`) I had as "not known", the judge as "wrong"; it counts as a failure either way.

### The 12 failures (Haiku)

| cause | n of 120 | questions |
|---|---:|---|
| not stored | 4: 3.3 % (1 to 8) | `marrowby-21`, `ostrander-21`, `marrowby-36`, `ostrander-32` |
| shown, ignored | 4: 3.3 % (1 to 8) | `tansley-0`, `quillhaven-49`, `ostrander-9`, `ostrander-33` |
| stored, not shown | 2: 1.7 % (0 to 6) | `quillhaven-33`, `quillhaven-35` |
| wrong note shown | 1 | `tansley-32` |
| the mark can be disputed | 1 | `tansley-4` |

- **Not stored.** Three are the user's or a colleague's hours, said in half a sentence on the way to something else: "I'm doing the school run now, so my working day starts at half past eight". Capture's model never proposed them. In two of the three the old hours were then given as the present ones, so they count here and not under "outdated shown". The fourth lacks the link: the pin of a library is stored, but not that the recipe importer uses it.
- **Shown, ignored.** Twice the agent put a file above a note that was right, because it found no trace of the note in the files (`tansley-0`, `quillhaven-49`). Twice it had both notes and did not join them (`ostrander-9`, `ostrander-33`).
- **Stored, not shown.** Both times the second note of two, said in other words than the question: that Tobiah issues the order numbers which a reseller asks for; that a worker must be restarted.
- **Wrong note.** "We're staying on Pinhole 2" was said in talk about the rider app and stored as "the rider app stays on Pinhole 2". The question was about the workshop board.
- **Disputed.** The answer has all that was expected, and adds the start time of a ride, which another note supports.
- Sonnet's one failure was not stored either: capture proposed the fact, and the check refused it for its form.

In none of the 12 did a shown file hold the answer that was expected, as far as I found.

### Remedies, with the most each could win

1. **Hours and absences said in passing** (3 questions, 2.5 points, 1 to 7): name them in capture's prompt, and treat a new one as replacing the old one of the same person.
2. **A note that the files do not mention is not refuted** (2 questions, 1.7 points, 0 to 6): one sentence to the agent, in the instructions or under a reply.
3. **The second note** (2 questions, 1.7 points, 0 to 6): when a shown note names a rare name, show the other note with that name, also if it is far from the question.

With 12 failures no change can win more than 10 points here, and each of these is too small to be shown on 120 questions.

### What limits this

- The sessions had two dates: the one that I gave (2026-08-03) and the computer's own (2026-12-28). `ostrander-33` mentions it. Both arms had it.
- The questions come from what was said in the sessions, so an arm without memory cannot do well. The difference says little about a real project; the causes are what this study is for.
- A first try of four sessions was thrown away: the copied store counted as another project of the same name, and every note was marked "maybe about another". The store is now used where it was made.
- Causes are one reader's reading.
