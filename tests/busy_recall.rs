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
