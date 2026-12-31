//! `hippo-mem forget` as a user or a script meets it. The questions in a terminal
//! are tested in src/about.rs, and with a real one in eval/pick/wipe.py.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-forget-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(d)
    }

    fn hippo(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(["--namespace", "shop"])
            .args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdin(Stdio::null());
        c
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = self.hippo(args).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn save(&self, text: &str) -> String {
        let (ok, s) = self.run(&["remember", text]);
        assert!(ok, "{s}");
        s.split('#').nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// On Windows nobody reads what a running hippo has locked for a moment.
fn read(f: &Path) -> Vec<u8> {
    for _ in 0..100 {
        match std::fs::read(f) {
            Err(e) if e.raw_os_error() == Some(33) => std::thread::sleep(Duration::from_millis(50)),
            r => return r.unwrap(),
        }
    }
    std::fs::read(f).unwrap()
}

fn holds(dir: &Path, s: &str) -> bool {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|f| f.path())
        .any(|f| if f.is_dir() { holds(&f, s) } else { String::from_utf8_lossy(&read(&f)).contains(s) })
}

#[test]
fn without_a_terminal_it_only_lists() {
    let p = Place::new("list");
    let boss = p.save("Thistlewood is led by Marnie Okafor");
    let crates = p.save("Marnie ships in crates stamped HX-7");
    let (ok, s) = p.run(&["forget", "--about", "Thistlewood"]);
    assert!(ok && s.contains("Nothing is deleted yet") && s.contains("there may be more"), "{s}");
    assert!(s.contains(&format!("#{crates} ")) && s.contains(&format!("[Marnie, as in #{boss}]")), "{s}");
    assert!(p.run(&["list"]).1.contains("HX-7"));

    let (ok, s) = p.run(&["forget", &boss, &crates]);
    assert!(ok && s.contains(&format!("#{boss} forgot\n#{crates} forgot")), "{s}");
    assert!(!holds(&p.0.join("home"), "HX-7") && !holds(&p.0.join("home"), "Okafor"));
}

#[test]
fn one_number_works_as_before_and_both_at_once_do_not() {
    let p = Place::new("one");
    let id = p.save("The staging server is called Heron");
    assert!(!p.run(&["forget"]).0);
    assert!(!p.run(&["forget", &id, "--about", "Heron"]).0);
    assert_eq!(p.run(&["forget", &id]), (true, "forgot\n".into()));
    let (ok, s) = p.run(&["forget", &id]);
    assert!(!ok && s.starts_with("not found\n"), "{s}");
}

/// hippo running as a server, stopped at the end.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const TEXT: &str = "HX-7-Okafor";
const LEFT: &str = "the deleted text is still in hippo's files on disk";

impl Place {
    /// Another program in the middle of reading the database, a backup say.
    fn reader(&self) -> rusqlite::Connection {
        let c = rusqlite::Connection::open(self.0.join("home/memory.db")).unwrap();
        c.execute_batch("BEGIN; SELECT count(*) FROM memories").unwrap();
        c
    }

    fn on_disk(&self) -> bool {
        holds(&self.0.join("home"), TEXT)
    }

    /// The reader is done, and hippo, which nobody asks anything, cleans up.
    fn gone_by_itself(&self, reader: &rusqlite::Connection) {
        assert!(self.on_disk(), "the reader kept nothing from being removed");
        reader.execute_batch("COMMIT").unwrap();
        let t = Instant::now();
        while self.on_disk() {
            assert!(t.elapsed() < Duration::from_secs(40), "still on disk");
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

#[test]
fn the_command_says_what_a_reader_keeps_on_disk_and_the_next_one_removes_it() {
    let p = Place::new("left");
    let ids = [p.save(&format!("Crates are stamped {TEXT}")), p.save(&format!("{TEXT} pays late"))];
    let reader = p.reader();
    let (ok, s) = p.run(&["forget", &ids[0]]);
    assert!(ok && s.starts_with("forgot; ") && s.contains(LEFT), "{s}");
    let (ok, s) = p.run(&["forget", &ids[1], "999"]);
    assert!(ok && s.starts_with(&format!("#{} forgot\n#999 not found\nBut {LEFT}", ids[1])), "{s}");
    assert!(p.on_disk());
    reader.execute_batch("COMMIT").unwrap();
    let (_, s) = p.run(&["list"]);
    assert!(!p.on_disk() && !s.contains(TEXT), "{s}");
    // Nothing is left to do or to say.
    let id = p.save("The staging server is called Heron");
    assert_eq!(p.run(&["forget", &id]), (true, "forgot\n".into()));
    let names = std::fs::read_dir(p.0.join("home")).unwrap().flatten().map(|f| f.file_name());
    assert!(!names.into_iter().any(|n| n.to_string_lossy().contains("scrub")));
}

#[test]
fn the_tool_says_it_and_the_server_removes_it_unasked() {
    let p = Place::new("tool");
    let id: i64 = p.save(&format!("Crates are stamped {TEXT}")).parse().unwrap();
    let mut c = Running(p.hippo(&["serve"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap());
    let (mut to, mut from) = (c.0.stdin.take().unwrap(), BufReader::new(c.0.stdout.take().unwrap()));
    let mut rpc = |method: &str, params: Value| -> String {
        writeln!(to, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).unwrap();
        let mut l = String::new();
        from.read_line(&mut l).unwrap();
        let v: Value = serde_json::from_str(&l).unwrap();
        v["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    };
    let who = json!({"name": "t", "version": "0"});
    rpc("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who}));
    let mut call = |name: &str, args: Value| rpc("tools/call", json!({"name": name, "arguments": args}));
    let reader = p.reader();
    let s = call("forget", json!({"id": id}));
    assert!(s.starts_with(&format!("forgot #{id}; ")) && s.contains(LEFT), "{s}");
    p.gone_by_itself(&reader);
    let s = call("remember", json!({"text": "Lunch is at noon", "key": "lunch"}));
    assert!(s.starts_with("saved #"), "{s}");
    assert_eq!(call("forget", json!({"key": "lunch"})), "forgot 1 under lunch");
    // What it had replaced is named before it goes, and can hold again.
    let num = |s: String| -> i64 {
        s.split('#')
            .nth(1)
            .unwrap()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .unwrap()
    };
    let old = num(call("remember", json!({"text": "The till listens on port 7000"})));
    let new = num(call(
        "remember",
        json!({"text": "The till listens on port 7001", "replaces": old, "key": "till"}),
    ));
    for by in [json!({"id": new}), json!({"key": "till"})] {
        let s = call("forget", by);
        assert!(
            s.starts_with("Nothing is deleted yet") && s.contains("port 7000") && s.contains("restore"),
            "{s}"
        );
    }
    let s = call("forget", json!({"key": "till", "older": "restore"}));
    assert!(s.starts_with("forgot 1") && s.contains("Holds again"), "{s}");
    let s = call("list", json!({}));
    assert!(s.contains("port 7000") && !s.contains("port 7001"), "{s}");

    // Its other wordings are refused, the memory is not.
    let stop = "CREATE TRIGGER no BEFORE UPDATE OF cues ON memories BEGIN SELECT RAISE(ABORT, 'no'); END";
    reader.execute_batch(stop).unwrap();
    let s = call("remember", json!({"text": "User drives a Tesla", "cues": ["vehicle"]}));
    assert!(s.starts_with("saved #") && s.contains("saved without its cues"), "{s}");
    assert!(call("list", json!({})).contains("Tesla"));
}

/// One request of the page, and its answer.
fn post(at: &str, key: &str, path: &str, body: Value) -> Value {
    let mut s = std::net::TcpStream::connect(at).unwrap();
    let body = body.to_string();
    write!(
        s,
        "POST {path} HTTP/1.1\r\nHost: {at}\r\nx-hippo-token: {key}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    serde_json::from_str(out.split_once("\r\n\r\n").unwrap().1).unwrap_or_else(|_| panic!("{out}"))
}

#[test]
fn the_page_says_it_and_removes_it_unasked() {
    let p = Place::new("page");
    let ids = [p.save(&format!("Crates are stamped {TEXT}")), p.save(&format!("{TEXT} pays late"))];
    let mut c = Running(p.hippo(&["ui", "--port", "0"]).stdout(Stdio::piped()).spawn().unwrap());
    let mut l = String::new();
    BufReader::new(c.0.stdout.take().unwrap()).read_line(&mut l).unwrap();
    let (at, key) = l.trim().split_once("http://").unwrap().1.split_once("/#").unwrap();
    let post = |path: &str, body: Value| post(at, key, path, body);
    let n = |i: usize| ids[i].parse::<i64>().unwrap();
    let reader = p.reader();
    // One memory, and those chosen on the Forget page.
    let v = post("/api/forget", json!({"id": n(0), "ns": "shop"}));
    assert!(v["ok"] == true && v["left"].as_str().unwrap().contains(LEFT), "{v}");
    let v = post("/api/about/forget", json!({"ns": "shop", "ids": [n(1)]}));
    assert!(v["kept"] == json!([]) && v["left"].as_str().unwrap().contains(LEFT), "{v}");
    p.gone_by_itself(&reader);
    let id: i64 = p.save("The staging server is called Heron").parse().unwrap();
    assert_eq!(post("/api/forget", json!({"id": id, "ns": "shop"})), json!({"ok": true}));
}

impl Place {
    /// No `--namespace`, with which there is no team, and the sessions of this place.
    fn bare(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"));
        c
    }

    fn keep(&self, text: &str) -> String {
        let out = self.with(&["remember", text], &[], "");
        out.split("saved #").nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    }

    /// As `run`, with these variables, `stdin` given, and the sessions of this
    /// place.
    fn with(&self, args: &[&str], env: &[(&str, &str)], stdin: &str) -> String {
        let mut c = self.bare(args);
        c.env_remove("CLAUDECODE");
        for (k, v) in env {
            c.env(k, v);
        }
        let mut child =
            c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let s = String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{args:?}: {s}");
        s
    }

    /// What the server answers to one call of `forget`.
    fn tool(&self, args: Value) -> String {
        let say = |id: u32, method: &str, params: Value| {
            format!("{}\n", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        };
        let who = json!({"name": "t", "version": "0"});
        let mut c = self.bare(&["serve"]);
        c.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut c = Running(c.spawn().unwrap());
        let mut to = c.0.stdin.take().unwrap();
        let mut from = BufReader::new(c.0.stdout.take().unwrap());
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who});
        to.write_all(say(1, "initialize", hello).as_bytes()).unwrap();
        let mut l = String::new();
        from.read_line(&mut l).unwrap();
        to.write_all(say(2, "tools/call", json!({"name": "forget", "arguments": args})).as_bytes()).unwrap();
        l.clear();
        from.read_line(&mut l).unwrap();
        let v: Value = serde_json::from_str(&l).unwrap();
        v["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    }

    fn git_init(&self) {
        let out = Command::new("git").args(["init", "-q"]).current_dir(self.0.join("shop")).output();
        assert!(out.unwrap().status.success());
    }
}

const TRANSCRIPTS: &str = "The transcripts of past sessions still say it";
const TEAM: &str = "The line is gone from the file; git history and clones of others keep it.";

#[test]
fn a_plain_forget_says_no_more_than_that() {
    let p = Place::new("plain");
    let id = p.keep("The quokka shelf is by the north door");
    assert_eq!(p.with(&["forget", &id], &[], ""), "forgot\n");
    let id: i64 = p.keep("The quokka shelf is by the south door").parse().unwrap();
    assert_eq!(p.tool(json!({"id": id})), format!("forgot #{id}"));
}

#[test]
fn what_past_sessions_still_say_is_said_without_saying_it() {
    let p = Place::new("sessions");
    let said = "we always restart the zorvex worker after a quimby deploy";
    let dir = p.0.join("claude/projects/p");
    std::fs::create_dir_all(&dir).unwrap();
    let line = json!({"type": "user", "sessionId": "11111111-1111-1111-1111-111111111111",
                      "cwd": std::fs::canonicalize(p.0.join("shop")).unwrap(), "timestamp": "2026-01-10T10:00:00.000Z",
                      "message": {"role": "user", "content": said}});
    std::fs::write(dir.join("11111111-1111-1111-1111-111111111111.jsonl"), format!("{line}\n")).unwrap();
    // Saved by hand: no session is noted, and there is no index yet.
    let id = p.keep(said);
    assert_eq!(p.with(&["forget", &id], &[], ""), "forgot\n");
    // The index has its words.
    p.with(&["sessions", "search", "zorvex"], &[], "");
    let id = p.keep(said);
    let out = p.with(&["forget", &id], &[], "");
    assert!(out.contains(TRANSCRIPTS) && !out.contains("zorvex"), "{out}");
    let id: i64 = p.keep(said).parse().unwrap();
    let out = p.tool(json!({"id": id}));
    assert!(out.contains("transcripts of past sessions still say it") && !out.contains("zorvex"), "{out}");
    // Without an index, a memory that came from a session.
    p.with(&["sessions", "forget"], &[], "");
    let hook = json!({"cwd": p.0.join("shop"), "session_id": "22222222-2222-2222-2222-222222222222",
                      "hook_event_name": "UserPromptSubmit",
                      "prompt": "we always rinse the plimsoll rack after a gadwall run"});
    let out = p.with(&["hook", "prompt"], &[], &hook.to_string());
    let id =
        out.split("#").nth(1).and_then(|s| s.split_whitespace().next()).unwrap_or_else(|| panic!("{out}"));
    let out = p.with(&["forget", id], &[], "");
    assert!(out.contains(TRANSCRIPTS) && !out.contains("plimsoll"), "{out}");
    assert!(!holds(&p.0.join("home"), "plimsoll rack"));
}

#[test]
fn a_line_that_was_shared_is_said_to_stay_in_git() {
    let p = Place::new("shared");
    p.git_init();
    p.with(&["team", "init"], &[], "");
    let id = p.keep("The vizsla desk is never shared");
    assert_eq!(p.with(&["forget", &id], &[], ""), "forgot\n");
    let share = |text: &str| -> String {
        let out = p.with(&["remember", "--share", text], &[], "");
        out.split("saved #").nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    };
    let out = p.with(&["forget", &share("The narwhal desk is shared")], &[], "");
    assert!(out.contains(TEAM) && !out.contains("narwhal"), "{out}");
    let out = p.tool(json!({"id": share("The narwhal chair is shared").parse::<i64>().unwrap()}));
    assert!(out.contains("git history and clones keep it") && !out.contains("narwhal"), "{out}");
    assert!(!holds(&p.0.join("home"), "narwhal") && !holds(&p.0.join("shop/.hippo"), "narwhal"));
}

#[cfg(unix)]
#[test]
fn what_model_mode_made_of_it_is_named_and_stays() {
    use std::os::unix::fs::PermissionsExt;
    let p = Place::new("derived");
    let model = p.0.join("model");
    let note = "The kestrel depot moved to Bergen last spring, and every driver should know it. ".repeat(4);
    let consolidate = |of: &str| {
        let script = format!(
            "#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{{\"type\":\"result\",\"result\":\"{{\\\"facts\\\":[{{\\\"source\\\":{of},\\\"text\\\":\\\"Depot number {of} is in Bergen.\\\"}}]}}\",\"usage\":{{}}}}'\n"
        );
        std::fs::write(&model, script).unwrap();
        std::fs::set_permissions(&model, std::fs::Permissions::from_mode(0o755)).unwrap();
        let env = [("HIPPO_LLM_COMMAND", model.to_str().unwrap())];
        p.with(&["--mode", "model", "--llm-stages", "consolidate", "consolidate"], &env, "");
    };
    let id = p.keep(&note);
    consolidate(&id);
    let fact = (id.parse::<i64>().unwrap() + 1).to_string();
    let out = p.with(&["forget", &id], &[], "");
    let named = format!("#{fact} \"Depot number {id} is in Bergen.\"");
    assert!(out.contains(&named) && out.contains(&format!("hippo-mem forget {fact}")), "{out}");
    assert!(!out.contains("kestrel"), "{out}");
    assert!(p.with(&["list"], &[], "").contains("Depot number"), "it was not asked to go");
    let id = p.keep(&note);
    consolidate(&id);
    let fact = id.parse::<i64>().unwrap() + 1;
    let out = p.tool(json!({"id": id.parse::<i64>().unwrap()}));
    assert!(out.contains(&format!("#{fact} from it")) && out.contains("ask the user"), "{out}");
    assert!(!out.contains("Bergen") && !out.contains("kestrel"), "{out}");
}

#[test]
fn a_save_that_waits_on_the_same_subject_is_named() {
    let p = Place::new("waits");
    let save = |key: &str, text: &str| {
        let out = p.with(&["remember", "--key", key, text], &[], "");
        out.split("saved #").nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    };
    // Before review is on: the tests may run in an agent's shell.
    let office = save("office.city", "The ocelot office is in Leeds");
    let depot: i64 = save("depot.city", "The ocelot depot is in Hull").parse().unwrap();
    p.with(&["review", "on"], &[], "");
    for (key, text) in
        [("office.city", "The ocelot office is in York now"), ("depot.city", "It moved to Bath")]
    {
        p.with(&["remember", "--key", key, text], &[("CLAUDECODE", "1")], "");
    }
    let out = p.with(&["forget", &office], &[], "");
    assert!(
        out.contains("hippo-mem review drop w1") && !out.contains("w2") && !out.contains("ocelot"),
        "{out}"
    );
    let out = p.tool(json!({"id": depot}));
    assert!(out.contains("w2") && !out.contains("w1") && !out.contains("ocelot"), "{out}");
    assert!(!holds(&p.0.join("home"), "in Leeds") && !holds(&p.0.join("home"), "in Hull"));
}

#[test]
fn the_page_says_after_a_deletion_where_the_text_still_is() {
    let p = Place::new("page-reach");
    p.git_init();
    p.with(&["team", "init"], &[], "");
    let share = |text: &str| -> i64 {
        let out = p.with(&["remember", "--share", text], &[], "");
        out.split("saved #").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap()
    };
    let (one, two) = (share("The narwhal desk is shared"), share("The narwhal chair is shared"));
    // A fact that model mode made of the second, and a save that waits and names it.
    let fact: i64 = p.keep("Furniture stands by the window").parse().unwrap();
    let db = rusqlite::Connection::open(p.0.join("home/memory.db")).unwrap();
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS model_derived (id INTEGER PRIMARY KEY, source_id INTEGER NOT NULL);
         INSERT INTO model_derived VALUES ({fact}, {two});"
    ))
    .unwrap();
    p.with(&["review", "on"], &[], "");
    p.with(&["remember", "A narwhal lamp arrives in May"], &[("CLAUDECODE", "1")], "");
    let mut c = Running(p.bare(&["ui", "--port", "0"]).stdout(Stdio::piped()).spawn().unwrap());
    let mut l = String::new();
    BufReader::new(c.0.stdout.take().unwrap()).read_line(&mut l).unwrap();
    let (at, key) = l.trim().split_once("http://").unwrap().1.split_once("/#").unwrap();
    let v = post(at, key, "/api/forget", json!({"id": one, "ns": "shop"}));
    assert_eq!(v["elsewhere"], json!([TEAM]), "{v}");
    let v = post(at, key, "/api/about/forget", json!({"ns": "shop", "ids": [two], "names": ["narwhal"]}));
    let said = v["elsewhere"].to_string();
    for part in [TEAM, "Furniture stands by the window", "review drop w1", "backups", "transcripts and notes"] {
        assert!(said.contains(part), "no {part:?} in {said}");
    }
    assert!(!said.contains("git history of a memories file") && !said.contains("narwhal chair"), "{said}");
    let list = p.with(&["list"], &[], "");
    assert!(list.contains("Furniture stands"), "it was not asked to go: {list}");
}
