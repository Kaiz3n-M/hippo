//! Model mode against a stand-in for the `claude` command: no network.
#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A fake `claude`: it notes HIPPO_CHILD and its flags, then picks the
/// memories whose text mentions "atlas" (or fails, with FAKE_FAIL set).
fn fake_claude(dir: &Path) -> PathBuf {
    let bin = dir.join("claude");
    std::fs::write(
        &bin,
        r#"#!/bin/sh
echo "child=$HIPPO_CHILD args=$*" >> "$(dirname "$0")/calls.log"
[ -n "$FAKE_FAIL" ] && exit 1
ids=$(grep -o '<memory id="[0-9]*" date="[0-9-]*">[^<]*atlas' | grep -o 'id="[0-9]*"' | grep -o '[0-9]*' | paste -sd, -)
printf '{"is_error":false,"result":"{\\"relevant\\":[%s],\\"answerable\\":true}","usage":{"input_tokens":100,"output_tokens":5},"total_cost_usd":0.0002}' "$ids"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

struct Server {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    id: u64,
}

impl Server {
    fn start(dir: &Path, extra: &[(&str, &str)]) -> Server {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo"));
        c.arg("serve")
            .env("HIPPO_DB", dir.join("t.db"))
            .env("HIPPO_HOME", dir)
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_CHILD")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (k, v) in extra {
            c.env(k, v);
        }
        let mut child = c.spawn().unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut s = Server { child, stdin, stdout, id: 0 };
        s.rpc(
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
            true,
        );
        s.rpc(json!({"jsonrpc":"2.0","method":"notifications/initialized"}), false);
        s
    }

    fn rpc(&mut self, msg: Value, reply: bool) -> Value {
        writeln!(self.stdin, "{msg}").unwrap();
        if !reply {
            return Value::Null;
        }
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn call(&mut self, name: &str, args: Value) -> String {
        self.id += 1;
        let r = self.rpc(
            json!({"jsonrpc":"2.0","id":self.id,"method":"tools/call","params":{"name":name,"arguments":args}}),
            true,
        );
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    }

    fn stop(mut self) {
        drop(self.stdin);
        self.child.wait().unwrap();
    }
}

fn hippo(dir: &Path, args: &[&str], env: &[(&str, &str)], stdin: &str) -> std::process::Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo"));
    c.args(args)
        .env("HIPPO_DB", dir.join("t.db"))
        .env("HIPPO_HOME", dir)
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("HIPPO_CHILD")
        .env_remove("HIPPO_MODE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn recall_uses_the_model_and_falls_back_to_cpu() {
    let dir = std::env::temp_dir().join(format!("hippo-model-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bin = fake_claude(&dir);
    let bin = bin.to_str().unwrap();

    // CPU mode first: the reply every model-mode failure must reproduce.
    let mut s = Server::start(&dir, &[]);
    assert!(s.call("remember", json!({"text":"The atlas API listens on port 8080"})).starts_with("saved #"));
    assert!(
        s.call("remember", json!({"text":"Deploys of the atlas API go out on Tuesdays"}))
            .starts_with("saved #")
    );
    s.call("remember", json!({"text":"The user's dog is called Miso"}));
    let cpu = s.call("recall", json!({"query":"which port does the atlas api use"}));
    let cpu_none = s.call("recall", json!({"query":"what is the staging database password"}));
    s.stop();
    assert!(cpu.contains("8080"), "{cpu}");
    assert!(!std::path::Path::new(&dir.join("calls.log")).exists(), "CPU mode calls no model");

    let model = [("HIPPO_MODE", "model"), ("HIPPO_LLM_COMMAND", bin)];
    let mut s = Server::start(&dir, &model);
    let got = s.call("recall", json!({"query":"which port does the atlas api use"}));
    // The model picked both atlas memories, and only those.
    assert!(got.contains("8080") && got.contains("Tuesdays") && !got.contains("Miso"), "{got}");
    s.stop();
    let calls = std::fs::read_to_string(dir.join("calls.log")).unwrap();
    assert!(
        calls.starts_with("child=1 args=-p --safe-mode --setting-sources  --strict-mcp-config"),
        "{calls}"
    );
    assert!(calls.contains("--tools  --output-format json --model haiku"), "{calls}");

    // A failing model: the CPU replies, byte for byte.
    let failing = [("HIPPO_MODE", "model"), ("HIPPO_LLM_COMMAND", bin), ("FAKE_FAIL", "1")];
    let mut s = Server::start(&dir, &failing);
    assert_eq!(s.call("recall", json!({"query":"which port does the atlas api use"})), cpu);
    assert_eq!(s.call("recall", json!({"query":"what is the staging database password"})), cpu_none);
    s.stop();

    // Stage `deep`: the same here, where a search has nothing to add; and
    // the CPU replies when the model fails.
    let deep = [("HIPPO_MODE", "model"), ("HIPPO_LLM_COMMAND", bin), ("HIPPO_LLM_STAGES", "deep")];
    let mut s = Server::start(&dir, &deep);
    assert_eq!(s.call("recall", json!({"query":"which port does the atlas api use"})), got);
    s.stop();
    let mut s = Server::start(&dir, &[&deep[..], &[("FAKE_FAIL", "1")]].concat());
    assert_eq!(s.call("recall", json!({"query":"which port does the atlas api use"})), cpu);
    assert_eq!(s.call("recall", json!({"query":"what is the staging database password"})), cpu_none);
    s.stop();

    // The daily cap: no call past it, and the CPU reply.
    let capped = [("HIPPO_MODE", "model"), ("HIPPO_LLM_COMMAND", bin), ("HIPPO_LLM_MAX_CALLS", "0")];
    let before = std::fs::read_to_string(dir.join("calls.log")).unwrap().lines().count();
    let mut s = Server::start(&dir, &capped);
    assert_eq!(s.call("recall", json!({"query":"which port does the atlas api use"})), cpu);
    s.stop();
    assert_eq!(std::fs::read_to_string(dir.join("calls.log")).unwrap().lines().count(), before);

    // Usage is logged and shown.
    let stats = String::from_utf8(hippo(&dir, &["stats"], &[], "").stdout).unwrap();
    let n = std::fs::read_to_string(dir.join("calls.log")).unwrap().lines().count();
    assert!(stats.contains(&format!("model calls in all: {n} calls")), "{stats}");
    assert!(stats.contains("  recall: ") && stats.contains("  deep: "), "{stats}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_model_child_never_runs_hippo_hooks_or_server() {
    let dir = std::env::temp_dir().join(format!("hippo-child-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = json!({"session_id":"s1","prompt":"I always use pnpm, never npm, in this repo","cwd":dir})
        .to_string();
    let child = [("HIPPO_CHILD", "1")];
    let out = hippo(&dir, &["-n", "t", "hook", "prompt"], &child, &input);
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().trim().is_empty());
    // Nothing was captured either.
    let list = String::from_utf8(hippo(&dir, &["export"], &[], "").stdout).unwrap();
    assert!(!list.contains("pnpm"), "{list}");
    let out = hippo(&dir, &["serve"], &child, "");
    assert!(!out.status.success());
    // Without the variable the same hook does capture.
    hippo(&dir, &["-n", "t", "hook", "prompt"], &[], &input);
    let list = String::from_utf8(hippo(&dir, &["export"], &[], "").stdout).unwrap();
    assert!(list.contains("pnpm"), "{list}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn consolidate_does_nothing_in_cpu_mode() {
    let dir = std::env::temp_dir().join(format!("hippo-consolidate-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = hippo(&dir, &["consolidate"], &[], "");
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("nothing to do"));
    let _ = std::fs::remove_dir_all(dir);
}

/// `HTTP_PROXY` is common on work machines, and "nothing leaves the machine"
/// must hold there too.
#[test]
fn a_local_model_is_not_reached_through_a_proxy() {
    let dir = std::env::temp_dir().join(format!("hippo-proxy-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let listen = || std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let (proxy, model) = (listen(), listen());
    proxy.set_nonblocking(true).unwrap();
    model.set_nonblocking(true).unwrap();
    let url = |l: &std::net::TcpListener| format!("http://{}", l.local_addr().unwrap());
    let (via, llm) = (url(&proxy), url(&model));
    let mut s = Server::start(
        &dir,
        &[
            ("HIPPO_MODE", "model"),
            ("HIPPO_LLM_PROVIDER", "ollama"),
            ("HIPPO_LLM_MODEL", "stub"),
            ("HIPPO_LLM_URL", &llm),
            ("HIPPO_LLM_TIMEOUT_MS", "500"),
            ("HTTP_PROXY", &via),
            ("ALL_PROXY", &via),
        ],
    );
    s.call("remember", json!({"text":"The atlas API listens on port 8080"}));
    // The stub never answers: the CPU reply. Only who was called matters.
    assert!(s.call("recall", json!({"query":"which port does the atlas api use"})).contains("8080"));
    s.stop();
    assert!(proxy.accept().is_err(), "the proxy was called");
    assert!(model.accept().is_ok(), "the model was not called");
    let _ = std::fs::remove_dir_all(dir);
}

/// Both stages where the model picks: it reads the cues, masked; the agent
/// does not see them; and a playbook comes whole, with its marks.
#[test]
fn cues_and_playbooks_in_the_stages_where_the_model_picks() {
    let dir = std::env::temp_dir().join(format!("hippo-model-cues-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bin = fake_claude(&dir);
    let script = std::fs::read_to_string(&bin).unwrap();
    // What it is sent, kept.
    let script = script.replacen("$(grep", "$(tee -a \"$(dirname \"$0\")/sent.log\" | grep", 1);
    assert!(script.contains("sent.log"), "{script}");
    std::fs::write(&bin, script).unwrap();
    let bin = bin.to_str().unwrap();
    let mut s = Server::start(&dir, &[]);
    s.call(
        "remember",
        json!({"text":"The atlas API listens on 8080","cues":["where do I reach the map service", "zebra door"]}),
    );
    let saved = s.call(
        "remember",
        json!({"text":"Playbook: release atlas\nWhen: ship or publish the atlas API\n1. `atlasctl build`\n\
            2. `atlasctl publish`\nCheck: `atlasctl status`"}),
    );
    assert!(saved.starts_with("saved #2"), "{saved}");
    s.stop();
    let token = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
    let db = rusqlite::Connection::open(dir.join("t.db")).unwrap();
    // As no version stores them: a cue with a secret, a run that went on.
    db.execute_batch(&format!(
        "UPDATE memories SET cues = cues || char(10) || 'token {token}', text = text WHERE id = 1;
         CREATE TABLE IF NOT EXISTS playbook_went_on (id INTEGER PRIMARY KEY, steps TEXT NOT NULL,
             sure INTEGER NOT NULL DEFAULT 1);
         INSERT INTO playbook_went_on VALUES (2, 'atlasctl announce', 1);"
    ))
    .unwrap();
    for stage in ["recall", "deep"] {
        let _ = std::fs::remove_file(dir.join("sent.log"));
        let env = [("HIPPO_MODE", "model"), ("HIPPO_LLM_COMMAND", bin), ("HIPPO_LLM_STAGES", stage)];
        let mut s = Server::start(&dir, &env);
        let got = s.call("recall", json!({"query":"where do I reach the map service of atlas"}));
        assert!(got.contains("#1 The atlas API listens on 8080"), "{stage}: {got}");
        assert!(!got.contains("zebra") && !got.contains("map service"), "{stage}: {got}");
        let sent = std::fs::read_to_string(dir.join("sent.log")).unwrap();
        assert!(
            sent.contains("not something it says: where do I reach the map service. zebra door"),
            "{sent}"
        );
        assert!(sent.contains("token [redacted]") && !sent.contains(&token[4..14]), "{stage}: {sent}");
        let got = s.call("recall", json!({"query":"release atlas"}));
        for part in
            ["1. `atlasctl build`", "2. `atlasctl publish`", "atlasctl status", "INCOMPLETE", "announce"]
        {
            assert!(got.contains(part), "{stage}: no {part} in {got}");
        }
        s.stop();
    }
    let _ = std::fs::remove_dir_all(dir);
}
