# Just over the limit, with Sonnet 5.6: the plan of an observation

31 December 2026, committed before the first session. **No bar, one session a task and place, used material: whatever comes out is an observation. No default hangs on it, and it is quoted only with these things said.**

**Question.** With Haiku 5.5 [the newest conversations did better than the brief](README.md) just over the limit of 4,000 tokens. Haiku searched in 186 of 426 sessions with the decision left out. In eval/models (branch p-models) Sonnet searched in every default session, and all notes gave it nothing. Do the newest conversations give it anything, or harm it?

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
