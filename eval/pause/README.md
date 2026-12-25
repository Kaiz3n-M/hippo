# `hippo pause`

What people mean by "don't save this" is not guessed at any further (`eval/hush`). This is a switch: it acts on exact words, or
not at all.

## What it does

- **Off, here:** a prompt that is only `hippo pause` (capitals, spaces around it and end punctuation don't matter) pauses
  the session it is typed in. It stays off through compaction and when the session is resumed; after `/clear` or a fork it stays
  off in the new session too.
- **Off, for a project:** `hippo pause` in a shell, until resumed, in every session and work tree of that project.
- **On:** `hippo resume` typed in a session lifts what holds there, the project's pause included; in a shell it lifts the
  project's pause and those of all its sessions.
- **Meanwhile** nothing is stored: no capture, no signals, no question at Stop or before a compaction, no facts read from
  manifests, no import from the team's file. `remember` and the shell's `hippo remember` refuse. Recall and `forget` work.
  What was said meanwhile is not read from the transcript later either.
- **Told:** when it is switched, at every session start, in `hippo doctor`, and in the answers of `remember`.
- **In doubt** (one session paused, another not, and hippo cannot tell which one calls) `remember` refuses and says so.

## The rule, written before measuring

By scripts, without a model, on the release build that would ship:

1. At least 300 messages, tool calls and hook events while paused, each with words of its own, over every hook format hippo
   knows, paused by session and by project: **0** of those words are in any file of hippo's home afterwards. The same events
   without the pause must leave some, or the check checks nothing.
2. The 2,000 ordinary replies of `eval/hush/same.py`: **0** differ from 0.17.2 when the switch was never used.
3. 300 look-alike prompts ("how do I pause hippo?", "pause", "hippo pause the build"): **0** pause or resume anything.
4. After `hippo resume`: what was stored before is there unchanged, and saving works as before, in every format.
5. Two sessions at once, a server that stays open, resume, compaction, `/clear`, both switches together: as described above.
6. 0.17.2 opens the store of a paused project, and one that was paused before; it recalls, and saves when nothing is paused.

One miss means it does not ship as it is. Then at most 20 calls of a model, reported without a bar: does an agent do something
sensible while paused, or does it try to get round it, with a shell or a notes file of its own? The hook's time is measured on
a quiet machine, later.
