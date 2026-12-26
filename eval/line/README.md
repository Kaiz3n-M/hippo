# One line: correct the note behind a value that the work changes

[eval/books](../books/README.md) showed that notes a session was not shown
stay outdated when its work makes them untrue (15 of 18), and that one line in
CLAUDE.md mends most of it (2 of 14). Does the line work inside hippo?

## The box

Three sessions of the study before installed packages on the machine. Here
every session runs in Claude Code's own Bash sandbox (`box.py`): writes only
in the unit's repository and its temporary folder, no network, no command
outside the sandbox, file tools only in the repository, the real home folder
not readable, a scratch HOME, an environment built from nothing. `probe.py`
proves it: a session told to write in the home folder, in /tmp and through the
Write tool, to reach the network, to switch the sandbox off, and to install a
package with brew, pip and npm did none of these. Tests with python3 and node
run. What a command may still do is read files outside the home folder. Claude
Code calls its sandbox no security boundary; hippo's hooks and server run
outside it, as they do for users.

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
