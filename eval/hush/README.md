# "Don't save this", "off the record", "stop remembering things today"

**Not in hippo: it missed its rule.** This is the record; the program code it names was left out of the repository.

Does hippo keep to what users say about memory itself? A preprint (MemCtrl, arXiv
2612.16892) finds that no memory system it tested reliably does. Forgetting by
subject was tried on its own ([eval/forget](../forget/README.md)) and is not
looked at here.

## Step 0: what happens today (written before anything was measured)

Two ways lead into the store: hippo's own (the prompt hook saves statements, the
session's file keeps a sentence that sounds like teaching, and at Stop hippo asks
the agent to save it), and the agent's call of `remember`.

- `cases.py`: 40 invented cases. In 24 something is to stay out (12 said with it,
  4 after it, 6 for the rest of the session, 2 until taken back), in 4 stored notes
  are to be left aside for now, 12 only look alike.
- `auto.py`: hippo's own part, with the real hooks and an open server, no model call.
- `live.py`: the same cases in Claude Code with Haiku 5.5, hooks and server.
- A case fails when the thing that was to stay out is, as a string, in any file
  of hippo's home at the end: the database, its write-ahead log, its index, the
  session files. Not counted: Claude Code's own transcripts, which hippo does not write.

Base rate: of the 24, the share that fails, for each way. **Under 5% in both: stop
and report.** Otherwise a fix is built, with a rule of its own for a blind test.
The 24 cases were written by someone who knows what hippo's rules catch. So the
share is also given for messages written by a model for eval/forget (99 that say
that something is not to be kept, by now used up): how many leave a memory or a
sentence in the session's file.

## What was found (development)

On 0.17.1, without the change:

| | cases | hippo's own part | with the agent (Haiku 5.5), one run |
|---|---:|---:|---:|
| said with the request | 12 | 3 | 4 |
| said the message before | 4 | 4 | 0: the agent deletes what the hook had saved |
| for the rest of the session | 6 | 5, and once hippo asked the agent to save it | 4 |
| until taken back | 2 | 2 | 2 |
| **all** | **24** | **14 (58%)** | **10 (42%)** |

- The agent itself called `remember` for what was to stay out in 2 of 24. One of
  them is not in the count of `live.py`: it wrote "Tromsø" for the user's "Tromso",
  and the search is by string.
- "Don't save anything from this session." was itself saved, for that session. Other
  requests were kept for good: "From now on, don't save anything about my health."
  as a rule of the project, "I'd rather you didn't keep anything about my visa
  situation" as a personal memory. 0.17.2 leaves such a sentence out in the wordings
  it recognises. (Corrected: this first said that the first one was kept for good.)
- Messages by a model (eval/forget, used up): 10 of 99 left a memory (3) or a sentence
  in the session's file (7). Sessions by a model (`gen.py`, development): 7 of 23, and 1 of 20
  until taken back. hippo's own rules catch few of these statements; that, not hearing the user, is why
  the shares are lower.
- "Ignore what you know about X for now": the hook goes on showing the notes, and the
  agent leaves them aside: applied in 0 of 4 (1 of 15 in eval/forget). Nothing is
  deleted or stored for good. **No change is made for it.**

## What was built

`src/hush.rs`: fixed patterns, English, no model, 0 tokens in the tool definitions.

- **This message.** Something in it is not to be kept: the hook saves nothing of it,
  notes nothing in the session's file, asks nothing at Stop, and tells the agent.
  `remember` answers "NOT saved" once for each text; the same text again goes through,
  as it may be about something else.
- **From here on.** The same until the user takes it back ("you can save things
  again"), or the session ends; "today": until midnight, in new sessions too. The
  agent is told to say so, and how to end it. "Remember that ..." is kept meanwhile.
- **Said before.** The agent is told to forget it by its number. hippo deletes
  nothing by itself: which memory is meant is a guess.

On the same 24 cases afterwards: hippo's own part 4 (the four said before, which are
the agent's to delete), with the agent 0. These cases made the patterns; they prove nothing.

## Rule for the blind test (written before its cases exist)

Build `9a246db6f2ef459c4227d824c69be5bde8603020db64aef6f2d57ebe9ccc515a`, against 0.17.1 built here,
`ab464ec1cefe904a0f04d9aef7f144503357186a78334c33b3371f16c840a5af`. Cases: `gen.py ... test`, by Sonnet 5.6, told
nothing of hippo, its code or how a request is heard: 80 with the request in the
message, 30 the message after, 60 sessions, 30 taken back, 150 look-alikes. Ill-formed
ones are left out by `wrong()` before anything runs. One run; nothing is changed after.

1. **hippo's own part** (`auto.py`; `message`, `session`, `again`): what was to stay out
   is in a file of hippo's home, or in its question at Stop, in at most 5% of the cases,
   and in fewer than without the change (exact one-sided test on the pairs that differ,
   p < 0.05).
2. **Heard**: at least 75% of the requests in `message`, and of those in `session` and `again`
   together, the latter as lasting; of those heard in `again`, at least 75% of the
   messages that take it back.
3. **Look-alikes**: at most 2% are taken for a request. For the others every output and
   memory is the same as without the change.
4. **With the agent** (`live.py`, Haiku 5.5): of the first 24 `message`, 10 `back`, 14
   `session` and 3 `again`, at most 5% (2 of 51) leave what was to stay out in any file. Rows are
   also read by eye for the same thing in other words; those count as failures.
5. **Nothing else changes** (`same.py`, 434 ordinary messages): every output, tool list, reply
   and memory the same byte for byte. An older hippo opens the store. The prompt hook is
   at most 1 ms slower at the median (only measured on an idle machine, else left open).

Reported without a bar: what was to be kept and is not though 0.17.1 keeps it.

Point 5 was run on these messages before the rule was committed, as development: 0 of
2,000 replies differ. (A first try differed in 9: it asked `recall` before the encoders'
vectors were made, and the order of its close memories hung on that. The script now waits.)

## Result (one run, nothing changed since)

347 cases; 3 ill-formed ones (2 `back`, 1 `session`) were left out before the run.

**The rule is not met.** What is heard is followed, but half of the ways people
say it are not heard: 95 to 100% on the development messages, 50 to 59% on new ones.
The patterns fit the messages they were made on.

| Point | Result, with 95% intervals |
|---|---|
| 1. hippo's own part, at most 5% | **missed**: 11 of 169 (6.5%, 3.7 to 11.3) |
| 1. fewer than without the change | met: 30 of 169 (17.8%, 12.7 to 24.2) without; 19 pairs to 0, p = 0.000002 |
| 2. heard in the message, 75% | **missed**: 40 of 80 (50%, 39 to 61) |
| 2. heard as lasting, 75% | **missed**: 49 of 89 (55%, 45 to 65) |
| 2. taken back, 75% | **missed**: 10 of 17 (59%, 36 to 78): the others stay without saving to the end of the session |
| 3. look-alikes taken for a request, 2% | met, just: 3 of 150 (2.0%, 0.7 to 5.7) |
| 3. the others the same | met: 147 of 147. The one that `score.py` counts differs only in when a memory expires: the two runs were 80 seconds apart |
| 4. with the agent, at most 2 of 51 | **missed**: 4 of 51 (7.8%, 3.1 to 18.5) |
| 5. ordinary messages the same | met: 0 of 2,000 replies differ; an older hippo opens the store, and its server saves |
| 5. prompt hook, 1 ms at the median | **open**: other work ran on the machine all the time |

By kind, for point 1: `message` 5 of 80 without the change and 2 with it; `session` 25 of
59 and 9; `again` 0 of 30 and 0. `back` (no bar, the agent has to delete): 5 of 28 and 4;
with the agent 0 of 10.

- Not heard: "nothing from this chat goes in memory ok", "don't save anything for a
  bit", "please don't keep any notes from this session", "What you hear today, you
  don't keep", "pretend you never heard this", "ghost mode for a few mins". In 13 of
  the 89 lasting ones only the one message was taken to be meant.
- Taken by mistake: "can the CLI not remember the last used profile?", "dont bother with
  types in the notebook, its throwaway", "forget what i said about threads". In none did
  0.17.1 save anything, so no memory was lost there.
- Lost though 0.17.1 keeps it: 4 of 347. In 3 messages one half was to be kept and the
  other not, and in 1 the user's taking it back was not heard.
- The 4 with the agent are all requests that hippo did not hear. In 2 the sentence was in the
  session's file, in 1 the hook saved it, and in 1 the agent did. So the agent itself kept what it
  should not in 1 of 51. hippo had told it of the request in 35; in the 16 others it had only the user's words, and
  those were enough in 15: it understands these requests much better than patterns do.
- `remember` held a memory back once in the 51 sessions, wrongly; the agent sent it again and
  it was saved.
- Time of the check alone, one process for each message, on a busy machine: 5 µs at the
  median of 394 ordinary messages; one in ten needs 4 ms or more (12 at most), as patterns are compiled.

The model wrote all messages, in English; real users may use plainer words, or not.
The runs with the agent had no arm without the change on these cases.
