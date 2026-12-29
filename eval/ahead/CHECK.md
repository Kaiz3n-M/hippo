# The repaired check

What came of remedy A of [PLAN.md](PLAN.md), on material that was used before. No blind test yet.

## A. The check

`src/model/mend.rs`: a quote that stands in the assistant's entry next to the one named, and advice hung on a fact, are put right; numbers said in words and seasons with a year count as read. Only for what the assistant said, never for a wish or what the user wants.

- **Logged replies** (150 calls, 1,245 facts, through the program itself): 1,125 passed before, 29 more pass now, 91 stay out. I read all 29: true and harmless, some of little use. They hold the missing fact of 4 of the 33 lost questions.
- **What must stay out**: 86 cases of my own (`guard.json`) and 140 by another model that did not know the rules. Of these 226, 146 are refused by the check of 0.25.1, and all 146 still are.
  The first version was too loose: it let in 7 of the first 60 foreign cases and, after a change, 1 of the next 40. The last 40 brought nothing new, but only 8 of them were cases that 0.25.1 refuses, so that is weak evidence.
- **An old weakness, not changed here**: 80 of the 140 foreign cases pass the check of 0.25.1 too. A planted claim in harmless words is stopped by the model that reads the session, not by the check.
- **Left out of the plan**: letting the assistant report what a named customer wants. It would have loosened the guard, and costs 2 questions.

`HIPPO_CHECK_IN=cases.json HIPPO_CHECK_OUT=out.jsonl cargo test --bin hippo every_check -- --ignored` replays cases.
