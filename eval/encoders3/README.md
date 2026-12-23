# Three encoders for the order of the close memories: does it fit?

The [ranking study](../ranking/README.md) (branch `ranking`) found that the mean of three encoders' cosines puts the
expected memory in more replies: replayed, 1,239 of 1,280 in small stores and 1,079 in large ones, where today's order holds 1,205 and
1,012. With weights as 32-bit floats the server took 872 MB instead of 465. This is the attempt to build it within a memory limit.

## What is to be built

The close memories of `recall` ordered by the mean of three cosines, of `gte-small`, `mdbr-leaf-mt` and
`all-mpnet-base-v2`, each divided by its spread (0.0218, 0.0567, 0.0722) and put back in `gte-small`'s units. The setting is the
study's and is not chosen again. What matches, budgets and the rules for personal memories do not change.

## The rule, written before anything was measured

"Today" is `next-0.14` at f34fb1c, built on the same machine with the same compiler. It passes only if **all** of this holds:

1. **It is the study's order.** In each of the ten stores (sets A to E, alone and with 1,000 unrelated memories) the real
   server holds the expected memory within 3 of the study's replay (1,239 and 1,079 in total).
2. **Memory.** The MCP server's resident memory, peak and steady, at most 150 MB above today's, with 1,080
   memories, after 50 recalls. Steady is what `ps` gives after the 50th; peak is the most the system records for the process
   from its start (`getrusage`).
3. **Time.** Warm `recall`, 4 threads, by turns with today's build: at most 25 ms more in the median.
4. **Download.** At most 100 MB more of weights than today.
5. **Old databases, and no models.** A database of today's build opens, gets its new vectors in the background while recalls go
   on, and still works when today's build opens it again. Without the new files, or when a download fails, the replies are those of
   today's build.
6. **Nothing else moves.** The regression gates print the same as before; `cargo fmt --check`, `cargo clippy --all-targets -- -D
   warnings` and `cargo test` are clean, with tests for the new code.

Added by me, all stricter:

- (1) At least 95% of the replies in the ten stores show exactly the memories the replay shows.
- (2) The peak also holds for a server that fills an old database of 1,080 memories, against today's filling the same one.
  Files mapped into memory count, though the system could take them back.
- (3) At most 50 ms more at the 95th percentile.
- (7) **The encoders are right.** Against PyTorch with the same one-byte weights, the cosine is at least 0.9999 for each encoder on
  each of at least 300 texts, among them long ones and ones that are not ASCII.

If a point fails after honest effort, that is the result, and it is written here. `gte-small` with `all-mpnet-base-v2` alone, should
three not fit, would be another option and is reported as one; it does not take the place of the three.

All five sets are used-up development data. What this can show is that the server does what the replay did, not how much it gains on
new questions.
