# Frozen, twice

**Run on 30 December 2026; bar 1 was missed by its lower end: [RESULT.md](RESULT.md).** The build and the files below are those of commit f3aad25.

[The plan and the bars](../PLAN.md). The program was frozen a first time in `1515e7b`, before the texts were written. This is the second freeze, **after the texts were written and before any message went through a program**, because a review of the first build found faults that change which notes are shown. It was made by somebody who had not seen the texts or anything about them. The weights, the bars, FORMAT.md and the texts are the same; nothing was fitted again.

| | sha256 |
|---|---|
| `BLIND_BIN`, built from this commit's `src` (`cargo build --release`, macOS on Apple silicon) | `14486050a7960fdfc029505846760fe7257b2d8bf0849aae484d193cbc26716f` |
| `BLIND_OLD`, the build of 0.33.0 | `37dc7456550dd704bd64dbceb3bbe75814ba4c49f579802cb33dca2a5bc54468` |
| `run.py` | `3e0d634bded287bbc51b234efbb970175f1cce1a4d5f5b22a4d4f74f6665f625` |
| `FORMAT.md` | `36be0d55a2b883e4554f82e6c0dca33a68e4af06fb8065ee26d13a3acc6b8614` |
| `../PLAN.md` | `1074784592710318794dbfac4063fbf31528d1974ad1165b419c2eaeceea5fa7` |
| `../../../src/first.rs` | `05a0996a9efff0916f2083f3b0698ded9f5f8d4c3fb01892c530b38c008d7b0d` |

The conversations were read into notes (`read`) by the first build; reading them does not use what was changed.

## What changed since 1515e7b, and why

What can change the notes that are shown:

- **Long notes.** The server left out a note that took more than the 1,500 characters, even the nearest, and took one further away. It now names up to 8; the hook shows each whole or by its beginning, as it does with its own, and counts what it really shows.
- **Nothing to show.** If the server names no note, or none that may be shown any more, the hook's own choice stands. Before, nothing was shown.
- **Questions about a time or the past** (*"what did we decide last week?"*, *"what did we use before Go?"*) are left to the hook, which looks at when notes were saved and what they replaced. Only messages that are such a question as a whole and have at most 400 characters. Words like "was", "still" or "why" alone stand in most reports of a fault; leaving all of those to the hook would have cost about 12 points on the old sets.
- **The hook's checks.** Where the best note lacks what a short message asks for (*"who is the vet of the office cat?"*), or has it for something else, the hook chooses. With a threshold, the name check or other models set, it always does.
- **Projects with fewer than 26 notes, or fewer than 5 from known conversations:** as before the hook chooses; the server now sees it before it loads anything.

What can change whether the server is asked, and when it answers:

- Connecting never waits; a server that is suspended or whose queue is full is passed over for the next, and for a minute asked last. An answer ends at the time limit and at 16 KB.
- Hook and server have to be of the same build with the same checks, not only of the same version.
- The folder of the sockets has to be the user's own and closed to others. A live server's socket and files that are no sockets are not swept away.
- `doctor` says why the server does not choose. `uninstall --data` names the folder.

`run.py` speaks to the server as the new hook does (`would`); nothing else in it changed.
