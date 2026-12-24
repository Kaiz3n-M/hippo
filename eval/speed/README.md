# The same replies, sooner

A `recall` with other wordings (`also`) read each of up to five wordings by itself with three encoders, after the reranker was done. Question, 2026-12-23: how much of that is waiting, and can
it go without changing one reply?

**What changed**

1. *All wordings in one pass of each encoder.* The weights stay in the mapped file as bytes and are widened for each pass, which for a dozen tokens is most of the work. Five wordings now widen them once. Their
   vectors are averaged before memories are compared, so five wordings cost one scan.
2. *The encoders read while the reranker does.* Neither needs the other.
3. *The reranker reads four pairs per pass, the passes side by side*, instead of 32 pairs in one pass whose every step waits for the slowest core.
4. *Attention keeps up to 48 sums running instead of 16.* Same order of adding, same bits.
5. *On x86-64, FMA and AVX2 where the processor has them.* A binary for any x86-64 cannot assume FMA, and there each `mul_add` of attention, GELU and layer norm was a call into the C library for one number.

Stored vectors, model files and the database are untouched.

**Time** (M3 Pro, load 7 to 25 from other work, so the differences count more than the levels; 4 threads as in our other tests; calls by turns, one round):

| calls | store | 0.15.0 | now |
|---|---|---:|---:|
| 770 with `also` (2 to 4, mostly 4) | 1,080 memories | 145.5 ms | **83.9** |
| 386 without | 1,080 | 98.0 | 75.6 |
| 386 with | 80 | 126.2 | 71.2 |
| 96 with | 10,000 | 176.6 | 99.1 |
| 96 without | 10,000 | 182.1 | 120.1 |
| 194 with, 11 threads | 1,080 | 159.5 | 93.3 |

95th percentile of the first row: 186 → 110 ms. Resident memory there: 443 → 373 MB. Start of the server: 61 and 60 ms.

**The aim was 50 ms, and this is not it.** What is left is the reranker: `recall` has it read 60 memories, which alone takes 60 to 80 ms here. In a profile of a store of 10,000 it was 80% of the reply's time, and
the encoders finished within it. Fewer memories to rerank, or a smaller reranker, could change replies.

**The same replies** (`ab.py`, old = 0.15.0): calls that Haiku 5.5 wrote for set H, whole reply compared.

| calls | store | other replies |
|---|---|---:|
| 770 with `also` | 80 memories | 0 |
| 770 with `also` | 1,080 | 0 |
| the same 770 without `also` | 1,080 | 0 |
| 96, with and without | 10,000 | 0, 0 |

Also the same: what the prompt hook adds to 194 prompts, and `hippo bench eval/dev_dataset.json`. The numbers underneath are not bit for bit the same with Accelerate, whose product of a row depends in its last
bits on where the row lies: vectors differ by at most 2e-7, reranker scores by 1.4e-5 (2,400 pairs). An order can turn only where two scores are that close; none did.

The 10,000 are the 1,080 of one store, its fillers repeated with a number added and their vectors copied: right for time, not for quality.

**On x86-64: reasoned, not measured.** `mul_add` without FMA is a call per number. A C copy of the attention loop, built for x86-64 and run under Rosetta, took 152 µs with the calls and 9 µs with AVX2 and FMA, same bits.
That is a hint of the size, for one loop, on no real processor. The matrix products (`gemm`) choose their instructions themselves already. The new code path has only been compiled for ARM, with an ARM feature in its place; CI
compiles and tests the real one. Steps 1 to 3 hold everywhere, but how much they give on Linux and Windows is unknown.

**Tried and dropped.** Calling Accelerate directly instead of through candle: no less processor time beyond the noise. Preparing the question's own vectors before the encoders fill the thread pool: 0 to 3 ms.
