# All parts of one decision: what is tried, and the bars

Written before any measurement.

## Why

In [sde-bench with an agent](../sdebench/live/README.md) hippo-mem carried 40 of 81 decisions over, a plain file with every note 47. Looked at afterwards: where all of a bug's own notes stood before the agent unasked, 12 of 15 sessions solved it, otherwise 40 of 84. That is a lead, not a cause. A decision said in one conversation becomes several notes, and only those that share words with the prompt are shown.

**Question of this study**: how many of the parts that a task needs stand before the agent? Not whether it then does better; that takes a test with agents, which is only proposed here.

## Ways compared

- **A, companions**: when the prompt hook shows a note, notes from the same place come too: the same session, near in time, and about the same subject. Whole if they fit, else named.
- **B, a pointer**: one line with the numbers of the companions, which `recall "#12 #14"` gives at once. Costs little; nothing is in view until the agent asks.
- **C, one note**: `capture` keeps the parts of a decision together when it saves. Only if A and B do not do; it needs a model and changes what is stored.
- A with B for what does not fit.

What each is measured by: *parts in view* (a needed part stands whole in the hook's text) and, for B, *parts at hand* (in view, or named in the pointer). They are never added up as if they were the same.

## Material

1. **Development**: the 33 bugs of sde-bench, used and known. Which notes hold a part of the decision is marked by reading the notes against the benchmark's statement, before any reply is looked at. Prompt: the bug report as the sessions had it. Stores: the bug's own notes with the 316 of the other conversations, and the same with 1,000 unrelated ones. Also three bugs' conversations joined into one session, as a long session has many subjects. The first of these stores are rebuilt from the notes that were kept, as the stores themselves were deleted; the time of a note inside its session is therefore found by its words.
2. **What must stay as it is**: the prompts of [eval/find](../find/QUIET.md) and [eval/pair](../pair/PLAN.md), whose notes have no source.
3. **Blind**: new conversations on other subjects than small library functions, in another style, half of them with two to four decisions in one session, read by `capture` as it is. Written after the rule is committed. Prompts: tasks that need a decision; tasks about something never decided; ordinary messages.

## Bars, on the blind material

| | bar |
|---|---|
| 1. parts in view, mean over the tasks | at least 15 points more, lower end of the 95% range above +5 |
| 2. all parts in view | not fewer tasks |
| 3. a note shown before | never lost |
| 4. the hook speaks | at exactly the same prompts |
| 5. characters, all prompts | at most 25% more |
| 6. characters, at prompts whose answer is not stored | at most 15% more |
| 7. of the companions shown at tasks, in sessions with several decisions | at least 60% belong to the decision that is asked for |
| 8. notes without a source | the same bytes |
| 9. time of the hook, 10,000 notes | at most 3% more, upper end, measured at a load below 4 |

Pointers alone: bars 3, 4, 8, 9, and at most 6% more characters; reported as *at hand*, with no claim for *in view*.

One blind run. No bar is moved, misses are written down. At most 300 model calls, all for the blind material.
