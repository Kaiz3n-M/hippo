//! `hippo-mem last` says of a memory whether it was shown, or why not, from what
//! hooks and server wrote down, and for a rule names the closest memories
//! without a verdict; and what they wrote down holds no text and nothing of a
//! memory that was forgotten. Keyword-only and offline.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Place {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("hippo-last-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        for d in ["home", "shop"] {
            std::fs::create_dir_all(p.join(d)).unwrap();
        }
        Place(p)
    }

    fn cmd(&self, project: &str) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.current_dir(self.0.join("shop"))
            .env("HIPPO_HOME", self.0.join("home"))
            .env_remove("HIPPO_DB")
            .env("HIPPO_NAMESPACE", project)
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_STOP_MISTAKES", "1")
            .stderr(Stdio::null());
        c
    }

    fn cli(&self, project: &str, args: &[&str]) -> String {
        String::from_utf8(self.cmd(project).args(args).output().unwrap().stdout).unwrap()
    }

    fn remember(&self, text: &str) -> i64 {
        self.cli("shop", &["remember", text])
            .split('#')
            .nth(1)
            .and_then(|s| s.split_whitespace().next()?.parse().ok())
            .unwrap()
    }

    fn hook(&self, args: &[&str], input: Value) -> String {
        let mut c = self.cmd("shop");
        let mut p = c.arg("hook").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        p.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
        String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
    }

    fn start(&self, session: &str) -> String {
        self.hook(&["session-start"], json!({"session_id": session, "source": "startup"}))
    }

    fn prompt(&self, session: &str, prompt: &str) -> String {
        self.hook(&["prompt"], json!({"session_id": session, "prompt": prompt}))
    }

    fn last(&self, rule: &str) -> String {
        self.cli("shop", &["last", rule])
    }

    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.0.join("home/memory.db")).unwrap()
    }

    /// The answer for the memory that comes first for `rule`, whose text has `part`.
    fn first(&self, rule: &str, part: &str) -> String {
        let s = self.last(rule);
        assert!(s.contains("if none is it, the rule is probably not stored"), "{s}");
        assert!(!s.contains("Not stored") && !s.contains("the agent had it"), "{s}");
        let line = s.lines().find(|l| l.starts_with('#')).unwrap_or_default();
        assert!(line.contains(part), "{s}");
        self.last(line.split_whitespace().next().unwrap())
    }

    /// Every value in the tables of the notes.
    fn noted(&self) -> Vec<String> {
        let db = self.db();
        let mut out = Vec::new();
        for t in ["receipts", "receipt_items", "receipt_changes"] {
            let mut s = db.prepare(&format!("SELECT * FROM {t}")).unwrap();
            let n = s.column_count();
            let mut rows = s.query([]).unwrap();
            while let Some(r) = rows.next().unwrap() {
                out.extend((0..n).map(|i| format!("{:?}", r.get_ref(i).unwrap())));
            }
        }
        out
    }

    fn serve(&self) -> Server {
        let mut c = self.cmd("shop");
        let mut p = c.arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let out = BufReader::new(p.stdout.take().unwrap());
        let mut s = Server(p, out);
        let params = json!({"protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": {"name": "t", "version": "1"}});
        s.ask(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": params}));
        s.say(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        s
    }
}

struct Server(Child, BufReader<std::process::ChildStdout>);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Server {
    fn say(&mut self, m: Value) {
        writeln!(self.0.stdin.as_mut().unwrap(), "{m}").unwrap();
    }

    fn ask(&mut self, m: Value) -> Value {
        self.say(m);
        let mut l = String::new();
        self.1.read_line(&mut l).unwrap();
        serde_json::from_str(&l).unwrap()
    }

    fn call(&mut self, tool: &str, args: Value) -> String {
        let p = json!({"name": tool, "arguments": args});
        let r = self.ask(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": p}));
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    }
}

#[test]
fn a_memory_was_shown_or_not_and_a_rule_gets_no_verdict() {
    let p = Place::new("three");
    assert!(p.last("").contains("No session of \"shop\" is on record"));
    let shown = p.remember("Install packages with pnpm, never npm");
    p.cli("blog", &["remember", "Posts are written in British spelling"]);
    let old = p.remember("Deploys go out on Fridays from the main branch");
    p.cli("shop", &["remember", "--replaces", &old.to_string(), "Releases leave every Monday morning"]);
    assert!(p.last("pnpm packages").contains("Whether they were shown is not known"));
    assert!(p.start("s1").contains("pnpm"));
    p.prompt("s1", "ok");
    p.prompt("s1", "/compact");
    p.prompt("s1", "tidy the readme wording please");
    p.remember("Name migrations after the ticket number");

    let s = p.last("install packages with pnpm");
    let first = s.lines().skip_while(|l| !l.starts_with('#')).take(2).collect::<Vec<_>>().join("|");
    assert!(first.starts_with(&format!("#{shown} ")) && first.contains("    shown: "), "{s}");
    assert!(s.contains("    not shown: it is stored for project \"blog\""), "{s}");
    let s = p.last(&format!("#{shown}"));
    assert!(s.starts_with(&format!("#{shown} ")) && s.contains("\nShown in the latest session"), "{s}");
    assert!(s.contains("session start") && !s.contains("prompt hook"), "{s}");
    let s = p.first("British spelling posts", "British");
    assert!(s.contains("Stored, but not shown") && s.contains("stored for project \"blog\""), "{s}");
    assert!(s.contains("only a word or two") && s.contains("was a command"), "{s}");
    let s = p.first("deploys on Fridays", "Fridays");
    assert!(s.contains("Stored, but not shown") && s.contains("it had been replaced by #"), "{s}");
    assert!(s.contains("Since replaced") && s.contains("Monday"), "{s}");
    let s = p.first("migrations ticket number", "ticket");
    assert!(s.contains("it was not stored yet") && !s.contains("did not match"), "{s}");
    let s = p.last("no emojis anywhere");
    assert!(s.contains("if none is it, the rule is probably not stored") && !s.contains("Not stored"), "{s}");
    assert_eq!(s.lines().filter(|l| l.starts_with('#')).count(), 5, "{s}");
    assert!(p.last("#999").starts_with("There is no memory #999"));
    let s = p.last("");
    assert!(s.contains("session s1") && s.contains("3 prompts") && s.contains("Install packages"), "{s}");
}

#[test]
fn a_forgotten_memory_leaves_nothing_and_no_text_is_noted() {
    let p = Place::new("forget");
    let id = p.remember("The quoll service listens on port 9417");
    let other = p.remember("The wombat queue is drained nightly");
    p.start("s1");
    let out = p.prompt("s1", "which port does the quoll service use?");
    assert!(out.contains("9417"), "{out}");
    p.cli("shop", &["recall", "quoll service port"]);
    let left = |id: i64| -> i64 {
        let q = "SELECT (SELECT count(*) FROM receipt_items WHERE id = ?1)
                      + (SELECT count(*) FROM receipt_changes WHERE id = ?1)";
        p.db().query_row(q, [id], |r| r.get(0)).unwrap()
    };
    assert!(left(id) > 1 && left(other) > 0);
    // Without the times: any four digits come up in them.
    let words = p.noted().into_iter().filter(|v| !v.starts_with("Real("));
    let all = words.collect::<Vec<_>>().join(" ").to_lowercase();
    // SQLite gives text back as bytes there.
    let bytes = |s: &str| s.bytes().map(|b| b.to_string()).collect::<Vec<_>>().join(", ");
    for w in ["quoll", "9417", "wombat", "which"] {
        assert!(!all.contains(w) && !all.contains(&bytes(w)), "{w}: {all}");
    }
    p.cli("shop", &["forget", &id.to_string()]);
    assert_eq!(left(id), 0);
    let s = p.last("");
    assert!(!s.contains(&format!("#{id} ")) && s.contains("nothing that is still stored"), "{s}");
    let s = p.last("quoll service port");
    assert!(!s.contains("9417") && !s.contains(&format!("#{id} ")), "{s}");
    assert!(p.last(&format!("#{id}")).starts_with("There is no memory"));
    // An older hippo, which knows nothing of the notes, deletes the row alone.
    p.db().execute("DELETE FROM memories WHERE id = ?1", [other]).unwrap();
    assert_eq!(left(other), 0);
}

#[test]
fn a_recall_counts_for_the_only_session_and_for_none_of_two() {
    let p = Place::new("two");
    for i in 0..40 {
        p.remember(&format!("Never rename the numbered warehouse planner module {i} without asking ops"));
    }
    let id = p.cli("shop", &["remember", "Invoices are archived in the basement folder"]);
    let id = id.split('#').nth(1).unwrap().split_whitespace().next().unwrap().to_string();
    let said = |p: &Place| p.last(&format!("#{id}"));
    p.start("s1");
    p.prompt("s1", "tidy the readme wording please");
    let s = said(&p);
    let mut server = p.serve();
    if s.contains("not shown") {
        assert!(s.contains("no room") && s.contains("did not match"), "{s}");
    }
    server.call("recall", json!({"query": "where are invoices archived"}));
    let s = said(&p);
    assert!(s.contains("\nShown") && s.contains("  recall"), "{s}");
    // A second session: the server cannot tell whose call it is.
    p.start("s2");
    p.prompt("s2", "tidy the readme wording please");
    server.call("recall", json!({"query": "where are invoices archived"}));
    let s = said(&p);
    assert!(s.contains("maybe: recall, in one of the sessions running here"), "{s}");
    let saved = server.call("remember", json!({"text": "Badges are printed on Thursdays"}));
    assert!(saved.starts_with("saved #"), "{saved}");
}

/// A note too long for the hook is only named there: the agent had not read it,
/// unless it did so by its number afterwards.
#[test]
fn a_named_note_was_not_shown_until_it_is_read() {
    let p = Place::new("named");
    let story = "The harbour crane was painted twice, and nobody minded the colour. ".repeat(50);
    let id = p.remember(&format!("The quoll service keeps a port open. {story}"));
    let said = |p: &Place| p.last(&format!("#{id}"));
    p.start("s1");
    let out = p.prompt("s1", "which port does the quoll service keep open?");
    assert!(out.contains("characters, not shown;"), "{out}");
    let s = said(&p);
    assert!(s.contains("Named, not shown, in the latest session here"), "{s}");
    assert!(s.contains("named, not shown: the agent had only its first words"), "{s}");
    assert!(!s.contains("the agent had it") && !s.contains("\nShown"), "{s}");
    let all = p.cli("shop", &["last"]);
    assert!(all.contains("(named, not shown: its first words only)"), "{all}");
    let near = p.last("quoll service port");
    assert!(near.contains("    named, not shown: ") && !near.contains("    shown: "), "{near}");
    let whole = p.serve().call("recall", json!({"query": format!("#{id}")}));
    assert!(whole.contains("nobody minded"), "{whole}");
    let s = said(&p);
    assert!(s.contains("\nShown") && s.contains("first only named, then read with recall"), "{s}");
    assert!(s.contains("prompt hook: named, not shown") && s.contains("  recall\n"), "{s}");
    let all = p.cli("shop", &["last"]);
    assert!(all.contains(&format!("again: #{id} (now whole)")), "{all}");
}

#[test]
fn an_agent_without_hooks_or_deaf_at_prompts() {
    let p = Place::new("deaf");
    p.remember("Invoices are archived in the basement folder");
    let mut server = p.serve();
    server.call("recall", json!({"query": "where are invoices archived"}));
    let s = p.first("invoices archived basement", "Invoices");
    assert!(s.contains("\nShown") && s.contains("no hippo hooks"), "{s}");
    drop(server);
    let ask = json!({"conversation_id": "c", "session_id": "c1", "prompt": "I prefer tabs over spaces in Go files."});
    p.hook(&["prompt", "--format", "cursor"], ask);
    let s = p.first("tabs over spaces in Go", "tabs");
    assert!(s.contains("Stored, but not shown") && s.contains("takes nothing from hippo at prompts"), "{s}");
}

#[test]
fn a_note_that_could_not_be_written_is_owned_up_to() {
    let p = Place::new("lost");
    p.remember("Install packages with pnpm, never npm");
    p.start("s1");
    let db = p.db();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let out = p.prompt("s1", "install the packages with pnpm for this");
    assert!(out.contains("pnpm"), "{out}");
    db.execute_batch("ROLLBACK").unwrap();
    let s = p.last("");
    assert!(s.contains("could not be noted"), "{s}");
}

#[test]
fn a_stop_before_a_tool_and_a_compaction_are_told() {
    let p = Place::new("tool");
    let mut server = p.serve();
    p.start("s1");
    let args = json!({"text": "Migrations need DB_ROLE=migrator, or they fail", "avoid": "alembic upgrade unless DB_ROLE=migrator"});
    let saved = server.call("remember", args);
    assert!(saved.starts_with("saved #"), "{saved}");
    let s = p.first("migrations DB_ROLE migrator", "DB_ROLE");
    assert!(s.contains("\nShown") && s.contains("saved by the agent itself"), "{s}");
    let call = |session: &str, agent: Option<&str>| {
        let mut v = json!({"session_id": session, "tool_name": "Bash",
                           "tool_input": {"command": "alembic upgrade head"}});
        if let Some(a) = agent {
            v["agent_id"] = json!(a);
        }
        p.hook(&["pre-tool"], v)
    };
    p.prompt("s2", "tidy the readme wording please");
    assert!(call("s2", Some("helper")).contains("deny"));
    let s = p.first("migrations DB_ROLE migrator", "DB_ROLE");
    assert!(s.contains("shown to a subagent only") && s.contains("no record of this session before"), "{s}");
    assert!(call("s2", None).contains("deny"));
    p.hook(&["session-start"], json!({"session_id": "s2", "source": "compact"}));
    let s = p.first("migrations DB_ROLE migrator", "DB_ROLE");
    assert!(s.contains("\nShown") && s.contains("before a tool"), "{s}");
}

#[test]
fn notes_are_bounded() {
    let p = Place::new("bound");
    p.remember("Install packages with pnpm, never npm");
    p.start("old");
    p.db()
        .execute_batch(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000)
             INSERT INTO receipts SELECT 100 + i, unixepoch() - 60, 1, 'x', 'shop', 'prompt', '' FROM n;
             INSERT INTO receipt_items SELECT seq, 1, 'shown' FROM receipts WHERE seq > 100;",
        )
        .unwrap();
    let count = |t: &str| -> i64 {
        p.db().query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0)).unwrap()
    };
    p.prompt("s1", "install the packages with pnpm for this");
    assert_eq!(count("receipts"), 2000);
    assert!(count("receipt_items") <= 2000);
    // Older than a week: gone when the next session starts.
    p.db().execute_batch("UPDATE receipts SET at = at - 8 * 86400").unwrap();
    p.start("s2");
    assert_eq!((count("receipts"), count("receipt_items")), (1, 1));
}

/// A prompt for which nothing matched writes nothing to the database, and is
/// told all the same; at most 100 of them.
#[test]
fn a_prompt_that_matches_nothing_is_noted_in_the_session_alone() {
    let p = Place::new("quiet");
    let id = p.remember("Install packages with pnpm, never npm");
    p.start("s1");
    let count = || -> i64 { p.db().query_row("SELECT count(*) FROM receipts", [], |r| r.get(0)).unwrap() };
    let before = count();
    assert_eq!(p.prompt("s1", "tidy the readme wording please"), "");
    assert_eq!(count(), before);
    let state = std::fs::read_to_string(p.0.join("home/sessions/s1.json")).unwrap();
    assert!(!state.contains("readme") && !state.contains("pnpm"), "{state}");
    assert!(p.last("").contains("1 prompt\n"), "{}", p.last(""));
    // The session that spoke last, though it wrote nothing there.
    p.start("s2");
    p.prompt("s1", "tidy the readme wording please");
    let s = p.last(&format!("#{id}"));
    assert!(s.contains("(session s1)") && s.contains("\nShown"), "{s}");
    let mut st: Value = serde_json::from_str(&state).unwrap();
    let one = st["quiet"][0].clone();
    st["quiet"] = json!(vec![one; 100]);
    std::fs::write(p.0.join("home/sessions/s1.json"), st.to_string()).unwrap();
    p.prompt("s1", "tidy the readme wording please");
    let s = p.last("");
    assert!(s.contains("100 prompts") && s.contains("only the last 100 are on record"), "{s}");
}

impl Place {
    /// `n` memories without a key, saved one after the other; their numbers.
    fn fill(&self, n: usize, text: impl Fn(usize) -> String) -> Vec<i64> {
        let mut db = self.db();
        let tx = db.transaction().unwrap();
        let ids = (0..n)
            .map(|i| {
                tx.execute(
                    "INSERT INTO memories (namespace, text, tags, created_at) VALUES ('shop', ?1, '', unixepoch())",
                    [text(i)],
                )
                .unwrap();
                tx.last_insert_rowid()
            })
            .collect();
        tx.commit().unwrap();
        ids
    }

    fn why(&self, id: i64) -> String {
        let s = self.last(&format!("#{id}"));
        assert!(s.contains("Stored, but not shown"), "{s}");
        s
    }
}

fn detail(i: usize) -> String {
    format!("The depot at gate {i} keeps its spare pallets behind the blue shed number {}", i * 7)
}

/// With hundreds of memories the start brief looks at some of them only. What
/// it never looked at did not lose its place for want of room.
#[test]
fn in_a_full_store_the_start_says_what_it_looked_at() {
    let p = Place::new("full-start");
    let rule = p.remember("Never put a jokey line into a birthday card");
    // How work is done in the project is looked for among all of them.
    let on_work = p.remember("Never put a jokey line into a commit message");
    let keyed = p.cli("shop", &["remember", "The kiosk lease runs until spring", "--key", "kiosk.lease"]);
    assert!(keyed.contains('#'), "{keyed}");
    let put_right = p.fill(1, |_| "The night porter is called Osvaldo".into())[0];
    p.db().execute("UPDATE memories SET source = 'corrected' WHERE id = ?1", [put_right]).unwrap();
    let ids = p.fill(320, detail);
    let out = p.start("s1");
    let shown = |id: i64| out.contains(&format!("#{id} "));
    assert!(!shown(rule) && shown(on_work) && out.contains("Osvaldo"), "{out}");
    let looked = |s: &str| !s.contains("not among those a session start looks at");
    let s = p.why(rule);
    assert!(!looked(&s) && s.contains("60 newest") && !s.contains("no room"), "{s}");
    let at = ids.len() - 60;
    let s = p.why(ids[at - 1]);
    assert!(!looked(&s), "the 61st: {s}");
    assert!(!shown(ids[at]), "{out}");
    let s = p.why(ids[at]);
    assert!(looked(&s) && s.contains("no room"), "the 60th: {s}");

    // The note of a hippo that did not write down what it looked at.
    p.db()
        .execute_batch("UPDATE receipts SET flags = ''; DELETE FROM receipt_items WHERE why = 'room'")
        .unwrap();
    let s = p.why(rule);
    assert!(s.contains("hippo can't know why") && !s.contains("no room"), "{s}");
}

/// What the start looked at, and only that, is said to have had no room,
/// for each of many memories, with keys and without.
#[test]
fn in_a_full_store_keys_are_always_looked_at() {
    let p = Place::new("full-keys");
    p.remember("Badges are printed on Thursdays");
    let ids = p.fill(300, detail);
    let db = p.db();
    for id in ids.iter().take(100) {
        db.execute("UPDATE memories SET key = 'depot.' || id WHERE id = ?1", [id]).unwrap();
    }
    drop(db);
    let out = p.start("s1");
    for (i, id) in ids.iter().enumerate().step_by(9) {
        if out.contains(&format!("#{id} ")) {
            continue;
        }
        let s = p.why(*id);
        assert_eq!(s.contains("no room"), !(100..240).contains(&i), "{i}: {s}");
        assert_eq!(
            s.contains("not among those a session start looks at"),
            (100..240).contains(&i),
            "{i}: {s}"
        );
    }
}

/// Hundreds of memories that share words with what was asked: hippo compares
/// closely with the closest few only, and leaves out more than a note holds.
#[test]
fn in_a_full_store_the_reasons_at_prompts_and_recalls_claim_no_more_than_is_known() {
    let p = Place::new("full-asked");
    let far = p.remember("Badges are printed on Thursdays");
    let fact = p.fill(1, |_| "The project's package manager is pnpm".into())[0];
    p.db().execute("UPDATE memories SET key = 'stack.package-manager' WHERE id = ?1", [fact]).unwrap();
    let book = p.remember(
        "Playbook: Close the depot\nWhen: closing the depot\n1. Run `make lock`\n2. Ring the porter",
    );
    let ids = p.fill(320, detail);
    p.start("s1");
    p.prompt("s1", "where does the depot keep its spare pallets behind the blue shed?");
    p.prompt("s1", "how many lamps does the lighthouse need?");
    let s = p.why(far);
    assert!(s.contains("not close enough to the prompt") && !s.contains("below the threshold)"), "{s}");
    let s = p.why(book);
    assert!(s.contains("only gives the names of playbooks") && s.contains("not surely"), "{s}");
    let said: Vec<String> = ids.iter().step_by(40).map(|id| p.last(&format!("#{id}"))).collect();
    assert!(said.iter().any(|s| s.contains("more memories matched than a note holds")), "{said:?}");

    // A reply holds so many, and so much: which of the two it was is not noted.
    let mut server = p.serve();
    let q = json!({"query": "where are the spare pallets behind the blue shed?", "k": 2});
    let out = server.call("recall", q);
    assert!(out.contains("spare pallets"), "{out}");
    let s = ids.iter().map(|id| p.last(&format!("#{id}"))).find(|s| s.contains("but not shown")).unwrap();
    assert!(!s.contains("not among the closest to what"), "{s}");
    assert!(s.contains("or it did not fit"), "{s}");
}

/// A question about a time alone is answered with the newest of that time.
#[test]
fn what_was_saved_then_did_not_match_worse() {
    let p = Place::new("full-time");
    p.remember("Badges are printed on Thursdays");
    let ids = p.fill(30, detail);
    p.start("s1");
    let out = p.prompt("s1", "what did we decide today?");
    assert!(out.contains(&format!("#{} ", ids[29])), "{out}");
    let s = p.last(&format!("#{}", ids[2]));
    assert!(s.contains("saved in the time asked about") && !s.contains("others matched better"), "{s}");
}
