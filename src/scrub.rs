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

/// The log of `db` was just emptied: take the note away, but only if nobody
/// has committed since. Whoever owes does so with the write lock held, so
/// with that lock here no deletion can lie between the look and the removal.
pub fn pay(conn: &Connection, db: &Path) {
    #[cfg(test)]
    if let Some(meanwhile) = MEANWHILE.take() {
        meanwhile(db);
    }
    if conn.execute_batch("BEGIN IMMEDIATE").is_err() {
        return;
    }
    let mut log = db.as_os_str().to_owned();
    log.push("-wal");
    if std::fs::metadata(log).map_or(true, |m| m.len() == 0) {
        paid(db);
    }
    let _ = conn.execute_batch("ROLLBACK");
}

#[cfg(test)]
thread_local! {
    /// Run once between the emptying and the look.
    pub static MEANWHILE: std::cell::Cell<Option<fn(&Path)>> = const { std::cell::Cell::new(None) };
}

/// Do what is owed, without waiting for anyone. The caller sets the wait of
/// `conn` again.
pub fn settle(conn: &Connection, db: &Path) {
    if !owed(db) {
        return;
    }
    let _ = busy::wait(conn, Duration::ZERO);
    if matches!(empty(conn), Ok(true)) {
        pay(conn, db);
    }
}

/// For a process that stays: settle what is owed, by itself or by others,
/// also while nobody asks it anything. And once nothing has been written for a
/// while, copy the log into the database, so that a copy of the database file
/// alone lacks little. That waits for nobody and holds up no save.
pub fn watch(db: PathBuf, every: Duration) {
    std::thread::spawn(move || {
        let mut log = db.as_os_str().to_owned();
        log.push("-wal");
        let mut folded = None;
        loop {
            std::thread::sleep(every);
            let written = std::fs::metadata(&log).and_then(|m| m.modified()).ok();
            let idle = written.is_some_and(|t| t.elapsed().is_ok_and(|d| d >= every)) && written != folded;
            if (owed(&db) || idle)
                && let Ok(c) = Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            {
                settle(&c, &db);
                if idle && c.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(())).is_ok() {
                    folded = written;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_made_while_the_log_was_emptied_is_kept() {
        let dir = std::env::temp_dir().join(format!("hippo-scrub-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("m.db");
        let c = Connection::open(&db).unwrap();
        c.execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE t (x)").unwrap();
        owe(&db);
        // Another process deletes, and owes, between the emptying and the look.
        MEANWHILE.set(Some(|db| {
            let other = Connection::open(db).unwrap();
            owe(db);
            other.execute("INSERT INTO t VALUES (1)", []).unwrap();
            // So that closing does not empty the log.
            std::mem::forget(other);
        }));
        settle(&c, &db);
        assert!(owed(&db), "its note was taken away");
        settle(&c, &db);
        assert!(!owed(&db));
        drop(c);
        let _ = std::fs::remove_dir_all(dir);
    }
}
