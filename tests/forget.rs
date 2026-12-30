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

#[test]
fn the_page_says_it_and_removes_it_unasked() {
    let p = Place::new("page");
    let ids = [p.save(&format!("Crates are stamped {TEXT}")), p.save(&format!("{TEXT} pays late"))];
    let mut c = Running(p.hippo(&["ui", "--port", "0"]).stdout(Stdio::piped()).spawn().unwrap());
    let mut l = String::new();
    BufReader::new(c.0.stdout.take().unwrap()).read_line(&mut l).unwrap();
    let (at, key) = l.trim().split_once("http://").unwrap().1.split_once("/#").unwrap();
    let post = |path: &str, body: Value| -> Value {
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
    };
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
