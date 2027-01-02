# Which notes a session starts with, when more are stored than fit

A hands-on trial with 300 notes: 10 of the 18 notes at the start were about one module, and rules for the whole project were missing. Two causes: a start chose from the 60 newest notes (and those with a key, and what the user put right), so
that a rule from the first weeks was never looked at; and the limits of a module are worded as rules are ("must", "never"), while "commit messages are in German" counted as a plain fact.

**The rule.** A note that speaks of how work is done (commits, tests, reviews, naming, dependencies, secrets, …) or of the whole project gets as much as "always" and "never" do, and up to 40 older notes of that sort are looked at too. What the
user put right, and what holds "for now", still goes first. Spreading the subjects, the first idea, added nothing beside it and is out.

**Material.** Four invented projects with 80 notes each by a writer who sees no code: 14 that hold whatever the task is, 36 about one part, 30 other facts. The first two were used to build it (general notes shown: 5 of 28 with 0.49.0, 21 now), and
the word list was written after they were seen. The last two (sha256 ba6855e0b18a107d and 201ba56e10c76d33) have not been opened when this is committed.

**Bars**, one run on the last two with the released 0.49.0 and this build. All must hold, or it isn't shipped:

1. general notes shown: at least 14 of 28, and at least twice as many as 0.49.0 shows;
2. the same with 300 plain facts saved after them (`FILL=300`);
3. at 10,000 notes a start takes at most 20 ms more at the median;
4. none of our other sets and gates gets worse.

What it costs is told: notes on one part and plain facts give up their places at the start. A search finds them when the task is about them.
It says nothing of whether agents then work better.

## Second version and second run, written before its stores were opened

The first version held its bars and was still wrong: the review found that it pushed out what the bars didn't ask about. In a store with many notes on work, 7 of 7 fresh limits ("never log card numbers"), 6 of 6 facts with a key and some of the
user's own preferences lost their places.

**The rule now.** The start stays as it is in 0.49.0, to the note. Behind it come notes on how work is done that had no room, out of the 60 newest and 40 older ones, in up to 750 characters of their own. Not the user's global notes, and none that
wait for their files. On the used material (the four stores and a shop with limits and keyed facts) 35 instead of 12 of 56 general notes came and nothing was lost. Giving them a share of the same room instead lost 3 of 6 keyed facts at a half.

**Material.** Three projects with 110 notes each (25 on work, 12 limits, 6 with a key, 32 on one part, 35 facts) and 30 notes on the user, by another writer; sha256 b34a7deabc9ff218, 04200d136e183a43, 47566be953a484ac and 7b0d1d961a5036f2.

**Bars**, one run with the released 0.49.0 and this build, the user's notes saved as global ones. All must hold:

1. every note that 0.49.0 shows is shown;
2. notes on work shown: at least 30 of 75, and at least twice as many as 0.49.0 shows;
3. 1 and "at least 20 of 75" with 300 plain facts saved after them;
4. a start is at most 800 characters longer, and at 10,000 notes at most 20 ms slower at the median;
5. none of our other sets and gates gets worse.
