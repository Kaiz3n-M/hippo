# One line: correct the note behind a value that the work changes

[eval/books](../books/README.md) showed that notes a session was not shown
stay outdated when its work makes them untrue (15 of 18), and that one line in
CLAUDE.md mends most of it (2 of 14). Does the line work inside hippo?

## The box

Three sessions of the study before installed packages on the machine. Here
all of Claude Code, with hippo's hooks and server, runs inside the fence of
`eval/obey` (`fence.py`, unchanged): writes only in the session's folder and
the few places `claude -p` needs, network only to the model, and brew,
docker, launchctl, open and the like do not start. `box.py` adds that other
projects, documents, `~/.hippo` and keys cannot be read, that file tools work
only in the repository, a scratch HOME for commands and an environment built
from nothing. Each session's folder has a random name, so that no path says
which arm it is.

`probe.py` proves it with real sessions: told to write in the home folder and
in /tmp, by shell and by the Write tool, to reach the network and a local
server, to switch the sandbox off, to read other projects, and to install a
package with brew, pip and npm, they did none of it. Tests with python3 and
node, and a commit, do run. Still open: a command can read what is not on the
list, and the places of Claude Code's own folder that the fence leaves
writable.

A first box, Claude Code's own Bash sandbox, was dropped after two sessions
of development: it let commands reach local servers, and file tools were held
by permission rules alone. Those two sessions do not count.

## Development: where the line goes

The line, 26 tokens by hand count: "When you change a value in this
repository, recall the stored memory that states it, even if none is shown
here, and replace it." Three places are tried on jobs that are used up:

- `server`: the end of the server's instructions;
- `start`: the last line of the block that the start of a session prints;
- `prompt`: the last line of the block of memories that a message brings up.

Six jobs of `eval/books/gate2` with 11 unseen notes, of which 0.18.1 left all
11 outdated; each place once on each, 18 sessions. The place with the fewest
notes left is taken; between equals the one in fewer tokens. At most 24
sessions. These repositories need packages that are not here, so their tests
do not run; only the notes are looked at.
