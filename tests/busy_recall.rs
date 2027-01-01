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

/// The same for the hooks, the server's second look and the command line: none of
/// them shows what a changed team file deletes or replaces, nor waits long for it.
#[test]
fn hooks_and_commands_heed_a_changed_team_file_without_waiting() {
    let dir = std::env::temp_dir().join(format!("hippo-busy-hooks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["shop/.git", "shop/.hippo", "shop/src", "hippo"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let dir = dunce::canonicalize(dir).unwrap();
    std::fs::write(dir.join("shop/src/vault.rs"), "x").unwrap();
    let file = dir.join("shop/.hippo/memories.jsonl");
    let line = |id: &str, at: u32, text: &str, more: Value| -> String {
        let mut v = json!({"id": id, "at": at, "text": text});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        format!("{v}\n")
    };
    let secret = "The badger vault opens with the word marmalade";
    let port = "The badger API listens on port 7001";
    let tied = "The badger vault file must never log the word turnip";
    let kept = "The badger cron runs at dawn";
    let paths = json!({"paths": ["src/vault.rs"]});
    let before = [
        line("s1", 1_700_000_000, secret, json!({})),
        line("p1", 1_700_000_001, port, json!({"key": "badger.port"})),
        line("t1", 1_700_000_002, tied, paths),
        line("k1", 1_700_000_003, kept, json!({})),
    ];
    std::fs::write(&file, before.concat()).unwrap();

    let hippo = |args: &[&str]| {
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
            .env("HIPPO_NO_MODEL", "1")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    };
    // What it printed, on both streams, and how long it took.
    let run = |args: &[&str], input: &str| -> (String, Duration) {
        let t = Instant::now();
        let mut child = hippo(args).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        let said = [out.stdout, out.stderr].concat();
        (String::from_utf8_lossy(&said).into_owned(), t.elapsed())
    };
    let hook = |event: &str, session: &str, prompt: &str| {
        let input =
            json!({"session_id": session, "cwd": dir.join("shop"), "source": "startup", "prompt": prompt});
        run(&["hook", event], &input.to_string())
    };
    let asked = "which port does the badger API listen on?";
    let (listed, _) = run(&["list"], "");
    assert!([secret, port, tied, kept].iter().all(|t| listed.contains(t)), "{listed}");
    let (start, _) = hook("session-start", "a", "");
    assert!(start.contains("marmalade") && start.contains("7001"), "{start}");
    let (said, _) = hook("prompt", "b", asked);
    assert!(said.contains("7001"), "{said}");

    let mut server = hippo(&["serve"]).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = server.stdin.take().unwrap();
    let mut stdout = BufReader::new(server.stdout.take().unwrap());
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
               "clientInfo": {"name": "claude-code", "version": "0"}}),
    );
    let mut look = |session: &str| -> (String, Duration) {
        let edit = json!({"file_path": dir.join("shop/src/vault.rs"), "old_string": "x", "new_string": "y"});
        let t = Instant::now();
        let args = json!({"event": "PostToolUse", "tool": "Edit", "session": session, "agent": "",
                          "error": "", "input": edit.to_string()});
        let r = rpc("tools/call", json!({"name": "look", "arguments": args}));
        (r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string(), t.elapsed())
    };
    let (said, _) = look("b");
    assert!(said.contains("turnip"), "{said}");

    // A teammate takes both secrets back and moves the port.
    let moved = "The badger API listens on port 7002";
    let after = [
        format!("{}\n", json!({"id": "s1", "deleted": true})),
        line("p1", 1_700_000_001, port, json!({"key": "badger.port", "superseded_by": "p2"})),
        line("p2", 1_800_000_000, moved, json!({"key": "badger.port"})),
        format!("{}\n", json!({"id": "t1", "deleted": true})),
        before[3].clone(),
    ]
    .concat();
    std::fs::write(&file, &after).unwrap();
    let db = rusqlite::Connection::open(dir.join("hippo/memory.db")).unwrap();
    let live = || -> i64 {
        db.query_row("SELECT count(*) FROM memories WHERE superseded_by IS NULL", [], |r| r.get(0)).unwrap()
    };
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let gone = |what: &str, said: &str| {
        for w in ["marmalade", "turnip", "7001", "7002"] {
            assert!(!said.contains(w), "{what} shows {w}:\n{said}");
        }
    };
    // Before: 15 s and the notes (the prompt hook 5 s). The margins are for a
    // slow machine.
    let (said, took) = hook("session-start", "c", "");
    gone("session-start", &said);
    assert!(said.contains(kept) && took < Duration::from_secs(5), "{took:?}\n{said}");
    let (said, took) = hook("prompt", "f", asked);
    gone("prompt", &said);
    assert!(took < Duration::from_secs(4), "{took:?}\n{said}");
    // One that states something to save waits as it did for that, and for that only.
    let (said, _) =
        hook("prompt", "g", "I always use tabs for indentation. Which port does the badger API listen on?");
    gone("a prompt that saves", &said);
    assert!(said.contains("could not save") && !said.contains("saved from"), "{said}");
    let (said, took) = look("d");
    gone("look", &said);
    assert!(took < Duration::from_secs(4), "{took:?}");
    let (said, _) = run(&["recall", asked], "");
    gone("recall", &said);
    for args in [&["recall", "badger cron runs at dawn"][..], &["list"]] {
        let (said, took) = run(args, "");
        gone(args[0], &said);
        assert!(said.contains(kept) && took < Duration::from_secs(5), "{args:?} {took:?}\n{said}");
        assert!(said.contains("not in yet"), "{said}");
    }
    // Only copies had it.
    assert_eq!(live(), 4);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), after);
    db.execute_batch("COMMIT").unwrap();

    let (start, _) = hook("session-start", "e", "");
    assert!(start.contains("7002") && !start.contains("marmalade"), "{start}");
    drop(stdin);
    assert!(server.wait().unwrap().success());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A git repository with a store of its own, run through the real binary.
struct Shop(std::path::PathBuf);

impl Shop {
    fn new(name: &str) -> Shop {
        let dir = std::env::temp_dir().join(format!("hippo-busy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["shop/.git", "shop/src", "hippo"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let dir = dunce::canonicalize(dir).unwrap();
        std::fs::write(dir.join("shop/src/vault.rs"), "x").unwrap();
        Shop(dir)
    }

    fn hippo(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy();
            if name.starts_with("HIPPO_") || name.starts_with("CLAUDE") {
                c.env_remove(&k);
            }
        }
        c.current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_STOP_MISTAKES", "1")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }

    /// What it printed and how long it took.
    fn hook(&self, event: &str, session: &str, more: Value) -> (String, Duration) {
        let mut input = json!({"session_id": session, "cwd": self.0.join("shop"), "source": "startup"});
        input.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let t = Instant::now();
        let mut child = self.hippo(&["hook", event]).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{event}: {out:?}");
        (String::from_utf8_lossy(&out.stdout).into_owned(), t.elapsed())
    }

    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.0.join("hippo/memory.db")).unwrap()
    }

    fn count(&self, text: &str) -> i64 {
        let q = "SELECT count(*) FROM memories WHERE text LIKE '%' || ?1 || '%'";
        self.db().query_row(q, [text], |r| r.get(0)).unwrap()
    }
}

/// A session start waits about a moment in all while another process writes.
#[test]
fn a_session_start_leaves_its_writes_to_a_later_hook() {
    let shop = Shop::new("start");
    std::fs::write(shop.0.join("shop/Cargo.toml"), "[package]\nname = \"shop\"\nedition = \"2021\"\n")
        .unwrap();
    let never = shop.hippo(&["never", "add", "Gargamel"]).output().unwrap();
    assert!(never.status.success(), "{never:?}");
    let first = shop.hippo(&["remember", "The shop API listens on port 7001"]).output().unwrap();
    assert!(first.status.success(), "{first:?}");
    let db = shop.db();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    // Before: 10 s, waiting to write the project's facts and what is told once.
    // The margin is for a slow machine.
    let (said, took) = shop.hook("session-start", "a", json!({}));
    assert!(said.contains("7001") && took < Duration::from_secs(4), "{took:?}\n{said}");
    db.execute_batch("COMMIT").unwrap();
    // What was left out is written by the next one.
    shop.hook("session-start", "b", json!({}));
    assert!(shop.count("written in Rust") == 1, "the facts of the manifests");
    let _ = std::fs::remove_dir_all(&shop.0);
}

/// The look after an edit and the check before a command take no team file in,
/// and say nothing of what it has since deleted.
#[test]
fn look_and_the_command_check_heed_a_file_not_taken_in_yet() {
    let shop = Shop::new("look");
    std::fs::create_dir_all(shop.0.join("shop/.hippo")).unwrap();
    let file = shop.0.join("shop/.hippo/memories.jsonl");
    let line = |id: &str, at: u32, text: &str| {
        format!("{}\n", json!({"id": id, "at": at, "text": text, "paths": ["src/vault.rs"]}))
    };
    let tied = line("t1", 1_700_000_000, "The shop vault file must never log the word turnip");
    let guarded = line("g1", 1_700_000_001, "Never run make deploy on a Friday");
    std::fs::write(&file, format!("{tied}{guarded}")).unwrap();
    assert!(shop.hippo(&["list"]).output().unwrap().status.success());

    let mut server = shop.hippo(&["serve"]).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = server.stdin.take().unwrap();
    let mut stdout = BufReader::new(server.stdout.take().unwrap());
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
               "clientInfo": {"name": "claude-code", "version": "0"}}),
    );
    // A guard for the shared note, as `remember` with `avoid` sets one.
    let args = json!({"text": "Never run make deploy on a Friday", "avoid": "make deploy"});
    let r = rpc("tools/call", json!({"name": "remember", "arguments": args}));
    assert!(!r.to_string().contains("avoid was not kept"), "{r}");
    let mut look = |session: &str| -> String {
        let edit =
            json!({"file_path": shop.0.join("shop/src/vault.rs"), "old_string": "x", "new_string": "y"});
        let args = json!({"event": "PostToolUse", "tool": "Edit", "session": session, "agent": "",
                          "error": "", "input": edit.to_string()});
        let r = rpc("tools/call", json!({"name": "look", "arguments": args}));
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    };
    let check = |session: &str| {
        shop.hook("pre-tool", session, json!({"tool_name": "Bash", "tool_input": {"command": "make deploy"}}))
            .0
    };
    assert!(look("a").contains("hippo-memory"));
    assert!(check("a").contains("Friday"));

    // A teammate takes both back.
    let gone = ["t1", "g1"].map(|id| format!("{}\n", json!({"id": id, "deleted": true}))).concat();
    std::fs::write(&file, &gone).unwrap();
    assert_eq!(look("b"), "{}");
    assert_eq!(check("b"), "");
    // One is still there: that one is said as before.
    std::fs::write(&file, format!("{tied}{}\n", json!({"id": "g1", "deleted": true}))).unwrap();
    assert!(look("c").contains("turnip"));
    assert_eq!(check("c"), "");
    assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 2);
    drop(stdin);
    assert!(server.wait().unwrap().success());
    let _ = std::fs::remove_dir_all(&shop.0);
}

/// A team's note that the user confirmed as a rule is in a file that Claude Code
/// reads. A start that can't take in that the team took it back says so.
#[test]
fn a_start_under_a_lock_names_the_rules_the_team_took_back() {
    let shop = Shop::new("rulegap");
    std::fs::create_dir_all(shop.0.join("shop/.hippo")).unwrap();
    let file = shop.0.join("shop/.hippo/memories.jsonl");
    let line = |id: &str, text: &str, more: Value| -> String {
        let mut v = json!({"id": id, "at": 1_700_000_000, "text": text});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        format!("{v}\n")
    };
    let (gone, old) = ("Commit subjects start with the area", "Deploy the shop on Mondays only");
    let new = "Deploy the shop on Tuesdays only";
    // Rules that the team takes back and the user has of their own, for all
    // projects or in CLAUDE.md, still hold.
    let (both, own) = ("Ask before you touch the depot", "Name branches after the ticket number");
    std::fs::write(
        &file,
        [
            line("g1", gone, json!({})),
            line("r1", old, json!({})),
            line("b1", both, json!({})),
            line("o1", own, json!({})),
        ]
        .concat(),
    )
    .unwrap();
    assert!(shop.hippo(&["--namespace", "global", "remember", both]).output().unwrap().status.success());
    std::fs::write(shop.0.join("shop/CLAUDE.md"), format!("# Shop\n\n- {own}\n")).unwrap();
    assert!(shop.hippo(&["list"]).output().unwrap().status.success());
    // As `hippo-mem rules` leaves it, which only a person in a terminal can run.
    let rules = shop.0.join("shop/.claude/rules/hippo.local.md");
    let db = shop.db();
    db.execute_batch(
        "CREATE TABLE confirmed (id INTEGER PRIMARY KEY, at INTEGER NOT NULL);
         CREATE TABLE rule_files (path TEXT PRIMARY KEY, root TEXT NOT NULL, names TEXT NOT NULL, lines TEXT NOT NULL);
         INSERT INTO confirmed SELECT id, 0 FROM memories;",
    )
    .unwrap();
    let (path, root) = (rules.to_string_lossy(), shop.0.join("shop").to_string_lossy().into_owned());
    db.execute("INSERT INTO rule_files VALUES (?1, ?2, 'shop', '')", [&path, &root.as_str().into()]).unwrap();
    let start = |session: &str| -> String {
        let input = json!({"session_id": session, "cwd": shop.0.join("shop"), "source": "startup"});
        let mut child = shop
            .hippo(&["hook", "session-start"])
            .env("CLAUDE_PROJECT_DIR", shop.0.join("shop"))
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    start("a");
    let written = std::fs::read_to_string(&rules).unwrap();
    assert!(written.contains(gone) && written.contains(old), "{written}");

    assert!(written.contains(both), "{written}");

    let after = [
        format!("{}\n", json!({"id": "g1", "deleted": true})),
        format!("{}\n", json!({"id": "b1", "deleted": true})),
        format!("{}\n", json!({"id": "o1", "deleted": true})),
        line("r1", old, json!({"superseded_by": "r2"})),
        line("r2", new, json!({"at": 1_800_000_000})),
    ]
    .concat();
    std::fs::write(&file, after).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let said = start("b");
    let (_, no_longer) =
        said.split_once("no longer among the user's confirmed rules").unwrap_or_else(|| panic!("{said}"));
    assert!(no_longer.contains(&format!("- {gone}")) && no_longer.contains(&format!("- {old}")), "{said}");
    assert!(!no_longer.contains(both) && !no_longer.contains(own) && !said.contains(new), "{said}");
    // The file is left as it is, to be brought up to date by a later hook.
    assert_eq!(std::fs::read_to_string(&rules).unwrap(), written);

    // The same where the team file is as it was and a rule just can't be noted.
    db.execute_batch("COMMIT").unwrap();
    start("c");
    let mine = "Run the shop tests before a push";
    assert!(shop.hippo(&["remember", mine]).output().unwrap().status.success());
    db.execute("INSERT INTO confirmed SELECT id, 0 FROM memories WHERE text = ?1", [mine]).unwrap();
    start("d");
    assert!(std::fs::read_to_string(&rules).unwrap().contains(mine));
    db.execute("DELETE FROM confirmed", []).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let said = start("e");
    assert!(
        said.split_once("no longer among the user's confirmed rules").is_some_and(|(_, l)| l.contains(mine)),
        "{said}"
    );
    db.execute_batch("COMMIT").unwrap();
    let _ = std::fs::remove_dir_all(&shop.0);
}

/// Ordinary short writes are waited out, once for the whole hook.
#[test]
fn a_start_waits_out_a_short_lock() {
    let shop = Shop::new("short");
    shop.hook("session-start", "a", json!({}));
    std::fs::write(shop.0.join("shop/Cargo.toml"), "[package]\nname = \"shop\"\nedition = \"2021\"\n")
        .unwrap();
    let db = shop.db();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    std::thread::scope(|s| {
        s.spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            db.execute_batch("COMMIT").unwrap();
        });
        shop.hook("session-start", "b", json!({}));
    });
    assert_eq!(shop.count("written in Rust"), 1);
    let _ = std::fs::remove_dir_all(&shop.0);
}

/// A compaction or `/clear` with no stop to forget waits for no other writer.
#[test]
fn a_compaction_with_no_stop_recorded_does_not_wait() {
    let shop = Shop::new("nostop");
    assert!(
        shop.hippo(&["remember", "Never run make deploy on a Friday"]).output().unwrap().status.success()
    );
    // A guard, as `remember` with `avoid` leaves one, and no stop yet.
    let db = shop.db();
    db.execute_batch(
        "CREATE TABLE guards (id INTEGER PRIMARY KEY, guard TEXT NOT NULL,
             stopped INTEGER NOT NULL DEFAULT 0, overruled INTEGER NOT NULL DEFAULT 0);
         INSERT INTO guards (id, guard) SELECT id, 'make deploy' FROM memories;",
    )
    .unwrap();
    shop.hook("session-start", "a", json!({}));
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    // Before: 5 s more.
    let (_, took) = shop.hook("session-start", "a", json!({"source": "compact"}));
    assert!(took < Duration::from_secs(4), "{took:?}");
    let _ = std::fs::remove_dir_all(&shop.0);
}
