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
