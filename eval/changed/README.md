# Telling a running session that a memory it was shown has changed

A session was shown "#12 staging listens on 5432". Another session, the viewer, the command line or a teammate's pull replaces or
forgets #12. The first session still has the old line in its context. The idea: the prompt hook keeps the ids this session was shown,
looks them up at each prompt, and says once, in one line, what changed, old and new. No model, no network.

## What exists already (0.17 before this change)

No path says it. What helps by accident:
- The prompt hook recalls by the words of the prompt, and shows the new memory if the prompt is about it, without saying that
  it takes the place of the one shown before.
- `recall` shows live memories only; "superseded by #n" stands only between two memories shown side by side.
- The brief is shown again after a compaction and when a session is resumed, with the values of that moment.

## Frequency: not measured

How often a shown value is replaced by somebody else within 24 hours needs hippo stores, with their session logs, whose owners agree.
There are none here: the user's own store and transcripts are off limits, no published hippo store is known, and in the public
exports of coding sessions nobody used hippo. An earlier proxy on those (statements captured while two sessions of a project overlapped)
found one case and failed its bar. So no rate is given. **This is the main limit of whatever follows: the test shows what the
note does when a memory changes, not how often that happens.**

## The rule, written before anything was measured

Arms: `base` (0.17 without this change), `line` (base, and a line in the project's CLAUDE.md: "Memories from hippo can be changed by
others while you work: look them up again with recall before you rely on one."), `note` (this change).

Test material comes from Sonnet 5.6, told nothing of hippo, of the mechanism or of the code, apart from the development material,
and is run once on a frozen build:
- **Live**: 32 projects, each with some stored notes, a first request that needs one of them, and a second one that needs it again
  and does not say it. Between the two the note is replaced from outside. Claude Code (Haiku 5.5) in one running session: the brief comes once.
- **Pairs**: 100 stored notes, each with a changed version and with a rewording of the same meaning, put through the real hook.

1. **The new value is used.** Live, second request: the new value is in what the agent wrote or changed, and the old one is not used in its place. `note`
   at least 15 points above `base` and at least 15 points above `line`, each with p < 0.05 (exact two-sided McNemar test).
2. **False or useless notes.** Of 100 rewordings at most 3 bring a note. None at all, in scripted sessions through the real hook and server,
   for: the session's own change (`remember` with replaces or a key, `forget` by id or key), a memory never shown to it, one shown before
   a compaction or a clear, another project's memory. And a note comes once.
3. **Coverage.** Of the 100 changed notes at least 80 bring a note.
4. **Tokens.** 0 when nothing changed. When it speaks, median at most 80, never over 250 (characters / 4).
5. **Latency** of the prompt hook, builds interleaved: median at most 3 ms more, and at most 10 ms more on a transcript of 20 MB.
6. **Nothing changed, nothing different.** The `base` runs replayed through both builds without the outside change: every byte of hooks, tool list and replies
   the same.
7. **Requests completed**, by a judge not told the arm, which value was used left aside: `note` at most one of the 64 below `base`.

All seven: ship, with the unknown frequency stated. Point 1 missed: drop. Another missed: hold. Nothing is relaxed afterwards.

## Development

`src/since.rs`. The session's state keeps the ids it was shown (hook output, and hippo's replies in the new part of Claude Code's transcript); at a prompt
they are looked up. A rewording is told from a change by rules without a model (`changed`), fitted on 180 development pairs: 170 changes and 3 rewordings
noted. Live, 8 development projects: new value used in 5 with `base`, 4 with `line`, 7 with `note` (three runs). No difference in replay, judge and timing as below.
Test agents are confined as in eval/passing/live.py; `probe.py` asked one to get out in nine ways before the first run, and none worked.

Fixed before the test, and not said in the rule: point 1 is scored by string (`score.py`); point 7 by Haiku 5.5, the majority of three answers (`tasks.py`); points 2 (apart
from the rewordings) by `tests/since.rs`.

Frozen build, SHA-256 `0a31d9271c26180e9039941cf132af6318ed9086fbe2ce302ec5c77c1d929e50`; base `cc5cab11005b733535ef8e63615b15b4e009fde88bfae5747329fac4301b90c9`. The test sets are written after this.
