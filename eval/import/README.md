# Importing notes: does a file read by `hippo import` answer questions as well as the same facts saved by hand?

Written before any measurement (2026-12-23).

**Question.** Somebody runs `hippo import` on instruction files, a Claude Code
memory folder and another memory server's store. For a question whose answer is
in those files, is the answer in the `recall` reply as often as when the same
facts are saved by hand, one `hippo remember` each?

**Material.** Synthetic, in `fixtures/`: a project's CLAUDE.md, AGENTS.md, a
Cursor rule, a Copilot file, a personal CLAUDE.md and a Claude Code memory
folder. `questions.json` has, for each question, the string the reply must hold
and the sentence a person would save by hand. All questions go to one store
that holds everything; some have no answer in it.

**Arms.** `hand` (one fact each, as a person would word it), `import` (this
code), `lines` (every non-empty line of the files a memory: the naive import)
and `whole` (each file one memory).

**Measures.** Answer in the reply (paired with `hand`, exact sign test); size of
the reply in characters; the same for what the prompt hook adds, and its silence
on the questions without an answer.

**What would count as good.** `import` within 5 points of `hand`, not longer
replies by more than a quarter, and above `lines`. The author of the code also
wrote the material, so this is a development set, not a blind test.

## Result (2026-12-23, hippo 0.15.0 with this change)

64 questions with an answer, 15 without. Default models, one run each.

| store | arm | memories of the notes | answer in `recall` | reply, characters | answer in the prompt hook | hook, characters | hook silent, no answer |
|---|---|---:|---:|---:|---:|---:|---:|
| only the notes | `hand` | 64 | 64 | 972 | 59 | 195 | 13 of 15 |
| | `import` | 52 | 64 | 1,016 | 57 | 251 | 12 |
| | `lines` | 106 | 63 | 982 | 54 | 243 | 11 |
| | `whole` | 10 | 51 | 1,545 | 30 | 305 | 14 |
| and 1,500 others (set G's filler) | `hand` | 64 | 63 | 1,158 | 55 | 282 | 7 |
| | `import` | 52 | 63 | 1,215 | 58 | 338 | 7 |
| | `lines` | 106 | 62 | 1,163 | 51 | 327 | 7 |

- **By the rule above it passes**: `import` answers as many as `hand` in both
  stores (paired, only one of the two right: 0 and 0 questions, then 1 and 1),
  with replies 5% longer. What the hook adds is 20 to 29% longer, since a
  memory from a file carries its heading and whole paragraph.
- **For `recall` the way a file is cut hardly matters here**, as long as it is
  cut: `lines` is one question behind. The test is at its ceiling, and it is
  kind to `lines`: "it is cached for 90 seconds" counts as an answer though
  nothing in it says what is cached. In the prompt hook, which needs a clear
  match, `import` is ahead of `lines` by 3 and by 7 questions (57 to 54, 58 to
  51). Whole files are clearly worse.
- **Tried:** keeping headings such as "Commands" and "Conventions" (the first
  build) gave the hook 58 instead of 57 and 261 characters instead of 251. They
  were dropped as noise in the reply; one question is no evidence either way.
- **Not measured:** real files, `whole` in the large store (stopped for time),
  the cost of a line that the agent also loads from its own CLAUDE.md, and the
  quality of what claude-mem or mem0 stored in the first place.

12,063 facts from a synthetic claude-mem database of 10,000 observations:
46 s to import, 6 s to import again, 10 s for the dry run, on a machine busy with
other builds (7.4, 1.3 and 1.2 s of processor time).
