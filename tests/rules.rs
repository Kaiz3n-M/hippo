//! Every rule is in the brief of a full store, whatever its age, and what is
//! no rule any more is not. Offline, without models.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const RULE: &str = "Commits in this project are signed off with git commit -s";

impl Place {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("hippo-rules-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        for d in ["home", "shop"] {
            std::fs::create_dir_all(p.join(d)).unwrap();
        }
        Place(p)
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo"));
        c.current_dir(self.0.join("shop"))
            .args(args)
            .env("HIPPO_HOME", self.0.join("home"))
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .stderr(Stdio::null());
        c
    }

    fn cli(&self, args: &[&str]) -> String {
        String::from_utf8(self.cmd(args).output().unwrap().stdout).unwrap()
    }

    fn remember(&self, text: &str) -> i64 {
        id(&self.cli(&["remember", text]))
    }

    fn start(&self) -> String {
        let mut p = self
            .cmd(&["hook", "session-start"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        p.stdin.take().unwrap().write_all(br#"{"session_id":"s1","source":"compact"}"#).unwrap();
        String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
    }

    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.0.join("home/memory.db")).unwrap()
    }

    fn fill(&self, n: usize, text: impl Fn(usize) -> String) {
        let mut db = self.db();
        let tx = db.transaction().unwrap();
        for i in 0..n {
            let q = "INSERT INTO memories (namespace, text, tags, created_at) VALUES ('shop', ?1, '', unixepoch())";
            tx.execute(q, [text(i)]).unwrap();
        }
        tx.commit().unwrap();
    }

    fn call(&self, tool: &str, args: serde_json::Value) -> String {
        let mut p = self.cmd(&["serve"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut out = BufReader::new(p.stdout.take().unwrap());
        let mut send = |v: serde_json::Value| writeln!(p.stdin.as_mut().unwrap(), "{v}").unwrap();
        let info = serde_json::json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}});
        send(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": info}));
        send(serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        send(serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                                "params": {"name": tool, "arguments": args}}));
        let mut l = String::new();
        out.read_line(&mut l).unwrap();
        l.clear();
        out.read_line(&mut l).unwrap();
        let _ = p.kill();
        let _ = p.wait();
        let v: serde_json::Value = serde_json::from_str(&l).unwrap();
        v["result"]["content"][0]["text"].as_str().unwrap_or(&l).to_string()
    }
}

fn id(said: &str) -> i64 {
    said.split('#')
        .nth(1)
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok())
        .expect(said)
}

fn fact(i: usize) -> String {
    format!("The depot at gate {i} was painted blue by Osvaldo in the spring of {}", 1900 + i)
}

#[test]
fn an_old_rule_nobody_marked_is_in_the_brief_of_a_full_store() {
    let p = Place::new("old");
    let rule = p.remember(RULE);
    p.fill(320, fact);
    let out = p.start();
    assert!(out.contains(&format!("#{rule} {RULE}\n")), "{out}");
    // Facts do not follow it there.
    let (_, after) = out.split_once("Notes that read like rules").unwrap();
    assert_eq!(after.lines().filter(|l| l.starts_with('#')).count(), 1, "{after}");
    assert!(p.cli(&["last", &format!("#{rule}")]).contains("\nShown"));
}

#[test]
fn a_small_store_starts_as_before() {
    let p = Place::new("small");
    p.remember(RULE);
    p.remember("The depot was painted blue by Osvaldo");
    let out = p.start();
    assert!(out.contains(RULE) && !out.contains("Notes that read like rules"), "{out}");
}

#[test]
fn a_mark_decides_and_goes_over_to_what_replaces_it() {
    let p = Place::new("mark");
    // Reads like a fact.
    let text = "Osvaldo painted the depot blue in the spring";
    let said = p.call("remember", serde_json::json!({"text": text, "tags": ["rule", "paint"]}));
    let marked = id(&said);
    let other = p.remember(RULE);
    p.fill(320, fact);
    let out = p.start();
    assert!(out.contains(&format!("#{marked} {text}\n")), "{out}");
    assert!(!p.cli(&["recall", "who painted the depot blue in the spring"]).contains("#rule"));

    let new = "Osvaldo painted the depot green in the autumn";
    let said = p.call("remember", serde_json::json!({"text": new, "replaces": marked}));
    p.fill(70, |i| fact(i + 400));
    let out = p.start();
    assert!(out.contains(&format!("#{} {new}\n", id(&said))) && !out.contains(text), "{out}");

    // The user takes one out; an agent that saves it again does not put it back.
    assert!(p.cli(&["rules"]).contains(RULE));
    assert!(p.cli(&["rules", "--remove", &other.to_string()]).contains("marked 1 of 1"));
    p.call("remember", serde_json::json!({"text": RULE, "tags": ["rule"]}));
    assert!(!p.start().contains(RULE));
    assert!(p.cli(&["rules", "--all"]).contains(RULE));
}

#[test]
fn what_no_longer_holds_is_not_shown() {
    let p = Place::new("gone");
    let ids: Vec<i64> = (0..4).map(|i| p.remember(&format!("{RULE} in part {i}"))).collect();
    p.fill(320, fact);
    let db = p.db();
    db.execute("UPDATE memories SET superseded_by = 400 WHERE id = ?1", [ids[0]]).unwrap();
    db.execute("UPDATE memories SET expires_at = unixepoch() - 5 WHERE id = ?1", [ids[1]]).unwrap();
    db.execute(
        "UPDATE memories SET expires_at = unixepoch() + 5000, session = 'other' WHERE id = ?1",
        [ids[2]],
    )
    .unwrap();
    let out = p.start();
    for (i, part) in ["part 0", "part 1", "part 2"].iter().enumerate() {
        assert!(!out.contains(part), "{i}: {out}");
    }
    assert!(out.contains("part 3"), "{out}");
}

#[test]
fn past_the_cap_rules_are_left_out_whole_and_counted() {
    let p = Place::new("cap");
    let marked = p.remember("Osvaldo painted the depot blue");
    p.cli(&["rules", "--add", &marked.to_string()]);
    let text = |i: usize| {
        format!(
            "Never rename the warehouse planner module number {i} without asking the operations team first, END{i}."
        )
    };
    p.fill(200, text);
    let out = p.start();
    assert!(out.contains(&format!("#{marked} ")), "the marked one goes first: {out}");
    for l in out.lines().filter(|l| l.contains("Never rename")) {
        assert!(l.contains("END"), "{l}");
    }
    assert!(out.len() < 1500 + 8000 + 700, "{}", out.len());
    let shown = out.lines().filter(|l| l.starts_with('#')).count();
    assert!(
        out.contains(&format!("({} more may be rules: recall \"all rules\";", 201 - shown)),
        "{shown} {out}"
    );
    let first = p.call("recall", serde_json::json!({"query": "all rules"}));
    let next = |n: usize| p.call("recall", serde_json::json!({"query": format!("all rules {n}")}));
    let all = format!("{first}\n{}\n{}", next(2), next(3));
    assert_eq!(next(4), "no more rules");
    assert_eq!(all.lines().filter(|l| l.starts_with('#')).count(), 201, "{all}");
}

#[test]
fn nothing_is_marked_while_saving_is_paused() {
    let p = Place::new("paused");
    let rule = p.remember(RULE);
    let plain = p.remember("Osvaldo painted the depot blue");
    p.fill(320, fact);
    p.cli(&["pause"]);
    let tags = || -> String {
        p.db().query_row("SELECT group_concat(tags) FROM memories", [], |r| r.get(0)).unwrap()
    };
    let before = tags();
    p.cli(&["rules", "--add", &plain.to_string()]);
    p.call("remember", serde_json::json!({"text": "Osvaldo painted the depot blue", "tags": ["rule"]}));
    assert_eq!(tags(), before);
    assert!(p.start().contains(&format!("#{rule} {RULE}")), "the brief goes on");
}
