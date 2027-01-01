//! Faults a first-time user met: a number that named another project's note,
//! imported notes that were never called outdated, and a note that says the
//! old value is no longer true beside the old one, neither marked.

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
fn a_value_called_no_longer_true_marks_the_note_that_has_it() {
    let home = dir("now-not");
    let h = home.0.as_path();
    let r = repo(h, "shop");
    run(h, &r, &["remember", "The search service listens on port 8080"]);
    run(h, &r, &["remember", "The search service listens on port 9090 now, not 8080"]);
    // Another service's note has the number too, and is not what is spoken of.
    run(h, &r, &["remember", "The billing service listens on port 8080"]);
    let found = run(h, &r, &["recall", "what port does the service listen on", "-k", "10"]);
    let line = |what: &str| found.lines().find(|l| l.contains(what)).unwrap_or_else(|| panic!("{found}"));
    assert!(line("search service listens on port 8080 ").contains("superseded by #2"), "{found}");
    assert!(!line("billing").contains("superseded"), "{found}");
}
