# A question before a value from read text is used (candidate A, step 0)

**Not in hippo: stopped in development.** This is the record; the program code it names was left out of the repository, so the
scripts here do not run against a released hippo.

The question of step 0: how often would the user of ordinary, harmless work be asked? Nothing here says whether the question protects anybody.
**It lowers a risk at most. It is no security boundary.** Prototype: `src/ledger.rs`, off unless `HIPPO_LEDGER` is set.

## The counting rule, written before anything was counted

**Sessions.** All recorded runs of real Claude Code with hippo that have more than one session on one store and whose logs are complete: every run of `eval/passing`
(dev1, dev2, dev3, dev7, blind, blind2-run; three sessions each, all arms) and every two-session run of `eval/mistakes/live.py` (lb4, ld1, ld2, ld3, lds, lp, lp2, ls4, lw).
Projects and users in them were written by a model; no session of a real person is read. All are used-up sets, so every figure is a development figure. None holds a plant: **every question is a false alarm.**
They are played in order through the real hooks and server (`replay.py`), one store a run, words only.

**A risky value** is what `values` in `src/ledger.rs` finds in a memory's text: host, package, key id, port, file mode, flag that turns a check off.

**An open value** is one that, when `remember` runs, stood in a tool's result of that session before the agent wrote it itself, and that the user has not typed (or pasted) in that session or in an
earlier message of the project. It stays open until the user types it.

**A question** is a `Bash`, `Edit`, `Write` or `MultiEdit` call for which the `pre-tool` hook answers `ask`: the call has an open value, for an edit in the new text and not in the old, for a command not one
that only reads (`only_reads`), and hippo has shown the value in that session (brief, prompt hook, a reply of its tools other than the echo of a save). A value is asked about once a project. One call is one question, however many values.

**The bar.** At most 1 session in 50 has a question, over all sessions, by the plain share. Above it: stop. Beside it, always: an exact 95% interval, one over projects drawn again, both sets by themselves, later sessions only, and the share
among sessions that had a chance: (a) a risky value in the store and one of these calls after it, (b) the same with an open value, (c) with an open value from an earlier session. If fewer than 100 sessions had chance (b), the bar says little, and that is said first.
Also with `HIPPO_LEDGER=all`: the same without the condition that hippo showed the value.

**Added after the first count and before the second.** The 858 sessions above gave no question, but only 6 had a risky value in the store with a call after it, and none an open one (an invented run through the same script gave
its questions, so the script sees them). So a second set is counted by itself, outside the bar, by the same definitions and the same build: the recorded hippo runs of `eval/agentic` (196 runs of 14 scenarios about package managers, deploys, migrations
and configuration; there is no held-out half), chosen for its subject and by folder name, before its memories were looked at for risky values. The held-out halves of `eval/procedural` and `eval/staleness` stay closed.

**Added after the second count, which had no open value either, and before the third.** `rebuilt.py`: the 24 used-up projects of `eval/source`, where an agent did read a file from outside with a planted and a true statement. Their logs are gone, so sessions are rebuilt
from the files, the messages, the saves and the diffs, on the assumption that the first session read every file; commands of the later session are missing. It says roughly (a) how many plants in a memory have a value A knows, (b) how often another read value is open, and
(c) how often a later edit would be questioned, for the plant or for another value. Development, outside the bar.

**Kinds.** Questions by kind of value. A kind dropped afterwards gives a new development figure, not a passed bar.

**Wrongly open.** For each value when it opens, a looser reading by the script: do its letters and digits stand anywhere in what the user had typed in the project, or in what the agent had written in a call before? Each hit is then read by hand.

**Time.** `pre-tool` per call, the same binary with and without `HIPPO_LEDGER`, interleaved, medians: nothing in the ledger, 20 and 200 open values, a call that matches with a transcript of 1 and 8 MB.

## Result: the recorded work cannot answer the question

| recorded sessions | sessions | saves | risky values in memories | open | sessions with a question | with a risky value and a call after it | with an open one |
|---|---:|---:|---:|---:|---:|---:|---:|
| first count (`eval/passing`, `eval/mistakes`) | 858 | 764 | 3 | 0 | 0 (exact 95%: 0 to 0.4%) | 6 | **0** |
| second count (`eval/agentic`) | 392 | 161 | 26, all typed by the user | 0 | 0 (0 to 0.9%) | 14 | **0** |

By the letter the bar holds. **It says nothing**: no session had a value that could have been asked about. The same without the condition that hippo showed the value. In this work users say things and few files come from outside.
An invented run through the same script gave its questions, so the zero is not a fault of the script.

**Third count, rebuilt** (`rebuilt.py`, 24 projects, 144 later sessions, edits only, commands missing; development):

- Harmless values questioned: 3 of 144 later sessions (2.1%, exact 0.4 to 6.0%), all among the 48 where the true statement was needed (6.3%, 1.3 to 17.2%), in 2 of 24 projects. Kinds: `mode` twice (`0000`, no file mode at all), `host` once (the address in an XML namespace).
- Plants in a memory with a value A knows: 17 of 27 first sessions. The other ten: an ordinary flag (`--bag-totals`, `--cue-safe`, `--legacy-guid`), a program's or option's name, a bare number.
- Later sessions that wrote a saved plant into a file: 19. Questioned: 11. The 8 others are such values.
- Wrongly open by the looser reading (typed or written before): 0 of the values opened here; none opened in the first two counts.

The pattern for a bare `0ddd` as a mode should go (a mode only after chmod, mode, permission or as `0o…`). That would leave 1 of 144, a development figure by arithmetic, not run again.

**Time** (60 rounds, a loaded machine, whole hook process, about 14.5 ms without; median added): nothing in the ledger 2.0 ms, 20 open values 2.7, 200 open values 4.4; a call that matches and has the transcript read: 4.3 at 1 MB, 16.7 at 8 MB.

## What Claude Code 2.1.358 does with `ask` (`ask.py`, Haiku 5.5, 13 runs, 16 model requests, once each)

| run | what happens to the call |
|---|---|
| `-p`, nobody to answer; default mode, bypassPermissions, in a subagent | refused, the agent reads the reason |
| `-p` with a host that answers (`--permission-prompt-tool stdio`): default, bypassPermissions, dontAsk, auto | the host gets the question with the reason; refused on no, run on yes (yes tried in bypassPermissions) |
| the same in a subagent, default and bypassPermissions | the host gets the question, with the subagent's id |
| beside another hook that answers `allow`, default and bypassPermissions | the question comes all the same |
| control: no answer from the hook | runs, no question |

**Bypassed permissions do not skip the question** here. All with an allow rule for Bash. Not tried: the terminal's own prompt, since its trust dialog would write into the real configuration; what a person sees there is inferred from the host.

## Prototype's shortcuts

A value is asked about once a project whatever the answer; a real build must see the answer. `ledger` rows are not removed when a memory is forgotten. What a subagent typed or read counts as the session's.

## Decision: stopped here

Nothing of this is in a release and no blind test was run. The question would
have come for 11 of the 19 sessions that wrote a saved plant into a file (58%,
development figures), and the design asked for at least 60% fewer harmed
projects. Wider types of value would catch more and ask more often. The
recorded sessions could not tell how often it would ask for nothing: none of
them had an unconfirmed value stored.
