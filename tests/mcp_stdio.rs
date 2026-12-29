//! Drives the real binary over stdio JSON-RPC, keyword-only so it runs offline.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn a_damaged_database_is_told_at_session_start() {
    let dir = std::env::temp_dir().join(format!("hippo-test-damaged-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("memory.db"), "not a database ".repeat(200)).unwrap();
    let hook = |event: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .args(["hook", event])
            .env("HIPPO_HOME", &dir)
            .env_remove("HIPPO_DB")
            .env("HIPPO_NO_MODEL", "1")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let said = hook("session-start");
    assert!(said.contains("not working") && said.contains("is damaged"), "{said}");
    assert_eq!(hook("prompt"), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn serves_tools_over_stdio() {
    let dir = std::env::temp_dir().join(format!("hippo-test-{}", std::process::id()));
    let mut child = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .arg("serve")
        .env("HIPPO_DB", dir.join("t.db"))
        .env("HIPPO_HOME", &dir)
        .env("HIPPO_NO_MODEL", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut rpc = |msg: Value, reply: bool| -> Value {
        writeln!(stdin, "{msg}").unwrap();
        if !reply {
            return Value::Null;
        }
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };
    let init = rpc(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
        true,
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "hippo-mem");
    rpc(json!({"jsonrpc":"2.0","method":"notifications/initialized"}), false);

    let tools = rpc(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}), true);
    let names: Vec<&str> =
        tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for n in ["remember", "recall", "forget", "list"] {
        assert!(names.contains(&n), "missing tool {n}");
    }
    assert!(!names.contains(&"look"), "only hooks call it: it must cost no tokens");

    let mut call = |id: u64, name: &str, args: Value| -> String {
        let r = rpc(
            json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}}),
            true,
        );
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    };
    // Without the encoders there is nothing to say; a hook reads that as `{}`.
    let hook = json!({"event":"PostToolUse","tool":"Bash","input":"{\"command\":\"make x\"}","error":"","session":"s","agent":""});
    assert_eq!(call(90, "look", hook), "{}");
    assert_eq!(call(91, "look", json!({})), "{}");
    assert!(call(3, "remember", json!({"text":"The atlas API listens on port 8080"})).starts_with("saved #"));
    assert!(call(4, "recall", json!({"query":"atlas api port"})).contains("8080"));
    // No match: what is closest.
    let got = call(5, "recall", json!({"query":"staging database password"}));
    assert!(got.starts_with("#1 The atlas API"), "{got}");

    // Secrets are masked before they are stored, and the caller is told.
    let saved = call(6, "remember", json!({"text":"The staging database password is hunter2"}));
    assert!(saved.contains("redacted"), "{saved}");
    let got = call(7, "recall", json!({"query":"staging database password"}));
    assert!(got.contains("[redacted]") && !got.contains("hunter2"), "{got}");

    // Temporary steering: kept for this server's session, with its expiry shown.
    let saved =
        call(8, "remember", json!({"text":"For now, the atlas API runs on port 3001", "expires":"session"}));
    assert!(saved.contains("(this session only)"), "{saved}");
    let got = call(9, "recall", json!({"query":"atlas api port", "k": 5}));
    assert!(got.contains("3001") && got.contains("this session only"), "{got}");
    let saved = call(10, "remember", json!({"text":"The atlas API is frozen", "expires":"7d"}));
    assert!(saved.contains("(until "), "{saved}");
    let bad = rpc(
        json!({"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"remember",
            "arguments":{"text":"The atlas API moves soon","expires":"someday"}}}),
        true,
    );
    assert!(bad.to_string().contains("not a duration"), "{bad}");

    drop(stdin);
    child.wait().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}
