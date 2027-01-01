//! Faults a first-time user met: a number that named another project's note.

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
