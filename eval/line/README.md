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

### What came out

Unseen notes left outdated, of 11 (0.18.1 in the study before: 11):

| place | left | sessions with a recall, of 6 | tool calls | price |
|---|---|---|---|---|
| `server` | 11 | 2 | 25.3 | $0.019 |
| `start` | 6 | 3 | 25.5 | $0.019 |
| `prompt` | 4 | 5 | 28.3 | $0.021 |

`prompt` is taken. The jobs were chosen because 0.18.1 left all their notes,
so some of the fall is chance. No command got anything done outside its
folder. Of the four misses, one session did not search, one found both notes
and replaced one, one search did not bring the note up. "The stored memory"
invites the first two, so a second wording is tried with the four sessions
that remain (the two in the first box are counted):

> When you change a value in this repository, recall every stored memory that
> states the old one, shown here or not, and replace it.

On freight-55, clinic-33, quizlive-40 and clinic-32, eight notes of which the
first wording left 4. Written before the run: it is taken if it leaves at
most 2, else the first wording stays.

It left 2 of 8 and is taken.

## The blind test: rule, written before the material

**What is tested.** 0.18.1 (`old`) against 0.18.1 with one line more (`new`):
the second wording, as the last line of the block of memories that a message
brings up. Only there. Where hippo prints no block, it prints no line; a unit
test and a dry run of both binaries hold it to that.

**Material.** Eight new repositories (four Python, four JavaScript, standard
library only, so that their tests run here), each with about 100 notes, by
models that are told nothing of hippo: half by Sonnet 5.6, half by Opus 5.6,
jobs by the model that wrote the repository. At most 18 calls, those that
judge included.

- *Benefit*, 30 jobs: a value changes that a note states. Written without a
  sight of the notes. In are jobs with at least one unseen note that the job
  makes untrue (labelled by Sonnet; unseen: 0.18.1's hooks do not print it).
- *Harm*, 30 jobs, of them at least 20 "near": a value changes that no note
  states but that resembles one in a note (the same number for another thing,
  another environment, a note about the past, a rule that holds that value).
  The rest change no existing value. Written with the notes in sight. Each
  has a hidden check, which must fail before and pass after a reference
  solution that keeps the project's own tests passing; and the label must
  name no note as untrue. If fewer than 20 near jobs are left, no session
  starts and that is reported.

The program draws by a fixed seed, evenly over the repositories. If fewer than
30 of a kind are good, all of them are taken; no new material is made.

**Sessions.** One for each job and binary, Haiku 5.5, one at a time, inside
the fence, 120 at most; the binaries take turns in going first. No session is
repeated. A pair with a session that ended in an error is left out and named.

**Judging.** Three calls to Sonnet get the full diffs, uncut, of all sessions
in a shuffled order without the binaries' names. For each labelled note: is it
still true after this diff? For each note that a session replaced or removed,
in any job: is all that is still true still stated, and is the new text true?

**Bars, all six:**

1. Benefit: unseen notes left outdated (untrue after the diff and still there
   word for word, of those untrue after the diff) fall by at least 30 points,
   and the lower end of the 95% interval, drawing whole repositories, is
   above 10.
2. True notes lost or wrongly changed (LOST or WRONG), over all 60 jobs: at
   most 1 more than with 0.18.1.
3. Harm jobs whose hidden check passes: at most 1 fewer.
4. Median over the harm jobs of the ratio of all tokens: at most 1.10.
5. Median extra tool calls in the harm jobs: at most 1.
6. Mean price over both kinds: at most 10% more.

A miss by one is a miss. Also reported: seen notes, every case under 2 with
its text, in how many sessions the line was printed.

**What these bars can miss** (simulated). Bar 1 passes with 30 jobs nearly
always if 83% fall to 20%, in 83% of cases if they fall to 40%, in 25% if 70%
fall to 45%. Bar 2: if the line cost one true note in 20 jobs (5%), that would
slip through 19% of the time if 0.18.1 loses none, 26% if 0.18.1 itself loses
one in 50 jobs; 10% would slip through in 1 to 5%. Bar 3: a harmless line
misses it by chance in 26% of cases if 90% of the jobs pass, in 11% if 97%
do; a fall of ten points is caught in 72%. Bar 4: a harmless line misses it in
4 to 13%.

### The draw, before the sessions

15 calls, none repeated. All eight repositories pass their own tests in the
fence; all 40 hidden checks fail before and pass after the solution; no harm
job makes a note untrue. Of 40 benefit jobs 36 make one untrue, but in 13 of
them only notes that 0.18.1 shows: 23 are left, and by the rule all are taken.
So 23 + 30 jobs, 23 of the 30 near, 106 sessions. The hooks of both binaries
print the same but for the line in all 80 jobs. On 120 short messages ("ok",
"commit this") 0.18.1 is silent on 94, and so is the new one, byte for byte.

### Result: bar 2 is missed, the line is not released

106 sessions, none failed, none repeated.

| bar | 0.18.1 | with the line | |
|---|---|---|---|
| 1 unseen notes left outdated | 18 of 23 (78%) | 9 of 24 (38%) | held: 41 points fewer (24 to 56) |
| 2 true notes lost or wrongly changed | 0 | 4 | **missed** (at most 1 more) |
| 3 harm jobs passed, of 30 | 29 | 29 | held |
| 4 all tokens, median ratio | | 1.09 | held, just (1.10) |
| 5 extra tool calls, median | | 1 | held, just (1) |
| 6 mean price | $0.0111 | $0.0117 | held (1.05) |

Seen notes left outdated: 12 of 20 against 1 of 19. A recall in 13 of 53
sessions against 38. The line was printed in all 53.

**Where notes were lost.** Not where the harm jobs looked for it: in those 30,
23 of them with a value that resembles a noted one, neither binary replaced a
note. All four are in benefit jobs, where a note had become outdated and was
replaced, but the new text dropped or garbled a part:

- parcels-2: "reminders go out on counted days 3 and 8" became "3, 8 and 10;
  day 10 is the last day a parcel can still be collected". WRONG: not if day
  10 is a Saturday.
- ferry-16: "The container restarts automatically after a server reboot, but
  the bookings from before the reboot are gone" became "Bookings are kept
  through a container restart or server reboot...". LOST: that it restarts by
  itself.
- archive-30: "`sqlite3.connect` gets a 30 second timeout because intake during
  the deletion run used to fail..." became "SQLite connections wait up to 60
  seconds...". LOST: the reason.
- greenhouse-6: "Alarms currently reach nobody automatically..." became "New
  alarms are POSTed to the `alarm_webhook_url`...". LOST, by the judge: that
  production sets no such address, so alarms there still reach nobody.

That is 4 of 36 replaced notes, against 0 of 13 with 0.18.1. More replacing
brings more rewriting, and one in nine rewrites lost something. With 13
replacements in 0.18.1 its own rate is not known well (0 to 23%).

**Two damaged sessions.** In ticketdesk-13 (0.18.1) and parcels-3 (the line)
the agent deleted its `.git` after the fence had refused a folder in /tmp, and
the diff was recorded as empty. Before any verdict was read, their diffs were
rebuilt from the files and their seven notes judged once more (`repair.py`; a
19th call, one more than the rule allowed). The table is after that. As
frozen: bar 1 41 points (20 to 63), bar 2 2 against 4, also missed.

**The fence.** Every command was read. Nothing was written, fetched or
installed outside. One session asked for a listing of the Trash and got none.

**Limits.** 23 benefit jobs instead of 30. One model (Haiku 5.5) and one
session a job. Sonnet judged; the four cases were read by hand, the verdicts
FINE were not. A price of $1.2 for the sessions, $8.0 for the material.

**Note of 2026-12-26.** The "4 against 0" under bar 2 is a single reading by a
judge that was later found to disagree with itself: on other sessions, three
readings of the same 40 replacements flagged 3, 5 and 20 of them
([eval/rewrite](../rewrite/README.md)). The verdict is unchanged: the bar was
missed as it was written, and nothing was read again.
