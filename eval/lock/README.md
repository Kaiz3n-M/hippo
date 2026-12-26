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

# Second round

The first round missed rule 3. Its pause of 20 ms between the parts of an
import is what made the import slower.

Tried on release builds, a loaded Mac (load 11 to 50), 8,000 notes; median of 5
runs (4 on the slow disk), longest save also of the worst run:

| | import alone | import, 3 writers | longest save | 100 ms disk: import alone, 3 writers | longest save |
|---|---|---|---|---|---|
| 0.18.0 | 1.18 s | 1.81 s | 1.14 (2.59) s | 1.04, 4.24 s | 1.82 (2.38) s |
| a. no pause | 1.00 s | 1.63 s | 0.30 (0.97) s | 1.01, 2.25 s | 0.57 (0.67) s |
| b. 20 ms, only if somebody waits (told by a file they touch) | 0.98 s | 1.46 s | 0.37 (0.86) s | 0.98, 2.06 s | 0.49 (0.61) s |
| b. the same, 10 ms and waits of 8 ms | 0.99 s | 1.70 s | 0.32 (0.60) s | | |
| c. 10 ms always, waits of 8 ms | 1.09 s | 1.43 s | 0.51 (0.58) s | | |
| first round, 20 ms always | 1.24 s | 1.45 s | 0.54 (0.82) s | | |

Chosen: a, the simplest; the others differ from it by less than the runs differ
among themselves.

## Rule for the second round, written before the counted run

Final build against 0.18.0 with the harness, release, interleaved, one run of
the whole table, nothing left out.

3a. An import of 8,000 notes, alone, beside 1 and beside 3 writers (rest of 20
    ms), on the normal disk (100 rounds) and the 100 ms disk (40 rounds), 7
    times each: no save refused; the longest save of all runs at most 1 s; the
    median import at most 10% longer than 0.18.0's in each of the six cases.
8. A deletion while another program reads (it lets go only afterwards), by the
   command, the tool, both ways of the page, and `forget --about`: the reply
   says that the text is still on disk, it is, and once the reader lets go it is
   gone from memory.db and memory.db-wal without anyone asking. The reply to
   any other deletion is what it was. (tests/forget.rs, src/about.rs)
1, 2, 4 to 7 as in the first round.

## Result of the second round (25 December 2026, load 12 to 20)

3a, 7 runs each, median (longest save: the worst of all 7):

| | import, 0.18.0 | import, after | | longest save, 0.18.0 | after | |
|---|---|---|---|---|---|---|
| alone | 0.82 s | 0.81 s | pass | | | |
| alone, 100 ms disk | 1.00 s | 1.00 s | pass | | | |
| 1 writer | 0.87 s | 0.91 s | pass (+4%) | 0.98 s | 0.20 s | pass |
| 1 writer, 100 ms disk | 2.29 s | 1.69 s | pass | 0.43 s | 0.19 s | pass |
| 3 writers | 1.42 s | 1.58 s | **missed** (+12%) | 1.78 s | 0.57 s | pass |
| 3 writers, 100 ms disk | 3.46 s | 2.61 s | pass | 3.23 s | 1.10 s | **missed** |

No save was refused. So 3a is missed too, by little and in two of the cases.
The slower import beside 3 writers is no accident: it was slower in all 7 pairs
of runs. The writers get in where they used to wait, and the import waits for
them; all of it together was done sooner (4.3 against 4.7 s). What saves an
import is again exactly 0.18.0's code, so there is no part left to take out but
the new waiting itself.

8: passed. The four tests fail on 0.18.0, which says "forgot" and no more. The
page was also clicked through in a headless browser, both ways.

The others again, release builds, 0.18.0 against the final build:

| | 0.18.0 | after | |
|---|---|---|---|
| 1. 100 ms disk, 3 writers: refused; longest save, worst run | 5; 5.4 s | 0; 0.86 s | pass |
| 1. 100 ms disk, 8 writers | 53; 5.4 s | 0; 2.7 s | pass, by little |
| 2. normal disk, 3 and 8 writers: longest save, worst run | 42; 365 ms | 37; 64 ms | pass |
| 4. a reader for 8 s: another's save; the forget | 5.0; 5.4 s | 0.11; 5.1 s | pass |
| 5. alone: save, recall, forget | 0.1, 0.2, 0.4 ms | 0.1, 0.2, 0.6 ms | pass; the forget at the limit |
| 5. alone, 100 ms disk: forget | 209 ms | 207 ms | pass |
| 6. prompt; prompt that saves, 30 rounds | 23.8; 26.9 ms | 22.5; 25.3 ms | pass |
| 6. session start, 30 rounds | 18.0 ms | 20.2 ms | **missed** by 0.2 ms |
| 6. all three again, 120 rounds, load 4 | 22.7; 25.3; 19.5 ms | 22.7; 25.5; 19.4 ms | no difference |
| 7. locked throughout: the prompt hook gives up | 8.7 s | 8.0 s | pass |

(100 ms disk alone: 3 runs of 0.18.0, 2 of the final build.)
A forget among 8 writers on the 100 ms disk took up to 5.3 s.
