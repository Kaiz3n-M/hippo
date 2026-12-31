# What forgetting clears, and what it doesn't

Four things take text away. None of them reaches a copy that somebody else holds.

## `forget`

`hippo-mem forget <id or key>` (also `forget --about`, the memory page and the
agent's `forget` tool) deletes the memory, the older values behind it if you say
so, and what hippo-mem kept with it: tags, cues, the words quoted from the
session, its vectors and index snapshots. What is deleted is overwritten in the
database, and the write-ahead log is emptied. If another program is reading, or
hippo-mem is stopped right after the deletion, the log is emptied later, and
hippo-mem says so where it can.

From the command line and the `forget` tool, it also says where the text may
still be, when that applies (the memory page does not):

- **Past sessions.** What was said in them stays in Claude Code's transcripts,
  and `hippo-mem sessions` can find it there. Delete the transcript to remove
  it. `sessions forget` only deletes the index, which is built again from the
  transcripts.
- **A team.** The line is gone from the file. Git history and other people's
  clones keep it. If the file could not be written, the line is there until the
  next sync.
- **Model mode.** Facts it made from a note are memories of their own and stay.
  They are named, with the command that forgets them.
- **A save that waits for your yes** on the same subject stays, and can still be
  accepted. It is named, with the command that drops it.

## `scan --apply`

Masks what looks like a secret: in memories and their older values, and in saves
that wait. It deletes the index of past sessions if that holds one (it is built
again, masked). It does not rewrite a team's file, but says if one holds a
secret. Secrets are found by patterns, which miss some. Rotate a credential that
was stored.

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
| The team's file | the line's text is removed | **not rewritten** | **stays** |
| Git history, other clones | **stays** | **stays** | **stays** |
| Transcripts, exports, backups, files you imported from | **stay** | **stay** | **stay** |
| A hash of the text (below) | **stays** | **stays** | deleted |

## A hash of the text stays

After `forget`, the database still has a SHA-256 hash of a note that was
imported or that `capture` saved, so that the next import or reading does not
bring it back. A shared line's id in the team's file is made from its text too.
A hash is not the text, but whoever has the database or the file can confirm a
short text that they guess, such as a name with a number.
