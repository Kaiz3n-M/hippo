//! Waiting for a database that another process is writing to.
//!
//! SQLite's own wait (`busy_timeout`) soon tries only every 100 ms, and
//! nothing queues: with several writers, or one that lets go for a moment
//! only, the lock can be taken again before each try, until the save fails
//! after 5 s although the lock was free a hundred times. Many short waits of
//! uneven length find one of those moments.

use rusqlite::{Connection, ffi};
use std::cell::Cell;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::os::raw::{c_int, c_void};
use std::time::{Duration, Instant};

/// How long a write waits, unless it is told otherwise.
pub const WAIT: Duration = Duration::from_secs(5);
/// How long what the user or the agent asked for waits (the server, the
/// command line). MCP clients commonly
/// give a call a minute.
pub const ASKED: Duration = Duration::from_secs(15);
/// How long a search waits to write down what can as well be written later:
/// most locks are gone by then, and the reply is not held up for the rest.
pub const BRIEF: Duration = Duration::from_millis(200);
/// What a hook's waits of `BRIEF` or less come to at most, all together (`share`):
/// it makes several writes, and the user waits for them all.
pub const SHARED: Duration = Duration::from_millis(300);
/// The longest wait between two tries.
const STEP: Duration = Duration::from_millis(16);

/// Let what `conn` does from now on wait up to `limit` for the lock.
pub fn wait(conn: &Connection, limit: Duration) -> rusqlite::Result<()> {
    // The limit is the pointer itself: nothing to keep alive or to free.
    let ms = usize::try_from(limit.as_millis()).unwrap_or(usize::MAX) as *mut c_void;
    // SAFETY: the handle is open as long as `conn` is, and `again` only reads
    // its arguments.
    match unsafe { ffi::sqlite3_busy_handler(conn.handle(), Some(again), ms) } {
        ffi::SQLITE_OK => Ok(()),
        code => Err(rusqlite::Error::SqliteFailure(ffi::Error::new(code), None)),
    }
}

thread_local! {
    static SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
    static LEFT: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// From now on the waits of `BRIEF` or less of this thread have `total` between
/// them: one may take all of it, and what is used up is gone. Longer ones, for
/// what must be written, are their own.
pub fn share(total: Duration) {
    LEFT.set(Some(total));
}

/// SQLite's question after its `tries`th try in vain: once more?
unsafe extern "C" fn again(limit: *mut c_void, tries: c_int) -> c_int {
    let limit = Duration::from_millis(limit as usize as u64);
    let now = Instant::now();
    let since = SINCE.get().filter(|_| tries > 0).unwrap_or(now);
    SINCE.set(Some(since));
    // A limit of zero asks how things stand, and is no wait.
    let shared = LEFT.get().filter(|_| !limit.is_zero() && limit <= BRIEF);
    let left = shared.unwrap_or_else(|| limit.saturating_sub(now - since));
    if left.is_zero() {
        return 0;
    }
    std::thread::sleep(step(tries).min(left));
    if let Some(left) = shared {
        LEFT.set(Some(left.saturating_sub(now.elapsed())));
    }
    1
}

/// The wait after try `tries`: 1 ms at first, as most locks are held for less,
/// then anything up to `STEP`, so that two that wait do not keep in step.
fn step(tries: c_int) -> Duration {
    let most = Duration::from_millis(1 << tries.clamp(0, 10)).min(STEP).as_micros() as u64;
    let random = RandomState::new().build_hasher().finish();
    Duration::from_micros(500 + random % most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_are_short_and_uneven() {
        let all: Vec<Duration> = (0..200).map(step).collect();
        assert!(all.iter().all(|w| *w <= STEP + Duration::from_millis(1)), "{all:?}");
        assert!(all[0] < Duration::from_millis(2));
        let later: std::collections::HashSet<&Duration> = all[10..].iter().collect();
        assert!(later.len() > 100, "{later:?}");
    }

    #[test]
    fn brief_waits_share_one() {
        let dir = std::env::temp_dir().join(format!("hippo-busy-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let open = || Connection::open(dir.join("m.db")).unwrap();
        let (a, b) = (open(), open());
        a.execute_batch("PRAGMA journal_mode = WAL; BEGIN IMMEDIATE").unwrap();
        share(Duration::from_millis(400));
        wait(&b, BRIEF).unwrap();
        let took = |b: &Connection| {
            let t = Instant::now();
            assert!(b.execute_batch("BEGIN IMMEDIATE").is_err());
            t.elapsed()
        };
        // The first has all of it, though it asked for less.
        let first = took(&b);
        assert!(first >= Duration::from_millis(400), "{first:?}");
        let second = took(&b);
        assert!(second < Duration::from_millis(100), "{second:?}");
        // One that must write has its own.
        wait(&b, Duration::from_millis(250)).unwrap();
        assert!(took(&b) >= Duration::from_millis(250));
        LEFT.set(None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wait_ends_at_its_limit() {
        let dir = std::env::temp_dir().join(format!("hippo-busy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let open = || Connection::open(dir.join("m.db")).unwrap();
        let (a, b) = (open(), open());
        a.execute_batch("PRAGMA journal_mode = WAL; BEGIN IMMEDIATE").unwrap();
        wait(&b, Duration::from_millis(150)).unwrap();
        // The second wait has as long as the first.
        for _ in 0..2 {
            let t = Instant::now();
            assert!(b.execute_batch("BEGIN IMMEDIATE").is_err());
            let took = t.elapsed();
            assert!(took >= Duration::from_millis(150) && took < Duration::from_secs(2), "{took:?}");
        }
        wait(&b, Duration::ZERO).unwrap();
        assert!(b.execute_batch("BEGIN IMMEDIATE").is_err());
        a.execute_batch("COMMIT").unwrap();
        b.execute_batch("BEGIN IMMEDIATE; COMMIT").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
