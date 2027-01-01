//! `hippo-mem lint`, as a user runs it, on a repository and a home folder of
//! its own.

use std::path::PathBuf;
use std::process::Command;

struct Place {
    root: PathBuf,
}

impl Place {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-lint-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shop")).unwrap();
        std::fs::create_dir_all(root.join("home")).unwrap();
        Self { root: dunce::canonicalize(&root).unwrap() }
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let p = self.root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }

    fn git(&self, args: &[&str]) {
        let o = Command::new("git")
            .arg("-C")
            .arg(self.root.join("shop"))
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.autocrlf=false",
            ])
            .args(args)
            .env("HOME", self.root.join("home"))
            .env("USERPROFILE", self.root.join("home"))
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    }

    fn commit(&self, what: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--no-verify", "-m", what]);
    }

    /// Claude Code's memory folder for the repository.
    fn memory(&self) -> String {
        let enc: String = self
            .root
            .join("shop")
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        format!("home/.claude/projects/{enc}/memory")
    }

    fn lint(&self) -> String {
        let home = self.root.join("home");
        let o = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .arg("lint")
            .current_dir(self.root.join("shop"))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("HIPPO_HOME", home.join(".hippo"))
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("HIPPO_DB")
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        // No store is made for it.
        assert!(!home.join(".hippo").exists());
        String::from_utf8(o.stdout).unwrap()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn line<'a>(out: &'a str, at: &str) -> &'a str {
    out.lines().find(|l| l.starts_with(at)).unwrap_or("")
}

#[test]
fn only_what_held_when_the_line_was_written_is_said() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let p = Place::new("moved");
    p.git(&["init", "-q"]);
    p.write("shop/scripts/deploy.sh", "#!/bin/sh\necho deploy the whole shop to production\n");
    p.write("shop/scripts/seed.sh", "#!/bin/sh\n");
    p.write("shop/src/cart.js", "export function addToCart() {}\n");
    p.write(
        "shop/package.json",
        "{\"scripts\":{\"e2e\":\"x\"},\"devDependencies\":{\"react\":\"18.2.0\"}}\n",
    );
    p.write("shop/package-lock.json", "{}\n");
    let notes = "# Shop\n\
                 - Deploy with `scripts/deploy.sh`.\n\
                 - Seed with `scripts/seed.sh`.\n\
                 - Run `npm run e2e` before a release.\n\
                 - `addToCart` is the only way in.\n\
                 - The shop runs on React 18.\n\
                 - Put new pages in `src/pages/YourPage.tsx`, like `path/to/file.ts`.\n\
                 - In the billing repository see `lib/invoice.rb`.\n\
                 - Never commit `dist/bundle.js` or `src/**/*.snap`.\n";
    p.write("shop/CLAUDE.md", notes);
    p.commit("first");
    let healthy = p.lint();
    assert!(healthy.contains("1 file checked, nothing to say"), "{healthy}");

    p.git(&["mv", "scripts/deploy.sh", "scripts/release.sh"]);
    p.git(&["rm", "-q", "scripts/seed.sh", "package-lock.json"]);
    p.write("shop/pnpm-lock.yaml", "lockfileVersion: '9.0'\n");
    p.write("shop/src/cart.js", "export function add() {}\n");
    p.write("shop/package.json", "{\"scripts\":{},\"devDependencies\":{\"react\":\"19.1.0\"}}\n");
    p.commit("refactor");
    // Written after the change: nothing of it held then.
    p.write("shop/AGENTS.md", "- `scripts/seed.sh` was removed; there is no `npm run e2e` now.\n");
    p.commit("note it");
    let out = p.lint();
    assert!(line(&out, "CLAUDE.md:2:").contains("renamed to scripts/release.sh"), "{out}");
    assert!(line(&out, "CLAUDE.md:3:").contains("scripts/seed.sh no longer exists"), "{out}");
    let e2e = line(&out, "CLAUDE.md:4:");
    assert!(e2e.contains("script 'e2e'") && e2e.contains("now uses pnpm"), "{out}");
    assert!(line(&out, "CLAUDE.md:5:").contains("`addToCart` no longer appears"), "{out}");
    assert!(line(&out, "CLAUDE.md:6:").contains("is now 19.1.0, was 18.2.0"), "{out}");
    assert!(out.contains("5 lines to look at, 2 files checked"), "{out}");
}

#[test]
fn a_file_taken_out_by_a_commit_that_edits_the_notes_is_left_alone() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let p = Place::new("seen");
    p.git(&["init", "-q"]);
    p.write("shop/src/old.rs", "fn main() {}\n");
    p.write("shop/README.md", "x\n");
    p.write("shop/CLAUDE.md", "- The old way is in `src/old.rs`.\n");
    p.commit("first");
    p.git(&["rm", "-q", "src/old.rs"]);
    p.write("shop/CLAUDE.md", "- The old way is in `src/old.rs`.\n- It is gone.\n");
    p.commit("drop it");
    assert!(p.lint().contains("nothing to say"), "{}", p.lint());
}

#[test]
fn memory_longer_than_claude_code_loads_and_files_git_does_not_have() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let p = Place::new("memory");
    p.git(&["init", "-q"]);
    p.write("shop/tool.py", "\n");
    p.commit("first");
    let long: String = (0..250).map(|i| format!("- note {i}\n")).collect();
    let memory = p.memory();
    let index = p.write(&format!("{memory}/MEMORY.md"), &long);
    p.write(&format!("{memory}/tools.md"), "Secret stays here.\nRun `tool.py` first.\n");
    let out = p.lint();
    assert!(out.contains("250 lines") && out.contains("from line 201 on"), "{out}");
    assert!(!out.contains("Secret"), "{out}");
    // 25 KB comes first for long lines.
    std::fs::write(&index, format!("{}\n", "x".repeat(999)).repeat(40)).unwrap();
    assert!(p.lint().contains("from line 26 on"), "{}", p.lint());

    // The note was last written while tool.py was there; the removal comes later.
    p.git(&["rm", "-q", "tool.py"]);
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let note = p.root.join(format!("{memory}/tools.md"));
    let first = std::time::SystemTime::now();
    std::fs::File::options().write(true).open(&note).unwrap().set_modified(first).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    p.commit("remove the tool");
    let out = p.lint();
    assert!(out.contains("tools.md:2: tool.py no longer exists"), "{out}");
    // Edited since: taken as read again.
    std::fs::File::options().write(true).open(&note).unwrap().set_modified(later).unwrap();
    assert!(!p.lint().contains("tool.py"), "{}", p.lint());
}

#[test]
fn outside_a_repository_only_the_length_is_checked() {
    let p = Place::new("bare");
    p.write("shop/CLAUDE.md", "- see `gone/file.rs`\n");
    let out = p.lint();
    assert!(out.contains("only the length of MEMORY.md was checked"), "{out}");
}
