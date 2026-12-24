# Cues that the encoders read

Three small encoders order what is only close to a question. They read a memory's key and text, but not its `cues`: the other wordings that the agent writes when it saves. [eval/reach](../reach/README.md) found that in stores of 1,000
the missing memories are nearly all lost to reworded questions, and that cues in the vector looked promising. Two changes are tested here, each by itself:

- **Lead 1, cues:** a memory with cues is read as "text (cue; cue)", in one vector.
- **Lead 2, the slip:** matches past the third are to give way to closer memories, and did not when none of them was among the encoders' 20 nearest.

## Do agents write cues?

Counted in the recorded sessions of our own evals, `remember` calls with cues, by the version of the tool's definition that says "Always add cues":

| sessions | calls | with cues |
|---|---:|---:|
| real coding sessions, Haiku 5.5 (passing, mistakes, laststeps) | 357 | 319 (89%), 3.4 each |
| the same, Sonnet 5.6 | 10 | 10 |
| one save a session (eval/cues.py) | 1,269 | 1,226 (97%), 3.0 each |

They are what one would hope for: "which python version does the tower laptop have", "midnight cutoff for daily highs". Other clients and models were not seen, and imported notes have none. In the tests here one note in ten has none.

## On development data

Sets G and H, the worlds of eval/reach, and eval/several: all used up. Cues by Haiku 5.5 from `remember`'s definition, twenty notes at a time, no question shown. Replayed in Python from vectors that hippo's own encoders made. Right memory in the
reply, of 1,097 questions with one memory; all of them, of 190 with several:

| | with 1,000 more | several | alone | several |
|---|---:|---:|---:|---:|
| 0.17 as it was | 1043 | 156 | 1086 | 168 |
| the slip mended | 1046 | 155 | 1086 | 168 |
| **text and cues in one vector** | **1065** | **167** | **1091** | **174** |
| the better of the text's and the cues' vector | 1059 | 160 | 1092 | 175 |
| the mean of the two | 1065 | 163 | 1089 | 174 |
| the cues' vector alone | 1056 | 161 | 1090 | 173 |
| one vector, the slip mended | 1067 | 167 | 1091 | 175 |

- **One vector** is as good as any, and the cheapest: one text to read, one vector to keep.
- **Memories without cues** lose a little beside those that have them: when only the right one had none, 1032 where 1046 were found before. Taking 0.004 off the cosine of a memory with cues, a fifth of its spread, gives that back (1050) and costs
  nothing elsewhere.
- **Cues made without a model do nothing** for those that have none (all without cues in the vector, slip mended, 1046): the six rarest words of the text once more 1048, the best of its sentences 1040, the mean of that and the whole 1048. Not built.

**Real servers**, the worlds of eval/reach with one note in ten without cues, 0.17 as it was and with the cues read: one memory 442, 451 of 457 with 1,000 more and 455, 456 alone; several 58, 57 and 65, 65 of 70. Without any cues every
reply is the same. The slip mended changed nothing that is counted here.

**What `remember` finds.** It names an older note that a new one may replace, with the help of the same encoders. Of 40 corrections of eval/correct, their notes saved with cues among 1,095 others, both builds name the right one in 36.

## The rule for the blind test, written before its worlds exist

`blind.py`. **Worlds:** Sonnet 5.6 writes fourteen projects of 60 notes, one user of 50 and the questions, told nothing of a memory tool or of cues; Haiku 5.5 writes 1,000 unrelated notes. Haiku writes the cues of every note, twenty at a time, from
`remember`'s own definition, and sees no question; one note in ten, by the hash of its text, is saved without. Haiku writes the call of each question from `recall`'s own definition, once, the same for every build. Seven plain questions of each
project are also asked in another's store. Stores: "small" (a project and the user) and "large" (1,000 more), written by the old build and then opened by each, as after an update. Reader: Haiku with the real definition, the call and the
reply, one reading; answers labelled by eval/closest's judges, none by hand. Replies that are the same for all builds are not read and count as no difference.

**Builds:** *old* = next-0.17 as it was; *cue* = old and lead 1; *slip* = old and lead 2; *both*.

**Size.** On development data 2.7% of the questions with one memory were gained in the large store and 0.7% lost: 2 points. A sign test sees that at p < 0.05 in 71% of samples of 600 questions, 84% of 800, 93% of 1,000 (4,000 draws each). So
1,000 questions with one memory are asked for: 55 reworded and 15 plain a project, 57 about the user.

**Lead 1 ships only if all of this holds, *cue* against *old*:**

1. **Large, one memory:** the right memory in the reply more often, at least +1 point, sign test p < 0.05.
2. **Large, right answers**, all answerable questions: not fewer, and the lower end of the 95% range above -2 points.
3. **Small:** the right memory (one memory) at most 0.5 points less often; right answers at most 1 point fewer, lower end above -3.
4. **Several memories:** all of them in the reply at most 2 points less often in either store.
5. **Wrong answers:** unanswerable questions at most 1 point more in each store, upper end at most +3; answerable ones at most 1 point more in each.
6. **Notes without cues** beside others that have them: in the large store the right one missing in at most two questions more.
7. **Tokens:** the mean reply at most 3% longer in each store. **Time:** the median `recall` at most 10 ms more, the median `remember` at most 5 ms more.
8. **Stores in which no note has cues:** every reply the same to the byte, in both sizes.
9. **Update:** `recall` answers while the vectors of an old store are made, its median then at most 1.5 times the usual; 0.16.0 opens the store afterwards and gives the replies it gave before.

**Lead 2 mends a slip.** Its gain on development data was 3 of 1,097, for which a test like this would need several thousand questions, so none is asked for: it ships if, *slip* against *old*, the right memory is in the reply at least as often in both
stores, several memories lose at most 2 points, right answers at most 1 point, wrong ones gain at most 1 point, and replies are at most 3% longer.

If both hold, *both* must pass lead 1's points 1 to 7 as well, for what ships is the two together. Run once. What fails stays out and the rule is not changed.

**Frozen** 24 December 2026, before cues or calls were written or a question looked at. Only counts were seen: 890 notes, 1,000 unrelated ones, 1,024 questions with one memory, 126 with several, 426 that nothing stored answers. SHA-256: worlds as written
`3669eb6c7209222bc8ad23c3e53e551c5433ce1fe1b172be60f5b3c42274f708`; old `c8581b6844c46cb40ce5e2662e7c617e31dadb64a53dd5e989a9b7ef06a1090e`, slip `0a13c3a7964738842e27b3ebeb63a2e5c110cba15a9b91b3e89c06778b7a4a02`, cue
`ed698b46d6791d190558744a59c16317523ff64401c53e1769bd4dbb03d83e23`, both `083adc05e0fc06612935752b81c6bb7d06a9cf89e450939ee6962c54c411a220`. The script changed after the rule's commit in one thing: the first five questions of a store are asked again at
the end, because the encoders load while a server already answers and the very first reply was another order's.

## Result: both hold

Run once on 24 December 2026. 1,024 questions with one memory, 126 with several, 426 that nothing stored answers; 1,698 of 1,890 notes with cues, 2.8 each. Points with 95% ranges, sign tests. 6,309 replies read; 120 of 3,152 questions had the same reply from
all builds.

| *cue* against *old* | large (1,000 more) | small |
|---|---|---|
| 1, 3. right memory in the reply, one memory | 976 → 994, **+1.8 (+0.9 to +2.7), +20 -2, p = 0.0001**, holds | 1017 → 1019, holds |
| 2, 3. right answers, of 1,150 | 956 → 980, +2.1 (+0.0 to +4.2), p = 0.06, holds | 1042 → 1036, -0.5 (-2.2 to +1.2), holds |
| 4. several memories, all in the reply, of 126 | 108 → 113, holds | 120 → 119, -0.8, holds |
| 5. wrong, unanswerable, of 426 | 7 → 2, holds | 1 → 2, +0.2 (-0.5 to +1.2), holds |
| 5. wrong, answerable, of 1,150 | 30 → 32, +0.2, holds | 14 → 25, **+0.96 (+0.1 to +1.8), holds by a hair** |
| 6. notes without cues, right one in the reply, of 118 | 112 → 112, holds | 117 → 117 |
| 7. tokens a reply | 353.0 → 352.7, holds | 272.2 → 272.4, holds |
| 7. median `recall`, 200 calls by turns | 149.5 → 152.3 ms, holds | 125.8 → 128.3 ms, holds |
| 8. stores without cues, other replies | 0 of 1,576, holds | 0 of 1,576, holds |

7 and 9, measured with the build of both (`upgrade.py`; an M3 Pro, load 8 to 14 from other work):

| memories | background after the update | database | `recall` before, meanwhile | `remember` before, after |
|---:|---:|---:|---:|---:|
| 1,000 | 55 s | 4.2 → 7.9 MB | 152, 162 ms | 1.1, 1.1 ms |
| 10,000 | 522 s | 41.6 → 78.7 MB | 150, 162 ms | 2.5, 2.6 ms |

A build of next-0.16 opened such a store of 1,000 afterwards and gave 40 of 40 replies as before the update. Holds.

| *slip* against *old* | large | small |
|---|---|---|
| right memory in the reply, one memory | 976 → 978, +2 -0 | 1017 → 1018, +1 -0 |
| several memories | 108 → 108 | 120 → 120 |
| right answers | 956 → 959 | 1042 → 1043 |
| wrong, answerable; unanswerable | 30 → 30; 7 → 8 | 14 → 14; 1 → 1 |
| tokens | 353.0 → 352.8 | 272.2 → 272.0 |

Lead 2 holds: no gain is shown, and no loss. *Both* passes lead 1's points too: large 995 (+1.9, p = 0.00007), right answers 984 (+2.4, +0.3 to +4.5), several 113, wrong 31 and 2; small 1019, right answers 1038 (-0.3, -2.0 to +1.4), several 119, wrong 23
(+0.8) and 2; notes without cues 112; tokens 352.3 and 272.2; time 152.9 and 124.8 ms.

**The eleven more wrong answers in the small store.** All 20 new ones were looked at afterwards; no label was changed. In 19 the right memory is in the same place of both replies. Nearly all give the right answer and add a true fact of another stored note, which the judge,
who is shown only the start of a reply, takes for invented. So it looks like noise of the judge; that is a reading after the fact, not a result.

**What cues are worth at all**, seen by the way: with 1,000 more, the right memory in 953 replies without any cues, 976 when the search and the reranker read them, 994 when the encoders do too.

**Not checked:** cues of other clients and models (only Haiku's were tested, written for twenty notes at a time from their text, not out of a conversation); other readers than Haiku; labels by hand; stores above 1,000 for the gain; languages other than English; the
database shared at the same time by an old and a new server. Notes saved by the new build with cues have no vector of the text alone, so an older hippo that opens the store makes those first, in the background, and until then orders by its reranker.

## Recheck of the small store's wrong answers: the rule, written before it is run

What would ship, *both*, gave 23 wrong answers where *old* gave 14 of 1,150 (+0.8, -0.1 to +1.7), and that the judge erred was only said after looking. Its prompt shows the first 450 characters of a reply, which has
1,090 on average, so it can take a true fact for an invented one. `recheck.py`: the same worlds, cues and calls; the small stores made and asked again by next-0.17 as it was and by the merged build; each of the two replies to an answerable question
read twice anew by Haiku where they differ; the same judges and labels, but shown the whole reply, the whole expected facts and the whole answer.

Lead 1 stays only if, in the mean of the two readings over all 1,150 questions, wrong answers are at most **+0.5 points** and the lower end of the 95% range is at or below 0, and right answers are at most **1 point fewer**. Otherwise it is taken out of 0.17, whatever the
blind test said. Run once. If over 2% of the replies are not among those of the blind test, nothing is read and the reason is looked for.

### Result: lead 1 stays

Run once on 24 December 2026, by build 14d2a05. 2 of the 2,228 replies were not among those of the blind test (0.1%); the replies of 1,114 of 1,150 questions differ, if only in their order. 4,456 answers, no label missing.

| small store, mean of two readings, of 1,150 | *old* | *both* | |
|---|---:|---:|---|
| wrong | 10.0 | 7.5 | -0.22 points (-0.70 to +0.27), holds |
| right | 1019.0 | 1023.0 | +0.35 points (-1.03 to +1.70), holds |

So the blind test's 14 → 23 does not come back when the judge sees the whole reply. The right answers are fewer in both builds than in the blind test (1,042 and 1,038): these are other readings and another view for the judge, so
only the two builds can be compared, not the two tests. The large store was not judged again this way.
