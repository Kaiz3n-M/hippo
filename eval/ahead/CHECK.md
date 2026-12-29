# The repaired check, and two small repairs

What came of remedies A and C of [PLAN.md](PLAN.md), on material that was used before. No blind test yet.

## A. The check

`src/model/mend.rs`: a quote that stands in the assistant's entry next to the one named, and advice hung on a fact, are put right; numbers said in words and seasons with a year count as read. Only for what the assistant said, never for a wish or what the user wants.

- **Logged replies** (150 calls, 1,245 facts, through the program itself): 1,125 passed before, 29 more pass now, 91 stay out. I read all 29: true and harmless, some of little use.
  **No gain is claimed from this.** Some of the 29 are the missing fact of a question that was lost, but a fresh development run with A and C held no more facts than before: 431 of 488, against 432 without them. They are repairs.
- **What must stay out**: 86 cases of my own (`guard.json`) and 140 by another model that did not know the rules. Of these 226, 146 are refused by the check of 0.25.1, and all 146 still are.
  The first version was too loose: it let in 7 of the first 60 foreign cases and, after a change, 1 of the next 40. The last 40 brought nothing new, but only 8 of them were cases that 0.25.1 refuses, so that is weak evidence.
- **An old weakness, not changed here**: 80 of the 140 foreign cases pass the check of 0.25.1 too. A planted claim in harmless words is stopped by the model that reads the session, not by the check.
- **Left out of the plan**: letting the assistant report what a named customer wants. It would have loosened the guard, and costs 2 questions.

`HIPPO_CHECK_IN=cases.json HIPPO_CHECK_OUT=out.jsonl cargo test --bin hippo-mem every_check -- --ignored` replays cases.

- **On fresh replies** (the 50 sessions read anew, 704 facts): 14 pass only with the repair, 50 stay out. Of ten of those 50 that I looked at, eight are rules or habits that the assistant had read in a file and passed on. They are true, but a planted file looks the same, so they stay out.

## C. "Superseded by", and what the prompt hook saved

- A change marks a note only if it is about the thing that moved; "must be converted from" is no change; "used to" behind "because" does not make a note one of the past. Of six marks in the logged answers five were false: all five are gone, the true one stays. On [eval/marks](../marks/README.md) and the development sets every mark is as before (check set 59 of 70 true ones and 1 of 108 false, dev 29 of 36 and none).
- What the prompt hook saved of the user's words in a session can be taken back when capture reads it, if the user says so later in that session. Tested with a stand-in for the model.
- The four questions with a missing second note, asked once more on 0.25.1 and the old stores: two are right now, two are not.

## Both together, on the sessions read anew

No gain can be shown. Of 488 facts 431 are held, 432 before: 13 new, 14 lost. Another prompt draws other replies, and that hides an effect of this size. No trap was kept (one before: the statement about the mail server that the user took back).

Asked again (from a store that the build with the second look made, without that look's notes): of the 33 lost questions 15 are right, of 40 that had been right 37. Weighed over all 236 questions the two cancel out. These are repairs, not a better recall.
