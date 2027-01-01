//! Which session a running server serves: the real program over stdio, with the
//! hooks Claude Code would run. Each Claude Code is played by a shell, which is
//! the parent of its server and runs its hooks. Keyword search only, so it runs
//! offline.
#![cfg(any(target_os = "macos", target_os = "linux"))]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("hippo-server-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["shop/.git", "hippo"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        Scratch(dunce::canonicalize(dir).unwrap())
    }

    /// A Claude Code begun with session `id`, its server started for it.
    fn claude(&self, id: &str, client: &str) -> Claude<'_> {
        self.claude_behind(id, client, "")
    }

    /// `wrapper`: what stands between it and its server.
    fn claude_behind(&self, id: &str, client: &str, wrapper: &str) -> Claude<'_> {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let orders = self.0.join(format!("orders-{n}"));
        assert!(Command::new("mkfifo").arg(&orders).status().unwrap().success());
        let serve = match wrapper {
            "" => "\"$BIN\" serve <&3 3<&- &".to_string(),
            w => format!("{w} <&3 3<&- &"),
        };
        // It runs what it is told until its server's input ends.
        // The pipe stays open: an order given while it is closed between two would be lost.
        let script = format!(
            "exec 3<&0; {serve} exec 3<&- </dev/null >/dev/null
             exec 4<>\"$ORDERS\"; while read -r order <&4; do eval \"$order\"; done"
        );
        let mut c = Command::new("sh");
        c.args(["-c", &script]);
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy();
            if name.starts_with("HIPPO_") || name.starts_with("CLAUDE") {
                c.env_remove(&k);
            }
        }
        let mut child = c
            .current_dir(self.0.join("shop"))
            .env("BIN", env!("CARGO_BIN_EXE_hippo-mem"))
            .env("ORDERS", &orders)
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NO_MODEL", "1")
            .env("CLAUDE_CODE_SESSION_ID", id)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let stdin = Some(stdin);
        let mut s = Claude { scratch: self, child, stdin, stdout, orders, id: 0, done: 0 };
        s.rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": client, "version": "0"}}),
        );
        let ready = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(s.stdin.as_mut().unwrap(), "{ready}").unwrap();
        s
    }
}

struct Claude<'a> {
    scratch: &'a Scratch,
    child: Child,
    /// None once it is closed, which ends the server.
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    orders: PathBuf,
    id: u64,
    done: u64,
}

impl Drop for Claude<'_> {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Claude<'_> {
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{msg}").unwrap();
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn call(&mut self, name: &str, args: Value) -> String {
        let r = self.rpc("tools/call", json!({"name": name, "arguments": args}));
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    }

    fn run(&mut self, command: &str) {
        self.done += 1;
        let done = self.orders.with_extension(format!("done{}", self.done));
        let order = format!("{command}; : > '{}'\n", done.display());
        std::fs::write(&self.orders, order).unwrap();
        let t = Instant::now();
        while !done.exists() {
            assert!(t.elapsed() < Duration::from_secs(60), "{command}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// A hook of session `id`, as Claude Code runs it: `how` says what stands around
    /// `"$BIN" hook ...`, which is `@`.
    fn hook_as(&mut self, id: &str, event: &str, source: &str, how: &str) {
        let input = self.scratch.0.join(format!("input-{}-{}", self.child.id(), self.done));
        let v = json!({"session_id": id, "source": source, "cwd": self.scratch.0.join("shop"),
                       "prompt": "what is next?"});
        std::fs::write(&input, v.to_string()).unwrap();
        let hook = format!("\"$BIN\" hook {event} < '{}' > /dev/null", input.display());
        self.run(&how.replace('@', &hook));
    }

    /// The session-start hook, run by a shell of its own.
    fn starts(&mut self, id: &str, source: &str) {
        let how = format!("( CLAUDE_PID=$$ CLAUDE_CODE_SESSION_ID={id} @ ; : )");
        self.hook_as(id, "session-start", source, &how);
    }

    /// Keep `text` for the session only.
    fn keep(&mut self, text: &str) {
        let r = self.call("remember", json!({"text": text, "expires": "session"}));
        assert!(r.starts_with("saved #"), "{r}");
    }

    /// The session-only notes the server shows now.
    fn sees(&mut self) -> Vec<&'static str> {
        let list = self.call("list", json!({}));
        let found = self.call("recall", json!({"query": "quokka numbat wombat port"}));
        let see = |w: &&str| {
            assert_eq!(list.contains(*w), found.contains(*w), "{list}\n{found}");
            list.contains(*w)
        };
        ["quokka", "numbat", "wombat"].into_iter().filter(see).collect()
    }
}

const NONE: [&str; 0] = [];

#[test]
fn the_server_goes_with_its_claude_code_after_clear_and_resume() {
    let s = Scratch::new("clear");
    let mut one = s.claude("a1", "claude-code");
    one.starts("a1", "startup");
    one.keep("The quokka port is 8101 today");
    assert_eq!(one.sees(), ["quokka"]);

    // /clear: a new session, which has no note of the old one and keeps its own.
    one.starts("a2", "clear");
    assert_eq!(one.sees(), NONE);
    one.keep("The numbat port is 8102 today");
    assert_eq!(one.sees(), ["numbat"]);

    // A second Claude Code in the project, with its own server: neither moves.
    let mut two = s.claude("b1", "claude-code");
    two.starts("b1", "startup");
    assert_eq!(two.sees(), NONE);
    two.keep("The wombat port is 8103 today");
    assert_eq!(one.sees(), ["numbat"]);
    assert_eq!(two.sees(), ["wombat"]);
    two.starts("b2", "clear");
    assert_eq!(one.sees(), ["numbat"]);
    assert_eq!(two.sees(), NONE);

    // The second resumes the session the first left: the first does not follow it.
    two.starts("a1", "resume");
    assert_eq!(two.sees(), ["quokka"]);
    assert_eq!(one.sees(), ["numbat"]);
    // /resume in the first: back to the note of that session.
    one.starts("a1", "resume");
    assert_eq!(one.sees(), ["quokka"]);
    // `--continue`: the server was given an id that no hook hears of.
    let mut three = s.claude("never-heard-of", "claude-code");
    three.starts("a1", "resume");
    assert_eq!(three.sees(), ["quokka"]);
}

/// Two Claude Codes that have the same process id, as in two containers, or a
/// later one with the id of an earlier one: the id alone is not believed.
#[test]
fn a_process_id_alone_moves_no_server() {
    let s = Scratch::new("same-pid");
    let (mut one, mut two) = (s.claude("a1", "claude-code"), s.claude("b1", "claude-code"));
    let start = |c: &mut Claude, id: &str, source: &str| {
        let how = format!("CLAUDE_PID=42 CLAUDE_CODE_SESSION_ID={id} @");
        c.hook_as(id, "session-start", source, &how);
    };
    start(&mut one, "a1", "startup");
    one.keep("The quokka port is 8101 today");
    start(&mut two, "b1", "startup");
    two.keep("The wombat port is 8103 today");
    assert_eq!(one.sees(), ["quokka"]);
    assert_eq!(two.sees(), ["wombat"]);
}

#[test]
fn only_claude_codes_own_hooks_move_a_server() {
    let s = Scratch::new("own");
    let mut claude = s.claude("a1", "claude-code");
    claude.starts("a1", "startup");
    claude.keep("The quokka port is 8101 today");
    // A fork runs beside the session it came from.
    claude.starts("f1", "fork");
    assert_eq!(claude.sees(), ["quokka"]);
    // Another agent started from Claude Code's shell has its variables.
    claude.hook_as("x1", "session-start", "clear", "( CLAUDE_PID=$$ @ ; : )");
    assert_eq!(claude.sees(), ["quokka"]);
    // One with a session variable of its own, which inherits only the process id.
    // awk stands for it: what runs the hook is not Claude Code, nor a shell of its.
    let nested = "CLAUDE_PID=$$ CLAUDE_CODE_SESSION_ID=x2 awk 'BEGIN { system(ENVIRON[\"RUN\"]) }'";
    let input = s.0.join("nested");
    let v = json!({"session_id": "x2", "source": "clear", "cwd": s.0.join("shop")});
    std::fs::write(&input, v.to_string()).unwrap();
    let run = format!("RUN='\"$BIN\" hook session-start < {} >/dev/null; :'", input.display());
    claude.run(&format!("( export {run}; {nested} )"));
    assert_eq!(claude.sees(), ["quokka"]);
    // And so may another agent's server.
    let mut other = s.claude("a1", "codex");
    other.starts("a2", "startup");
    assert_eq!(other.sees(), NONE);
}

/// Behind a wrapper the server cannot know its Claude Code, and does as 0.37.0 did.
#[test]
fn behind_a_wrapper_no_session_is_followed() {
    let s = Scratch::new("wrapper");
    let mut one = s.claude_behind("s1", "claude-code", "sh -c '\"$BIN\" serve; :'");
    one.starts("s1", "startup");
    let mut two = s.claude("t1", "claude-code");
    two.starts("s1", "resume");
    two.keep("The wombat port is 8103 today");
    two.starts("s2", "clear");
    two.keep("The numbat port is 8102 today");
    // Two sessions of the project lately: a session of its own.
    assert_eq!(one.sees(), NONE);
    assert_eq!(two.sees(), ["numbat"]);
}

/// Where nothing tells where it went on to, the server stays where it was last
/// known to be, and what is saved there stays in view.
#[test]
fn without_word_from_the_hooks_the_server_stays_where_it_was() {
    let s = Scratch::new("older");
    let mut claude = s.claude("a1", "claude-code");
    claude.starts("a1", "startup");
    claude.keep("The quokka port is 8101 today");
    claude.starts("a2", "clear");
    // Another agent or an older hook, which says no process; then `/branch`.
    claude.hook_as("c1", "session-start", "startup", "CLAUDE_CODE_SESSION_ID=c1 @");
    claude.keep("The numbat port is 8102 today");
    claude.hook_as("f1", "session-start", "fork", "( CLAUDE_PID=$$ CLAUDE_CODE_SESSION_ID=f1 @ ; : )");
    claude.hook_as("f1", "prompt", "", "( CLAUDE_PID=$$ CLAUDE_CODE_SESSION_ID=f1 @ ; : )");
    // Longer than a second: a session made up anew would have another name.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(claude.sees(), ["numbat"]);
    // Where the hooks tell again, it follows again.
    claude.starts("a3", "clear");
    claude.keep("The wombat port is 8103 today");
    assert_eq!(claude.sees(), ["wombat"]);
    claude.starts("a2", "resume");
    assert_eq!(claude.sees(), ["numbat"]);
}

/// A note for the session saved before any hook had told of it stays in view
/// once one does.
#[test]
fn a_note_saved_before_the_first_hook_goes_along() {
    let s = Scratch::new("early");
    let mut one = s.claude("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    one.starts("a1", "startup");
    assert_eq!(one.sees(), ["quokka"]);
    // It is that session's from then on.
    one.starts("a2", "clear");
    assert_eq!(one.sees(), NONE);
    one.starts("a1", "resume");
    assert_eq!(one.sees(), ["quokka"]);
}

/// `/clear` is the first that is heard: the note is the one of the session that was left.
#[test]
fn a_note_saved_before_a_clear_stays_with_the_session_left() {
    let s = Scratch::new("early-clear");
    let mut one = s.claude("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    one.starts("a2", "clear");
    assert_eq!(one.sees(), NONE);
    one.starts("a1", "resume");
    assert_eq!(one.sees(), ["quokka"]);
}

/// Another session seen lately is taken for the server's own until its hooks
/// tell: what it saved so goes along too, and that session's notes do not.
#[test]
fn a_note_filed_under_a_guessed_session_goes_along() {
    let s = Scratch::new("early-guess");
    let mut two = s.claude("b1", "claude-code");
    two.starts("b1", "startup");
    two.keep("The wombat port is 8103 today");
    let mut one = s.claude("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    one.starts("a1", "startup");
    assert_eq!(one.sees(), ["quokka"]);
    assert_eq!(two.sees(), ["wombat"]);
}

/// A reply made from a copy of the database, as the team's file changed while
/// another process held it, moves such a note there only: the move is still made.
#[test]
fn a_reply_from_a_copy_does_not_use_up_the_move() {
    let s = Scratch::new("early-copy");
    let file = s.0.join("shop/.hippo/memories.jsonl");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let line = |id: &str, text: &str| format!("{}\n", json!({"id": id, "at": 1_700_000_000, "text": text}));
    std::fs::write(&file, line("t1", "The team's cron runs at dawn")).unwrap();
    let mut one = s.claude("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    one.starts("a1", "startup");
    let more = line("t1", "The team's cron runs at dawn") + &line("t2", "The team's logs are in the cellar");
    std::fs::write(&file, more).unwrap();
    let db = rusqlite::Connection::open(s.0.join("hippo/memory.db")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let listed = one.call("list", json!({}));
    assert!(listed.contains("quokka") && listed.contains("not in yet"), "{listed}");
    db.execute_batch("COMMIT").unwrap();
    assert_eq!(one.sees(), ["quokka"]);
}

/// With no later call, the move is made when the server ends.
#[test]
fn a_note_saved_before_the_first_hook_is_moved_as_the_server_ends() {
    let s = Scratch::new("early-end");
    let mut one = s.claude("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    one.starts("a1", "startup");
    drop(one.stdin.take());
    // The server's shell waits for it.
    one.run("wait");
    let db = rusqlite::Connection::open(s.0.join("hippo/memory.db")).unwrap();
    let of: String =
        db.query_row("SELECT session FROM memories WHERE text LIKE '%quokka%'", [], |r| r.get(0)).unwrap();
    assert_eq!(of, "a1");
}

/// Each of them waiting for the lock by itself would keep the server for long.
#[test]
fn a_server_that_ends_waits_once_for_all_its_early_notes() {
    let s = Scratch::new("early-locked");
    let mut one = s.claude("a1", "claude-code");
    for (i, w) in ["quokka", "numbat", "wombat", "bilby", "dingo"].iter().enumerate() {
        one.keep(&format!("The {w} port is 810{i} today"));
    }
    one.starts("a1", "startup");
    let db = rusqlite::Connection::open(s.0.join("hippo/memory.db")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let t = Instant::now();
    drop(one.stdin.take());
    one.run("wait");
    // 5 s for the notes and 5 s for what `hippo-mem last` shows, not 25 and more.
    assert!(t.elapsed() < Duration::from_secs(18), "{:?}", t.elapsed());
}
