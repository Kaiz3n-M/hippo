//! Faults a first-time user met: a number that named another project's note,
//! and imported notes that were never called outdated. And what a review of the
//! mending found.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str) -> Dir {
    let d = std::env::temp_dir().join(format!("hippo-audit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    Dir(dunce::canonicalize(&d).unwrap())
}

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn repo(home: &Path, name: &str) -> PathBuf {
    let r = home.join(name);
    std::fs::create_dir_all(&r).unwrap();
    git(&r, &["init", "-q", "-b", "main"]);
    r
}

fn out(home: &Path, cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .args(args)
        .current_dir(cwd)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("HIPPO_HOME", home.join("store"))
        .env("CLAUDE_CONFIG_DIR", home.join("claude"))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .output()
        .unwrap()
}

fn run(home: &Path, cwd: &Path, args: &[&str]) -> String {
    let o = out(home, cwd, args);
    assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn a_number_from_another_project_deletes_nothing_unasked() {
    let home = dir("forget");
    let h = home.0.as_path();
    let (a, b) = (repo(h, "atlas"), repo(h, "borealis"));
    run(h, &a, &["remember", "The atlas API listens on port 8080"]);
    let refused = out(h, &b, &["forget", "1"]);
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(!refused.status.success(), "{said}");
    assert!(said.contains("atlas") && said.contains("--namespace") && said.contains("port 8080"), "{said}");
    for flag in ["--add", "--remove"] {
        let o = out(h, &b, &["rules", flag, "1"]);
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("atlas"), "{o:?}");
    }
    // The command that is offered keeps what was given.
    let db = h.join("store").join("memory.db");
    let db = db.to_str().unwrap();
    let o = out(h, &b, &["--db", db, "forget", "--restore", "1"]);
    let said = String::from_utf8_lossy(&o.stderr);
    let offered = said.lines().last().unwrap();
    assert!(
        offered.contains("--db") && offered.contains("memory.db") && offered.contains("--restore"),
        "{said}"
    );
    let o = out(h, &b, &["forget", "--with-older", "1"]);
    assert!(String::from_utf8_lossy(&o.stderr).contains("--with-older"), "{o:?}");
    assert!(run(h, &a, &["list"]).contains("port 8080"));
    run(h, &b, &["--namespace", "atlas", "forget", "1"]);
    assert!(!run(h, &a, &["list"]).contains("port 8080"));
}

#[test]
fn an_imported_note_is_watched_for_what_it_names() {
    let home = dir("import");
    let h = home.0.as_path();
    let r = repo(h, "shop");
    std::fs::create_dir_all(r.join("scripts")).unwrap();
    std::fs::write(r.join("scripts/deploy.sh"), "true\n").unwrap();
    std::fs::write(r.join("scripts/seed.sh"), "true\n").unwrap();
    std::fs::write(
        r.join("CLAUDE.md"),
        "# Shop\n\n- Deploy by running ./scripts/deploy.sh from main\n\
         - The plan is a scripts/later.sh that nobody has written\n",
    )
    .unwrap();
    git(&r, &["add", "."]);
    git(&r, &["commit", "-qm", "x"]);
    run(h, &r, &["import", "--yes"]);
    assert!(!run(h, &r, &["list"]).contains("may be outdated"));
    std::fs::write(
        r.join("CLAUDE.md"),
        "# Shop\n\n- Deploy by running ./scripts/deploy.sh from main\n\
         - The plan is a scripts/later.sh that nobody has written\n- Seed with ./scripts/seed.sh\n",
    )
    .unwrap();
    run(h, &r, &["import", "--yes"]);
    // As 0.41.0 left them: nothing recorded. The next import records it.
    rusqlite::Connection::open(h.join("store/memory.db"))
        .unwrap()
        .execute("DELETE FROM memory_code", [])
        .unwrap();
    run(h, &r, &["import", "--yes"]);
    git(&r, &["rm", "-q", "scripts/deploy.sh", "scripts/seed.sh"]);
    let list = run(h, &r, &["list"]);
    assert!(list.contains("scripts/deploy.sh no longer exists"), "{list}");
    assert!(list.contains("scripts/seed.sh no longer exists"), "{list}");
    assert!(!list.contains("later.sh no longer"), "{list}");
}

#[test]
fn another_projects_notes_are_merged_only_when_it_is_named() {
    let home = dir("merge");
    let h = home.0.as_path();
    let (a, b) = (repo(h, "atlas"), repo(h, "borealis"));
    run(h, &a, &["remember", "User's editor is Helix"]);
    run(h, &a, &["remember", "User's editor is Neovim"]);
    let refused = out(h, &b, &["tidy", "--all", "--merge", "1"]);
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(!refused.status.success(), "{said}");
    assert!(said.contains("atlas") && said.contains("tidy --merge 1"), "{said}");
    assert!(run(h, &a, &["list"]).contains("Helix"));
    run(h, &b, &["--namespace", "atlas", "tidy", "--merge", "1"]);
    assert!(!run(h, &a, &["list"]).contains("Helix"));
}

#[test]
fn a_pulled_note_that_looks_like_one_of_yours_is_stored() {
    let home = dir("team");
    let h = home.0.as_path();
    let r = repo(h, "shop");
    run(h, &r, &["remember", "The EU cluster is deployed on Mondays"]);
    run(h, &r, &["team", "init"]);
    let file = r.join(".hippo/memories.jsonl");
    // A teammate, with a store of their own.
    let other = dir("teammate");
    let o = other.0.as_path();
    let theirs = repo(o, "shop");
    run(o, &theirs, &["team", "init"]);
    run(o, &theirs, &["remember", "--share", "The US cluster is deployed on Mondays"]);
    std::fs::copy(theirs.join(".hippo/memories.jsonl"), &file).unwrap();
    run(h, &r, &["team", "sync"]);
    let list = run(h, &r, &["list"]);
    assert!(list.contains("The EU cluster") && list.contains("The US cluster"), "{list}");
}

/// The offered command is pasted: nothing in a project's name may run then.
#[cfg(unix)]
#[test]
fn a_project_name_in_the_offered_command_runs_nothing() {
    let home = dir("quote");
    let h = home.0.as_path();
    let b = repo(h, "borealis");
    let name = "a `touch ran1` $(touch ran2) it's";
    run(h, &b, &["--namespace", name, "remember", "The till listens on port 9"]);
    let db = h.join("$(touch ran3).db");
    std::fs::copy(h.join("store/memory.db"), &db).unwrap();
    for db in [None, Some(db.to_str().unwrap())] {
        let mut args = vec!["forget", "1"];
        if let Some(db) = db {
            args.splice(0..0, ["--db", db]);
        }
        let o = out(h, &b, &args);
        let said = String::from_utf8_lossy(&o.stderr);
        let offered = said.split("or: hippo-mem ").nth(1).unwrap().trim();
        let line = format!("'{}' {offered}", env!("CARGO_BIN_EXE_hippo-mem"));
        let o = Command::new("sh")
            .args(["-c", &line])
            .current_dir(&b)
            .env("HOME", h)
            .env("HIPPO_HOME", h.join("store"))
            .env("CLAUDE_CONFIG_DIR", h.join("claude"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&o.stdout);
        assert!(o.status.success() && said.contains("forgot"), "{line}: {o:?}");
    }
    for ran in ["ran1", "ran2", "ran3"] {
        assert!(!b.join(ran).exists() && !h.join(ran).exists(), "{ran}");
    }
}
