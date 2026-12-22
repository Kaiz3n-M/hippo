# Aftermath: learning from what the user changed in the agent's code

The idea: the agent writes `.unwrap()`, the user changes it to `?` and says
nothing, and next time the agent knows. This is a study of public data, to
decide whether to build it. No hippo code and no model runs.

## What would justify building it

Written before anything was counted.

**Words.** *Agent commit*: carries an agent's own mark (a co-author line, a
"Generated with" line or an agent account). *Unmarked commit*: any other commit
that is not a merge or a bot's. It is probably a person's, but an agent whose
mark was turned off looks the same. *Work block*: agent commits by one author
with less than two hours between them, standing in for a session. *Correction*:
an unmarked commit, within 14 days, that changes or deletes lines an agent
commit added, after leaving out white space, formatting, moved lines, renames,
reverts of whole commits and large commits (over 10 files or 300 changed
lines), which are mostly later feature work.

**Build only if all four hold:**

1. **Often enough.** At least 1 *useful* correction per 10 work blocks. Useful
   means that a reader, from the diff alone, sees a lasting preference or
   project rule that would help in another session.
2. **Clear enough.** Of at least 100 corrections read at random, at least 30%
   are useful.
3. **It happens again.** After at least 20% of the useful corrections, a later
   agent commit in the same repository, within 60 days, does the same thing
   again. Only those can be saved by a memory.
4. **A rule can find them.** A rule without a model, chosen on one half of the
   repositories and tested on the other, picks useful corrections with at least
   80% precision (95% interval above 60%) and still finds at least 1 per 50
   work blocks.

If one clearly fails, don't build. If the interval of one straddles its bar and
the others pass, the answer is "not shown", which also means don't build. The
definitions may be repaired if they turn out to be broken; every repair is
listed below with its reason. The four bars do not move.
