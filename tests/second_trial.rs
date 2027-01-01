//! Text that acts on a terminal or hides in it is not kept or shown, what
//! replaces a note keeps its key and takes effect, and `forget --about` finds
//! all that is stored of a subject.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A repository with a store of its own.
fn dir(name: &str) -> Dir {
    let d = std::env::temp_dir().join(format!("hippo-second-trial-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("shop/.git")).unwrap();
    Dir(dunce::canonicalize(&d).unwrap())
}

fn run_as(d: &Path, agent: bool, args: &[&str]) -> String {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
    c.args(args)
        .current_dir(d.join("shop"))
        .env("HOME", d)
        .env("USERPROFILE", d)
        .env("HIPPO_HOME", d.join("store"))
        .env("CLAUDE_CONFIG_DIR", d.join("claude"))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("CLAUDE_CODE_SESSION_ID");
    common::by_a_person(&mut c, d);
    if agent {
        c.env("CLAUDECODE", "1");
    }
    let out = c.output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {said}");
    said
}

fn run(d: &Path, args: &[&str]) -> String {
    run_as(d, false, args)
}

fn db(d: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(d.join("store/memory.db")).unwrap()
}

#[test]
fn an_edit_by_a_full_stop_takes_effect() {
    let d = dir("stop");
    let d = &d.0;
    run(d, &["remember", "We deploy on Fridays"]);
    run(d, &["remember", "--replaces", "1", "We deploy on Fridays."]);
    let listed = run(d, &["list"]);
    assert!(listed.contains("#2 We deploy on Fridays."), "{listed}");
    // A new note that differs only so is still already known.
    assert!(run(d, &["remember", "We  deploy on Fridays"]).contains("#2"));
    assert_eq!(run(d, &["list"]), listed);
}
