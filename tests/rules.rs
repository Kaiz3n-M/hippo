//! `hippo rules` from outside: what a session's start says, what an agent can
//! and cannot do. Offline, without models. The dialogue is tested in
//! src/confirmed.rs.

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
        self.cli(&["list"]); // makes the store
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
fn the_brief_is_as_before_but_for_one_line_that_can_be_turned_off() {
    let p = Place::new("line");
    p.fill(320, fact);
    let before = p.start();
    assert!(!before.contains("hippo rules"), "{before}");
    let p = Place::new("line2");
    p.remember("Never push to main without asking, and always run make check before you commit");
    p.fill(320, fact);
    let out = p.start();
    let (with, without): (Vec<&str>, Vec<&str>) = out.lines().partition(|l| l.contains("`hippo rules`"));
    assert!(with.len() == 1 && with[0].starts_with("(1 of the notes"), "{out}");
    assert!(p.cli(&["rules", "--hint", "off"]).contains("no longer say"));
    assert_eq!(p.start().lines().collect::<Vec<_>>(), without);
    p.cli(&["rules", "--hint", "on"]);
    assert_eq!(p.start(), out);
    p.cli(&["pause"]);
    assert!(!p.start().contains("`hippo rules`"));
}

#[test]
fn an_agent_can_confirm_nothing() {
    let p = Place::new("agent");
    let said = p.call("remember", serde_json::json!({"text": RULE, "tags": ["rule"]}));
    let one = id(&said).to_string();
    assert!(p.cli(&["rules"]).contains(RULE), "without a terminal it lists");
    p.cli(&["rules", "--add", &one]);
    let n: i64 = p
        .db()
        .query_row("SELECT count(*) FROM sqlite_master WHERE name IN ('confirmed', 'rule_files')", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, 0);
    assert!(!p.start().contains("<hippo-rules>") && !p.0.join("shop/.claude").exists());
}

#[test]
fn one_that_is_none_is_proposed_no_more_and_nor_is_what_replaces_it() {
    let p = Place::new("none");
    let one = p.remember(RULE);
    assert!(p.cli(&["rules", "--remove", &one.to_string()]).contains("marked 1 of 1"));
    assert!(!p.cli(&["rules"]).contains(RULE) && p.cli(&["rules", "--all"]).contains(RULE));
    assert!(!p.cli(&["recall", "how are commits signed off"]).contains("no-rule"));
    let new = "Commits in this project are signed off with git commit --signoff";
    p.call("remember", serde_json::json!({"text": new, "replaces": one}));
    assert!(!p.cli(&["rules"]).contains(new) && p.cli(&["rules", "--all"]).contains(new));
}

#[test]
fn every_rule_can_be_recalled_page_by_page() {
    let p = Place::new("pages");
    let text = |i: usize| {
        format!(
            "Never rename the warehouse planner module number {i} without asking the operations team first."
        )
    };
    p.fill(200, text);
    let page = |n: usize| p.call("recall", serde_json::json!({"query": format!("all rules {n}")}));
    let all = format!("{}\n{}\n{}", page(1), page(2), page(3));
    assert_eq!(page(4), "no more rules");
    assert_eq!(all.lines().filter(|l| l.starts_with('#')).count(), 200, "{all}");
}

#[test]
fn nothing_is_marked_while_saving_is_paused() {
    let p = Place::new("paused");
    let plain = p.remember("Osvaldo painted the depot blue");
    p.cli(&["pause"]);
    let tags = || -> String {
        p.db().query_row("SELECT group_concat(tags) FROM memories", [], |r| r.get(0)).unwrap()
    };
    let before = tags();
    p.cli(&["rules", "--add", &plain.to_string()]);
    assert_eq!(tags(), before);
}

#[test]
fn two_that_differ_stand_together_and_the_older_is_marked() {
    let p = Place::new("differ");
    let old = p.remember("SQL keywords are always written in upper case.");
    p.remember("Always ask before you add a dependency to the project.");
    p.remember("Never use tabs in Swift files, always four spaces.");
    let new = p.remember("SQL keywords are always written in lower case.");
    let out = p.cli(&["rules"]);
    let l: Vec<&str> = out.lines().collect();
    let at = l.iter().position(|x| x.contains(&format!("#{new} SQL"))).expect(&out);
    assert!(l[at].ends_with(&format!("; differs from #{old})")), "{out}");
    assert!(l[at + 1].contains(&format!("#{old} SQL")), "{out}");
    assert!(l[at + 1].ends_with(&format!("; maybe outdated: #{new} is newer and differs)")), "{out}");
    assert_eq!(out.matches("maybe outdated").count(), 1, "{out}");
}

#[test]
fn what_an_agent_suggests_is_offered_and_not_confirmed() {
    let p = Place::new("suggest");
    let a = p.remember("Labels for the oven go on the left shelf");
    let b = p.remember("The oven's labels are on the right shelf these days");
    let no = p.remember(RULE);
    p.cli(&["rules", "--remove", &no.to_string()]);
    let text = p.cli(&["rules", "--review"]);
    assert!(
        text.contains(&format!("#{a} Labels")) && text.contains("--suggest") && !text.contains(RULE),
        "{text}"
    );
    let said = p.cli(&[
        "rules",
        "--suggest",
        &a.to_string(),
        &format!("{no}"),
        "99",
        "--outdated",
        &format!("{a}:{b}"),
        "7:x",
    ]);
    assert!(said.contains("1 of them maybe outdated") && said.contains("Not a note here: 99 7:x"), "{said}");
    let out = p.cli(&["rules"]);
    let first = out.split("Doubtful").next().unwrap();
    assert!(
        first.contains(&format!("#{b} The oven")) && first.contains(&format!("maybe outdated: #{b} ")),
        "{out}"
    );
    assert!(!out.contains(RULE), "what the user said is no rule stays none: {out}");
    assert!(!p.start().contains("<hippo-rules>"));
    p.cli(&["pause"]);
    assert!(!p.cmd(&["rules", "--suggest", &a.to_string()]).status().unwrap().success());
}

#[test]
fn a_long_store_is_reviewed_page_by_page_and_offers_80_lines() {
    let p = Place::new("long");
    p.fill(900, |i| {
        format!("The {} shelf number {i} has labels that are kept in order", ["left", "right"][i % 2])
    });
    assert!(p.cli(&["rules", "--review"]).contains("hippo rules --review 2"));
    assert!(p.cli(&["rules", "--review", "2"]).contains("shelf number"));
    assert_eq!(p.cli(&["rules", "--review", "90"]), "no more notes\n");
    let n = p.cli(&["rules"]).lines().filter(|l| l.starts_with("  #")).count();
    assert!(n <= 80, "{n}");
}
