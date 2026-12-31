# The running server chooses the notes for a message: the blind test

Fixed before its material was written. The program, the rule, the form of the texts ([blind/FORMAT.md](blind/FORMAT.md)) and the runner ([blind/run.py](blind/run.py)) stand in one commit; `blind/FROZEN.md` has the sha256 of the build.

## What is tested

Claude Code's prompt hook asks the server of the project that runs already which notes fit a message (`src/first.rs`). The server has the sentence encoders, the hook has not.

- **The rule.** Looked at are the 60 notes nearest by the encoders and the 30 that share the most words. A note's score:
  `30.31 near + 55.23 beside + 1.432 ln(1 + among) + 0.636 words + 0.716 ln(memories) - 21.24`.
  `near`: the encoders' cosine. `beside`: how much nearer than usual its two nearest neighbours in its conversation are. `among`: how many of its neighbours are among the 15 nearest. `words`: shared words beyond the usual, for the message's length.
  The best has to reach -1.5; then up to 8 notes that are at most 1.5 behind that line, 1,500 characters together with the rules.
- **Rules** (`never`, `always`, `every`) for the message or a step of it stay, as the hook would show them.
- **No note near enough:** of the hook's own choice the best one, and rules in it.
- **The hook's own choice stands, as before,** if no server runs, if it has not loaded, is of another build, has other settings or answers too late, if fewer than 5 of the 15 nearest notes have a known conversation (imports), for other languages than English, and for messages that ask for several things together. Since the second freeze also for short questions about a time or the past, where the best note would not pass the hook's checks for a short message, with a threshold or name check set, and where none of the server's notes can be shown.
- **The wait.** The hook asks at once and begins its own choice at the same time. Notes in the server's answer end that; if the hook is done first, it waits up to 12 ms more for the answer.

The weights were fitted on used material: eval/unseen/blind, both sets of eval/together, sde-bench's notes. All of its figures are development figures.

## The bars

One run, two stores of about 650 and 1,650 notes; "today" is the released program.

1. Needed parts in view at tasks: at least +10 points, lower end of the 95% range (projects, and conversations in them, drawn again) above +4.
2. Tasks with all parts in view: more.
3. Notes at `open` and at `ordinary` messages, where nothing is asked for: no more than today, each counted apart, in total over the set.
4. `open` messages that get any note: at most 3 of 36 more than today.
5. Text at a task: at most 1,500 characters of notes, on average at most 2.2 times today's.
6. Time of the prompt hook from start to end, first message of a session and later ones, short and long: median at most +20 ms at 650 and 1,650 notes and +30 at 10,000, 95% at most +60. Without a server, with one that hangs or was started just before: at most +30.
7. Turned off, or without a server: the same bytes as today.

Beside the bars: decisions settled over two conversations, on their own and by the conversation a part was said in; long and short reports; notes that say what was replaced; sessions of several messages; how often the server chose.

## Fixed with it

- **The computer has to be quiet.** On a busy one the answer comes too late more often, and then today's choice is shown. `run` waits before each case until the load is under 8, for half an hour at most, and `report` says at how many messages the server chose. A case is never run again because of what came out.
- A program that breaks off is started again and goes on after the last finished case.
- What a bar says is what counts. Nothing is changed after the texts were seen; if a bar is missed, the feature is not on by default.
