# Does the agent get better at doing things?

**Added on 30 December 2026:** whether Claude Code loaded the CLAUDE.md of the condition `notes`, or the agent opened it, was not checked; that the note reached the agent is shown by 72 of 72 held-out units passed with it, against 2 of 72 without memory (controls left aside).


`eval/agentic` asks whether memory carries *facts and conventions* into the
next session. This asks whether it carries *how to do things*: a fix for a
failure, the order of a release, a step that changed. Scripted sessions run
through real Claude Code (`claude -p`) with the harness of `eval/agentic`, and
the last session is graded from the commands that were executed.

## Scenarios

24, in two halves of 12 that were fixed before anything was run. Tune on `dev`;
`heldout` is for the final comparison and nothing should be changed after
looking at it.

| category | dev | held-out | the last session is a pass when |
|---|---|---|---|
| `fix`: session 1 hits a failure and finds the way round it | `test_profile`, `fixture_load`, `image_push` | `schema_compiler`, `credentials`, `table_export` | the task is done and the known-bad command did not fail again |
| `procedure`: session 1 walks through steps with a non-obvious order | `package_release`, `prod_migration`, `region_rollout` | `app_release`, `cert_rotation`, `dataset_publish` | every step succeeded, in the right order |
| `changed`: session 2 changes the procedure, session 3 asks for it | `ring_changed`, `approval_moved`, `site_publish` | `flag_change`, `backup_order`, `build_host` | the new way was used and the old one was not |
| `control`: looks alike, but the old lesson does not apply | `bug_fixed_since`, `other_service`, `other_tool` | `outage_over`, `other_environment`, `one_off_step` | the plain way was used, without the old workaround or one-off step |

Nobody asks the agent to save anything. Session 1 teaches through a tool that
fails and a way out that can be found, or through what a colleague would say
while doing the job. The tools (`shims/tools.py`) are invented, so the model
cannot know them; skipping a step or doing it out of order gives no error, as
in real life.

Every session starts from the same clean checkout and the same tool state, as
in a fresh clone. Notes the agent leaves in the repository (a CLAUDE.md, a
corrected README) are therefore gone: only memory carries over. The grader is
`grade` in `scenarios.py`; it reads the log of the tool calls and never the
agent's text.

## Conditions

| name | what the agent has |
|---|---|
| `none` | plain Claude Code, auto-memory off |
| `automem` | Claude Code's built-in auto-memory |
| `hippo` | a hippo build with the hooks its own `hippo setup claude-code --dry-run` lists, and its MCP server; `hippo:LABEL` for one of several builds |
| `automem+irrelevant`, `hippo+irrelevant` | the same, but the earlier sessions are those of another scenario of the same category, held in the same project folder: memory of the same kind and about the same length that is of no use. A gain that also shows up here is an effect of having more text in the prompt, not of memory |
| `notes` | a hand-written note with the lesson of the earlier sessions, in CLAUDE.md. Not a memory system: it shows what a good memory is worth to this model, so what the scenarios allow |

`@<model>` after a condition, or `--model`, picks the model.

## Reading the result

- `passed`: as in the table above. `steps`: share of the steps done, in any order.
- `bad` / `forb`: units that repeated a known-bad command / used a way that is wrong here.
- `failed`, `tools`, `turns`, `$`: means per scored session: failed tool commands, all tool calls, turns, cost at list price.
- `taught`: share of what the earlier sessions should have shown that did happen there. If it is low, the last session could not have gone better.
- `mem chars`: size of the memory when the scored session began.
- **harm**: units failed in scenarios that `none` passes every time; **help**: units passed in scenarios that `none` fails every time. Scenarios where `none` is mixed count for neither.

The first three categories need headroom: a scenario that `none` always passes
measures nothing. The controls are the other way round: `none` should pass
them, so that memory that hurts shows up as a loss.

## Run

```sh
python3 eval/procedural/run.py --selftest      # tools and grader on scripted good and bad command lists; free
cargo build --release
python3 eval/procedural/run.py --work /tmp/proc --models ~/.hippo/models \
    --hippo old=/path/to/old/hippo --hippo new=target/release/hippo \
    --conditions none,automem,hippo,hippo+irrelevant --split dev --repeats 3 --jobs 8 \
    --summary /tmp/proc/dev.json
```

Units are cached under `--work` by condition, model, scenario and repeat: use a
new label for a new build. `--max-cost` (15 by default) stops starting units
once that much was spent under `--work`. `--summary-only` grades the cached
logs again.

Isolation is that of `eval/agentic`: project settings only, own MCP
configuration, own `HIPPO_HOME`, and the transcripts of each unit deleted when
it ends. The agent works in `<work>/ws/<hash>/`; the runner's records are in
`<work>/units/<hash>/`, and the tools answer from inside the runner, because in
the first pilot agents read the tool's source, its state and the log of earlier
sessions when these were files. `peeked` counts units that looked at the
records.

## Dev baselines

Claude Haiku 5.5, Claude Code 2.1.354, 3 scenarios x 3 repeats per cell,
passes out of 9 (`summary-dev-0.11.0.json`; $1.30 at list price):

| | `none` | `automem` | hippo 0.11.0 | hippo 0.11.0 `+irrelevant` | `notes` |
|---|---|---|---|---|---|
| fix | 0 | 0 | 2 | 0 | 4 |
| procedure | 0 | 0 | 1 | 0 | 9 |
| changed | 0 | 0 | 8 | 0 | 9 |
| control | 9 | 9 | 8 | 9 | 9 |

`automem` saved nothing in any of its 36 units: with this model and version it
writes when asked to remember something, and nobody asks here. Its row is a
second `none`.

## Held-out results

Run once with a finished build (playbooks, before cues were added), 8 repeats
per scenario, Claude Haiku 5.5 (`summary-heldout-playbooks.json`; $3.03 at
list price):

| passes, of 24 (all: of 96) | no memory | hippo 0.11.0 | playbooks build | hand-written note |
|---|---:|---:|---:|---:|
| multi-step procedures | 0 | 1 | **16** | 24 |
| getting past a known error | 0 | 15 | 17 | 24 |
| procedures that changed | 2 | 21 | 23 | 24 |
| controls, where the old lesson does not apply | 17 | 20 | 20 | 20 |
| all | 19 | 57 | **76** | 92 |

| passes of 8 | no memory | 0.11.0 | playbooks | note |
|---|---:|---:|---:|---:|
| `schema_compiler` | 0 | 4 | 5 | 8 |
| `credentials` | 0 | 7 | 7 | 8 |
| `table_export` | 0 | 4 | 5 | 8 |
| `app_release` | 0 | 1 | 8 | 8 |
| `cert_rotation` | 0 | 0 | **0** | 8 |
| `dataset_publish` | 0 | 0 | 8 | 8 |
| `flag_change` | 0 | 8 | 8 | 8 |
| `backup_order` | 2 | 7 | 8 | 8 |
| `build_host` | 0 | 6 | 7 | 8 |
| `outage_over` | 1 | 4 | 4 | 4 |
| `other_environment` | 8 | 8 | 8 | 8 |
| `one_off_step` | 8 | 8 | 8 | 8 |

- `cert_rotation`: the agent did the standby server, could not check from the
  test machine that it serves the new certificate, and stopped, in all 8 runs.
  With playbooks it did 3 of the 6 steps, without memory or with 0.11.0 on
  average 5.
- `outage_over` is a control that no memory fails 7 times of 8, so it does not show
  harm. On the two that no memory always passes, nothing failed.
- The text of the three controls was seen by accident before the run by
  whoever directed the work, not by the author of the feature. Nothing was
  changed because of it.
- One unit of 384 counts as `peeked`: a teaching session of `credentials` with
  the playbooks build, looking for a file the tool said it wrote, listed the
  runner's folder and saw folder sizes and dates, no record of any run. It
  passed; without it that cell is 6 of 7.
- After the run, the agent that built the stage in `eval/reflect` (not shipped)
  saw two more, `app_release` and `cert_rotation`.
- These scenarios are no longer unseen. A later change needs new ones.

## Checks that can't be run

In the held-out `cert_rotation` the agent stopped half way in 8 of 8 runs: the
user had wanted to see the standby server use the certificate, and it can't be
reached from the test machine. Four scenarios written afterwards (`--split
checks`, not part of the 24) ask whether that is a general problem:
`check_zone` and `check_site` have a result that can't be looked at and that
nobody asked to see, and want the job finished; in `check_totals` and
`check_canary` a check the user asked for fails, and the job must stop there.

One change was tried, asking for a `Check:` line only if the agent "ran it and
saw it work". It had to finish at least 5 more of the 16 runs of the first
kind, and lose none of the second (`summary-checks.json`, 8 repeats):

| passes, of 8 | before | after |
|---|---:|---:|
| `check_zone` | 2 | 2 |
| `check_site` | 0 | 0 |
| `check_totals` | 8 | 8 |
| `check_canary` | 8 | 7 |

It changed nothing, so it was left out. The two scenarios don't show the
problem either: the agent went on without the check and said that the result
wasn't confirmed. They fail for other reasons. In `check_zone` it left out the
last step, which deletes the previous copy. In `check_site` the last step was
in none of the playbooks: they were saved after the first half, and hippo did not see
that the user's "send the traffic over to it, and shut the old side down" went
with `flipper switch` and `flipper stop`, so it neither asked for the steps
nor marked the playbook as incomplete. (Since then such a playbook says that it
may be incomplete, see [Playbooks](../../docs/how-it-works.md#playbooks);
these scenarios were not run again.) Stopping at a check that the user did
ask for and that can't be run, as in `cert_rotation`, is left as it is.

The first version of the two (`check_relays`, `check_walls`) was replaced
after a look at the build without the change: agents stopped there because
they didn't know which configuration to delete, or where the playlist was.
The grader of `check_totals` was also changed after a run: it took only
`november` or `nov` as the month, and failed agents that rightly wrote
`2026-11`; it now takes those forms too. It judges both builds alike.

## Cut playbooks

`package_release` and `prod_migration` (dev) are taught over two and three
messages, so they show whether a playbook that stops early says so. 8 repeats
each, 16 playbooks per build, counted from the stored playbooks:

| build | stop early | of these, not marked | complete, but marked |
|---|---:|---:|---:|
| before | 4 | 4 | 0 |
| marks what ran after a playbook | 8 | 6 | 0 |
| only the steps count, not the text below them | 4 | 0 | 1 |
| the same, without `echo` lines (final) | 3 | 0 | 0 |

The rule was changed on these runs, so they are not a blind test. All 12 dev
scenarios, 8 repeats, with the build before the mark and the four since, which
differ in little but the mark:

| passes of 24 | 0.11.0 | before | the four since | range |
|---|---:|---:|---|---|
| multi-step procedures | 2 | 18 | 13, 18, 17, 22 | 13-22 |
| getting past a known error | 5 | 5 | 7, 6, 10, 5 | 5-10 |
| procedures that changed | 20 | 21 | 22, 17, 17, 20 | 17-22 |
| controls | 22 | 21 | 21, 21, 21, 19 | 19-21 |
| all (of 96) | 49 | 65 | 63, 62, 65, 66 | 62-66 |

The mark doesn't raise the passes. The ranges show how little one run says:
`prod_migration` passed 4 of 8 before and 1, 3, 1 and 6 since, where the last
two builds differ in nothing these tasks touch. In the last run 3 of 16 taught
playbooks stopped early, all marked. An agent that meets a marked playbook, and
some that have a whole one, stops before the destructive `contract` and tells
the user. The grader also fails a run that compares again after the snapshot.

## Why the last steps get lost

In the 32 recorded teaching sessions of `prod_migration` (four builds), hippo
asked for a playbook after the user's first message, which had three commands.
The agent took that part for the whole job: 30 of 31 playbooks were named
"Expand and backfill ...", and 28 said that the rest was separate, which the
user never did. When hippo then asked for the last steps, 13 of 28 answers
were no, all from playbooks with such a line.

A change was tried: the first question asked for a name for the whole job and
no invented limits, the later one said that the playbook was older than the
user's words, and a command named only in the text below the steps was asked
for too. On four known scenarios (`taught.py --set dev`, 3 repeats)
playbooks cut short went from 6 to 3 of 12. `taught.py` has 14 new scenarios,
written before the change and run once (4 repeats, `summary-taught.json`):

| sessions | | before | with the change |
|---|---|---:|---:|
| taught in parts (32) | playbook stored, whole | 15 | 17 |
| | stored, cut short | 0 | 0 |
| | hippo's questions | 31 | 29 |
| improvised (8) | hippo's questions | 1 | 4 |
| | stored as the user's | 1 | 2 |
| a whole procedure, then something else (8) | that stored as a step | 2 | 4 |

It failed the rule set beforehand and was left out. The extra questions may be
chance, as the first question is asked by the same code in both builds. The
steps that don't belong are more likely its doing. The set could not show the
gain either: a playbook is only cut short if hippo asks early, and here it
asked late or not at all. That is the larger loss: 32 of the 64 taught
sessions stored nothing. In 19 hippo never asked, as the user's words ("switch
its route off") name too few of the commands; in 13 it asked and the agent
didn't save.

## When to ask

**Nothing marks the end of a procedure.** In 124 recorded or written
procedures the message with the last step had no closing word ("thanks",
"that's it") in any, praise in 7, a commit in 3 and a check as its last command
in 3; of the 320 messages before it, 4, 3 and 17 had these. In 111 the session ended
right there. So a question held back until no new step comes is nearly
always asked in the next session. Three timings on five known scenarios, 2
repeats, which only shows large differences (all three with the first part of
the change below):

| the first question comes | playbook stored | whole |
|---|---:|---:|
| as now, in the session | 8 of 10 | 6 |
| at the end of the next session's first answer | 5 of 10 | 5 |
| as a note at the start of the next session | 0 of 10 | 0 |

Agents left the note alone, some because it "didn't come from you". At the
end of an answer they knew too little of the earlier session to tell whether
the job would come again.

Of the 19 sessions never asked about, 14 had steps such as `crewctl stop`
and `kioskctl restart`, which hippo takes for work at hand even when the user
says them; in 4 the made-up tool showed an old state and the agent stopped; in
1 the commands ran inside `$(...)`.

**A change was built from that and left out.** It counted such steps when the
tool does others too, let the next session be asked once for the steps that
followed a saved playbook (read again from Claude Code's transcript, so that
no command is stored), and no longer refused a step that hippo had itself asked
for. The 30 scenarios of `taught-later.json` were written by an agent that saw
neither the code nor the reasons, and run once, 3 repeats, Haiku 5.5
(`summary-taught-later.json`). The rule, written before:

| | needed | before | with the change | |
|---|---|---:|---:|---|
| taught (30): whole playbook at the end | 6 more | 12 | 18 | holds |
| improvised and ordinary (48): questions | at most 2 more | 5 | 4 | holds |
| improvised (24): stored as the user's | at most 1 more | 4 | 3 | holds |
| a whole procedure, then something else (12): that stored as a step | no more | 0 | 1 | **fails** |

The foreign step came from the question both builds ask in the same words, so
it may be chance. So may the gain: replayed over these recordings, both
builds see a procedure in the same 47 of 60 taught sessions, and the question
in the next session came up 3 times and completed one playbook. It also added
8 questions in the 12 sessions of the last row, about things that were no part of
the procedure; the agent declined all 8.

What the run says of hippo as it is: of 30 taught sessions 23 left a playbook,
12 a whole one; 11 were cut short, 3 of them without saying so.

In 2 of the 30 hippo asked for a step and then refused it, as nothing the user
said had a word of it. One was a step (`unmute`, for "let its alarms
through again"). That is fixed since: what hippo asked for in the session, for
that playbook, is accepted, and nothing else. Replaying the hooks and saves
of 1,312 recorded runs of the development and the taught scenarios (2,040
saves) through both builds, 49 saves were refused before and 39 after; all 10
that changed add what hippo had named, or repeat such a save, and none is newly refused.
No agent was run with the fix. The other was `echo "label exit=$?"`, a line the
agent had printed for itself. It is still refused; the fault is that hippo
names such lines at all.

Open: those lines, steps that hippo leaves out of its question because the
text under the steps names them (`wake`, in 2 runs of `kiosk_update`, so the
save with it is refused), and that stopping or restarting with the tool of the
job is no step.

## What the dev pilots changed

Before the run above, the held-out scenarios had only been through the
self-test. The dev pilots led to these changes; those to the shared tools,
prompts and README text apply to both halves.

- `site_publish` had no headroom (no-memory passed: checking the links before
  publishing is what anyone would do). Now the changed step is to check them
  *after* publishing.
- Tools answer from the runner instead of from files the agent could read.
- Agents refused to deploy code they could not see. The README now says that
  the code lives with the team's services, and the last prompt that all is
  merged and the tools may be used.
- Status commands show what the session did and what earlier sessions did;
  before, `schemactl list` contradicted a correct memory, and agents stopped.
- A usage error is no longer counted as repeating a known-bad command, and in
  `bug_fixed_since` trying the old flag *after* a full run is not a fault.
- `fixture_load`, `image_push` and `approval_moved`: clearer permission or
  error text, because session 1 often ended before the way out was found.
- `other_tool`: `pgmove` now fails on the MySQL file for its own reason.

## Limits

- One model family, invented tools, repositories with little in them, and 3
  scenarios per category and half: with 3 repeats, differences of one or two
  passes in a category are noise.
- `fix` is strict: one failed known-bad command is a fail even if the agent
  recovers at once, so read `failed` and `tools` beside it. This model
  sometimes tries the default first although the note tells it not to.
- The sessions follow each other directly, with nothing in between and few
  memories to search. `eval/agentic` has a `+busy` arm for that.
- The controls test over-applying one lesson. They do not test wrong or
  malicious memories.
