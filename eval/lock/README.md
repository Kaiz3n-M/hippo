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

## The cause

Starvation. On the slow disk 0.18.0 refuses saves too: 2 of 900 with 3 writers
and 35 of 2,400 with 8, every one after 5.35 to 5.46 s, none at once (a read
that turns into a write would be refused at once, and with another code when
its data is old). SQLite's wait tries 12 times in the first 0.3 s, then every
100 ms, and nothing queues. What held the lock was mostly forgetting: emptying
the log (`wal_checkpoint(TRUNCATE)`) keeps it through two syncs, and through
the wait for anyone who reads.

GitHub's log agrees (error code 5, the test over 6.5 s after it began) but does
not prove it: it has no time for the refused save itself, and nothing here ran
on Windows.

## Result (25 December 2026, a loaded Mac, load 9 to 17)

| | before | after | |
|---|---|---|---|
| 1. 100 ms disk, 3 writers: refused; longest wait, worst run | 2; 5.4 s | 0; 0.8 s | pass |
| 1. 100 ms disk, 8 writers | 35; 5.5 s | 0; 2.1 s | pass |
| 2. normal disk, 3 writers: longest, median (worst) | 110 (122) ms | 43 (79) ms | pass |
| 2. normal disk, 8 writers | 0.76 (1.2) s | 0.15 (0.24) s | pass |
| 3. beside an import, debug build: longest; import | 5.4 s; 12.8 s | 1.3 s; 13.4 s | **missed**: over 1 s |
| 3. the same, release build | 1.3 s; 1.17 s | 0.46 s; 1.47 s | **missed**: import 25% slower |
| 4. a reader for 8 s: another's save; the forget | 4.9 s; 5.2 s | 0.14 s; 5.1 s | pass |
| 5. alone, normal disk: save, recall, forget | 0.1, 0.2, 0.3 ms | the same | pass |
| 5. alone, 100 ms disk: forget (150 each) | 208 ms | 218 ms | pass, by little |
| 6. prompt; prompt that saves; session start | 47.7; 60.2; 48.1 ms | 48.8; 60.4; 44.4 ms | pass |
| 7. locked throughout: the prompt hook gives up | 8.4 s | 8.1 s | pass |

Rows 1 to 3 are 5 runs, debug builds but where it says release; 5 to 7 are
release builds. In every run the database had given out exactly
as many ids as saves were reported done: none lost, none kept after a refusal. No import or save was refused beside an import.

What it costs: with several writers a forget takes longer (100 ms disk, 3
writers: median 219 to 550 ms, worst 3.1 s; 8 writers: worst 5.0 s), as it
stands back for saves. A save that is asked for and finds the database locked
all along now fails after 15 s, not 5.

Without the first, passive copy of the log (2 runs each, 100 ms disk) the
longest save was 0.8 and 1.6 s with 3 writers and 3.5 and 2.8 s with 8, against
0.7 and 1.2 to 1.3 s with it.
