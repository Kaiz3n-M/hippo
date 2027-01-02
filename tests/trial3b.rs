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
fn a_file_with_a_space_in_its_name_is_missed_when_it_goes() {
    let t = Place::new("spaced");
    for f in ["my dir/run.sh", "dir/run.sh", "deploy.sh", "prod/eu.yml", "other/run me.sh"] {
        t.write(&format!("shop/{f}"), "x\n");
    }
    t.git(&["add", "-A"]);
    t.git(&["commit", "-qm", "a"]);
    t.run(&["remember", "Start with `my dir/run.sh` each day"]);
    t.run(&["remember", "Then `run me.sh` at noon"]);
    t.run(&["remember", "Ship with `./deploy.sh prod/eu.yml` and `cargo run.sh`"]);
    std::fs::remove_file(t.root.join("shop/my dir/run.sh")).unwrap();
    std::fs::remove_file(t.root.join("shop/other/run me.sh")).unwrap();
    let out = t.list();
    assert!(out.contains("may be outdated: my dir/run.sh no longer exists"), "{out}");
    assert!(out.contains("may be outdated: run me.sh (other/run me.sh) no longer exists"), "{out}");
    let ship = out.lines().find(|l| l.contains("Ship with")).unwrap();
    assert!(!ship.contains("outdated"), "a command is no path: {out}");
}

#[test]
fn lint_names_a_removed_file_with_a_space() {
    let t = Place::new("lintspace");
    t.write("shop/my dir/go.sh", "x\n");
    t.write("shop/CLAUDE.md", "- Start with `my dir/go.sh`\n- Build with `cargo run.sh`\n");
    t.git(&["add", "-A"]);
    t.git(&["commit", "-qm", "a"]);
    t.git(&["rm", "-q", "my dir/go.sh"]);
    t.git(&["commit", "-qm", "b"]);
    let out = t.run(&["lint"]);
    assert!(out.contains("my dir/go.sh no longer exists"), "{out}");
    assert!(!out.contains("cargo run.sh"), "{out}");
}

#[test]
fn utf16_is_read_and_other_encodings_are_named_not_garbled() {
    let t = Place::new("encodings");
    let wide = |s: &str, big: bool| {
        let mark = std::iter::once(0xfeffu16);
        let units = mark.chain(s.encode_utf16());
        units.flat_map(|u| if big { u.to_be_bytes() } else { u.to_le_bytes() }).collect::<Vec<u8>>()
    };
    t.write("notes/le.md", wide("- The kiln takes 6 hours\n", false));
    t.write("notes/be.md", wide("- Glaze is stored cold\n", true));
    t.write("notes/latin.md", b"- The caf\xe9 opens at nine");
    let out = t.run(&["import", "../notes"]);
    assert!(out.contains("imported 2 memories"), "{out}");
    assert!(out.contains("latin.md: not UTF-8 text") && out.contains("iconv"), "{out}");
    let all = t.list();
    assert!(all.contains("The kiln takes 6 hours") && all.contains("Glaze is stored cold"), "{all}");
    assert!(!all.contains('\u{fffd}'), "{all}");

    let line = "{\"text\": \"Bisque fires first\", \"namespace\": \"shop\"}\n";
    let file = t.write("wide.jsonl", wide(line, false));
    let out = t.run(&["import", file.to_str().unwrap()]);
    assert!(out.contains("imported 1 memories"), "{out}");
    let (ok, out) = t.try_run(&["import", "-"], &wide("{\"text\": \"Cones are in the drawer\"}\n", false));
    assert!(ok && out.contains("imported 1 memories"), "{out}");
    for input in [&b"- caf\xe9\n"[..], b"{\"text\": \"caf\xe9\"}\n"] {
        let (ok, out) = t.try_run(&["import", "-"], input);
        assert!(!ok && out.contains("stdin is not UTF-8 text"), "{out}");
    }
    let latin = t.write("latin.json", b"[\"caf\xe9\"]");
    let (ok, out) = t.try_run(&["import", latin.to_str().unwrap()], b"");
    assert!(!ok && out.contains("latin.json is not UTF-8 text"), "{out}");
}

#[test]
fn a_date_that_no_calendar_has_is_an_error_and_loses_no_note() {
    let t = Place::new("dates");
    for day in ["2027-02-30", "2027-04-31", "2027-02-29"] {
        let (ok, out) = t.try_run(&["remember", "--expires", day, "Freeze is on"], b"");
        assert!(!ok && out.contains("no date in the calendar"), "{day}: {out}");
    }
    t.run(&["remember", "--expires", "2028-02-29", "Leap day is real"]);
    assert!(!t.list().contains("Freeze is on"));
    // A note whose file is dated so keeps the note, with the file's own day.
    t.write("notes/n.md", "---\nmodified: 2026-02-30\n---\n- The kiln takes 6 hours\n");
    t.run(&["import", "../notes"]);
    let all = t.list();
    assert!(all.contains("The kiln takes 6 hours") && !all.contains("2026-03-02"), "{all}");
    let (ok, out) = t.try_run(&["list", "--as-of", "2026-02-30"], b"");
    assert!(!ok && out.contains("is not a day"), "{out}");
}

#[test]
fn a_blank_argument_is_an_error_that_says_what_to_give() {
    let t = Place::new("blank");
    t.run(&["remember", "The kiln takes 6 hours"]);
    let cases: [&[&str]; 8] = [
        &["forget", "--about", ""],
        &["forget", "--about", "  "],
        &["forget", "--about", "<private>x</private>"],
        &["recall", " "],
        &["history", ""],
        &["sessions", "search", " "],
        &["import", "--into", "", "x.md"],
        &["import", "--into", " ", "x.md"],
    ];
    for args in cases {
        let (ok, out) = t.try_run(args, b"");
        assert!(!ok && (out.contains("empty") || out.contains("nothing to")), "{args:?}: {out}");
    }
    assert!(t.list().contains("The kiln takes 6 hours"));
}

/// A copy of `memory.db` without its log, as somebody moving it would make.
#[test]
fn an_idle_server_puts_what_was_saved_into_the_database_file() {
    use std::io::{BufRead, BufReader};
    let t = Place::new("idle");
    let home = t.root.join("home");
    let mut server = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .arg("serve")
        .current_dir(t.root.join("shop"))
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("HIPPO_HOME", home.join(".hippo"))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("HIPPO_DB")
        .env_remove("HIPPO_NAMESPACE")
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut to = server.stdin.take().unwrap();
    let mut from = BufReader::new(server.stdout.take().unwrap());
    let mut call = |line: &str, answered: bool| {
        writeln!(to, "{line}").unwrap();
        let mut reply = String::new();
        if answered {
            from.read_line(&mut reply).unwrap();
        }
        reply
    };
    call(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
        true,
    );
    call(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, false);
    let reply = call(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"remember","arguments":{"text":"The kiln takes 6 hours"}}}"#,
        true,
    );
    assert!(reply.contains("saved"), "{reply}");
    let copy = t.root.join("copy.db");
    let there = || {
        std::fs::copy(home.join(".hippo/memory.db"), &copy).unwrap();
        let c = rusqlite::Connection::open(&copy).unwrap();
        c.query_row("SELECT count(*) FROM memories", [], |r| r.get::<_, i64>(0)).is_ok_and(|n| n == 1)
    };
    let began = std::time::Instant::now();
    let mut found = there();
    while !found && began.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        found = there();
    }
    // Still running: it is not the end that did it.
    let running = server.try_wait().unwrap().is_none();
    let _ = server.kill();
    let _ = server.wait();
    assert!(found && running);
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

/// `HIPPO_NAMESPACE=` in a script, and `-n "$UNSET"`.
#[test]
fn a_blank_project_name_is_none() {
    let t = Place::new("blank-name");
    for (i, n) in ["", " "].iter().enumerate() {
        let (ok, out) = t.try_run(&["-n", n, "remember", &format!("fact {i} of the shop")], b"");
        assert!(ok, "{out}");
    }
    let (_, out) = t.try_run(&["list"], b"");
    assert!(out.contains("fact 0 of the shop") && out.contains("fact 1 of the shop"), "{out}");
}

/// A notes file nobody corrected must not bring back what was replaced.
#[test]
fn a_notes_file_does_not_bring_back_what_was_replaced() {
    let t = Place::new("replaced-notes");
    let run = |args: &[&str]| {
        let (ok, out) = t.try_run(args, b"");
        assert!(ok, "{args:?}: {out}");
        out
    };
    run(&["remember", "--key", "deploy.target", "We deploy the shop to Heroku from main."]);
    run(&["remember", "--key", "deploy.target", "We deploy the shop to Hetzner with Kamal."]);
    t.write("shop/CLAUDE.md", "- We deploy the shop to Heroku from main.\n- Lint with ruff.\n");
    let dry = run(&["import", "--dry-run"]);
    assert!(dry.contains("would save 1 memories") && dry.contains("was #1, now #2"), "{dry}");
    let out = run(&["import", "--yes"]);
    assert!(out.contains("imported 1 memories") && out.contains("was #1, now #2"), "{out}");
    let list = run(&["list"]);
    assert!(!list.contains("Heroku") && list.contains("Hetzner") && list.contains("ruff"), "{list}");
    run(&["import", "--yes", "--again"]);
    assert!(run(&["list"]).contains("Heroku"));
}

/// Nor an older backup, unless it has what was said again later.
#[test]
fn an_older_export_does_not_bring_back_what_was_replaced() {
    let t = Place::new("replaced-export");
    let run = |args: &[&str]| {
        let (ok, out) = t.try_run(args, b"");
        assert!(ok, "{args:?}: {out}");
        out
    };
    run(&["remember", "The cache server is redis-old-1"]);
    run(&["remember", "Lint with ruff"]);
    let b = run(&["export"]);
    let b: String = b.lines().filter(|l| l.starts_with('{')).map(|l| format!("{l}\n")).collect();
    t.write("shop/b.jsonl", &b);
    run(&["remember", "--replaces", "1", "The cache server is valkey-new-7"]);
    run(&["forget", "2"]);
    let out = run(&["import", "b.jsonl"]);
    assert!(out.contains("imported 1 memories") && out.contains("redis-old-1: was #1, now #3"), "{out}");
    let list = run(&["list"]);
    assert!(
        !list.contains("redis-old-1") && list.contains("valkey-new-7") && list.contains("ruff"),
        "{list}"
    );
    // On the other computer it was chosen again, later than here.
    let later = r#"{"namespace":"shop","text":"The cache server is redis-old-1","created_at":4000000000}"#;
    t.write("shop/later.jsonl", later);
    assert!(run(&["import", "later.jsonl"]).contains("imported 1 memories"));
}

/// The same words under another key are another memory.
#[test]
fn an_export_brings_back_the_same_words_under_another_key() {
    let t = Place::new("two-keys");
    let run = |args: &[&str]| {
        let (ok, out) = t.try_run(args, b"");
        assert!(ok, "{args:?}: {out}");
        out
    };
    run(&["remember", "PostgreSQL 16", "--key", "prod.database"]);
    run(&["remember", "PostgreSQL 16", "--key", "test.database"]);
    let b = run(&["export"]);
    let b: String = b.lines().filter(|l| l.starts_with('{')).map(|l| format!("{l}\n")).collect();
    t.write("shop/e.jsonl", &b);
    // Times are kept in seconds.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(&["remember", "PostgreSQL 17", "--key", "prod.database"]);
    run(&["forget", "2"]);
    let dry = run(&["import", "e.jsonl", "--dry-run"]);
    assert!(dry.contains("would save 1 memories") && dry.contains("later value"), "{dry}");
    let out = run(&["import", "e.jsonl", "--again"]);
    assert!(out.contains("imported 1 memories") && out.contains("left out 1: a later value"), "{out}");
    let list = run(&["list"]);
    assert!(list.contains("[test.database] PostgreSQL 16"), "{list}");
    assert!(list.contains("[prod.database] PostgreSQL 17"), "{list}");
}
