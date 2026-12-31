# Just over the limit, with Sonnet 5.6: the plan of an observation

31 December 2026, committed before the first session. **No bar, one session a task and place, used material: whatever comes out is an observation. No default hangs on it, and it is quoted only with these things said.**

**Question.** With Haiku 5.5 [the newest conversations did better than the brief](README.md) just over the limit of 4,000 tokens. Haiku searched in 186 of 426 sessions with the decision left out. In eval/models ([PLAN](../../models/PLAN.md)) Sonnet searched in every default session, and all notes gave it nothing. Do the newest conversations give it anything, or harm it?

- **Arms, build, stores, fence and checks** are those of [PLAN.md](PLAN.md): a the brief, b the newest conversations, `HIPPO_NEWEST_NOTES=1`, the program of [arms.json](arms.json).
- **Tasks:** 36 of the 71, those of the lowest sha256 of "project/task", as in eval/models.
- **Sessions:** each task with its decision left out and with it in view, both arms, once: 144. At the $0.076 a session of eval/models about $11.
- **Model:** `claude-sonnet-5-6`, the same settings else. At most three at once; it waits at 70% of the five hours and stops at 80% of the week. A broken session is run once more.
- The log tells only that a session is done. Nobody looks at a result before the last one.

**What is told:** right, parts in view before and after a search, sessions that searched, cost; b minus a with the range of 10,000 draws of the projects; beside it Haiku's first session of the same tasks.

**How it is read.** With 36 pairs a difference under some 15 points is noise.

- b level with a in both places: with Sonnet the newest conversations are only a price, and the docs say so.
- b lower by 15 points or more where the decision is left out: a warning for those who use Sonnet, and the option's text says it.
- b higher by 15 points or more in view: the gain is not Haiku's alone; to be tested on new projects before anything else is said.

## Result

31 December 2026, one run after the commit of this plan (cfb8ecc). 144 sessions, none broken, 33 minutes. **$15.36 at list price, not the $11 estimated:** a session cost $0.107, not $0.076. Nobody looked at a result before the last one. Every session: [results-sonnet.json](results-sonnet.json).

| 36 tasks each | the brief (a) | the newest (b) | b minus a, points (95%) | Haiku 5.5, its first session of the same tasks |
|---|---:|---:|---|---|
| decision left out: right | 25 | 26 | +2.8 (-6.1 to +12.1) | 7 and 8, +2.8 (-5.7 to +12.1) |
| decision in view: right | 23 | 27 | +11.1 (+2.7 to +21.6) | 8 and 18, +27.8 (+14.7 to +41.7) |
| sessions that searched, left out / in view | 36 / 36 | 36 / 36 | | 15 / 6 and 16 / 10 |
| parts in view by the hooks, left out / in view | 56% / 64% | 56% / 100% | | 56% / 67% and 58% / 100% |
| and with the search | 100% / 100% | 99% / 100% | | 73% / 71% and 77% / 100% |
| cost a session, left out / in view | $0.102 / $0.098 | $0.117 / $0.109 | +14% / +11% | |

**Read by the rules above:**

- Left out: level. No harm seen, no gain.
- In view: +11.1 is under the 15 points that were set for saying more, so it counts as noise, though the range of the projects lies above 0. It is not evidence of a gain with Sonnet, and not of none.
- Sonnet searched in every session and so had nearly every part in both arms. If there is a gain in view, it is not that notes were missing.
- For Sonnet the option is mostly a price: 11 to 14% more a session. The docs say so.
