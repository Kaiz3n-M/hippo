//! A search while another process holds the database: the real program over
//! stdio. Keyword search only, so it runs offline.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn recall_does_not_wait_to_write_down_what_it_did() {
    let dir = std::env::temp_dir().join(format!("hippo-busy-recall-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["shop/.git", "hippo"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let dir = dunce::canonicalize(dir).unwrap();
    let hippo = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy();
            if name.starts_with("HIPPO_") || name.starts_with("CLAUDE") {
                c.env_remove(&k);
            }
        }
        c.current_dir(dir.join("shop"))
            .env("HOME", &dir)
            .env("USERPROFILE", &dir)
            .env("HIPPO_HOME", dir.join("hippo"))
            .env("CLAUDE_CONFIG_DIR", dir.join("claude"))
            .env("HIPPO_NO_MODEL", "1");
        c
    };
    let mut child = hippo()
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut id = 0;
    let mut rpc = |method: &str, params: Value| -> Value {
        id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(stdin, "{msg}").unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };
    rpc(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "t", "version": "0"}}),
    );
    let mut call = |name: &str, args: Value| -> (String, Duration) {
        let t = Instant::now();
        let r = rpc("tools/call", json!({"name": name, "arguments": args}));
        (r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string(), t.elapsed())
    };
    call("remember", json!({"text": "The atlas API listens on port 8080"}));
    call("remember", json!({"text": "The quokka job runs at noon"}));

    let db = rusqlite::Connection::open(dir.join("hippo/memory.db")).unwrap();
    // News the reply would also note as told: both writes it makes after a search.
    let told = db.execute("UPDATE project_dirs SET told = 0", []).unwrap();
    assert_eq!(told, 1, "the server noted its folder");
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let (found, took) = call("recall", json!({"query": "atlas api port"}));
    assert!(found.contains("8080"), "{found}");
    // 5 s and more before; the margin is for a slow machine.
    assert!(took < Duration::from_secs(4), "{took:?}");
    let (found, took) = call("recall", json!({"query": "quokka job"}));
    assert!(found.contains("noon") && took < Duration::from_secs(4), "{took:?}\n{found}");
    db.execute_batch("COMMIT").unwrap();

    // What was put off goes with the next note, or when the server ends.
    let notes = || -> i64 {
        db.query_row("SELECT count(*) FROM receipts WHERE via = 'recall'", [], |r| r.get(0)).unwrap_or(0)
    };
    assert_eq!(notes(), 0);
    drop(stdin);
    assert!(child.wait().unwrap().success());
    assert_eq!(notes(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A team file that changed while another process holds the database: what it
/// deletes or replaces is not shown, and it is not waited for.
#[test]
fn a_changed_team_file_is_heeded_without_waiting() {
    let dir = std::env::temp_dir().join(format!("hippo-busy-team-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["shop/.git", "shop/.hippo", "hippo"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let dir = dunce::canonicalize(dir).unwrap();
    let file = dir.join("shop/.hippo/memories.jsonl");
    let line = |id: &str, at: u32, text: &str, more: Value| -> String {
        let mut v = json!({"id": id, "at": at, "text": text});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        format!("{v}\n")
    };
    let secret = "The badger vault opens with the word marmalade";
    let port = "The badger API listens on port 7001";
    let kept = "The badger cron runs at dawn";
    let before = [
        line("s1", 1_700_000_000, secret, json!({})),
        line("p1", 1_700_000_001, port, json!({"key": "badger.port"})),
        line("k1", 1_700_000_002, kept, json!({})),
    ];
    std::fs::write(&file, before.concat()).unwrap();

    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
    for (k, _) in std::env::vars_os() {
        let name = k.to_string_lossy();
        if name.starts_with("HIPPO_") || name.starts_with("CLAUDE") {
            c.env_remove(&k);
        }
    }
    let mut child = c
        .current_dir(dir.join("shop"))
        .env("HOME", &dir)
        .env("USERPROFILE", &dir)
        .env("HIPPO_HOME", dir.join("hippo"))
        .env("CLAUDE_CONFIG_DIR", dir.join("claude"))
        .env("HIPPO_NO_MODEL", "1")
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut id = 0;
    let mut rpc = |method: &str, params: Value| -> Value {
        id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(stdin, "{msg}").unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };
    rpc(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "t", "version": "0"}}),
    );
    let mut call = |name: &str, args: Value| -> (String, Duration) {
        let t = Instant::now();
        let r = rpc("tools/call", json!({"name": name, "arguments": args}));
        (r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string(), t.elapsed())
    };
    let (listed, _) = call("list", json!({}));
    assert!([secret, port, kept].iter().all(|t| listed.contains(t)), "{listed}");

    let number = |text: &str| -> String {
        let line = listed.lines().find(|l| l.contains(text)).unwrap();
        line.split_whitespace().next().unwrap().to_string()
    };
    let (of_secret, of_port) = (number(secret), number(port));

    // A teammate takes the secret back, moves the port and adds a note.
    let moved = "The badger API listens on port 7002";
    let added = "The badger logs are in the cellar";
    let after = [
        format!("{}\n", json!({"id": "s1", "deleted": true})),
        line("p1", 1_700_000_001, port, json!({"key": "badger.port", "superseded_by": "p2"})),
        line("p2", 1_800_000_000, moved, json!({"key": "badger.port"})),
        before[2].clone(),
        line("n1", 1_800_000_001, added, json!({})),
    ]
    .concat();
    std::fs::write(&file, &after).unwrap();
    let db = rusqlite::Connection::open(dir.join("hippo/memory.db")).unwrap();
    let rows = || -> i64 {
        db.query_row("SELECT count(*) FROM memories WHERE superseded_by IS NULL", [], |r| r.get(0)).unwrap()
    };
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    for (name, args) in [
        ("list", json!({})),
        ("recall", json!({"query": "badger vault word api port logs cron"})),
        ("recall", json!({"query": of_secret})),
        ("recall", json!({"query": of_port})),
    ] {
        let (r, took) = call(name, args.clone());
        // 15 s before; the margin is for a slow machine.
        assert!(took < Duration::from_secs(5), "{name} {args}: {took:?}");
        assert!(!r.contains("marmalade") && !r.contains("7001"), "{name} {args}\n{r}");
        assert!(!r.contains("7002") && !r.contains("cellar"), "{name} {args}\n{r}");
        assert!(r.contains("not in yet"), "{name} {args}\n{r}");
        // Of a replaced one it does not say that there is none.
        if args["query"] == of_port.as_str() {
            assert!(r.contains("was replaced by a note that is not in yet"), "{r}");
        }
        assert_eq!(r.contains(kept), !args.to_string().contains('#'), "{name} {args}\n{r}");
    }
    // Only the copy had it.
    assert_eq!(rows(), 3);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), after);
    db.execute_batch("COMMIT").unwrap();

    let (listed, _) = call("list", json!({}));
    assert!([moved, added, kept].iter().all(|t| listed.contains(t)), "{listed}");
    assert!(!listed.contains("marmalade") && !listed.contains("7001") && !listed.contains("not in yet"));
    assert_eq!(rows(), 3);
    drop(stdin);
    assert!(child.wait().unwrap().success());
    let _ = std::fs::remove_dir_all(&dir);
}
