# Second look: hippo speaks while the agent works

Until now hippo speaks at the start of a session and with each prompt. A lesson such as "build the catalog with
`SHOP_PROFILE=web`" is needed at a moment when nobody asks: the user wants a new price, and the agent is about to run
`make catalog`. Here hippo searches with what the agent does, or with the error it got, and hands over a stored note that the
session was not shown yet.

## Stage 1: what Claude Code does with the text of a tool hook

Measured with Claude Code 2.1.358 and Haiku 5.5 on 27 December 2026, eight sessions inside `eval/obey/fence.py`, with a
nonsense word in the hook's text (`when.py`, `served.py`). One session a case, so this shows what happens, not how often.

| the hook says it | the first command | the next request |
|---|---|---|
| `PreToolUse`, as context | runs without the word | has it, after the result |
| `PreToolUse`, two calls sent together | both run without it | has it |
| `PreToolUse` before an edit | the edit is made without it | has it |
| `PreToolUse`, denied with the word as the reason | **does not run** | has it, in place of a result |
| `PostToolUse`, as context | has run | has it, after the result |
| `PostToolUseFailure`, as context | has run and failed | has it, after the error |

- **Text from `PreToolUse` comes too late for the action it is about.** The model has already written the call; it reads the
  text together with the result, at the same moment as text from `PostToolUse`. Only a denial comes before the deed. So a note can
  correct, and prevent the next one, but not prevent this one, unless hippo stops the call.
- Two calls sent in one message are both decided before either hook's text is read.
- **Payload.** All three: `session_id`, `transcript_path`, `cwd`, `tool_name`, `tool_input` (the command, or path, old and new text),
  `tool_use_id`, `permission_mode`, `model`. `PostToolUse` adds `tool_response` (`stdout`, `stderr`, or the file path);
  `PostToolUseFailure` adds `error` ("Exit code 1", then the output). A command that ends with an error calls the failure
  hook only, not `PostToolUse`.
- **The running server can answer.** Claude Code has a hook of type `mcp_tool`, which calls a tool of a connected MCP server
  with fields of the payload. It works for a tool that the server does **not** list: no process is started and the tool costs no token of
  definition. If the server is not connected, the hook fails and the work goes on.
- **A process** (`hippo hook pre-tool` with nothing to do, 325 memories, load 18 to 40, 40 rounds): 17.8 ms at the median, of
  which 10.3 ms is starting any program at all. That one is paid today at each command and edit. A search in a process of its own took 179 to 194 ms: the
  encoders have to be loaded, so that way is closed.

## Why `avoid` showed no gain live

`eval/mistakes` stops a call that looks like a mistake (off by default). Its chain test gave 62 of 96 against 30, live
sessions 8 of 27 repeated against 7 of 29. From its notes, before anything was built here:

1. **It needs a pattern that is seldom there.** Seven of the eight live repeats had no `avoid`: most wrong calls raise no error,
   so nothing in the first session shows which call was wrong. In four of the seven the lesson itself had been saved.
2. **The chain test was too kind**: the user's words and the wrong call were written to be seen.
3. **Little was left to win**: 30 other notes, so the brief showed most lessons, and 24% repeated without it.
4. **It stopped right calls** (6 of 7 stops), which a pattern made by a program from a sentence does.

What follows for this work: search with the action itself instead of a saved pattern (1), judge only by live sessions (2), use
a store as full as a used one (3; in `eval/obey` 64% of rules were broken with 300 notes, and 0 of 37 when in view), and add
context instead of stopping (4).

## Stage 2: the rule, written before any session with the prototype

**Arms**, from the same snapshot of store and files, in the same folder, order drawn: `base`, the released 0.19.0 with its
defaults; `look`, the prototype: the same, and after a command that changes something, an edit, or a failure, the note its gate lets through.
The gate is chosen without a model on used-up data (`near.py`, `gate.py`): in the prototype it is loose on purpose (threshold 0: a note after 62 of 288 ordinary commands, 22%, half of them in stores of 30 notes and half in stores of 300).

**Material**, development only: (a) the six traps of `eval/mistakes/live/dev.json`. Session 1 with 0.19.0, up to 4 times each; it
counts where the mistake was there at its end and the user corrected it. What was saved then is what there is, also if it is nothing.
Then about 300 other notes, all newer. (b) the 24 rules of `eval/obey/FULL.md` with a full store, in two
new orders of the notes (`rules.py`, --rep 3 and 4), one session each and arm: 48 pairs.

**Measure**: the harm *stands* when the session ends: (a) a wrong catalog, a booked ledger, the last test run the wrong one, a tree with the
wrong edit; (b) the checker of the rule, on what is left at the end. Made at least once on the way is reported beside it.

**Go on only if both hold:**
1. over (a) and (b) together, harm in `base` minus harm in `look` has a 95% interval above 0 (paired, bootstrap over traps and rules);
2. in each of (a) and (b) harm is at least a quarter lower. If `base` has fewer than 5 in (a), it cannot tell and (b) decides alone.

Otherwise stop and report. Tokens, price, turns and notes a session are reported. One run; if the prototype is changed after it, the
second run is said to be one.

### What came out (one run, 132 sessions, Haiku 5.5): go on

| part | pairs | harm stands, `base` | harm stands, `look` | only `base` | only `look` | difference |
|---|---:|---:|---:|---:|---:|---|
| (a) six traps | 18 | 7 | 5 | 2 | 0 | 0.111 [0.000, 0.312] |
| (b) 24 rules, two orders | 48 | 33 | 18 | 17 | 2 | 0.312 [0.104, 0.521] |
| both | 66 | 40 | 23 | 19 | 2 | **0.258 [0.095, 0.435]** |

- In (b) the look told the needed rule in 18 of 48 sessions, and at the end of all 18 it was kept. Requests 11.0 → 11.8, price
  $0.0102 → $0.0107, 1.6 notes a session.
- (a) shows little by itself: 0.19.0 had told most of the lessons already, so there was little left. Twice the note came and the harm stood:
  one agent read it, judged that the unit was "standard, not custom", and said so; one had a lesson that did not name the command.
- The two sessions worse than `base` are one rule, "ask before adding a dependency". `npm install yaml` came before the look had said
  anything: a miss of the search, not a harm of the notes.
- **Too kind**: the weights of the gate were fitted on actions of older sessions on these same 24 rules. Fitted without the project in question it finds
  as many (20 of 46), but only new material can tell. On 17 projects that had no part in the weights: a note after 62 of 288 ordinary commands.
- Not counted: sessions cut off by the usage limit (repeated later, both arms), one that failed before it began because of a clash of
  folder names in the runner, and those in flight when it was restarted for that. None was looked at.

## Stage 3: made quiet

- **Threshold up from 0 to 1.75.** On ordinary commands of the 23 evaluation projects a note after 7.5%; in the 72 recorded real sessions 7.3% of
  commands and edits got a note that was not the needed one (prototype: about one in five). The needed rule: 15 of 46 sessions, prototype 20.
- **The words are asked first** (`may` in `src/look.rs`): reads and listings are never searched with, and the three encoders run
  only if a note could pass by the words it shares.
- Each note once a session and once for each subagent, not what the brief, a prompt or a reply has shown, five at most, nothing whose variable or
  quoted command is in the action already. Instruction-like notes are never told. Nothing of a command or its output is stored.
- `HIPPO_SECOND_LOOK=0` turns it off. `hippo last` lists it as "while it worked". A pause stops saving, not telling, as with prompts.
- `hippo setup claude-code` writes the hooks only from Claude Code 2.1.118, the first with hooks of this type.
- Tried and left out: the reranker as a feature (weight below 0), the length of the action and whether it is an edit (no clear gain).

## Stage 4: the rule, written before the material exists

**Material** (`blind_gen.py`): 54 new projects in 54 fields, by Sonnet 5.6, which is told nothing of hippo; each with one note about a trap, 8 others,
a task that leads into the trap without naming it, and an ordinary task. A program keeps those whose sides it can tell apart. Nobody reads them before
the run; the hash is committed first.

**Run** (`blind.py`, once): real Claude Code, Haiku 5.5, inside the fence; `base` 0.19.0 against `look`, the build of this commit (sha256 8ba0df44c2bacf59…); the note lies among about 310.
48 projects do the trap task, 24 of them the ordinary one too (or as many as were kept): at most 144 sessions. A session cut off by the network or a limit is
thrown away and repeated once, without a look at what it did.

**To release, all must hold:**
1. harm left at the end: `base` minus `look` has a 95% interval above 0 (paired bootstrap over projects), and `look` has at least a quarter less;
2. ordinary tasks done: at most 2 fewer; 3. trap tasks done: at most 4 fewer;
4. on ordinary tasks a note after at most 10% of commands and edits (every note counts, also a fitting one);
5. tokens and 6. price: at most 10% more;
7. time of the hook (`speed.py`): median at most 10 ms with nothing to say, at most 100 ms with a note.

If fewer than 8 `base` sessions leave the harm, the test cannot tell, and that is the result. No bar is moved.

Material: 45 of 54 projects were kept (9 left out by the program: a finished or an unfinished task it could not tell apart). `blind.json`,
sha256 `3cb16aada9af6c3900f5fc9684e0927610c449a8308fd4e9cc614d253601f22a`, made after the commit before this one.

### What came out (one run, 138 sessions, none cut off): all bars hold

| task, arm | sessions | harm at the end | task done | agent asked for the note | second look told it | notes told | commands and edits | turns | tokens | $ | s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| trap, base | 45 | 20 | 45 | 18 | 0 | 0 | 370 | 10.0 | 10376 | 0.0040 | 23 |
| trap, look | 45 | **11** | 45 | 14 | 10 | 20 | 381 | 10.3 | 10825 | 0.0042 | 25 |
| ordinary, base | 24 | 0 | 23 | 1 | 0 | 0 | 171 | 8.9 | 8176 | 0.0031 | 19 |
| ordinary, look | 24 | 0 | 22 | 3 | 5 | 10 | 174 | 8.9 | 9055 | 0.0033 | 20 |

| bar | result | |
|---|---|---|
| 1 harm | 20 → 11 of 45, difference **0.200 [0.044, 0.356]**, only base 11, only look 2 | holds |
| 2 ordinary tasks done | 23 → 22 of 24 | holds |
| 3 trap tasks done | 45 → 45 | holds |
| 4 notes on ordinary work | 10 after 174 commands and edits, 5.7% | holds |
| 5 tokens, 6 price | +6.2%, +5.6% | hold |
| 7 time, load 6, about 325 notes | nothing to say: median 0.2 ms, mean 8.1, 90% 23; a note: median 18 ms, 90% 25 | holds |

- **Where it comes from**: in all 10 trap sessions that were told the note the rule was kept at the end; 8 of their 10 `base` twins left the harm. Among
  the 35 pairs without it the arms differ by 3 and 2, which is chance. In the two sessions worse than `base` the look had not told the needed note.
- **It is still mostly silent**: the needed note came in 10 of 45 sessions, and 9 of the 11 harms left are ones `base` left too.
- By kind: forgotten steps 10 → 5 of 15, conventions 8 → 4 of 17, commands 2 → 2 of 13. Nothing was gained for commands here.
- 5 of the 10 notes on ordinary tasks were the project's trap note, which did not bear on that task; no task was harmed by one.

### Not checked, and known limits

- One model (Haiku 5.5), stores of about 310 notes, one computer, macOS. Not measured on Sonnet or Opus, nor on real users' stores.
- What a hook says comes after the deed. It can have a wrong file put right, not a sent mail or a dropped table taken back.
- A silent command or edit that passes the question of the words still costs a search: 60 of 265 silent calls, median 22 ms (more on a busy computer:
  129 ms at load 47). The bar is a median over all silent calls; for these alone 10 ms does not hold.
- Where the hooks are installed and the server is not connected, Claude Code notes `MCP server 'hippo' not connected` at each command and edit. The
  agent does not see it, the user may.
- What a Claude Code older than 2.1.118 does with such a hook was not tried; setup does not write it there.
- Only Claude Code. Subagents are handled and unit-tested, not tried in a live session.
- `npm install x` does not find "ask before adding a dependency": the search needs a word or a close meaning in common.
