# Command line

[Back to the README](../README.md)

The same binary is the MCP server, the hook runner and a CLI. Run
`hippo-mem <command> --help` for every option.

| command | what it does |
|---|---|
| `hippo-mem serve` | run the MCP server on stdio (what agents start), or over HTTP with `--http` |
| `hippo-mem remember "<text>"` | store a memory (`--key` for a keyed fact, `--global` for a fact about you, `--cue "what car do I own?"` for another way you may ask for it, `--expires 7d` for one that stops being recalled; see [Expiring memories](#expiring-and-session-memories)) |
| `hippo-mem recall "<question>"` | search; shows what matches and, when nothing does, the closest memories under "no memory matches; the closest" (`no memory` with `HIPPO_STRICT=1`; `--json` lists matches only). An agent's `recall` [also gets close ones beside the matches](#mcp-tools); `--scores` shows scores, `--explain` every score part with no threshold |
| `hippo-mem list` | most recent memories of this project (`-n global` for yours), with when each expiring one stops |
| `hippo-mem show <id>` | one memory with everything known about it: day, project, key, tags, how it was saved, session, the words it rests on, commit, what it replaced, whether it was shown lately; see [Where a memory came from](#where-a-memory-came-from) |
| `hippo-mem me` | what hippo-mem knows about you, from the memories every project gets, in groups; see [What it knows about you](#what-it-knows-about-you) |
| `hippo-mem review [on\|off\|accept <id>\|drop <id>]` | off by default: what your agent saves by itself waits for your yes; see [Review before saving](#review-before-saving) |
| `hippo-mem history <id, key or words>` | the values a fact had, oldest first; see [History](#history-and-the-past) |
| `hippo-mem never "<word or phrase>"` | store nothing that names it; see [Never save](#never-save) |
| `hippo-mem forget <id>...` | delete memories. If one replaced older values, they are listed first, and you choose: delete them too (`--with-older`), or only this one, so that the value before it holds again (`--restore`). A key goes with its older values at once, unless a note without that key stands behind it. A number of another project's note is named as such and asked about in a terminal; without one nothing goes, and hippo-mem says the `--namespace` command that does it (`rules --add`, `--remove` and `tidy --merge` likewise). If a `git pull` has just changed what the number or key means, hippo-mem shows what is there now and asks first; without a terminal, run the same command again. A number that another memory has replaced deletes nothing: hippo-mem shows what holds now, and `--with-older` deletes only the old version and what that had replaced |
| `hippo-mem forget --about "<name>"` | list what may be about a customer, a person, a tool, a plan, and choose what goes; see [Forgetting a subject](#forgetting-a-subject) |
| `hippo-mem rules` | go through the notes that may be your rules and confirm yours; see [Your rules](#your-rules) |
| `hippo-mem pause`, `hippo-mem resume` | store nothing in this project, and store again (see [Pausing](agents.md#pausing)) |
| `hippo-mem tidy` | list repeats and what may be the same or an older value, and expired memories (a dry run unless `--apply`, which merges only notes with the same text, deletes the expired ones and, in a terminal, asks about the rest) |
| `hippo-mem sessions [search "words"\|show <id>\|forget\|ignore\|unignore]` | search past Claude Code sessions word for word; nothing is read until you run it (see [past sessions](how-it-works.md#search-of-past-sessions)) |
| `hippo-mem stats` | counts per namespace, and in [model mode](configuration.md#model-mode) the model calls made today and in all |
| `hippo-mem consolidate` | model mode, stage `consolidate`: save the atomic facts in long memories as separate keyed memories tagged `derived` (the Stop hook runs it in the background; `--all` for every namespace, `--limit`, `--min-chars`) |
| `hippo-mem capture on\|off\|status\|past\|undo\|run` | off by default: have a model read each Claude Code session when it is over and save the lasting facts (see [model mode](configuration.md#model-mode)). `on` says what is sent and what it costs, and is refused in an agent's shell; `status` lists what each reading saved; `undo [n]` takes the last reading, or number n, back; `run` reads what is waiting now; `past` reads the sessions you had before, once you agree (see [past sessions through capture](how-it-works.md#the-sessions-you-had-before)) |
| `hippo-mem project` | which project this folder is, what else has its name, and memories saved before hippo-mem told them apart. `hippo-mem project use <name>` keeps this repository's memories under another name, or shares another project's; `hippo-mem project move <id>...` (or `--from <name>`) makes memories saved elsewhere this project's. A name that reads as a command (`list`, `show`, `none`) needs `--` before it: `hippo-mem project use -- list` |
| `hippo-mem lint` | some of the lines of `CLAUDE.md`, `AGENTS.md` and rules that name a file or script that has gone, and a `MEMORY.md` longer than is loaded; see [Check your notes files](#check-your-notes-files) |
| `hippo-mem doctor` | check the database, models, project detection and each agent's setup, and count stored secrets; exits with 1 if the program an agent's server runs is gone |
| `hippo-mem last [rule or "#12"]` | what the latest session here was shown, when and by which path; for `"#12"`, whether it was shown or why not; for a rule in your words, the five closest memories, each with that answer. "Shown" means handed to the agent, not that it heeded it. Keeps ids, times and reasons only, for 7 days or 2,000 events |
| `hippo-mem scan` | list memories that hold a secret or read as instructions to the agent; `--apply` masks the secrets in place. In a git repository it also reads the manifests into [stack facts](how-it-works.md#project-facts-from-manifests) now (the session-start hook does it when they change) and lists them, with any a memory of yours keeps out |
| `hippo-mem ui` | see, ask, edit and delete memories in a local web page |
| `hippo-mem import` | save the notes you already have: agents' instruction files, Claude Code's memory, other memory servers; see [Import](#import-the-notes-you-already-have) |
| `hippo-mem export` | JSON Lines backup; `hippo-mem import` restores it. `--with-sources` adds [where each came from](#where-a-memory-came-from). `--format markdown` or `skills` for files to read; see [Backup and move](#backup-and-move) |
| `hippo-mem team init\|share\|unshare\|sync\|status` | share project memories with your team through git (see [below](#sharing-with-a-team)) |
| `hippo-mem setup [agent]` | connect an agent, or without a name those found on this computer, after asking once (`--yes` does not ask, `--dry-run` only shows; see [agents.md](agents.md)) |
| `hippo-mem uninstall` | take hippo-mem out of every agent, and say what stays; `--data` also deletes the memories and models, after a typed yes; `--dry-run` only shows |
| `hippo-mem demo` | saving, recall, a changed fact and silence, on a throwaway store, by keywords and with no download |
| `hippo-mem hook <event>` | run as an agent hook (installed by `setup`) |
| `hippo-mem bench` | evaluate retrieval on a labelled dataset (see [benchmarks.md](benchmarks.md)) |

Where the database can't be written to, as in a read-only sandbox, `export`, `list`, `recall`, `history`, `show`,
`me` and `stats` still read it and say so once, and the session-start and prompt hooks still give their notes.
Nothing is saved. If the latest changes are in `memory.db-wal` and SQLite can't read that file without writing
beside it, they say so and read nothing. The MCP server and the other commands need a database they can write to.

```sh
hippo-mem remember "The atlas API listens on port 8080"
hippo-mem recall "which port does atlas use" --scores
hippo-mem recall "which port does atlas use" --explain
hippo-mem -n global list
```

## History and the past

```sh
hippo-mem history deploy.target
hippo-mem recall --as-of 2026-03-01 "where does the shop deploy?"
hippo-mem list --as-of 2026-03-01
```

`history` takes a memory's number, its key, or words from any of its values,
replaced ones too. Each value has the days it was held (your local days), how
it was saved and what replaced it. A memory forgotten with its older values
appears nowhere. Where words are all in more than one memory, none is chosen:
they are named, those with earlier values first, each with the command that
shows it.

`--as-of DAY` answers from what hippo-mem held as true at the end of that day.
It is about **when hippo-mem learnt something, not when it became true**: a move
made in February and saved in April is not there in March. Also:

- Forgotten memories are gone from the past too.
- What `capture past` read in an old session is there from the day of that reading on.
- An import keeps the dates of a hippo-mem export, but not replaced values.
- Where nothing says when a value was replaced (a `tidy` merge, or an older
  note kept in place of a newer one), the later of the two saving days is
  taken.
- For which files a memory is, and until when, is shown as it is now: earlier
  values of those are not kept.
- A memory edited in place (`scan --apply` masking a secret) shows as it is now.
- Memories of one session only are left out.

## Where a memory came from

When a memory is saved, hippo-mem keeps the session and the time beside it and, where
it has them at that moment, the words it rests on:

| saved by | session | words |
|---|---|---|
| the prompt hook, from what you typed | yes | your sentence |
| `capture` | yes | the quote the model had to give |
| the agent with `remember` | yes, where hooks tell hippo-mem which session runs | no |
| `hippo-mem remember` | only in the shell of a Claude Code session | no |
| an import, a team file, the page, `consolidate`, a manifest | no | no |

`hippo-mem show <id>` prints it and who said it, you or the assistant, with the command that shows that session:

```
from      you said on 2026-11-12 in session ab12cd34: "we always use pnpm in this repo"
next      hippo-mem sessions show ab12cd34
```

Memories from before this say "not recorded". The words are cut to 200 characters,
with secrets masked and without [private parts](#private-parts), and left out if they
name something you [never save](#never-save). An agent gets them only when it asks for that one
memory (`recall("#12")`), never in other replies or hooks. `forget` deletes them
with the memory, and `forget --about` also looks in them. They are not in the team's file, and
in an export only with `--with-sources`, which no import reads back.

## What it knows about you

`hippo-mem me` lists the memories that every project gets (`scope: "global"`), under
Preferences, How you work, People, Places and Other, each with its number. No model is asked:
the key or words of the text decide, so one may stand in the wrong place, and text that is
not in English mostly ends up under Other. `hippo-mem ui` opens with the same list
under About you.

## Review before saving

```sh
hippo-mem review on
hippo-mem review                  # what waits
hippo-mem review accept w3        # or: accept all
hippo-mem review drop w3          # or: drop all
```

Off by default. With it on, what an agent saves with `remember` and what `capture` reads
waits for your yes, for every project. Nothing that waits is recalled, listed or
exported. The agent is told that it waits. What goes in at once, as before:

- what you state in a prompt and the prompt hook picks up;
- what you save, edit or import yourself. `hippo-mem remember` run by an agent waits;
- facts from manifests, the team's file, and `consolidate`, which only splits memories you have.

If you ask your agent to remember something, the agent still writes it, so that waits too.
Until you accept a correction, the old memory is the one recalled.

A session start says at most once a day how many wait, and that some have for more than 30
days; none is ever deleted by itself. The list and the page show the day each was said, and an accepted
memory has that day. **The value said last holds, in whatever order you accept them**: one that was
said before the value you have now goes into its history, and the list says so before you accept, with the
value it would stand behind. `accept all` does the same with several values of one thing.
What the agent wanted to share with the team is shared when you accept it, and the list says so.
`capture undo` also deletes what still waits of that reading. `accept`, `drop` and `off` refuse to
run in an agent's shell, and so do `capture on`, `resume` and `never --remove`, which let more
be saved or sent. An agent that means to get round that can, as it runs as you.

`hippo-mem ui` has a Review page while it is on or something waits. A hippo-mem older than this one does
not know the switch and saves at once.

**An agent can't import while review is on.** `import` from an agent's shell is refused, with the command
to run in a terminal of your own (`--dry-run` still shows what it would save): an import keeps each note's own
day and what it replaced, which the list of what waits can't. `consolidate` is refused there too, and saves
nothing when it runs by itself. Not held back: notes from the team's file, which come through git, and
`tidy`, which only merges or removes what is stored.

## Never save

```sh
hippo-mem never salary                  # in this project
hippo-mem never "home address" --global # everywhere
hippo-mem never                         # list
hippo-mem never --remove salary
```

Taking a word off the list is refused in an agent's shell: run it in a terminal of your own.
`never add salary`, `never remove salary` and `never list` do the same. For a phrase that itself begins
with such a word use quotes (`hippo-mem never "add on"`), and for the word alone `--` (`hippo-mem never -- list`).
The answer names the exact words that are kept out. Up to 0.31 `never add salary` put the phrase "add salary" on the list, and
"salary" was stored all the same: `hippo-mem never` now points out such entries, with the commands that put them right.

Nothing whose text, key or tags name a listed word or phrase is stored: not by
`remember` (command or tool), the hooks, `capture`, `import`, the team file or
`consolidate`, and whoever saves is told so without the text being repeated.
Cues, paths and `avoid` commands that name one are left out too. The list stays
in the local database: no export and no team file carries it, and no model is
sent it. `capture` leaves out each message of a session that names a listed word, and
the reply to it, as it does for `<private>` parts: the model is not sent them, so other
facts in them are not kept either. With a common word that is a lot: `hippo-mem capture status` says how many of your messages
in the session read last were left out and by how many words, and `capture past` how many messages and whole
sessions. A stored memory that names one is not sent along. What the model
writes down is checked on your computer besides.

It **matches words, not meanings**. Whole words, any case and simple plurals
(`salary` matches "Salaries" and `user.salary_band`), and an accented letter in
either of its two spellings in Unicode; not "pay", "what she
earns", or `userSalary` written as one word. Text in a language written without
spaces is matched only where the term stands between punctuation or spaces, and other endings ("Марию" for
Мария, "Pawła" for Paweł), ss for ß and full-width letters are not matched: `never` says so when you add such a word.
What was stored before you added a term stays: `never` says how many memories
name it, and `hippo-mem forget --about` removes them. The search of past sessions
(`hippo-mem sessions`) shows what was said in them as it is: a listed word is not
taken out there. A project's list holds for
what is saved to it, and for what a session in it saves as global.

## JSON output

`recall`, `list`, `show`, `me`, `review`, `history`, `stats`, `doctor`, `lint` and `remember` take
`--json`: one object on one line on standard output, with `"version": 1` and
`"command"`. Within a version fields may be added; none changes its meaning or
goes away. Warnings stay on standard error, and a failed command exits
non-zero.

A memory is `{id, project, key, tags, text, saved_at, saved, source,
expires_at, paths, note}`: `saved_at` and `expires_at` in unix seconds, `saved` the
local day, `paths` the globs given with `--path`, `source` one of `agent`, `capture`, `session`, `corrected`, `cli`,
`import`, `ui` or null, `note` what the text output says in parentheses.
Secrets are masked.

| command | fields |
|---|---|
| `recall` | `query`, `project` (null with `--all-projects`), `memories` (each with `score`), `playbooks` (text or null) |
| `list` | `project`, `memories` |
| `show` | `memory`, with `how`, `status`, `session`, `session_from`, `said_at`, `quote`, `said_by` (`user`, `assistant`), `from`, `commit`, `repository`, `imported_from`, `replaced` (`id`, `text`), `replaced_by`, `cues`, `avoid`, `flagged`, `shown` (`times`, `last_at`, `last_session`, `last_via`) |
| `me` | `count`, `groups` (`group`: `preferences`, `how_you_work`, `people`, `places` or `other`; `name`; `memories`) |
| `review` | `on`, `waiting` (`id`, `project`, `text`, `key`, `tags`, `saved_at`, `source`, `session`, `quote`, `said_by`, `replaces`, `expires_at`, `avoid`, `flagged`, `long`: for more than 30 days) |
| `history` | `lines`, each `project` and `values`: memories with `how`, `status`, `replaced_by`, `replaced_at`. Where words match several memories, `lines` has the latest of them and `others` the rest (`id`, `project`, `key`, `text`, `earlier`: how many values it had before) |
| `stats` | `database`, `embeddings`, `reranker`, `projects` (`name`, `live`, `superseded`), `model_usage` |
| `doctor` | `hippo_mem` (the version), `binary`, `checks` (`status`: `ok`, `warning`, `problem` or `info`; `message`). With a `problem` it exits with 1: an agent's server runs a program that is gone |
| `lint` | see [Check your notes files](#as-json) |
| `remember` | `saved`, `id`, `duplicate_of`, `replaced`, `redacted`, `expires_at`, `similar` (`id`, `score`, `text`), `message`. Refused by the never-save list: `saved: false`, `message`, and exit code 1 |

`message` and `checks[].message` are sentences for people: do not parse them.

## MCP tools

| tool | what it does | reply |
|---|---|---|
| `remember(text, key?, replaces?, tags?, scope?, namespace?, shared?, expires?, cues?)` | Stores a fact in this project, or with `scope: "global"` in the user's global memory. A known `key` replaces the old value. A note is not stored twice when it is the same text, character for character, but for white space at the very end; only in a single line with no backtick, tab or leading space are runs of spaces also taken as one and one final full stop ignored; one that only reads alike is stored, and the reply names the one it is like where it finds it. `shared: true` also writes it to the repository's team file, if it has one. A secret value is stored as `[redacted]`. `expires`: `"session"`, a duration (`"7d"`, `"12h"`) or a date, for temporary instructions (see [below](#expiring-and-session-memories)). `cues`: up to four other ways it may be asked for, used only to find it (see [cues](how-it-works.md#cues)). | `saved #42`, plus any near-duplicate memories so the agent can replace one, and a line saying what was redacted; `(this session only)` or `(until 2026-12-26)` for an expiring one. A text starting with `Playbook:` is a [playbook](how-it-works.md#playbooks), whose key always starts with `playbook.` (the reply says so when you gave another) |
| `recall(query, also?, k?, budget?, namespace?)` | Up to `k` relevant memories (at most 50) from this project and global memory, within an approximate token budget. `also`: other wordings of the question; with `k` above 10 they are not used when something matches, unless [`HIPPO_WIDE_RECALL=on`](configuration.md#wide-recall). When nothing matches, the reply holds about 500 tokens of the closest, also with a larger `k` | one line per memory, then the closest other memories (without `k`, or when nothing matches) and the steps of a playbook the question asks for. `no memory` when the store has nothing to show, or with `HIPPO_STRICT=1` when nothing matches. `recall("#12")` returns playbook 12 whole, and any other memory with where it came from |
| `forget(id? \| key?, namespace?)` | Deletes a memory, or a key with its history. Nothing goes when the id was replaced (the reply shows what holds now), or when id and key do not belong together | `forgot #42` |
| `list(limit?, key_prefix?, namespace?)` | Most recent memories | one line per memory |

A field that a tool does not have is named under the reply. If it looks like one of
the tool's fields (`expire`, `ttl`, `global`), `remember` and `forget` do nothing
and say which was meant, since a note without its `expires` would stay for good. It is
only named where passing over it loses nothing: the right field is given too, or it says `false`. So
does `remember` with a `scope` other than `project` and `global`. Fields that
begin with `_`, such as `_meta`, are the client's and are not mentioned.

## Expiring and session memories

Not every instruction is meant to last. *"For now, skip the integration
tests"* steers this session; saved for good, it would steer every later one.
A memory can expire:

```sh
hippo-mem remember --expires 7d "Staging is frozen for the 3.2 release"
hippo-mem remember --expires 2026-12-31 "The billing API is in read-only mode"
```

- **A duration or a date** (`30m`, `12h`, `7d`, `2w`, `2026-12-31`, which means
  to the end of that day where you are): after that the memory is never listed, put in a
  brief or added to a prompt. An agent's `recall` may still show it, apart from
  the rest under "(ended, not so any more:)" with the day it ended, until
  `hippo-mem tidy --apply` deletes it.
- **`session`** (MCP `expires: "session"`, and what the prompt hook uses):
  recalled only in the agent session it was saved in, and for a week at most. For other sessions it is as if it
  were not there: they can't replace or forget it, by number or by key, and its key is free. So a note for a
  session and a lasting one under the same key can both stand; in that session its own is marked
  `(this session only)`. One exception: a server over stdio that is not sure which session it serves (any agent
  but Claude Code where it can tell, as above: Codex after `/clear`, two sessions in one project, Claude Code on
  Windows) lets the agent replace or forget a session note of the project that it names by number, also one
  it guessed, and the reply to a replacement quotes the old text. Else it could not remove its own. A note replaced that way stays for the session it was for,
  unless the new one is lasting. By key, and in what is shown as similar or already known, such notes stay out.
  After a restart, an HTTP server or one without hooks no longer lists or recalls the session notes saved
  before.
  Hooks know the session id. An MCP server is not told it with a call. For Claude
  Code on macOS and Linux the server can tell which session the process that
  started it is in, also after `/clear` and `/resume` ([Which session the server
  serves](how-it-works.md#server-session), and where it cannot). Otherwise it
  uses the session that hooks saw in the same project in the last half hour, if
  there is exactly one, and failing that a session of its own (only that server
  recalls those). Over HTTP each client has [a session of its
  own](#sharing-one-server-over-http). The
  shell has no session: `hippo-mem remember --expires session` is refused.
- `hippo-mem list`, `hippo-mem recall`, the UI and replies to the agent show
  `(this session only)` or `(until 2026-12-26)`. From the CLI and the UI you see
  every session's memories; agents see only their own session's.
- Saying again what is stored keeps one copy with the longer expiry: a session
  memory said for good becomes permanent. An expiring memory never replaces a
  permanent one, by key or `replaces`, and tidy never merges one with another
  memory. Expiring memories are not shared with the team and not exported if
  session-scoped (dated ones are exported with `expires_at`).
- `hippo-mem tidy` lists expired memories; `hippo-mem tidy --apply` deletes them (this
  `--undo` cannot bring back). What such a memory had replaced holds again, unless a teammate took it back; the
  command lists it.

The prompt hook keeps temporary steering this way. See [what the hooks
do](agents.md#temporary-instructions).

Databases from 0.5.1 and earlier get two columns (`expires_at`, `session`) the
first time 0.6 opens them. Older hippo-mem binaries keep working on them but recall
expiring memories as if they were permanent.

## Memories for some files

```
$ hippo-mem remember --path "src/api/**" "Handlers return Problem JSON"
saved #1
(only for src/api/**)
```

`--path` may be repeated (up to eight). Globs are relative to the project's
folder, written with `/` on every system: `?` is one character, `*` any part of
a name, `**` any folders, and a folder's name covers all in it. `*.md` means the
files at the top; `**/*.md` all of them. Nothing outside the project is
accepted, and `--path` needs a project (a git repository).

When the agent has edited a matching file, the hook that already speaks while it
works ([a second look](how-it-works.md), Claude Code only) offers the note, once
a session, within that hook's limits: one note at a time, five in a context.
An edit made through the shell (`sed`, a script) is not seen by it.

Wherever the note is shown, to you or to an agent, the files stand before its
text: `#5 (only for src/api/**) Handlers return Problem JSON`. Globs that read
as an instruction are not repeated: `(only for some files)`.

Where hippo-mem can tell that this hook is there (Claude Code, with the hook in
your settings or the project's, not turned off), the note is left out of the
session's opening brief, since the edit brings it. Everywhere else, the plugin
and other agents included, it stays in the brief with its files named. Prompts
and `recall` find it like any other note in both cases, and `hippo-mem last` says
when the brief left it out.

`list` shows the paths; export, import and the team file carry them; what
replaces such a memory is for the same files. An older hippo-mem reads the same
store and team file and ignores the paths. `remember` has no path parameter for
agents yet, and rules files imported with `paths:` keep them as words only.

## Searching every project

`recall` looks in the project you are in and in your own memories. To ask all
of them, once:

```
$ hippo-mem recall --all-projects "how do we deploy"
[shop] #1 The shop deploys with make ship (2026-12-28)
[global] #3 The user deploys on Tuesdays (2026-12-28)
```

Each result has its project's name (with `--as-of`, the search is of what hippo-mem
held in all of them on that day). Replaced and expired memories stay out, as
anywhere; a paused project is searched, since pausing stops only saving. Saved
playbooks are not part of this search. No hook and no MCP tool does this by
itself.

## Private parts

Put `<private>` and `</private>` around what hippo-mem must not keep:

```
rename the price field <private>the client is leaving, that is why</private> in every serializer
```

That part is not saved, not sent to a capture or other model that hippo-mem calls,
not used to search and not kept in session state: in a prompt, an answer in a
question dialog, `remember`, the reading of a session afterwards, an import, a
team file, the search of past sessions and "let's carry on". In a message, a tag
that is not closed covers the rest of it. In notes that are imported and in the
text of `remember`, an unclosed tag counts only where it begins a line, and then
to the end; elsewhere it is taken for a mention of the tag, so a `CLAUDE.md` that
explains it stays whole. Case and spaces in the tag do not matter, and a tag
inside a code block counts too. The agent is told in one line not to save that
part.

A message sent while the agent is still working counts like any other: replies
after it are held back until your next message, and the rest of it is kept.
Claude Code writes such messages in a form of their own, which it does not
document, so any line between two replies that has a private part holds them
back too.

It is a mark for hippo-mem only. **The agent and its provider still see the whole
message**, and the agent's own transcript keeps it. What the agent says or does
with it afterwards is its own: the capture model is not sent the replies to such
a message, but if the agent repeats the content later in its own words, hippo-mem
cannot tell.

## Import the notes you already have

```sh
hippo-mem import                         # finds your agents' notes and shows what it would save
hippo-mem import --yes                   # saves it
hippo-mem import --yes --prune           # also removes what your files no longer say
hippo-mem import ~/notes --dry-run       # a folder of Markdown files, or one file
hippo-mem import "$HOME/.claude-mem/claude-mem.db" --dry-run
```

Without a path, in a repository, it reads `CLAUDE.md`, `.claude/CLAUDE.md`,
`CLAUDE.local.md`, `AGENTS.md`, `GEMINI.md`, `.cursorrules`,
`.github/copilot-instructions.md`, the rules in `.claude/rules`,
`.cursor/rules` and `.github/instructions`, the memory folder Claude Code
keeps for the project, and your own `CLAUDE.md`, rules, Codex `AGENTS.md` and
`GEMINI.md`. It only shows them until you add `--yes`. A path you name is
imported at once, unless you add `--dry-run`.

| source | what is read | goes to |
|---|---|---|
| instruction files and rules | one memory per list item, table row, commented command or paragraph | the project; `global` for those in your home folder |
| Claude Code's memory folder | one memory per file; `MEMORY.md` for what it says itself | the project; `global` for `type: user` |
| other Markdown (a file or folder you name) | as instruction files, with the title | the current project |
| mcp-memory-service (`sqlite_vec.db`, or its JSON export) | live memories, with tags and dates | `global`; a named store to a namespace of its name |
| claude-mem (`claude-mem.db`, or its JSON export) | the facts of decisions and discoveries; `--all` for every observation | the project of each |
| mem0 (JSON from `get_all()`, or an export with a list of memories) | each memory, with its date | `global` |
| the [reference memory server](https://github.com/modelcontextprotocol/servers/tree/main/src/memory) (`memory.jsonl`) | each observation ("John_Smith: Speaks fluent Spanish") and relation ("John_Smith works at Anthropic") | `global` |

`--into <namespace>` puts everything in one place instead.

- **Folders.** A folder you name is read whole: every Markdown file at any depth.
  The one exception is the root of a code repository (`import .`), where only
  agents' instruction files are read, so that no README or doc comes in unasked.
  What is left is counted and named, and `--all` reads it. A folder named inside
  the repository is read whole, and so is the root of a notes vault (one with
  `.obsidian`, `.logseq`, `.foam` or `.dendron.yml`). `node_modules`, `.trash` and
  `worktrees` are never looked into. `target`, `vendor`, `dist` and `build` are
  read only when you name them.
- **Encodings.** Files and stdin are read as UTF-8, or as UTF-16 with its
  byte-order mark. Anything else, such as Latin-1, is left out by name: save it
  as UTF-8, or `iconv -f WINDOWS-1252 -t UTF-8 OLD > NEW`.

- **How a file is cut.** An item keeps the heading and the "Never do these:"
  line it stands under when it does not say them itself. Numbered steps, a
  sentence with its sub-points and a code block stay in one memory (long steps
  are cut and say "step 2 of 9"). A rule for some files says for which. HTML
  comments and included files (`@docs/x.md`) are left out, and what is left out
  is listed, except comments and lines without content.
- **Again.** Importing twice adds nothing. A note that changed in its Markdown
  file takes the place of what it said before, which stays in the history. One
  that is gone from its file is listed; `--prune` removes it for good, and at a
  terminal hippo-mem asks. Notes you saved, edited, repeated or confirmed as a rule
  in hippo-mem stay as they are, and so does everything from a folder that is missing
  or empty. `--dry-run` shows all of this first. What you forgot or replaced
  yourself is not brought back, also when the file now says it in other words:
  the new wording is listed and not saved (`--again` saves everything held back).
  The same goes for a note that says word for word what you replaced in hippo-mem,
  wherever that was from. What a file itself had changed, and says again, is saved.
  Of a forgotten note hippo-mem keeps no text, only a hash of it and the path of its
  file, so in a file with many notes it goes by the place between the
  neighbouring lines. A new line in that place is held back too, and a forgotten
  note whose file was also put in another order can come back. Import again when
  those files have changed: until you do, hippo-mem goes on giving the old version,
  and your agent may believe it over its own notes.
- **Safety.** The sources are opened read-only. Secrets are masked before
  anything is shown or saved, invisible characters are removed, and a line that
  reads as an instruction to override the agent is saved but marked, and hooks
  never add it to a prompt.
- Your agent still loads its own `CLAUDE.md` or `AGENTS.md`. Importing them
  helps the other agents you use, and `recall`; in the agent that reads the
  file anyway, a prompt may now carry a line of it twice.

## Check your notes files

`hippo-mem lint`, run inside a git repository, reads the instruction files and
rules of the project where they are, and says which lines to look at:

```console
$ hippo-mem lint
CLAUDE.md:2: scripts/deploy.sh was renamed to scripts/release.sh: update the path
CLAUDE.md:3: scripts/seed.sh no longer exists: correct the line or remove it
CLAUDE.md:4: script 'e2e' (npm) is no longer in package.json: name what replaced it, or remove the line
3 lines to look at in 1 notes file checked. Nothing was changed.
```

It reads `CLAUDE.md`, `.claude/CLAUDE.md`, `AGENTS.md`, `GEMINI.md`,
`.cursorrules`, Copilot's instructions, the rules folders, and `CLAUDE.md` and
`AGENTS.md` in subfolders (also `CLAUDE.local.md`), as far as git tracks them, and the length of Claude
Code's `MEMORY.md` for the project. It writes nothing, opens no memory database
and uses no model. What it could not check is listed after `not checked:`. It
exits with 0 whether or not it has something to say, and with 1 only if it
fails. [What it checks and what it misses](how-it-works.md#notes-files).

### A status for CI and commit hooks

With `--check` the exit status says what was found:

| status | meaning |
|---|---|
| 0 | every line that should have been checked was, and none is to be looked at |
| 1 | there are lines to look at |
| 2 | no line to look at, but lines could not be checked, or the command failed |

Any other status is a failure too. "Could not be checked" is: no git
repository; a shallow or partial clone; git failing or taking too long; a notes
file over 1 MB, over 5,000 lines, unreadable, beyond the first 2,000, or not on
disk (a sparse checkout, a deletion that is not staged); a manifest not on disk;
and more than 500 manifests of a kind. So a CI job on a shallow clone fails
instead of passing having checked nothing. Some things are listed after `not
checked:` and leave the status 0, as they are outside what is checked: notes
files git does not track, links out of the project, lines not committed yet,
everything before the first commit, and submodules, whose notes are checked by
running lint inside them. A repository without notes files has nothing to check:
0. A `MEMORY.md` that is too long is said and changes no status: it is yours,
not the repository's.

### Silencing a line

A line that is right as it stands can be silenced with an HTML comment, which
markdown does not show. A reason may follow the word.

```markdown
- `scripts/local.sh` is yours to write. <!-- hippo-lint-ignore -->

<!-- hippo-lint-ignore: kept as an example -->
- Handlers look like `src/handlers/orders.ts`.
```

The comment has to be on one line, and in backticks it is only text. In the
line, it silences that line. Alone on a line, it silences the next line
that is not blank; above a fenced block (```` ``` ```` or `~~~`) the whole block,
above a table the whole table. Only this word does: a comment that misspells it,
or any other comment, silences nothing by being there (its words count like the
rest of the line's). Inside a fenced block markdown shows the comment: write it behind a `#`
(`make old  # <!-- hippo-lint-ignore -->`), or put it above the fence.

An agent that reads the file as it is pays a few tokens for each comment. Claude
Code's documentation says it strips comments that stand on a line of their own
from `CLAUDE.md` before the agent sees them, and keeps those in code blocks
([memory](https://code.claude.com/docs/en/memory), read 2027-01-01); other
agents and other files may differ.

### In GitHub Actions

`--check` is in 0.42.0 and later. `fetch-depth: 0` is needed: the default is a
shallow clone, which cannot be checked (status 2).

```yaml
name: notes
on: [pull_request]
jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - run: curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo-mem/v0.42.0/install.sh | HIPPO_VERSION=v0.42.0 sh
      - run: ~/.local/bin/hippo-mem lint --check
```

This workflow has not been run on GitHub.

### Before a commit

Save as `.git/hooks/pre-commit` and make it executable (`chmod +x`), with
`hippo-mem` on the `PATH`:

```sh
#!/bin/sh
hippo-mem lint --check
[ $? -ne 1 ]
```

It stops the commit only when there are lines to look at (status 1); `git commit
--no-verify` goes past it. Anything else is printed and the commit goes on,
also when nothing could be checked (a shallow or partial clone, a file too long,
`hippo-mem` not found): let CI be the place that fails on that.

- The notes are read as they are being committed, from git's index, so a fix
  that is not staged does not count. Manifests and everything else are looked at
  on disk.
- A commit that removes a file a line names is stopped. A line you add or change
  in that commit has no date yet and is not checked.
- git does not run `pre-commit` for a merge that goes through without conflicts,
  nor for the commits of a rebase. So a merge that removes a named file goes in,
  and the next commit is the one stopped.

### As JSON

`--json` prints one object (see [JSON output](#json-output)), with or without
`--check`: `findings`, one for each name (`file`, `line`, `kind` of `file`,
`folder` or `script`, `name`, `runner` and `manifest` for a script,
`renamed_to`, `commit` that removed it and `commit_unknown`,
`message`); `memory` (`file`, `lines`, `bytes`, `first_line_not_loaded`,
`message`); `files_checked`; `complete`, false when `--check` would count
something as not checked; and `not_checked` (`reason`, `failed`).

`commit` is null where it is not known, and `commit_unknown` then says why: the
removal is not committed yet; no commit of its own is sure to have removed it (a
merge commit made the removal itself, the name came back since, or it went bit
by bit on separate branches); or git took too long or could not read the
history.

## Backup and move

```sh
hippo-mem export > memories.jsonl            # every namespace, oldest first
hippo-mem import memories.jsonl              # on another machine; restatements are skipped
hippo-mem export --format markdown > memories.md      # to read; import takes it back
hippo-mem export --format markdown --to memories/     # one file per project
hippo-mem export --format skills --to skills/         # each playbook as <name>/SKILL.md
```

The Markdown is grouped by project and kind. A comment before each memory holds
its key, tags and dates; the text under it is what `import` reads, so you can
edit it (without a key, an edited text comes in as a new memory). `import` of a
folder takes the files of an export as records, with their projects and keys, and
any other Markdown file beside them as notes. An older export does not bring back
what you have replaced since it was made: those memories are left out and named, and
`--again` takes them too, but never an older value of a key that has a later one. What you forgot since does come back. `--to` never
overwrites a file that hippo-mem did not write, or that was changed since it did.

**Copying the database.** While hippo-mem runs, `memory.db` is not all of it:
what was saved last is in `memory.db-wal` beside it, and a copy of `memory.db`
alone lacks that. For a backup take `hippo-mem export`, which reads both. It does
not hold replaced values. To move the whole database, history included, close
every agent and `hippo-mem ui` first, then copy `memory.db`, and `memory.db-wal`
too if it is still there (a program that was killed leaves it). A running server
copies the log into `memory.db` a few seconds after the last save, but do not
count on that for a backup.

## Sharing with a team

Project memories can be shared with everyone who works on the repository,
through a file the team commits: `.hippo/memories.jsonl`. There is no server
and no account; git carries the file.

```sh
hippo-mem team init               # opt in for this repository
hippo-mem team init --all         # share every memory of this project (lists them; confirm with --yes)
hippo-mem remember --share "Staging DB listens on port 5433"
hippo-mem team share 42 43        # share memories you already have
hippo-mem team unshare 42         # remove it from the file; your copy stays, as yours only
hippo-mem team sync               # write and read now (hooks and the MCP server do it on their own)
hippo-mem team status             # what this repository shares
git add .hippo/memories.jsonl .hippo/.gitattributes && git commit -m "Share project memory"
```

**What is shared.** Only memories you mark: `--share`, `hippo-mem team share`, a
Share button in `hippo-mem ui`, or `remember(…, shared: true)` from an agent. With
`init --all`, every memory of the project is, including later ones; `init
--all` lists what it would write and writes nothing until you add `--yes`.
It holds for the repository you run it in, its worktrees, and its folder after
a move, not for another repository of the same name.
Replacing a shared memory with a new text (a new value under its key, `replaces`, an edit in
`hippo-mem ui`) shares the new version, and forgetting one takes it out of the file. A note you already
had is never shared that way: if you say it again in place of a shared one, or `tidy` merges a shared one
into it, only the shared line goes. hippo-mem says so once, with the command that shares the note: `tidy` before
and after it merges, otherwise the next command, tool reply or session start. `tidy --undo` shares again what left the
file that way. Of two notes with the same text `tidy` keeps the shared one. `team unshare`
also works before the first sync, and for a note that was never shared: it then stays out until you share it.
With `init --all` that holds for the note as it is: a new text in its place is a new memory, and is shared like all
others; unshare that too. If a teammate shares a note in the very words of a private one of yours, the two
are one memory in your store, but your edits of it stay private until you share them. Never written: personal (`global`) memories, memories of other
projects, and text that looks like a credential (cloud and API keys, tokens,
private keys, `password=…`, URLs with a password, long random strings). These
are refused even when asked for.

**A line that is gone.** hippo-mem takes a memory out of the file by marking its line as deleted, never by
removing it. A shared memory with no line there at all was taken out by hand, or lost with a bad conflict
resolution, a revert or another branch, and nothing tells which. `team sync` and `team status` name it and write
nothing: `hippo-mem team share <id>` writes the line again, `hippo-mem team unshare <id>` keeps the memory yours.

**How teammates get them.** When a hook runs, or the MCP server answers, in a
repository with a team file, hippo-mem checks whether the file changed since it
last looked (a hash of a small file) and if so reads it into the project's
namespace. Nobody needs to run anything after `git pull`. Each memory keeps
its original date. A teammate's memory under a key you also have replaces
yours, unless yours is newer.

**When a teammate takes one back** (`forget` or `team unshare`), it goes for everybody who has it
from the file, and what the file had as its older values does not come back. But nobody else can delete a
memory that you wrote: yours stays, is no longer shared, and the sync names it with its number. `forget` in
your store takes only the memory you forget, and older values of your own, out of the file, not the line of a
teammate that yours had replaced.

**When you undo or restore**, the team gets the older value back too. `forget --restore` (and `older: "restore"` for an
agent, "Delete only this one" on the page), `capture undo`, `capture past --undo` and `tidy --undo` take out the line of the
newer value and give the one it had replaced a new line, whoever wrote either of them. A teammate whose own value under
that key, never shared and said after the older one, had given way to the newer gets theirs back, not the older one. What
somebody has replaced or taken back since stays as they left it, and the reply lists what holds again, what could not be brought back and what
came new from the team's file, read from your store after the sync (`tidy --undo` gives only the numbers).
If what holds again is your own and a teammate had taken it back, it holds for you alone: `forget --restore` says so,
and `hippo-mem team share <id>` shares it again.

For **one person with two machines** this means: what you wrote on the laptop and forget on the desktop
stays on the laptop, no longer shared, until you forget it there too (`hippo-mem forget <id>`).
What a hippo-mem before 0.28.1 read from the file counts as yours, as it did not note who wrote it.

**The file.** One memory per line, sorted by an id that starts with the
memory's time, so new memories are added at the end:

```
{"id":"6b26ecaa-2a178561e040","at":1797713066,"key":"deploy.target","text":"We deploy to Fly.io from main","superseded_by":"6b26f286-21899bf7ff9a","over":["6b26f286-21899bf7ff9a"]}
{"id":"6b26ecb4-cc989219512f","deleted":true}
{"id":"6b26f09c-262c27f84a2b","at":1797714076,"text":"Run migrations with make migrate"}
{"id":"6b26f286-21899bf7ff9a","at":1797714566,"key":"deploy.target","text":"We deploy to Railway from main"}
```

- Nothing in it depends on the machine: no local ids, paths, vectors or
  namespace names, and whitespace is normalised, so every clone writes the
  same bytes for the same memories.
- A playbook's line has its text twice: `text` on one line, as every memory,
  and `form` with its line breaks. A teammate's hippo-mem 0.11 reads the first and
  leaves the second in place. Should the two differ (an edit by hand), `text`
  counts. If someone replaces a shared playbook with hippo-mem 0.11, the new line
  has no `form`: its steps are found again by their numbers, but the line
  breaks within a step are gone.
- A line never changes except to end, or to get [cues](how-it-works.md#cues)
  if it had none: a replaced memory gets
  `superseded_by` and, since 0.30, `over` (everything that replaced it, on whichever branch), a forgotten one becomes `{"id":…,"deleted":true}` (its text
  leaves the file, though not git history). A value that an undo brings back gets a new line, with `again`: the id of its
  first one, and `nth`, its number among these (since 0.30). Both stay when that line is deleted. A hippo-mem before 0.29 reads that as a new memory. If a merge keeps two versions of
  a line, the more final one wins.
- `hippo-mem team init` also writes `.hippo/.gitattributes` with
  `memories.jsonl merge=union`, so git keeps both sides when two people add
  memories at once. If a host that ignores merge drivers leaves conflict
  markers in the file anyway, hippo-mem reads both sides and the next sync
  writes it back in order: commit that.
- Two people setting the same key at once: the later memory wins on every
  clone (on a tie, the larger id). The same sentence shared twice keeps the
  first.
- Two people replacing one memory by the other at once, each the other way round: the later memory holds.
  The file keeps both lines as replaced, and every clone reads the same from them, so what its writer does with the
  one that holds ends it as usual. This needs hippo-mem 0.30 on both sides ([the whole rule](how-it-works.md#what-holds-in-a-teams-file), [limits](limits.md)).
- If a sync is killed or cannot write the file, the next one writes what is missing. Until then your store
  keeps those lines.
- Edit memories with hippo-mem, not in the file: a line's id is tied to its text.

## Sharing one server over HTTP

By default each agent starts its own `hippo-mem serve` over stdio. To let several
agents, or another machine, share one process:

```sh
hippo-mem serve --http 127.0.0.1:7878                         # local only
HIPPO_TOKEN=$(openssl rand -hex 24) hippo-mem serve --http 0.0.0.0:7878
```

Point clients at `http://host:7878/mcp`. Without `HIPPO_TOKEN`, hippo-mem only
accepts loopback connections. On any other address it refuses to start without
a token, and clients must then send `Authorization: Bearer <token>`. The
server speaks plain HTTP; put it behind TLS if it leaves your machine.

**All clients save into one project:** that of the folder the server was started in (or of `--namespace`),
wherever each client works. Clients' MCP roots are not asked for. A tool call can name another project with
`namespace`.

**Each client has a session of its own.** A note saved with `expires: "session"` is recalled only by the MCP
session that saved it: not by another client, and not by the same one after it reconnects (or after the server
restarts), which is a new session. A client that sends no session (MCP 2026-07-28 has none) sees no
session-only note, and saving one is refused. This also holds for the notes that an agent's hooks save for
their session: this server does not recall them.

## Forgetting a subject

```sh
hippo-mem forget --about Thistlewood
hippo-mem forget --about Thistlewood "Marnie Okafor"   # more names of it
```

This lists the memories of this project, and those about you, that may be about
it, also those that have ended or were replaced and those that wait for your
review (numbered `w1`): first those that name it, then those that share a name, a code or a rare
word with one of these ("Marnie's workshop ships in crates stamped HX-7"), then
those that are only alike. Each comes with its number, the reason it is there
and its older versions. You type the numbers that are to go, see them once more
and confirm with `yes`. Until then nothing is deleted. Without a terminal, in a
script or when an agent runs it, it only lists.

hippo-mem does not know which of them are about your subject, and there can be more
than it finds. Look again with another name you see in the list. Choose
everything in one go: a memory that only shares a name with a deleted one is
not found again. When a memory also says something you want to keep, save that
part as a new memory before you delete it; an edit would keep the old text as
its history.

Deleting reaches hippo-mem's own files. It does not reach backups, files you made
with `hippo-mem export`, the git history of a memories file you share with a team,
or your agent's own transcripts and notes.

## Your rules

An agent treats a stored note as a note: it may be old, or wrong. A rule you
confirm is handed over as your own instruction. That takes two steps:

1. Tell your agent "go through my rules with hippo-mem". It runs
   `hippo-mem rules --review`, reads all notes and suggests which are rules and
   which two contradict each other. Nothing is confirmed by this.
2. Run `hippo-mem rules` in a terminal of your own. Type the numbers of your rules,
   or `all` for the first list. Where two contradict each other it asks which
   one holds.

If Claude Code is set up with hippo-mem, it then offers to keep your rules in files
Claude Code reads by itself: `.claude/rules/hippo.local.md` in the project
(named in the repository's own `.git/info/exclude`, so it is not committed) and
`rules/hippo.md` in your Claude Code folder for the rules about all your work.
Nothing is written unless you type `yes`. Otherwise, and in other agents that
run hippo-mem's session hook, each session starts with them.

- A rule that is replaced, changed or deleted is taken out of the files, and
  what replaced it waits for you to confirm it.
- Lines you add to the files yourself stay.
- `hippo-mem rules --remove 12` takes a rule back; the note stays stored.
- `hippo-mem setup claude-code --remove` removes the files.
- `hippo-mem rules --hint off` stops the line at session start that says how many
  notes may be rules.

Rules cost tokens in every session, as they do in `CLAUDE.md`. In our test with
about 300 notes a project, sessions cost 29% more where a rule applied and 78%
more in other small tasks than with 0.18.1
([eval/rules](../eval/rules/README.md)).

`hippo-mem rules` confirms nothing in an agent's shell. That stops accidents, not an
agent that means to get round it, since it runs as you. Read the list before
you type `all`: a note that somebody planted can be in it.

## The memory viewer

```sh
hippo-mem ui --open
```

This opens a local page. Pick a project on the left, or **About you** for the
memories every project shares: that page starts with
[`hippo-mem me`](#what-it-knows-about-you). The page has five views, and a sixth, **Review**,
while [something waits for your yes](#review-before-saving) or review is on:

- **Map.** A grey dot is a memory. A purple dot is something two or more
  memories share: a tool, a file, a command, a name in the code, or a topic
  (the first part of their keys). hippo-mem draws no line for memories that only
  sound alike. A dashed line leads to the longer memory a fact was taken
  from. Point at a dot to follow its lines, and click it to open it.
  Drag to move; pinch or turn the mouse wheel to zoom. With the keyboard, use the arrow
  keys, Enter, `+`, `-` and `0`. A large project starts with each memory
  gathered around the biggest thing it shares.
- **Memories.** The same memories as a list, by date or by topic.
- **Changes.** What each memory said before, with dates.
- **Clean up.** What [`hippo-mem tidy`](#tidy) finds: one button for notes with
  the same text, and one for each proposal. The server accepts a merge only while
  tidy proposes it.
- **Forget.** The same as [`hippo-mem forget --about`](#forgetting-a-subject):
  name something, tick what goes, confirm. Several names go with commas
  between them.

Type a question on the map the way you would ask your agent. The page shows
the memories `recall` finds for it, five at most and a playbook if one fits,
and lights them up. Below them are the closest ones hippo-mem left out. When your
agent would get nothing, the page says why. **Show scores** adds the numbers and the score hippo-mem needs.
The prompt hook reads a whole prompt and adds four memories and a playbook at most, so it can add fewer than you see here.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/ui-dark.png">
    <img src="../assets/ui.png" width="820" alt="The hippo-mem page: a question, the memory the agent gets, lit on the map, and the memories that came close">
  </picture>
</p>

An opened memory has **Edit** and **Delete**, its earlier wordings, and the
memories it connects to with the reason for each. In a project that
[shares memories](#sharing-with-a-team), it has a Share button too. An
edit keeps the old text as history. A delete removes the memory and its history
for good. If the memory was changed since you opened it, by your agent or in another
window, nothing is done: the page shows what it says now, and you choose.

It listens on `127.0.0.1` only. Each run prints a link with a random key after
the `#`, and every request must carry that key, so other websites open in your
browser can't read or change your memories.

## Tidy

As memory grows, it repeats itself: a hook saves "We deploy to Fly.io" when
"The shop deploys to Fly.io from main" is already there, or "User's editor is
Neovim" arrives while "User's editor is Helix" is still live. `hippo-mem tidy`
finds these. Only notes with the same text are merged without a question:

```sh
hippo-mem tidy              # this project and global memory; a dry run
hippo-mem tidy --apply      # merge the notes with the same text; in a terminal, ask about the rest
hippo-mem tidy --merge 9,1  # merge these proposals, by the notes to replace
hippo-mem tidy --all        # every namespace
hippo-mem tidy --merged     # what tidy has merged, and into what
hippo-mem tidy --undo       # bring back everything a tidy merged away
```

```
keep [shop] #8 The shop deploys to Fly.io from main (2026-10-19)
  may be the same       [shop] #9 We deploy to Fly.io #auto (2026-12-16)
keep [global] #4 User's editor is Neovim #auto (2026-12-12)
  may be an older value [global] #1 User's editor is Helix (2026-08-20)
```

Tidy also lists project memories that name code which changed since they were
saved (see [how it works](how-it-works.md#memories-that-name-code)). It never
changes those; it prints what to run:

```
#12 [shop] Deploy to production by running ./scripts/deploy.sh from main.
    scripts/deploy.sh was renamed to scripts/release.sh
    update: hippo-mem remember --replaces 12 'Deploy to production by running ./scripts/release.sh from main.'
    or:     hippo-mem forget 12
```

`hippo-mem ui` shows the same list under Clean up, with the buttons **Use the
suggestion**, **Still true** (check it against the code as it is now from here
on) and **Open**, to edit or delete it.

- A **duplicate** is the same text, character for character, but for white space at the very end; only in a single line with no backtick, tab or leading space are runs of spaces also taken as one and one final full stop ignored. No change of case, no
  articles, no other punctuation. The newest is kept. `remember` uses the same test for "already
  stored".
- **May be the same** and **may be an older value** are proposals: one note's
  words are all in the other, or one value differs. Words cannot tell "the EU
  cluster" from "the US cluster" or an invoice for one customer from another's,
  so each is merged only when you say so: `y` or `n` in a terminal, or its number
  with `--merge`. A bare `--apply` from a script or an agent leaves them.
- Merging supersedes, as a keyed update does: nothing is deleted, and `--undo`
  restores it (once, if it was merged twice or you saved it again since).
- Negations and contrasts ("never", "instead of", "but") and two different keys
  are never proposed. Between a project and global memory tidy keeps the global
  copy.
- Tidy matches words, not meaning: rewordings that change most of the words
  are not found.

How often it finds duplicates and how rarely it merges different facts is in
[benchmarks.md](benchmarks.md#tidy).
