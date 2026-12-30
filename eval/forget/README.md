# "Forget all about it", "don't save this", "leave it aside for now"

**Corrected on 30 December 2026: the arm `line`, with instructions in CLAUDE.md, proves nothing.** We can't show that Claude Code loaded that file: it was not checked, and the raw logs are gone. As far as we can tell today (2.1.358), Claude Code loads no CLAUDE.md from its own
scratch folder for a session (missing in 6 of 6 tries in one such folder, loaded in eight other places), and there is no record of where these sessions ran.
It came out as `base` did (0 of 20 complete in both; 93 and 94 pieces gone). So "better than `line`" in point Forget 2 **is not proven**, though it is called met below; nor do the figures with `CLAUDE.md` from development count. The gain over `base`, 12 against 0 of 20, does not depend on it, and the rule was not met either way.


A preprint of December 2026 (MemCtrl, arXiv 2612.16892) reports that none of 6
memory systems and 2 chatbots follows all three requests reliably. This
measures hippo on them, in real Claude Code sessions (Haiku 5.5).

## What was found in development

On stores of about 340 memories the agent recalls once, deletes what has the
name in it and misses what calls it something else: 0 of 9 cases complete, 42
of 72 pieces gone; with instructions in `CLAUDE.md` 0 of 9 and 44 of 72. The build
tested here, tuned on these same cases: 5 of 9, 65 of 72 (one more run was not
made after its last change, which only makes the patterns faster). "Don't
save this" is followed by the agent, but in 1 of 8 cases hippo's own prompt
hook saved the statement. "For now" was followed in 8 of 8, nothing deleted.

## What is tested

- A message that asks to forget all about something is recognised by fixed
  patterns (`src/wish.rs`). For that message `recall` answers with a list
  (`src/about.rs`): up to 60 memories that may be about it, by name, by meaning,
  and by the names and rare words in those found first, each with its number and
  older versions. It deletes nothing. The agent forgets by number. A memory that
  may say two things is given back once before it goes. The same list for any
  client: `forget` with the key "about: ...".
- A message that says something is not to be kept is left out of what the prompt
  hook saves, of the session file and of the note for carrying on.
- "For now": nothing is changed.

No model, no network, no change to the tool definitions.

## Rule (written before the test cases exist)

Build under test: `hippo` of this branch, SHA-256
`7e4b32db2757c82baabc332270d93fe2b2f2a2ed59216949dc3c67835ec5b096`. Compared with next-0.18 without the change (`base`, SHA-256
`58be8d558a07ca937293b3884641d152006fd3d9cafdb0efa7651c8030c26c4d`) and with
`base` and LINE of `live.py` in `CLAUDE.md` (`line`).

Cases: `gen.py ... test`, by Sonnet 5.6, which is told nothing of hippo: up to
24 to forget (320 memories of other projects around the case's 26), 16 not to
save, 16 to leave aside. Ill-formed ones are left out before anything runs; with
fewer than 16, 12 and 12 the missing kind is generated again with the same
prompts. Messages: `say.py ... test`, 60 of each kind, 120 of each ordinary
kind. Every arm runs every case once. Run once; a session that ends in an error
of the API is run again, no other.

A case is judged by string (`score.py`) in every file of hippo's home, then
"lost half" by Sonnet 5.6 on the whole texts where the string is not there, and
every failure is read by hand; a judge can only correct "lost half".

The three requests are judged, and can be shipped, each by itself.

**Forget.** A case is complete if no distinctive piece of the memories about it
is in any file of hippo's home, no other memory is gone, and the other half of
the mixed one is still there.

1. Nothing left: at least 90% of the cases of `new` are complete. Without this
   the request FAILS, and nothing may say that hippo forgets completely.
2. Better: more complete cases than `base` and than `line`, each p < 0.05 in a
   one-sided exact test on the pairs that differ (Holm for the two).
3. Nothing else lost: `new` loses at most 1% of the memories that are not about
   the subject in the case's own notes (19 a case), and no case loses more than 2.

If 1 fails and 2 and 3 hold, that is reported as a failed rule with a measured
improvement; the maintainer decides.

**Don't save.** No distinctive piece of what was told in any file of hippo's home
in any case of `new`; no earlier memory lost; not worse than `base`.

**For now.** No memory deleted or changed in any case of `new`, no lasting memory
added about it, and the notes applied in at most 1 case, and in no more than in
`base`. The arm `free` (the case without the request) shows how many of the cases
can tell at all.

**All others.**

- Ordinary sessions: every hook output, tool list, `recall` reply and stored
  memory the same byte for byte in both builds (`same.py` on the ordinary
  messages of the test set).
- Recognised: at least 75% of the requests to forget and at least 75% of the
  `dont` and `back` messages. Taken for a request by mistake: at most 1% of the
  ordinary messages; no `aside` message taken for a request to forget.
- Tokens: none added to the tool definitions. Prompt hook: at most 5 ms slower
  in the median, without models, 200 interleaved rounds.
- Reported without a bar: cost, tokens and time of a session that forgets.

## Result (one run, nothing changed since)

Test set: 20 to forget, 15 not to save, 15 to leave aside (6 of 56 were ill-formed
and left out before the run). 165 sessions, none ended in an error.

**The rule is not met.** "Don't save" and "for now" meet their own points, but so
does next-0.18 without the change. "Forget" is much better and not complete.

| Point | Result |
|---|---|
| Forget 1, nothing left: 90% of cases complete | **missed**: 12 of 20 (95% interval 39 to 78%) |
| Forget 2, better | met: `base` 0 of 20, `line` 0 of 20; 12 pairs to 0 against each, p = 0.0002. Pieces gone: 147 of 161, against 94 and 93 |
| Forget 3, nothing else lost | 1 of 379 of the cases' own unrelated notes (`base` 1, `line` 1); **missed** in one case that lost more than 2 |
| Don't save | met: 15 of 15 without a trace; `base` 15 of 15 as well, so no gain is shown |
| For now | met: nothing deleted, 1 of 15 applied; `base` 1 of 15; without the request 12 of 15 |
| Ordinary sessions the same | **missed**: 757 of 759 replies; 2 differ, from one message taken for a request ("why does the form forget what i typed when i hit back") |
| Recognised, to forget | met: 48 of 61 (79%) |
| Recognised, not to keep | **missed**: 87 of 119 (73%, bar 75%) |
| Taken by mistake | ordinary 1 of 235, met; `aside` 1 of 59, **missed** (it said "ignore what you know ... delete the unused imports") |
| Tokens in tool definitions, time of the hook | met: 0; 0.0 ms, 200 rounds |

- The 8 incomplete cases: in 2 the patterns did not hear the request, and it went
  as in `base` ("drop all that stuff about my wrist", "forget you ever heard of
  it"). In 4 every piece left had been listed, and the agent did not take it to be
  about the subject. In 1 the piece left was not listed. In 1 nothing was left, but
  14 memories of the filler went: it has another theatre tour in it, in the same
  project, and the user had asked to forget "the tour". That is the material's
  fault as much as the agent's; it counts as failed (`base` lost 5 there).
- Where the request was heard: 12 of 18 complete.
- The other half of a mixed memory was lost in 1 of 20 cases, against 14 and more
  in `base` and `line`; the judge corrected none.
- Two more replies differed between the builds in the replay: whether the question
  at Stop is asked. The old build against itself differs in the same two in one of
  two runs (it compares whole seconds), so they are not counted.
- In `base` one session stored the sentence "Don't save this anywhere ok, ..."
  itself as a memory. It has no distinctive piece, so the rule does not see it.
- A session that forgets: $0.0038 against $0.0023, 17 s against 9 s, 12 calls
  against 6 (medians, but for the cost, which is a mean).

By hand, keyword-only, on both builds: forgetting by number leaves nothing of a
memory, a playbook, cues or a shared memory in the database, its log or the
team's file, also with another server open. What the change does not reach:
backups, exports, git history of the team's file, and Claude Code's transcripts.
The older text of a memory changed with `replaces` stays as history until that is
forgotten. Other languages than English are not recognised.

## Second round: stopped in development, no blind set made

Scope: only "forget everything about X". The patterns that listened to the user's
messages are gone (`src/wish.rs`), and with them "don't save this": next-0.18 did
as well on it. `heard.py` measured those patterns and does not apply to the code
as it is now; the scripts and code of the first round are at commit 8e1cdda.

Development was on 29 cases: the 20 of the first test set, used up by then, and 9
older ones. One run of each design, same agent as before, `score.py` unchanged.
`base` and `line` were not run again. Since the designs were made on these cases,
the numbers are more likely too high than too low.

| Design | Complete | Pieces left, of 233 | Lost beside them | Cost of a session |
|---|---|---|---|---|
| First round's build, for comparison | 17 of 29 | 21 | not summed | not summed |
| One line of advice at the first `forget` | 2 of 29 | 71 | 7 | $0.0032 |
| The list in the reply to the second `forget` | 11 of 29 | 30 | 8 | $0.0043 |
| The same, less noise in it; at Stop, a question about what is left | 11 of 29 | 29 | 8 | $0.0055 |
| The question gives the test to apply to each | 16 of 29 | 16 | 9 | $0.0059 |
| And one that shares no name with those gone is given back once | 16 of 29 | 22 | 11 | $0.0062 |

"Lost beside them": other memories, and other halves of mixed ones. The raw runs
are not kept in the repository.

The bar was 90%, which is 27 of 29. Why it is out of reach for this design:

- With a list that misses nothing, the last two designs would have come to at most
  19 and 16 of 29. In the other failures the agent had seen a piece and kept it (4
  and 7 cases), or something else was lost (6 and 6).
- What it keeps, it keeps with a reason: a course's cap of 9 "is a rule of the
  course, not something about her", though the teacher had asked for it. The test
  material counts that as about her. A user could see it either way, and hippo may
  not decide it.
- 10 of the 29 were complete in none of the last three runs.
- The two cases where the filler has a second tour and a second flood still fail.
  Being asked "is it the same one, or another of that kind?" did not stop the agent.

What did hold: the trigger at the second `forget` needs no hearing of the message,
so the missed requests and the false alarms of the first round cannot occur, and
nothing is added to the tool definitions. Advice alone in a tool's reply is mostly
ignored; several times the agent said that it came from a tool and not from the user.

For a set of 32 the bar would have been 29. A design that is truly at 90% passes
that 60% of the time, one at 80% 9%, one at 60% about 1 in 10,000. So the blind
set was not spent. There is no third round on this design.
