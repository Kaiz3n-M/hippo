# What forgetting clears, and what it doesn't

Four things take text away. None of them reaches a copy that somebody else holds.

## `forget`

`hippo-mem forget <id or key>` (also `forget --about`, the memory page and the
agent's `forget` tool) deletes the memory, the older values behind it if you say
so, and what hippo-mem kept with it: tags, cues, the words quoted from the
session, its vectors and index snapshots. What is deleted is overwritten in the
database, and the write-ahead log is emptied. If another program is reading, or
hippo-mem is stopped right after the deletion, both happen later: the old text
is in the log until then, and hippo-mem says so where it can. Facts that
hippo-mem itself read from your project's manifests say nothing private, and the
log is not emptied for them.

From the command line, the `forget` tool and the memory page, it also says where
the text may still be, when that applies:

- **Past sessions.** Said when the transcript of the session the note came from
  is there, or the index of past sessions finds one of this project that says
  much the same (of a `global` note, of any project: `--all`). If that cannot be
  looked up in a moment, it says "may". What was said stays in the transcripts:
  delete them to remove it. `sessions forget` only deletes the index, which is
  built again from them. A note with no session and no index says nothing, so
  silence is not proof that no transcript has the text.
- **A team.** The line is gone from the file. If git tracks the file, its history
  and other people's clones keep it. If the file could not be written, the line
  is there until the next sync.
- **Model mode.** Facts it made from a note are memories of their own and stay.
  They are named, with the command that forgets them.
- **A save that waits for your yes** on the same subject stays, and can still be
  accepted. It is named, with the command that drops it.

## `scan --apply`

Masks what looks like a secret in memories and their older values, and in each
field of the saves that wait; if one is not cleared by that, it says so and how
to drop it. It deletes the index of past sessions if a message, answer, command
or title in it holds one. The index is built again from the transcripts, which
still hold the secret, with what the patterns recognise masked. It does not
rewrite a team's file, but says if one holds a secret. If the note here is clean,
`forget` alone would delete it for everybody: save it corrected with
`remember --replaces <id>` first, then forget the old id with
`--with-older`, which takes the old version too. That takes the old
line out if it is yours. A line that a teammate wrote stays, secret included,
until they forget the old note on their machine; `scan` says which of the two it
is. Secrets are found by patterns, which miss some. Rotate a credential that was stored.

## never-save

[`hippo-mem never add <word>`](cli.md#never-save) stops what names the word from
being stored from then on. It deletes nothing: what is stored stays until you
forget it, and the search of past sessions shows what was said as it is.

## `uninstall --data`

Deletes the database, the index of past sessions, hippo-mem's session files,
its rule files and the downloaded models. It leaves the team's file in your
repository, what you exported, the notes you imported from and your agent's
transcripts.

## Where text lands

| Where | `forget` | `scan --apply` | `uninstall --data` |
|---|---|---|---|
| Memories, older values, quoted words | cleared | masked | deleted |
| The database's freed space and write-ahead log | cleared | cleared | deleted |
| Saves that wait for your yes | **stay** | masked | deleted |
| Index of past sessions | **stays** | deleted if it holds a secret | deleted |
| Rule files hippo-mem wrote | cleared | written with secrets masked | removed |
| The team's file | the line's text is removed (not a teammate's line that you had replaced) | **not rewritten** | **stays** |
| Git history, other clones | **stays** | **stays** | **stays** |
| Transcripts, exports, backups, files you imported from | **stay** | **stay** | **stay** |
| A hash of the text (below) | **stays** | **stays** | deleted |

## A hash of the text stays

After `forget`, the database still has a SHA-256 hash of a note that was
imported or that `capture` saved, so that the next import or reading does not
bring it back. A shared line's id in the team's file is made from its text too.
A hash is not the text, but whoever has the database or the file can confirm a
short text that they guess, such as a name with a number.
