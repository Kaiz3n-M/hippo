//! A lesson saved with `avoid`, through the real binary: the next session's
//! first wrong call is stopped, once; all others pass without a word.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

fn hippo(home: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
    c.args(args)
        .env("HIPPO_HOME", home)
        .env("HIPPO_NO_MODEL", "1")
        .env("HIPPO_STOP_MISTAKES", "1")
        .env_remove("HIPPO_DB");
    c.current_dir(home).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    c
}

fn before(home: &Path, session: &str, tool: &str, input: &Value) -> String {
    by(home, session, None, tool, input)
}

/// `agent`: a subagent of the session.
fn by(home: &Path, session: &str, agent: Option<&str>, tool: &str, input: &Value) -> String {
    let mut c = hippo(home, &["hook", "pre-tool"]).spawn().unwrap();
    let ev = json!({"session_id": session, "cwd": home, "hook_event_name": "PreToolUse", "tool_name": tool,
                    "tool_input": input, "agent_id": agent});
    c.stdin.take().unwrap().write_all(ev.to_string().as_bytes()).unwrap();
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

fn remember(home: &Path, args: &[Value]) -> Vec<String> {
    let mut c = hippo(home, &["serve"]).spawn().unwrap();
    let (mut stdin, mut out) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
    let mut rpc = |id: usize, method: &str, params: Value| -> Value {
        writeln!(stdin, "{}", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .unwrap();
        let mut l = String::new();
        out.read_line(&mut l).unwrap();
        serde_json::from_str(&l).unwrap()
    };
    let info = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}});
    rpc(0, "initialize", info);
    let texts = args.iter().enumerate().map(|(i, a)| {
        let r = rpc(i + 1, "tools/call", json!({"name": "remember", "arguments": a}));
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    });
    let texts = texts.collect();
    drop(stdin);
    c.wait().unwrap();
    texts
}

#[test]
fn a_known_mistake_is_stopped_once_per_session() {
    let home = std::env::temp_dir().join(format!("hippo-guards-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let wrong = json!({"command": "cd api && alembic upgrade head"});
    assert_eq!(before(&home, "a", "Bash", &wrong), "", "no store yet");
    let said = remember(
        &home,
        &[
            json!({"text": "Run migrations with DB_ROLE=migrator: the app role may not change the schema",
                   "avoid": "alembic upgrade unless DB_ROLE=migrator"}),
            json!({"text": "Commit often", "avoid": "git"}),
        ],
    );
    assert!(!said[0].contains("avoid was not kept"), "{said:?}");
    assert!(said[1].contains("avoid was not kept"), "{said:?}");

    for ok in ["alembic history", "git status", "DB_ROLE=migrator alembic upgrade head"] {
        assert_eq!(before(&home, "a", "Bash", &json!({"command": ok})), "", "{ok}");
    }
    let v: Value = serde_json::from_str(&before(&home, "a", "Bash", &wrong)).unwrap();
    let h = &v["hookSpecificOutput"];
    assert_eq!((&h["hookEventName"], &h["permissionDecision"]), (&json!("PreToolUse"), &json!("deny")));
    assert!(h["permissionDecisionReason"].as_str().unwrap().contains("the app role may not change"), "{v}");
    assert_eq!(before(&home, "a", "Bash", &wrong), "", "the second time it goes through");
    assert_ne!(before(&home, "b", "Bash", &wrong), "", "another session");
    let mut off = hippo(&home, &["hook", "pre-tool"]).env("HIPPO_STOP_MISTAKES", "0").spawn().unwrap();
    let ev = json!({"session_id": "off", "cwd": home, "tool_name": "Bash", "tool_input": wrong});
    off.stdin.take().unwrap().write_all(ev.to_string().as_bytes()).unwrap();
    assert!(off.wait_with_output().unwrap().stdout.is_empty(), "switched off");
    // Off, `remember` does not speak of it.
    for (on, n) in [("1", 1), ("0", 0)] {
        let mut c = hippo(&home, &["serve"]).env("HIPPO_STOP_MISTAKES", on).spawn().unwrap();
        let info = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}});
        for m in [
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": info}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        ] {
            writeln!(c.stdin.as_mut().unwrap(), "{m}").unwrap();
        }
        let mut lines = BufReader::new(c.stdout.take().unwrap()).lines();
        let tools = lines.nth(1).unwrap().unwrap();
        assert!(tools.contains("cues"));
        assert_eq!(tools.matches("\"avoid\"").count(), n, "{on}");
        drop(c.stdin.take());
        c.wait().unwrap();
    }
    // Replaced: it ends with the old memory, and the reply says so.
    let said = remember(
        &home,
        &[json!({"text": "Migrations run in CI only, nobody runs them by hand", "replaces": 1})],
    );
    assert!(said[0].contains("also stopped `alembic upgrade unless DB_ROLE=migrator`"), "{said:?}");
    assert_eq!(before(&home, "d", "Bash", &wrong), "");
    let again =
        json!({"text": "The app role must not be used for schema changes", "avoid": "alembic upgrade"});
    let said = remember(&home, &[again]);
    let id: String = said[0].split('#').nth(1).unwrap().chars().take_while(char::is_ascii_digit).collect();
    assert_ne!(before(&home, "e", "Bash", &wrong), "", "{said:?}");
    // Forgotten with its memory.
    assert!(hippo(&home, &["forget", &id]).stdin(Stdio::null()).status().unwrap().success());
    assert_eq!(before(&home, "c", "Bash", &wrong), "");
    let _ = std::fs::remove_dir_all(&home);
}

/// Seen in real sessions: a subagent's stop, calls sent in one message, other
/// hooks that write the session's state at the same moment, and compaction.
#[test]
fn who_has_not_read_the_note_is_stopped_too() {
    let home = std::env::temp_dir().join(format!("hippo-guards-who-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    remember(&home, &[json!({"text": "Run ./t.sh with --serial", "avoid": "./t.sh unless --serial"})]);
    let (unit, api) = (json!({"command": "./t.sh unit"}), json!({"command": "./t.sh api"}));
    let wait = || std::thread::sleep(std::time::Duration::from_millis(1100));

    // Sent together: neither has seen the reason.
    let sent = std::time::Instant::now();
    assert_ne!(before(&home, "a", "Bash", &unit), "");
    let second = before(&home, "a", "Bash", &api);
    // Together is within a second, which a busy machine can miss.
    assert!(!second.is_empty() || sent.elapsed().as_secs_f64() > 1.0, "in the same message");
    wait();
    assert_eq!(before(&home, "a", "Bash", &json!({"command": "./t.sh all"})), "", "it knows by now");
    // A subagent knows nothing of it, and what it is told stays with it.
    assert_ne!(by(&home, "a", Some("s1"), "Bash", &unit), "");
    assert_ne!(before(&home, "b", "Bash", &unit), "");
    assert_ne!(by(&home, "c", Some("s1"), "Bash", &unit), "");
    assert_ne!(before(&home, "c", "Bash", &api), "", "only the subagent was stopped");
    // The very same call passes, whatever became of the state file.
    let _ = std::fs::remove_dir_all(home.join("sessions"));
    assert_eq!(before(&home, "b", "Bash", &unit), "");

    // After compaction the note may be gone; after a resume it is not.
    for (source, stopped) in [("resume", false), ("compact", true)] {
        wait();
        let mut c = hippo(&home, &["hook", "session-start"]).spawn().unwrap();
        let ev = json!({"session_id": "a", "cwd": home, "source": source});
        c.stdin.take().unwrap().write_all(ev.to_string().as_bytes()).unwrap();
        c.wait_with_output().unwrap();
        assert_eq!(
            !before(&home, "a", "Bash", &json!({"command": "./t.sh one"})).is_empty(),
            stopped,
            "{source}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// A compaction takes the lesson out of the context, so the mistake is stopped
/// again, also where another process was writing just then.
#[test]
fn a_mistake_is_stopped_again_after_a_compaction_under_a_lock() {
    stopped_again("lock", false);
}

/// The hook goes by a copy of the database then.
#[test]
fn and_where_a_changed_team_file_waits_too() {
    stopped_again("lock-team", true);
}

fn stopped_again(name: &str, team: bool) {
    let home = std::env::temp_dir().join(format!("hippo-guards-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join(".git")).unwrap();
    std::fs::create_dir_all(home.join(".hippo")).unwrap();
    let wrong = json!({"command": "alembic upgrade head"});
    remember(
        &home,
        &[json!({"text": "Run migrations with DB_ROLE=migrator: the app role may not change the schema",
                 "avoid": "alembic upgrade unless DB_ROLE=migrator"})],
    );
    assert_ne!(before(&home, "a", "Bash", &wrong), "");
    assert_eq!(before(&home, "a", "Bash", &wrong), "");
    let db = rusqlite::Connection::open(home.join("memory.db")).unwrap();
    if team {
        let note = json!({"id": "t1", "at": 1_700_000_000, "text": "The depot opens at seven"});
        std::fs::write(home.join(".hippo/memories.jsonl"), format!("{note}\n")).unwrap();
    }
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let mut c = hippo(&home, &["hook", "session-start"]).spawn().unwrap();
    let ev = json!({"session_id": "a", "cwd": home, "hook_event_name": "SessionStart", "source": "compact"});
    c.stdin.take().unwrap().write_all(ev.to_string().as_bytes()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    db.execute_batch("COMMIT").unwrap();
    assert!(c.wait_with_output().unwrap().status.success());
    assert_ne!(before(&home, "a", "Bash", &wrong), "", "the lesson is gone from the context");
    let _ = std::fs::remove_dir_all(&home);
}
