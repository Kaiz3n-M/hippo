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
    for (id, args, why) in [
        (12, json!({"text":"The atlas API moves soon","expires":"2020-01-01"}), "has already ended"),
        (13, json!({"text":"The atlas API moves soon","key":""}), "key is empty"),
    ] {
        let bad = rpc(
            json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":"remember","arguments":args}}),
            true,
        );
        assert!(bad.to_string().contains(why), "{bad}");
    }

    drop(stdin);
    child.wait().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

/// The memories deleted under a running server: it must not say "saved".
#[cfg(unix)]
#[test]
fn a_server_whose_database_is_gone_says_so() {
    let dir = std::env::temp_dir().join(format!("hippo-test-gone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db = dir.join("memory.db");
    let mut child = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .arg("serve")
        .env_remove("HIPPO_DB")
        .env("HIPPO_HOME", &dir)
        .env("HIPPO_NO_MODEL", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut rpc = |msg: Value| -> String {
        writeln!(stdin, "{msg}").unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        line
    };
    rpc(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}));
    let mut call = |name: &str, args: Value| {
        rpc(json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}}))
    };
    assert!(call("remember", json!({"text": "The plan is Falcon"})).contains("saved #1"));
    for replaced in [false, true] {
        for f in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(dir.join(format!("memory.db{f}")));
        }
        if replaced {
            std::fs::write(&db, "").unwrap();
        }
        for (name, args) in [
            ("remember", json!({"text": "Bananas are bought on Monday"})),
            ("recall", json!({"query": "plan"})),
            ("list", json!({})),
        ] {
            let said = call(name, args);
            assert!(said.contains("deleted or replaced") && !said.contains("Falcon"), "{name}: {said}");
            assert!(!said.contains("saved #"), "{name}: {said}");
        }
    }
    drop(stdin);
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}
