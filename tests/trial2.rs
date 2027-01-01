//! What a second new user met: a way round `review`, notes of one client's
//! session given to others, and an uninstall that took more than setup put in.

mod common;

use common::by_a_person;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Lines, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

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
        assert!(ok || Self::only_no_claude(args, &said), "{args:?}: {said}");
        said
    }

    /// Where Claude Code is not installed, as on GitHub, its hooks are set up
    /// and the command ends with an error about its server.
    fn only_no_claude(args: &[&str], said: &str) -> bool {
        args.starts_with(&["setup", "claude-code"])
            && said.contains("NOT registered, `claude` is not on PATH")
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
    assert!(!run(&["consolidate", "--quiet"]).0);
    // The Stop hook's run: nothing to tell anybody.
    assert_eq!(run(&["consolidate", "--quiet", "--background"]), (true, String::new()));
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

/// An agent's own `serve` over stdio.
struct Stdio2(Child, ChildStdin, Lines<BufReader<ChildStdout>>);

impl Drop for Stdio2 {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Stdio2 {
    fn new(p: &Place) -> Self {
        let mut c = p.command(&["serve"]);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut child = c.spawn().unwrap();
        let (to, from) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let mut s = Stdio2(child, to, BufReader::new(from).lines());
        s.send(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
            "capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
        );
        s.say(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        s
    }

    fn say(&mut self, m: &Value) {
        writeln!(self.1, "{m}").unwrap();
    }

    fn send(&mut self, m: &Value) -> Value {
        self.say(m);
        serde_json::from_str(&self.2.next().unwrap().unwrap()).unwrap()
    }

    fn call(&mut self, tool: &str, args: Value) -> String {
        said(&self.send(&json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":tool,"arguments":args}})))
    }
}

/// `a` has three notes for its session only; nothing `b` can call gets at them.
fn apart(
    p: &Place,
    sure: bool,
    a: &mut dyn FnMut(&str, Value) -> String,
    b: &mut dyn FnMut(&str, Value) -> String,
) {
    let mine = |text: &str, key: Option<&str>| match key {
        Some(k) => json!({"text": text, "key": k, "expires": "session"}),
        None => json!({"text": text, "expires": "session"}),
    };
    assert!(a("remember", mine("For now the zanzibar port is 9999", Some("port"))).starts_with("saved #1"));
    assert!(a("remember", mine("For now the zanzibar host is kappa", Some("host"))).starts_with("saved #2"));
    let plain = "The zanzibar build runs on the old runner today";
    assert!(a("remember", mine(plain, None)).starts_with("saved #3"));
    let mut check = |tool: &str, args: Value| {
        let said = b(tool, args.clone());
        // Its own words come back to it; nothing that only `a` said.
        for word in ["9999", "kappa", "old runner"] {
            assert!(!said.contains(word) || args.to_string().contains(word), "{tool} {args}: {said}");
        }
        said
    };
    for args in [json!({"query": "zanzibar port host build"}), json!({"query": "#1"}), json!({"query": "#3"})]
    {
        check("recall", args);
    }
    check("list", json!({}));
    check("list", json!({"key_prefix": "port"}));
    // Where the server knows its session, not by number either.
    for n in [1, 3].into_iter().filter(|_| sure) {
        let said = check("forget", json!({"id": n}));
        assert_eq!(said, format!("no memory #{n} here"));
        assert_eq!(check("forget", json!({"id": n, "older": "delete"})), format!("no memory #{n} here"));
        let replaced = check("remember", json!({"text": "The zanzibar thing moved", "replaces": n}));
        assert!(replaced.contains(&format!("memory #{n} not found")), "{replaced}");
    }
    assert_eq!(check("forget", json!({"key": "port"})), "no memory under port");
    assert_eq!(check("forget", json!({"key": "host", "older": "restore"})), "no memory under host");
    // The key is free, and the same words are not "already known".
    let said = check("remember", json!({"text": "The zanzibar port is 8080", "key": "port"}));
    assert!(said.starts_with("saved #4") && !said.contains("replaced"), "{said}");
    let said = check("remember", json!({"text": plain}));
    assert!(said.starts_with("saved #5") && !said.contains("similar"), "{said}");
    check("forget", json!({"id": 4}));

    let own = a("list", json!({}));
    assert!(own.contains("9999") && own.contains("kappa") && own.contains("old runner"), "{own}");
    // The user sees and deletes all of it.
    let all = p.ok(&["list"]);
    assert!(all.contains("9999") && all.contains("kappa"), "{all}");
    p.ok(&["forget", "host"]);
    assert!(!p.ok(&["list"]).contains("kappa"));
}

#[test]
fn another_sessions_note_is_not_there_over_stdio() {
    let p = Place::new("stdio");
    let (mut a, mut b) = (Stdio2::new(&p), Stdio2::new(&p));
    apart(&p, false, &mut |t, x| a.call(t, x), &mut |t, x| b.call(t, x));
}

#[test]
fn another_sessions_note_is_not_there_over_http() {
    let p = Place::new("http-keys");
    let server = Server::new(&p);
    let (a, b) = (server.open(), server.open());
    apart(&p, true, &mut |t, x| server.call(&a, t, x), &mut |t, x| server.call(&b, t, x));
}

/// Review on: a value that waits and is accepted leaves another session's note.
#[test]
fn what_is_accepted_leaves_another_sessions_note() {
    let p = Place::new("accept");
    let (mut a, mut b) = (Stdio2::new(&p), Stdio2::new(&p));
    a.call("remember", json!({"text": "For now the port is 9999", "key": "port", "expires": "session"}));
    p.ok(&["review", "on"]);
    let said = b.call("remember", json!({"text": "The port is 8080", "key": "port"}));
    assert!(said.contains("waits as w1"), "{said}");
    p.ok(&["review", "accept", "w1"]);
    let list = p.ok(&["list"]);
    assert!(list.contains("9999") && list.contains("8080"), "{list}");
    // By number, from a server unsure of its session, it waits and then replaces.
    let said = b.call("remember", json!({"text": "The port is 8081", "replaces": 1}));
    assert!(said.contains("waits as w2"), "{said}");
    p.ok(&["review", "accept", "w2"]);
    let list = p.ok(&["list"]);
    assert!(!list.contains("9999") && list.contains("8081"), "{list}");
}

/// Two sessions in one project, and servers that can't tell which is theirs: the
/// number that the agent was shown still works.
#[test]
fn by_number_a_server_unsure_of_its_session_reaches_the_note() {
    let p = Place::new("number");
    let (mut a, mut b) = (Stdio2::new(&p), Stdio2::new(&p));
    let note = |t: &str| json!({"text": t, "key": "port", "expires": "session"});
    a.call("remember", note("For now the port is 9999"));
    let said =
        b.call("remember", json!({"text": "For now the port is 7777", "replaces": 1, "expires": "session"}));
    assert!(said.starts_with("saved #2 (this session only), replaced #1"), "{said}");
    // It stays its session's: `a` has it, and `b`'s own list does not.
    let own = a.call("list", json!({}));
    assert!(own.contains("7777") && !own.contains("9999"), "{own}");
    assert_eq!(b.call("list", json!({})), "no memory");
    // A lasting one in its place is everybody's.
    let said = b.call("remember", json!({"text": "The port is 8080", "replaces": 2}));
    assert!(said.starts_with("saved #3") && !said.contains("this session only"), "{said}");
    a.call("remember", json!({"text": "For now the host is kappa", "expires": "session"}));
    assert!(b.call("forget", json!({"id": 4, "older": "delete"})).starts_with("forgot #4"));
    assert!(!a.call("list", json!({})).contains("kappa"));
}

/// Agents without Claude Code's follow: their hooks tell a new session after
/// `/clear`, and the server does not know of it.
#[test]
fn after_clear_the_note_that_the_hook_named_can_be_replaced_and_forgotten() {
    let p = Place::new("clear");
    let hook = |event: &str, session: &str| {
        let mut c = p.command(&["hook", event]);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        let cwd = p.0.join("shop");
        let said = json!({"session_id": session, "cwd": cwd, "prompt": "For now, skip the integration \
            tests."});
        writeln!(child.stdin.take().unwrap(), "{said}").unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    hook("session-start", "one");
    let mut a = Stdio2::new(&p);
    a.call("remember", json!({"text": "The build is green"}));
    a.call("list", json!({}));
    let mine = |text: &str| json!({"text": text, "expires": "session"});
    // The server now holds to session "one".
    a.call("remember", mine("For now the zanzibar host is kappa"));
    hook("session-start", "two");
    let named = hook("prompt", "two");
    assert!(named.contains("#3"), "{named}");
    let said = a.call(
        "remember",
        json!({"text": "For now the port is 7777", "replaces": 3,
        "expires": "session"}),
    );
    assert!(said.contains("replaced #3"), "{said}");
    assert!(a.call("forget", json!({"id": 4, "older": "delete"})).starts_with("forgot #4"));
    assert!(!p.ok(&["list"]).contains("7777"));
}

/// `setup --no-hooks` after `setup` takes the hooks out as a removal would.
#[test]
fn no_hooks_after_hooks_gives_the_hook_files_back() {
    let p = Place::new("nohooks");
    let had = [
        ("cursor", ".cursor/hooks.json", r#"{"hooks":{}}"#),
        ("codex", ".codex/hooks.json", r#"{"hooks":{"Stop":[]}}"#),
        ("claude-code", "claude/settings.json", r#"{"hooks":{"Stop":[]}}"#),
    ];
    for (agent, file, text) in had {
        std::fs::create_dir_all(p.0.join(file).parent().unwrap()).unwrap();
        std::fs::write(p.0.join(file), text).unwrap();
        p.ok(&["setup", agent]);
        p.ok(&["setup", agent, "--no-hooks"]);
        assert_eq!(std::fs::read_to_string(p.0.join(file)).ok().as_deref(), Some(text), "{file}");
        p.ok(&["setup", agent, "--remove"]);
        assert_eq!(std::fs::read_to_string(p.0.join(file)).ok().as_deref(), Some(text), "{file}");
    }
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

    // Changed since: only hippo's entries go, and nothing of the copy comes back.
    p.ok(&["setup", "claude-code"]);
    p.ok(&["setup", "codex"]);
    for (file, _) in &had[..2] {
        let now = std::fs::read_to_string(p.0.join(file)).unwrap();
        std::fs::write(p.0.join(file), now.replacen('{', "{\"theirs\":1,", 1)).unwrap();
    }
    p.ok(&["uninstall"]);
    for (file, _) in &had[..2] {
        let now = std::fs::read_to_string(p.0.join(file)).unwrap();
        assert!(now.contains("theirs") && !now.contains("hippo"), "{file}: {now}");
    }
}

/// A comment with a token that the user deleted after setup stays deleted, for each
/// agent whose config can hold one.
#[test]
fn uninstall_brings_back_nothing_deleted_since_setup() {
    let p = Place::new("deleted");
    let app = match () {
        _ if cfg!(target_os = "macos") => "Library/Application Support",
        _ if cfg!(windows) => "AppData/Roaming",
        _ => "xdg",
    };
    let zed = if cfg!(windows) { "AppData/Roaming/Zed" } else { "xdg/zed" };
    let map = |key: &str| format!("{{\n  \"{key}\": {{\n    // TOKEN=hunter2\n  }}\n}}\n");
    let hooks = "{\n  \"hooks\": {\n    \"Stop\": [\n      // TOKEN=hunter2\n    ]\n  }\n}\n".to_string();
    let cases = [
        ("cursor", ".cursor/mcp.json".to_string(), map("mcpServers")),
        ("claude-desktop", format!("{app}/Claude/claude_desktop_config.json"), map("mcpServers")),
        ("vscode", format!("{app}/Code/User/mcp.json"), map("servers")),
        ("zed", format!("{zed}/settings.json"), map("context_servers")),
        ("gemini", ".gemini/settings.json".to_string(), map("mcpServers")),
        ("claude-code", "claude/settings.json".to_string(), hooks.clone()),
        ("codex", ".codex/hooks.json".to_string(), hooks),
        ("codex", ".codex/config.toml".to_string(), "# TOKEN=hunter2\nmodel = \"x\"\n".to_string()),
    ];
    for (agent, file, had) in cases {
        let path = p.0.join(&file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &had).unwrap();
        let run = |args: &[&str]| {
            let mut c = p.command(args);
            c.env("APPDATA", p.0.join("AppData/Roaming"));
            let (ok, said) = Place::output(c);
            assert!(ok || Place::only_no_claude(args, &said), "{args:?}: {said}");
        };
        run(&["setup", agent]);
        let now = std::fs::read_to_string(&path).unwrap();
        assert!(now.contains("hunter2") && now.contains("hippo"), "{file}: {now}");
        let without: String = now.split_inclusive('\n').filter(|l| !l.contains("hunter2")).collect();
        std::fs::write(&path, without).unwrap();
        run(&["setup", agent, "--remove"]);
        let left = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(!left.contains("hunter2") && !left.contains("hippo"), "{file}: {left}");
    }
}

/// With options, and with the program at another path than now.
#[test]
fn uninstall_gives_back_after_setup_with_options_and_from_elsewhere() {
    let p = Place::new("options");
    let (claude, codex) = (p.0.join("claude/settings.json"), p.0.join(".codex/config.toml"));
    for (file, had) in [(&claude, "{\"hooks\":{\"Stop\":[]}}"), (&codex, "model = \"x\"")] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, had).unwrap();
    }
    p.ok(&["setup", "claude-code", "--all-notes", "9000", "--first-note"]);
    // A backslash in it, as every path on Windows has.
    let other =
        p.0.join(if cfg!(windows) { "bin" } else { "b\\in" })
            .join(format!("hippo-mem{}", std::env::consts::EXE_SUFFIX));
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_hippo-mem"), &other).unwrap();
    let mut c = p.command(&[]);
    let mut there = Command::new(&other);
    there.args(["setup", "codex"]).current_dir(p.0.join("shop"));
    for (k, v) in c.get_envs() {
        match v {
            Some(v) => there.env(k, v),
            None => there.env_remove(k),
        };
    }
    let (ok, said) = Place::output(there);
    assert!(ok, "{said}");
    c = p.command(&["uninstall"]);
    assert!(Place::output(c).0);
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), "{\"hooks\":{\"Stop\":[]}}");
    assert_eq!(std::fs::read_to_string(&codex).unwrap(), "model = \"x\"");
}
