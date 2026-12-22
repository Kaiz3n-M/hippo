# Value anchors: does hippo notice that a value changed?

"The API listens on port 8000" stays in memory after the config moved to 8081.
The idea: when a memory is saved, find the value it states in the project's
tracked config or code and keep the place (file, key, value); when that key
later holds another value, mark the memory with both. No model.

## The rule, written before anything was measured

Ship only if all of these hold, with the code frozen before step 1:

1. **Changed values are caught.** On a new set of memories written from old
   commits of at least 6 public repositories of different kinds (none used
   during development), by an agent that has not seen the detector, checked
   against later commits: at least 40% of the memories whose stated value
   changed are marked with the right file and new value, and the lower end of
   the 95% interval (Wilson) is at least 25%. At least 50 such memories.
2. **Almost no false marks.** On the same set, at most 1% of the memories
   that are still true at every later commit get a mark at any of them (at
   least 150 such memories), and at least 95% of all marks are right.
3. **Nothing new on the existing sets.** Not one valid memory of
   `eval/staleness` (90 development, 93 held-out) gets a mark it did not have.
4. **The held-out half of `eval/staleness`** is run once, after 1 and 2.
   Whatever comes out is reported. It must gain at least 2 of its 11
   changed values; with fewer, the feature stays out.
5. **Speed**, release build, medians: saving a memory that states a value
   costs at most 10 ms more in an ordinary repository and 50 ms more in one
   with 25,000 tracked files or more; a hook or recall that shows three
   anchored memories costs at most 2 ms more. A mark's first showing may run
   git (at most 30 ms).
6. The 8 search-quality gates give the same output as before.

If one fails, the feature is left out and recorded under "Tried, measured,
not shipped".

The 12 repositories of the blind sets were split before their facts were
written: `gotify_server`, `spring-petclinic_spring-petclinic-microservices`
and `koel_koel` are for a look at how the detector does on facts it was not
built with, and may be learnt from; the other nine are the test of step 1 and
2, opened once.

The test file (nine repositories, 360 memories) was hashed before the detector
ran on it: sha256 `dca8ccf76b8f16dfcb746053008b63c7649b4ecb1105527c4233e0735be4ddd1`.
The code it is run with is the commit that adds this line.
