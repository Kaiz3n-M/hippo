//! A store that can only be read: what only reads goes on, what writes fails.
//! Keyword-only and offline.
#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        for d in ["home", "copy"] {
            writable(&self.0.join(d), true);
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `chmod -R`, as far as the folder goes.
fn writable(dir: &Path, yes: bool) {
    let set = |p: &Path, mode| {
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode));
    };
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path());
    if yes {
        set(dir, 0o700);
    }
    files.for_each(|f| match f.is_dir() {
        true => writable(&f, yes),
        false => set(&f, if yes { 0o600 } else { 0o400 }),
    });
    if !yes {
        set(dir, 0o500);
    }
}

impl Place {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("hippo-read-only-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        for d in ["home", "shop", "copy"] {
            std::fs::create_dir_all(p.join(d)).unwrap();
        }
        Place(dunce::canonicalize(p).unwrap())
    }

    /// Whether it succeeded, stdout and stderr.
    fn run(&self, home: &str, args: &[&str], stdin: &str) -> (bool, String, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join(home))
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        let said = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (o.status.success(), said(&o.stdout), said(&o.stderr))
    }

    fn save(&self) {
        for text in ["We deploy the shop to Heroku", "We deploy the shop to Hetzner"] {
            assert!(self.run("home", &["remember", "--key", "deploy.target", text], "").0);
        }
    }
}

#[test]
fn what_only_reads_works_on_a_store_that_cannot_be_written() {
    let p = Place::new("reads");
    p.save();
    writable(&p.0.join("home"), false);
    for args in [
        &["export"][..],
        &["list"],
        &["recall", "where is the shop deployed"],
        &["history", "deploy.target"],
        &["show", "2"],
        &["stats"],
        &["list", "--as-of", "2099-01-01"],
    ] {
        let (ok, out, err) = p.run("home", args, "");
        assert!(ok && err.contains("nothing is saved"), "{args:?}: {out}{err}");
        assert!(args[0] == "stats" || out.contains("Hetzner"), "{args:?}: {out}{err}");
        // `export` also says how many it wrote.
        assert_eq!(err.lines().count(), 1 + usize::from(args[0] == "export"), "{args:?}: {err}");
    }
    let (ok, _, err) = p.run("home", &["remember", "The till is blue"], "");
    assert!(!ok && err.contains("can't be written to"), "{err}");
    let input =
        |more: &str| format!(r#"{{"session_id":"s","cwd":{},{more}}}"#, serde_json::json!(p.0.join("shop")));
    let (ok, out, _) = p.run("home", &["hook", "session-start"], &input(r#""source":"startup""#));
    assert!(ok && out.contains("Hetzner") && out.contains("nothing is saved"), "{out}");
    let asked = input(r#""prompt":"where is the shop deployed""#);
    let (ok, out, _) = p.run("home", &["hook", "prompt"], &asked);
    assert!(ok && out.contains("Hetzner"), "{out}");
    // Nothing is said to be saved or switched that is not.
    for prompt in ["remember that we always use tabs in this repo", "hippo pause"] {
        let (ok, out, _) = p.run("home", &["hook", "prompt"], &input(&format!(r#""prompt":"{prompt}""#)));
        assert!(ok && !out.contains("saved to") && !out.contains("paused"), "{prompt}: {out}");
    }
}

/// What is only in SQLite's log is read with it, or it is said that it was not.
#[test]
fn a_log_with_changes_is_never_left_out() {
    let p = Place::new("log");
    p.save();
    let db = p.0.join("home").join("memory.db");
    let held = rusqlite::Connection::open(&db).unwrap();
    held.execute_batch(
        "PRAGMA wal_autocheckpoint = 0;
         INSERT INTO memories (namespace, text, created_at) VALUES ('shop', 'The till is on port 9999', 1)",
    )
    .unwrap();
    let copy = |names: &[&str]| {
        let to = p.0.join("copy");
        writable(&to, true);
        let _ = std::fs::remove_dir_all(&to);
        std::fs::create_dir_all(&to).unwrap();
        for n in names {
            std::fs::copy(p.0.join("home").join(n), to.join(n)).unwrap();
        }
        writable(&to, false);
        p.run("copy", &["list"], "")
    };
    let (ok, out, err) = copy(&["memory.db", "memory.db-wal", "memory.db-shm"]);
    assert!(ok && out.contains("port 9999"), "{out}{err}");
    // Without the index of the log, SQLite would have to write one.
    let (ok, out, err) = copy(&["memory.db", "memory.db-wal"]);
    assert!(out.contains("port 9999") || !ok && err.contains("memory.db-wal"), "{out}{err}");
    // A link to the database: the log is beside the file, not beside the link.
    writable(&p.0.join("copy"), true);
    std::fs::remove_dir_all(p.0.join("copy")).unwrap();
    std::fs::create_dir_all(p.0.join("copy")).unwrap();
    std::os::unix::fs::symlink(&db, p.0.join("copy").join("memory.db")).unwrap();
    std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o400)).unwrap();
    let (ok, out, err) = p.run("copy", &["list"], "");
    assert!(out.contains("port 9999") || !ok && err.contains("memory.db-wal"), "{out}{err}");
}
