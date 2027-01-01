//! What a trial user of 0.43.0 found in import, dates, empty arguments and
//! file names, as a user runs it. Keyword-only, offline, with a home folder of
//! its own.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place {
    root: PathBuf,
}

impl Place {
    /// A home, and a repository `shop`.
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-trial3b-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shop")).unwrap();
        std::fs::create_dir_all(root.join("home")).unwrap();
        let t = Self { root: dunce::canonicalize(&root).unwrap() };
        t.git(&["init", "-q"]);
        t
    }

    fn write(&self, path: &str, text: impl AsRef<[u8]>) -> PathBuf {
        let p = self.root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }

    fn git(&self, args: &[&str]) {
        let o = Command::new("git")
            .arg("-C")
            .arg(self.root.join("shop"))
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    }

    fn try_run(&self, args: &[&str], stdin: &[u8]) -> (bool, String) {
        let home = self.root.join("home");
        let mut child = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .args(args)
            .current_dir(self.root.join("shop"))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("HIPPO_HOME", home.join(".hippo"))
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("HIPPO_NO_MODEL", "1")
            .env("TZ", "UTC")
            .env_remove("HIPPO_DB")
            .env_remove("HIPPO_NAMESPACE")
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("CODEX_HOME")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // It may stop before it has read all of it.
        let _ = child.stdin.take().unwrap().write_all(stdin);
        let o = child.wait_with_output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        (o.status.success(), out)
    }

    fn run(&self, args: &[&str]) -> String {
        let (ok, out) = self.try_run(args, b"");
        assert!(ok, "{args:?}: {out}");
        out
    }

    fn list(&self) -> String {
        self.run(&["list", "--limit", "1000"])
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_folder_named_inside_a_repository_is_read_whole() {
    let t = Place::new("inside");
    t.write("shop/docs/n.md", "- The kiln takes 6 hours\n");
    let out = t.run(&["import", "docs"]);
    assert!(out.contains("imported 1 memories"), "{out}");
    assert!(t.list().contains("The kiln takes 6 hours"));
}

#[test]
fn at_the_root_of_a_repository_what_is_left_is_counted_and_named() {
    let t = Place::new("root");
    t.write("shop/README.md", "- Glaze is stored cold\n");
    t.write("shop/docs/n.md", "- The kiln takes 6 hours\n");
    let out = t.run(&["import", "."]);
    assert!(out.contains("imported 0 memories"), "{out}");
    assert!(!out.contains("no notes found"), "{out}");
    assert!(out.contains("2 Markdown files (README.md, docs/n.md)"), "{out}");
    assert!(out.contains("`hippo-mem import --all .`"), "{out}");
    let out = t.run(&["import", "--all", "."]);
    assert!(out.contains("imported 2 memories"), "{out}");
    // Read once with --all, they are not gone when it is left out again.
    let out = t.run(&["import", "--prune", "."]);
    assert!(!out.contains("removed"), "{out}");
    assert!(t.list().contains("The kiln takes 6 hours"));
}

#[test]
fn a_vault_of_notes_kept_in_git_is_read_whole_and_build_folders_are_named() {
    let t = Place::new("vault");
    t.write("shop/.obsidian/app.json", "{}");
    t.write("shop/daily/n.md", "- The kiln takes 6 hours\n");
    t.write("shop/build/b.md", "- Bisque fires first\n");
    let out = t.run(&["import", "."]);
    assert!(out.contains("imported 1 memories"), "{out}");
    assert!(out.contains("1 Markdown file (build/b.md) not read"), "{out}");
    let out = t.run(&["import", "build"]);
    assert!(out.contains("imported 1 memories"), "{out}");
}
