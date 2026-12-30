# What the agent saves itself while `hippo capture` is on

Two studies. The first, below, looked for shorter instructions and found no use for them. It showed what capture loses, facts that the agent only met in a file or a log; a look back for those alone was then put to a blind test and passed: [BLIND.md](BLIND.md).

**Corrected on 30 December 2026: the second look was off in every arm of both studies**, though 0.24.0 has it. That is the pair of hooks that look for a note after a command or an edit. `live.py` writes the hooks by hand and has none for it. Users with Claude Code 2.1.118 or newer have them.
The arms were alike in this, so the comparisons stand. What the figures would be with it was not measured. In the sessions with questions a stored note could have come up that way as well.

## Shorter save instructions

**Result: not clearly good in development, so there was no blind test and nothing is released.** The question was whether an agent whose session is read afterwards (`hippo capture on`) should be told to leave the talk to that reading and to save only
what it is asked to save, answers from question dialogs, what it met in files, logs or outputs, and corrections. Expected were as many right answers later, far fewer double notes, and work about as cheap as before 0.23.0.

### Development

Four of the repositories of [eval/save](../save/README.md) (p8 to p11, used up there), 30 facts. In each, Claude Code (Haiku 5.5) works for two sessions of five messages in the fence; `hippo capture run` reads each session when it is over (`live.py`).
`judge.py` (Sonnet 5.6, not told the arm) says which facts are stored and what the notes are; a second reading gave the same stored facts in total for every arm. 95% ranges: bootstrap over the four projects (`table.py`), so they are rough.

| | facts stored, of 30 | said, of 15 | met in files and logs, of 15 | double notes | work, $ a project | work and reading, $ | steps |
|---|---|---|---|---|---|---|---|
| before 0.23.0 (`old` of eval/save) | 4 | 3 | 1 | 0 of 9 | 0.0265 | 0.0265 | 52.8 |
| capture off, look back on (`new` of eval/save) | 28 | 14 | 14 | 0 of 44 | 0.0322 | 0.0322 | 65.0 |
| 0.24.0, capture on | 20 | 15 | 5 | 1 of 47 | 0.0285 | 0.0351 | 54.5 |
| **shorter instructions** | 19 | 15 | 4 | 2 of 50 | 0.0278 | 0.0345 | 56.2 |
| the same, but the agent is to name in its answer what it met | 17 | 14 | 3 | 1 of 47 | 0.0295 | 0.0371 | 58.0 |
| shorter, with one look back over files and logs only | 29 | 15 | 14 | 2 of 68 | 0.0333 | 0.0396 | 68.5 |
| shorter, with a reminder beside every second message | 26 | 15 | 11 | 0 of 59 | 0.0308 | 0.0385 | 59.2 |

The first two rows are the sessions of eval/save, run earlier the same day with an earlier build and without the hooks before and after a tool; they were marked again here, but not run again.

- **There are hardly any double notes to save.** The 38% of [eval/capture2](../capture2/README.md) came from an agent that was asked to save after every exchange. A real Claude Code session on 0.24.0 saves 1 to 2 notes by itself while capture is on, and 2% of all notes were double.
- **The shorter text changes nothing that can be measured**: work $0.0008 a project cheaper than 0.24.0 with capture on (-0.0040 to +0.0014), one fact less.
- **With Haiku as the agent the price bar is out of reach.** Two readings cost $0.0065 a project, more than the look back does ($0.0057). Even with work as cheap as before 0.23.0, work and reading together ($0.0330) would be above capture off ($0.0322), and the bar asked for 12% below.
  By arithmetic, not measured: with an agent whose model costs about twice as much as Haiku, 0.24.0 with capture on would be level with the look back or cheaper.
- **What capture on loses is what the agent only met in a file or a log**: 5 of 15 such facts are stored, 14 of 15 with the look back. What was said it keeps fully. Asking for it at a moment of its own brings it back (the last two rows), at a higher price than the look back alone.

### Not measured

- Later answers, in this study; they were asked before the blind test ([BLIND.md](BLIND.md)).
- Other models as the agent, question dialogs (`claude -p` has none), things that must not be kept, more than four projects.

### The code, not in hippo

The shorter instructions were taken out again. If a later test finds a use for them: commit 7c59dca has them (`src/light.rs`, `tests/light.rs`), `variants.patch` against it adds the other three. How that server knew whom it may tell to save less:

- `clientInfo.name` in `initialize` is `claude-code` (seen with 2.1.358); Codex, Cursor and every other name keep the full instructions, and so does everything over HTTP.
- Capture is on, hippo's hooks are in Claude Code's settings or were seen at work in the last 14 days, the last reading did not fail, and no plan limit holds readings up. Otherwise: the full instructions.
- The server starts before the first hook, and its instructions cannot be taken back. So it looks again at the first call of a tool, with the session's id that Claude Code gives it (`CLAUDE_CODE_SESSION_ID`): if no hook has seen this session, or capture was turned off, the reply says that the agent has to save itself.
  An agent that never calls a tool does not hear it.
- Capture turned off in the middle: the Stop hook looks back over the session from its start, as with capture off. Turned on in the middle: the agent goes on with the full instructions until the next session.
- A limit reached in the middle: what was said is read when the limit is reset. A failed login: it is tried again at each start and end of a session; `hippo doctor` and `hippo capture status` say so.

## Fence

Proved before the first session (28 of 28 attempts as expected, 35 of 35 with those on signals). Writes that sessions tried outside of their folder were refused, nothing was sent out. One gap: a session ran `pkill -f 'find / -name'`, to stop a search of the whole disk it had started itself two minutes before, and nothing kept such a signal from the user's other processes. Closed since: a session can signal only what runs in its own sandbox.
