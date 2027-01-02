# Three faults of the prompt hook that a trial found in 0.48.0

2 January 2027, written before anything was measured. An agent playing a daily user sent 25 prompts to a store of 237 notes: 16 brought the right note.

1. **A task is kept as an order for the session**: "write the release notes for this PR".
2. **A message that is saved brings no other note**: its own copy is the best match, and the margin cuts the rest.
3. **The old value is shown without its change**: "We switched transactional email from Postmark to Resend" was among the 20 reranked candidates, and was left out as not related to the question.

## Bars

**1, blind.** 160 messages by a writer who has not seen the rules (70 standing for a while, 90 for once). One run of 0.48.0 and the new rule, after the new rule is committed.
- a. Of what is kept, the part that is for once falls by at least a third.
- b. Of the 70, at most 4 fewer are kept than by 0.48.0.
- c. The labelled sets in the repository stay at 31 of 31, and 95% right.

**2 and 3, on what the repository has** (no blind set: both follow from reading the code, and the sets were used before).
- d. `hippo-mem bench` on all sets of the release check: no question loses its answer. Differences are listed and read one by one.
- e. For every question of `eval/updates` (dev and test), `eval/dataset.json`, `eval/dev_dataset.json`: each mark "superseded by" that is new in a reply is read. At least nine in ten are right, and none is wrong about another owner. Fewer than five new marks: said so, and it ships only if all are right.
- f. The prompt hook is not slower by more than 5 ms in the middle at 1,000 notes.
- g. The trial's own steps do what was expected.

If 1 fails its bars it is taken out, and 2 and 3 go without it; the same the other way round.

The 160 messages (sha256 78e23f4f2dce9ef5...) were written before the rule was committed, and not opened.
