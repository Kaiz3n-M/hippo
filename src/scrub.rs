//! What is deleted leaves hippo's files too. SQLite overwrites it in the
//! database, but its write-ahead log keeps the old pages until the log is
//! emptied, and that has to wait for every process that is reading. When one
//! reads for longer than a deletion can wait, a file beside the database says
//! that the log is still to be emptied, and whichever hippo comes first does
//! it: the one that deleted, at its next write; a server, on its own; any
//! other, when it starts. The user is told in the meantime.

use crate::{busy, private};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Said after "forgot": the deletion is done, its text is not gone yet.
pub const LEFT: &str = "the deleted text is still in hippo's files on disk until another program that is reading \
                        them lets go; hippo then removes it without being asked";

/// How often a server looks whether something is still to be emptied.
pub const EVERY: Duration = Duration::from_secs(5);

fn mark(db: &Path) -> PathBuf {
    let mut p = db.as_os_str().to_owned();
    p.push("-scrub");
    p.into()
}

/// The log of `db` is to be emptied. A file, as the database may be locked.
pub fn owe(db: &Path) {
    let _ = private::create_new(&mark(db));
}

pub fn owed(db: &Path) -> bool {
    mark(db).exists()
}

pub fn paid(db: &Path) {
    let _ = std::fs::remove_file(mark(db));
}

/// Empty the log now, if nobody reads or writes for longer than the wait of
/// `conn`. Emptying holds the write lock until the disk has everything, so
/// the log is first copied while others may write: what is left is little.
pub fn empty(conn: &Connection) -> rusqlite::Result<bool> {
    let run = |sql| conn.query_row(sql, [], |r| r.get::<_, i64>(0));
    run("PRAGMA wal_checkpoint(PASSIVE)")?;
    Ok(run("PRAGMA wal_checkpoint(TRUNCATE)")? == 0)
}

/// Do what is owed, without waiting for anyone. The caller sets the wait of
/// `conn` again.
pub fn settle(conn: &Connection, db: &Path) {
    if !owed(db) {
        return;
    }
    // Taken away first: what another process deletes and owes from here on
    // may not be in what is emptied below.
    paid(db);
    let _ = busy::wait(conn, Duration::ZERO);
    if !matches!(empty(conn), Ok(true)) {
        owe(db);
    }
}

/// For a process that stays: settle what is owed, by itself or by others,
/// also while nobody asks it anything.
pub fn watch(db: PathBuf, every: Duration) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(every);
            if owed(&db)
                && let Ok(c) = Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            {
                settle(&c, &db);
            }
        }
    });
}
