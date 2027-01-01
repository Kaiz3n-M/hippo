# Known limits

[Back to the README](../README.md)

- **With hundreds of memories, rules you have not confirmed often never reach
  the agent.** A session start has room for 8 to 12 lines. In our test with
  about 300 memories and tasks chosen to tempt, a stored rule was broken in 27
  of 36 sessions. Confirm your rules with `hippo-mem rules` (then 4 of 72), or keep
  them in `CLAUDE.md` or `AGENTS.md` (3 of 72). Either makes sessions cost more
  ([eval/rules](../eval/rules/README.md)).
- **English works best.** hippo-mem's models are English. In Chinese, Japanese,
  Korean, Russian, German, Spanish, Italian, Portuguese and French `recall`
  finds more than before 0.18 in most of them, though less than in English
  (Korean least), and about half of lasting statements are captured. The prompt
  hook is quiet on most unrelated prompts in seven of them, but in German,
  Spanish, Italian, Portuguese and French it also shows the right memory less
  often than before. In Russian it still speaks on every prompt, in Japanese
  hardly ever. Asking in one language about notes in another is still weak. Our
  tests were written by a model; no native speaker checked them
  ([eval/lang](../eval/lang/README.md)).
- **Near misses still often get an answer.** "Who is Miso's vet?" gets `no
  memory` when the vet was never stored: hippo-mem checks that a question asking
  for an attribute (a vet, a version, a hostname, a birthday, a font) gets a
  memory that has it ([the attribute check](how-it-works.md#the-attribute-check)),
  and not for something else: "who is the release owner for the search
  service?" against the payments service's, "when is my mum's birthday?"
  against the user's own ([the qualifier check](how-it-works.md#the-qualifier-check)).
  That makes it silent on 51% of near misses on the held-out half of our
  dataset (8% before the attribute check; 58% over all its questions), 54%
  on a held-out developer set, and 13 of 21 on the half of a fresh set not
  looked at while building the qualifier check (5 before). The rest are not
  shaped like an attribute question ("how long are logs retained?", "has my
  talk been accepted?"), name an attribute that isn't listed, or put the
  qualifier where the rules don't look ("the p99 latency target" against
  "p95 latency"); hippo-mem stays silent on only 4 of LongMemEval's 30
  abstention questions, which are mostly counts and durations over several
  sessions. Catching these reliably needs reading comprehension a
  22M-parameter classifier doesn't have.
- **At long messages the prompt hook still speaks up too often.** At bug
  reports, logs and tasks about something your project has no memory of it
  added notes for 36% (54% with 0.28.0), at those about another project for 9%
  (20%). In stores of long memories only, it shows the needed one less often
  than 0.28.0 did (51.9% instead of 55.4%), and in stores of 1,000 memories
  too (39.9% instead of 41.9%). Where many memories are long, it takes 15 to 25%
  longer ([eval/find](../eval/find/QUIET.md)).
- **Of two memories that a question needs, the prompt hook often shows one.** In
  English and at short messages it looks for the other half, and still lacked it at
  47 of 70 such questions in a blind test, at 52 of 70 among 1,000 other memories.
  Whether answers get better by it was not measured
  ([eval/pair](../eval/pair/PLAN.md)).
- **A plain file with every note does better while it is small enough to be loaded.** Where an
  earlier conversation had decided how to fix a bug, an agent fixed 53 of 81 that way
  with hippo-mem as it is by default and 69 of 81 with all of about 320 notes in a `CLAUDE.md`, which cost
  2.5 times as much a session ([sde-bench](benchmarks.md#sde-bench-a-bug-fixed-the-way-it-was-decided)).
  By default hippo-mem did not show every note that was needed. With [all notes](configuration.md#all-notes) at the
  session start, a setting for up to 24,000 tokens, it reached 68 of 81, at 2.6 times the cost of a session by default.
  A store that is larger can't have it. Small projects have all notes by default since 0.34.0, up to 4,000 tokens; there a loaded
  `CLAUDE.md` with the same notes [did as well](benchmarks.md#small-projects-with-all-notes) as hippo-mem (36 and 37 of 71 tasks).
  Those were sessions with Claude Haiku 5.5; with Sonnet 5.6 all notes and the default [came out level](benchmarks.md#small-projects-with-all-notes). One note over the limit, a session starts with the brief again, or with [`--newest-notes`](configuration.md#newest-notes) (off by default) with a part of the notes.
- **Not all parts of a decision reach the agent.** Since 0.31.0 notes from the same
  conversation come along where two are shown; at half of the tasks of a test a part was still
  missing, and a third of the notes that came along were about something else
  ([eval/together](../eval/together/PLAN.md)). Imported notes, and those saved outside of a session, bring none.
  On a later blind set about 44% of what had been saved and was needed was in view by default with about 650 notes in the
  store and 40% with about 1,650. 29 of the 251 parts had never been saved: of all parts it is about 39% and 35%. Adding related notes with each message was tried and left out
  ([eval/unseen](../eval/unseen/blind/RESULT.md)).
- **Questions that share no words with the answer are often missed.** "What car
  do I own?" can find "User drives a Tesla Model 3", but under the default
  threshold only 51% of such questions in our dataset get their answer in the
  top 3 (77% with the threshold turned off; 43% on the half not looked at
  while tuning), because they look like unrelated questions. Lower
  `HIPPO_THRESHOLD` if recall matters more to you than silence. Memories
  saved with [cues](how-it-works.md#cues), which agents are asked to
  give, are found more often: on held-out questions that share no content
  word with the answer, 65% instead of 45%. Memories hippo-mem captures itself,
  and those saved by earlier versions, have none.
- **Category questions often miss.** A built-in glossary of about 3,300
  developer tools lets "which package manager should I use?" find "User
  prefers pnpm", but on a held-out set only 38% of such questions got their
  answer (25% with 0.6's glossary, 11% without one).
- **Automatic capture is deliberately narrow,** and automatic recall uses the
  same threshold, so "how do we ship this?" against "we deploy to Fly.io"
  usually gets nothing. The agent can still call `recall` itself.
- **"Don't save this" does not always work.** If you tell the agent not to save
  something, hippo-mem may still keep what you said in the same message or
  session. To be certain about what comes next, use
  [`hippo-mem pause`](agents.md#pausing), and `hippo-mem resume` when you are done:
  - **As a message** of its own, for that session. This works only in agents
    that run hippo-mem's hooks: Claude Code, Codex, Gemini CLI, Factory, Cline (not
    on Windows), Cursor and Copilot CLI.
  - **In a shell**, for the project, whatever the agent. VS Code, Zed,
    Claude Desktop, OpenCode, Windsurf, Antigravity and Amp have no hooks of
    hippo-mem's: a message does nothing there, even if the model answers "paused".
    Kiro CLI and Qwen Code have them, not yet tried in the real agent.

  **`hippo-mem doctor` says whether saving is paused.** What you said before stays:
  look with `hippo-mem list` (this project) and `hippo-mem -n global list` (about you),
  and delete with `hippo-mem forget <id>`.
- **Outdated memories are caught only through the code or the version they name.** A memory
  that names a file, script, tool or identifier is marked when that changes
  (100% precision, 78–94% recall on our [staleness benchmark](how-it-works.md#memories-that-name-code)).
  A changed version was marked in 57% of cases on 20 public repositories.
  About 95% of the warnings were right; the wrong ones name another file
  ([measurements and limits](how-it-works.md#versions-that-change)).
  "The API listens on port 8000" after the port moved is not marked. If your
  agent moves it, hippo-mem asks it to replace such notes: in a blind test 13 of 55
  were still left outdated (47 before, [eval/line2](../eval/line2/README.md)). If a
  person or a pull does, nothing notices. Not marked either are
  memories saved by earlier versions or outside a git repository. Checking out a branch that
  lacks a file can mark a memory saved on another branch.
- **A team in which some have an older hippo-mem** gets its file right in all but these cases. Update everybody to
  avoid them:
  - Two people replace one value by the other's at the same time. If both have hippo-mem 0.30, the one that was saved later
    holds for everybody who has 0.30; a teammate with an older version sees neither, but keeps what they wrote
    themselves. If such a teammate then forgets a value of theirs that holds this way, it goes for the others only once
    they have updated and synced. If one of the two has an older version, neither value holds for the team, as before 0.30:
    each stays only with whoever wrote it. The file does not show whether somebody has deleted one of them since, so
    hippo-mem does not bring any back by itself. `hippo-mem team status` names both; `hippo-mem remember "<its text>" --share`
    chooses one, for everybody who has 0.30.
  - `team status` cannot name such a pair if both lines have since been deleted, as a team on 0.28.1 does by
    forgetting what is left of them: their texts are gone from the file. Look in git's history of `.hippo/memories.jsonl`.
    If you share one of them again, whoever wrote the other has both in their own store, and only there: they
    forget theirs with `hippo-mem forget <id>`.
  - An older version that writes the file takes out of every deleted line what had replaced it, and which memory it was a line
    of. If two people had replaced one value by the other's and the one that does *not* hold was forgotten, the
    other then no longer holds for the team either: it stays with whoever wrote it, and with those on 0.30 who already had it; they can share it again. And a
    value that an undo had brought back out of such a pair, and that was forgotten since, can hold again for the others:
    whoever has it forgets it once more. The file does not tell these from a line that was deleted before anything replaced it.
  - Somebody undoes the replacement of a teammate's memory, and its writer, on 0.28.1 or older, forgets it before they have
    read that. The memory stays in the file until the one who undid it syncs again; then it goes for
    everybody. To tell this from a memory that was brought back on purpose, the file does not say enough.
- **The same words can stand twice in a store, or in a team's file.** Nothing is lost by it, and it costs a line where
  both are shown. It happens in four cases:
  - Once with a key and once without: they count as two memories, as a newer value under the key replaces only the first.
  - A private copy beside a shared one: if a teammate shares the words of a note that you keep to yourself (unshared, or
    imported), theirs comes in beside yours. The two are not made one, as what the team later does with
    theirs would then happen to your private one. `hippo-mem forget <id>` takes out yours.
  - Two people say the same words in the same second: both notes get the same id, and one store can show both.
  - Your private note was made one with a teammate's in the same words, and the teammate later replaces theirs, brings it
    back, says it anew and undoes that: yours is live again beside theirs, in your store only. In made-up stories it happened once in 6,000.
- **A value can still stay with its writer alone, though nobody ended it,** if three people set one key at once and two of
  them undo before they have read the others'. In made-up stories of that kind it happened in 2 of 11,000 on 0.31, and in
  15 of 3,000 before. Say it again if you miss one.
- **A word on the never-save list is found only as a word of its own.** Where words are written without spaces or
  with particles (`山田` in "山田さん", Thai, Korean), with another ending (`Мария` in "Марию"), with ss for ß ("STRASSE") or in full-width
  letters, what names it is still stored. `hippo-mem never` says so when you add such a word: add each form. In
  languages written like English it can only tell by a letter such as ł, č, ő or ş: of `Kowalski` ("Kowalskiego") or the Finnish `Helsinki`
  ("Helsingissä") it says nothing
  ([how it matches](cli.md#never-save)).
- **Keys differ by capitals.** `deploy.cmd` and `Deploy.CMD` are two keys, and both hold a current value.
- **`import` does not know that two work trees hold one file.** `CLAUDE.md` of a second work tree, on another
  branch, is a file of its own: a line that differs there is added beside the main one's, and both hold. Import
  from the main folder, or look with `--dry-run` first.
- **Search is exact, not approximate.** A prompt hook takes about 0.25 s on a
  project with 100,000 memories and about 1 s with a million
  ([measurements](how-it-works.md#large-stores)); past a few million it
  would need an approximate nearest-neighbour index.

- **`forget` does not reach everything** ([what it clears](forgetting.md)). Your agent's transcripts, git
  history and other people's clones of a team's file, exports and backups keep the text. Facts that model mode made
  from a note, and saves that wait for your yes on the same subject, stay until you remove them; the command line,
  the memory page and the `forget` tool name them.
- **A hash of a forgotten note stays** if it was imported or saved by `capture`, so that it is not brought back, and a
  shared line's id in the team's file is made from its text. A short text that somebody guesses can be confirmed with it.

What was tried and didn't work is listed in
[docs/how-it-works.md](how-it-works.md#tried-measured-not-shipped).
