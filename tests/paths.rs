//! `remember --path`: a memory tied to files, offered by the hook that speaks
//! while the agent works, and carried by export and the team file. Through the
//! command line and `hippo-mem serve`, keyword-only.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NOTE: &str = "Handlers return Problem JSON";

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-paths-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Home(dunce::canonicalize(&d).unwrap())
    }

    /// A folder that hippo takes for a repository.
    fn repo(&self, rel: &str) -> PathBuf {
        let d = self.0.join(rel);
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::write(d.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        d
    }

    fn command(&self, dir: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(dir)
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .env_remove("HIPPO_NAMESPACE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }

    fn run(&self, dir: &Path, args: &[&str], stdin: &str) -> String {
        let mut c = self.command(dir, args).spawn().unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).into_owned()
    }

    fn cli(&self, dir: &Path, args: &[&str]) -> String {
        self.run(dir, args, "")
    }

    /// What the hook after an edit of `file` says, in session `session`.
    fn edit(&self, dir: &Path, session: &str, file: &str) -> String {
        let input = json!({"file_path": dir.join(file), "old_string": "a", "new_string": "fn b() {}"});
        let args = json!({"event": "PostToolUse", "tool": "Edit", "input": input.to_string(),
            "error": "", "session": session, "agent": ""});
        let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "look", "arguments": args}});
        let hello = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "1"}}});
        let ready = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        let mut c = self.command(dir, &["serve"]).stderr(Stdio::null()).spawn().unwrap();
        let (mut to, mut from) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
        let mut line = String::new();
        writeln!(to, "{hello}").unwrap();
        from.read_line(&mut line).unwrap();
        writeln!(to, "{ready}\n{call}").unwrap();
        line.clear();
        from.read_line(&mut line).unwrap();
        drop(to);
        c.wait().unwrap();
        let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
        v["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{line}")).to_string()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_note_for_some_files_is_told_when_one_is_edited() {
    let h = Home::new("told");
    let shop = h.repo("shop");
    let out = h.cli(&shop, &["remember", "--path", "src/api/**", "--path", "src\\web\\*.ts", NOTE]);
    assert!(out.contains("saved #1") && out.contains("[paths: src/api/**, src/web/*.ts]"), "{out}");
    let out = h.cli(&shop, &["list"]);
    assert!(out.contains("[paths: src/api/**, src/web/*.ts]"), "{out}");
    assert_eq!(h.edit(&shop, "s1", "src/db/user.rs"), "{}");
    let out = h.edit(&shop, "s1", "src/api/v1/user.rs");
    assert!(out.contains(NOTE) && out.contains("files like the one you just edited"), "{out}");
    assert_eq!(h.edit(&shop, "s1", "src/web/a.ts"), "{}", "once a session");
    assert!(h.edit(&shop, "s2", "src/web/a.ts").contains(NOTE));
    // What takes its place is for the same files; what is forgotten is gone.
    h.cli(&shop, &["remember", "--replaces", "1", "Handlers return Problem JSON with a trace id"]);
    assert!(h.edit(&shop, "s3", "src/api/a.rs").contains("trace id"));
    h.cli(&shop, &["forget", "2"]);
    h.cli(&shop, &["remember", "The office is closed on Fridays"]);
    assert_eq!(h.edit(&shop, "s4", "src/api/a.rs"), "{}");
}

#[test]
fn a_path_stays_inside_the_project() {
    let h = Home::new("inside");
    let shop = h.repo("shop");
    for bad in ["/etc/**", "../other/**", "src/../../x"] {
        let out = h.cli(&shop, &["remember", "--path", bad, NOTE]);
        assert!(out.contains("--path"), "{bad}: {out}");
    }
    assert_eq!(h.cli(&shop, &["list"]).trim(), "");
    let out = h.cli(&h.0, &["remember", "--path", "src/**", NOTE]);
    assert!(out.contains("needs a project"), "{out}");
}

#[test]
fn export_import_and_the_team_file_carry_the_paths() {
    let h = Home::new("carry");
    let shop = h.repo("shop");
    h.cli(&shop, &["remember", "--path", "src/api/**", NOTE]);
    let lines = h.cli(&shop, &["export"]);
    assert!(lines.contains(r#""paths":["src/api/**"]"#), "{lines}");
    // Into another store, by import.
    let other = Home::new("carry-other");
    let there = other.repo("shop");
    std::fs::write(
        there.join("old.jsonl"),
        lines.lines().filter(|l| l.starts_with('{')).collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    other.cli(&there, &["import", "old.jsonl", "--yes"]);
    assert!(other.cli(&there, &["list"]).contains("[paths: src/api/**]"));
    // Through the team file.
    h.cli(&shop, &["team", "init"]);
    h.cli(&shop, &["team", "share", "1"]);
    let file = std::fs::read_to_string(shop.join(".hippo/memories.jsonl")).unwrap();
    assert!(file.contains(r#""paths":["src/api/**"]"#), "{file}");
    let mate = Home::new("carry-mate");
    let theirs = mate.repo("shop");
    std::fs::create_dir_all(theirs.join(".hippo")).unwrap();
    std::fs::write(theirs.join(".hippo/memories.jsonl"), file).unwrap();
    let out = mate.cli(&theirs, &["list"]);
    assert!(out.contains(NOTE) && out.contains("[paths: src/api/**]"), "{out}");
}
