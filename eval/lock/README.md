# Several processes writing to one database

Question: why did a save fail with "database is locked" on GitHub's Windows
runner, and does the change stop that without making anything slower?

`src/contention.rs` runs real processes against one database, on a SQLite VFS
that sleeps in each sync ("disk of 100 ms": 50 to 150 ms per sync). Per round
a writer saves, recalls, and every sixth time forgets a memory, 60 rounds.

    LOCK_WRITERS=3 LOCK_SYNC_MS=100 cargo test --bin hippo contention::measure \
        -- --exact --ignored --nocapture

`LOCK_IMPORT=n` adds a process that imports n notes; `LOCK_PAUSE_MS` lets the
writers rest between rounds.

## Rule, written before the change was measured

Before is 0.18.0 with this harness, after is with the change, both with the
limit a hook has (5 s), builds interleaved. Median of 5 runs unless it says so.

1. Slow disk (100 ms), 3 and 8 writers: no save refused in any run, and the
   longest wait of a save (worst run) at most half of before.
2. Normal disk, 3 and 8 writers: no save refused, the longest wait not longer.
3. Beside an import of 8,000 notes, 3 writers with a rest of 20 ms: no save
   refused, the longest wait under 1 s; the import at most 10% slower.
4. A forget while another process reads for 8 s: another process's save waits
   under 1 s, and the forget still says it is done after at most 6 s.
5. Alone: the median save, forget and recall at most 5% or 0.2 ms slower
   (whichever is more), on both disks.
6. The prompt hook and the session-start hook: median at most 5% or 2 ms
   slower, 30 rounds each.
7. Locked throughout: a hook gives up no later than before (0.2 s allowed).
