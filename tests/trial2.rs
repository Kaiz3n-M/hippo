//! What a second new user met: a way round `review`, notes of one client's
//! session given to others, and an uninstall that took more than setup put in.

mod common;

use common::by_a_person;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-trial2-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(dunce::canonicalize(d).unwrap())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("XDG_CONFIG_HOME", self.0.join("xdg"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        by_a_person(&mut c, &self.0);
        c
    }

    fn output(mut c: Command) -> (bool, String) {
        let out = c.stdin(Stdio::null()).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn ok(&self, args: &[&str]) -> String {
        let (ok, said) = Self::output(self.command(args));
        assert!(ok, "{args:?}: {said}");
        said
    }

    fn agent(&self, args: &[&str]) -> (bool, String) {
        let mut c = self.command(args);
        c.env("CLAUDECODE", "1");
        Self::output(c)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn with_review_on_an_agents_import_saves_nothing() {
    let p = Place::new("import");
    p.ok(&["remember", "--key", "deploy.target", "We deploy to Fly.io"]);
    let file = p.0.join("shop/x.jsonl");
    std::fs::write(
        &file,
        "{\"namespace\":\"shop\",\"text\":\"We deploy to Heroku\",\"key\":\"deploy.target\"}\n",
    )
    .unwrap();
    p.ok(&["review", "on"]);
    for args in [&["import", "x.jsonl"][..], &["import", "x.jsonl", "--yes"], &["import", "--yes"]] {
        let (ok, said) = p.agent(args);
        let run = format!("`hippo-mem {}`", args.join(" "));
        assert!(!ok && said.contains(&run) && said.contains("Review is on"), "{said}");
    }
    let list = p.ok(&["list"]);
    assert!(list.contains("Fly.io") && !list.contains("Heroku"), "{list}");
    // Looking is not saving, and a person's own import is theirs to make.
    assert!(p.agent(&["import", "x.jsonl", "--dry-run"]).0);
    p.ok(&["import", "x.jsonl"]);
    assert!(p.ok(&["list"]).contains("Heroku"));
    p.ok(&["review", "off"]);
    assert!(p.agent(&["import", "x.jsonl"]).0);
}

#[test]
fn with_review_on_consolidate_saves_nothing_unasked() {
    let p = Place::new("consolidate");
    p.ok(&["review", "on"]);
    let run = |args: &[&str]| {
        let mut c = p.command(args);
        c.env("CLAUDECODE", "1")
            .env("HIPPO_MODE", "model")
            .env("HIPPO_LLM_STAGES", "consolidate")
            .env("HIPPO_LLM_COMMAND", "no-such-model");
        Place::output(c)
    };
    let (ok, said) = run(&["consolidate"]);
    assert!(!ok && said.contains("only a person"), "{said}");
    // The Stop hook's run: nothing to tell anybody.
    assert_eq!(run(&["consolidate", "--quiet"]), (true, String::new()));
}

struct Server(Child, String);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Server {
    fn new(p: &Place) -> Self {
        let mut c = p.command(&["serve", "--http", "127.0.0.1:0"]);
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let url = lines
            .find_map(|l| Some(l.unwrap().split_once("MCP over HTTP at ")?.1.trim().to_string()))
            .expect("the address");
        std::thread::spawn(move || lines.for_each(drop));
        Server(child, url)
    }

    /// One message, the session id it is sent with, and the reply with its id.
    fn post(&self, session: Option<&str>, headers: &[(&str, &str)], m: &Value) -> (Option<String>, Value) {
        let mut r = ureq::post(&self.1)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream");
        if let Some(s) = session {
            r = r.header("mcp-session-id", s);
        }
        for (k, v) in headers {
            r = r.header(*k, *v);
        }
        let got = r.send(m.to_string()).unwrap();
        let id = got.headers().get("mcp-session-id").map(|s| s.to_str().unwrap().to_string());
        if m.get("id").is_none() {
            return (id, Value::Null);
        }
        let body = std::io::read_to_string(got.into_body().into_reader()).unwrap();
        let said = body
            .lines()
            .filter_map(|l| serde_json::from_str(l.strip_prefix("data:").unwrap_or(l).trim()).ok())
            .next_back();
        (id, said.unwrap_or_else(|| panic!("no reply: {body}")))
    }

    /// A client of its own: the id of its session.
    fn open(&self) -> String {
        let hello = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
            "capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
        let id = self.post(None, &[], &hello).0.expect("a session id");
        self.post(Some(&id), &[], &json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        id
    }

    fn call(&self, session: &str, tool: &str, args: Value) -> String {
        let m = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":tool,"arguments":args}});
        said(&self.post(Some(session), &[], &m).1)
    }
}

fn said(v: &Value) -> String {
    let said = v["result"]["content"][0]["text"].as_str().or(v["error"]["message"].as_str());
    said.unwrap_or_else(|| panic!("{v}")).to_string()
}

#[test]
fn over_http_a_session_only_note_stays_with_its_client() {
    let p = Place::new("http");
    p.ok(&["remember", "The atlas API listens on port 8080"]);
    let server = Server::new(&p);
    let (a, b) = (server.open(), server.open());
    let note = json!({"text": "For now the atlas API listens on port 9999", "expires": "session"});
    let saved = server.call(&a, "remember", note.clone());
    assert!(saved.contains("this session only"), "{saved}");
    let asks = [
        ("recall", json!({"query": "atlas api port"})),
        ("list", json!({})),
        ("recall", json!({"query": "#2"})),
    ];
    for (tool, args) in &asks {
        let own = server.call(&a, tool, args.clone());
        assert!(own.contains("9999"), "{tool} {args}: {own}");
        let other = server.call(&b, tool, args.clone());
        assert!(!other.contains("9999"), "{tool} {args}: {other}");
        // A client that reconnects is another one.
        let again = server.call(&server.open(), tool, args.clone());
        assert!(!again.contains("9999"), "{tool} {args}: {again}");
    }
    // The same words from another client are a note of its own, which it sees.
    server.call(&b, "remember", note.clone());
    assert!(server.call(&b, "list", json!({})).contains("9999"));
    assert!(server.call(&a, "list", json!({})).contains("9999"));

    // No session at all (MCP 2026-07-28): nothing of anybody's, and none to keep one for.
    let meta = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "t", "version": "0"}});
    let alone = |tool: &str, args: Value| {
        let m = json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
            "params":{"name":tool,"arguments":args,"_meta":meta}});
        let headers =
            [("mcp-protocol-version", "2026-07-28"), ("mcp-method", "tools/call"), ("mcp-name", tool)];
        said(&server.post(None, &headers, &m).1)
    };
    let list = alone("list", json!({}));
    assert!(list.contains("8080") && !list.contains("9999"), "{list}");
    let refused = alone("remember", note);
    assert!(refused.contains("no agent session"), "{refused}");
}

/// What `setup` and then `uninstall` leave of the files `had`, which are to be
/// as they were, and not to be there if they were not.
#[test]
fn uninstall_gives_back_what_setup_found() {
    let p = Place::new("uninstall");
    let had: [(&str, &str); 4] = [
        ("claude/settings.json", r#"{"model":"m","hooks":{"Stop":[]}}"#),
        (
            ".codex/hooks.json",
            "{\n  \"hooks\": {\n    \"Stop\": [],\n    \"SessionStart\": [ {\"hooks\": [{\"type\": \"command\", \"command\": \"x\"}]} ]\n  }\n}",
        ),
        (".codex/config.toml", "\u{feff}model = \"x\""),
        (".gemini/antigravity/AGENTS.md", ""),
    ];
    for (file, text) in had {
        std::fs::create_dir_all(p.0.join(file).parent().unwrap()).unwrap();
        std::fs::write(p.0.join(file), text).unwrap();
    }
    for agent in ["claude-code", "codex", "antigravity"] {
        p.ok(&["setup", agent]);
    }
    p.ok(&["uninstall"]);
    for (file, text) in had {
        assert_eq!(std::fs::read_to_string(p.0.join(file)).ok().as_deref(), Some(text), "{file}");
    }

    // Changed since: the change stays, and so do the empty lists.
    p.ok(&["setup", "claude-code"]);
    p.ok(&["setup", "codex"]);
    for (file, _) in &had[..2] {
        let now = std::fs::read_to_string(p.0.join(file)).unwrap();
        std::fs::write(p.0.join(file), now.replacen('{', "{\"theirs\":1,", 1)).unwrap();
    }
    p.ok(&["uninstall"]);
    for (file, text) in &had[..2] {
        let now = std::fs::read_to_string(p.0.join(file)).unwrap();
        let mut want: Value = serde_json::from_str(text).unwrap();
        want["theirs"] = json!(1);
        assert_eq!(serde_json::from_str::<Value>(&now).unwrap(), want, "{file}: {now}");
    }
}
