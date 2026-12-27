## The rule for the blind test, written before its material exists

**Material.** `gen.py WORK blind`: six other invented projects, the same briefs and counts, 1,000 new unrelated notes. Only counts are looked at before the run. **Builds:** *old* is 0.19.0 (12141c2), *new* this branch's commit of this rule, both built the same way here.
**Stores** as above, small and large, filled by the old build. Haiku 5.5 writes the call of each question once, for both. **Reading:** Haiku answers from the reply with the real definition and may call twice more, each build answering its own calls; one reading; all questions in the small store, the linked ones and those
nothing answers in the large one. Sonnet 5.6 marks the answers against the reference, without knowing the build. Ranges are 95% over questions (bootstrap, a question's two stores together where both are meant). Run once.

It ships only if all of this holds, *new* against *old*:

1. **Linked, all needed notes in the first reply:** more in each store, the lower end above 0 in each.
2. **Linked, right answers,** mean of the two stores: at least +4 points, the lower end above 0.
3. **One fact and near-duplicates, the needed note in the first reply:** at most 1.5 points fewer in the mean of the two stores. (For near-duplicates it is the one of the three that shares most of its words with question and answer.)
4. **One fact and near-duplicates, right answers,** small: at most 2 points fewer, the lower end above -6.
5. **Nothing stored, wrong answers,** mean of the two stores: at most 1.5 points more, the upper end at most +5.
6. **Linked, wrong answers,** mean of the two stores: not more.
7. **Tokens:** the first reply at most 2% longer in each store; all replies a question together at most 3% longer over all that is read.
8. **Time:** the median `recall`, both builds by turns, no build running: at most 15% more in a small store and in one of 10,000.
9. **10,000 notes** (two of the projects behind 9,750 others): linked, all in the first reply, more often; one fact at most one question fewer of about 45.
10. **Silence:** `hippo bench` on every set of the gates gives the same output as 0.19.0, and the prompt hook, which nobody asked, the same bytes on all blind questions (it has a deadline, so on a busy machine a build can differ from itself: a difference counts if it is there again when asked twice more).

A call cut off by sleep, network or a limit is repeated by the class that makes it, whatever it said. What fails stays out, and no bar is moved.
