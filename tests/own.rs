//! `history`, `show`, `--as-of`, `--json`, the Markdown export and the
//! never-save list, as a user or a script meets them.

mod common;

use common::by_a_person;
use serde_json::{Value, json};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-own-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(d)
    }

    fn hippo(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        // In a repository, the project is the folder's: no name is given.
        if !self.0.join("shop/.git").exists() {
            c.args(["--namespace", "shop"]);
        }
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("HIPPO_NAMESPACE")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        by_a_person(&mut c, &self.0);
        c
    }

    /// Success, and stdout with stderr after it.
    fn fed(&self, args: &[&str], stdin: &str) -> (bool, String) {
        let mut c = self.hippo(args);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn run(&self, args: &[&str]) -> String {
        let (ok, s) = self.fed(args, "");
        assert!(ok, "{args:?}: {s}");
        s
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.hippo(args).stdin(Stdio::null()).output().unwrap();
        let s = String::from_utf8(out.stdout).unwrap();
        let v: Value = serde_json::from_str(&s).unwrap_or_else(|e| panic!("{args:?}: {e}: {s}"));
        assert_eq!(v["version"], 1, "{s}");
        v
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn each_command_gives_one_object() {
    let p = Place::new("json");
    let saved = p.json(&["remember", "The shop deploys to Heroku", "--key", "deploy.target", "--json"]);
    assert_eq!((&saved["saved"], &saved["id"]), (&json!(true), &json!(1)));
    let saved = p.json(&["remember", "The shop deploys to Fly.io", "--key", "deploy.target", "--json"]);
    assert_eq!(saved["replaced"], json!([1]));
    let r = p.json(&["recall", "where does the shop deploy", "--json"]);
    assert_eq!((r["command"].as_str(), r["memories"][0]["id"].as_i64()), (Some("recall"), Some(2)));
    // By its number: a memory, not a playbook.
    let r = p.json(&["recall", "#2", "--json"]);
    assert_eq!((r["memories"][0]["id"].as_i64(), &r["playbooks"]), (Some(2), &json!(null)));
    assert_eq!(p.json(&["list", "--json"])["memories"][0]["key"], "deploy.target");
    assert_eq!(p.json(&["show", "2", "--json"])["memory"]["replaced"][0]["id"], 1);
    let h = p.json(&["history", "deploy.target", "--json"]);
    assert_eq!(h["lines"][0]["values"].as_array().unwrap().len(), 2);
    assert_eq!(p.json(&["stats", "--json"])["projects"][0]["superseded"], 1);
    std::fs::create_dir_all(p.0.join(".kiro")).unwrap();
    let checks = p.json(&["doctor", "--json"])["checks"].as_array().unwrap().clone();
    assert!(checks.len() > 3 && checks.iter().all(|c| c["status"].is_string()), "{checks:?}");
    assert!(checks.iter().any(|c| c["message"].as_str().unwrap().contains("Kiro")), "{checks:?}");
    let all = p.json(&["recall", "where does the shop deploy", "--all-projects", "--json"]);
    assert_eq!((&all["memories"][0]["project"], &all["project"]), (&json!("shop"), &json!(null)));
    let today = p.json(&["list", "--json"])["memories"][0]["saved"].as_str().unwrap().to_string();
    assert!(p.run(&["list", "--as-of", &today]).contains("Fly.io"));
    assert_eq!(p.run(&["list", "--as-of", "2001-01-01"]), "no memory to list under \"shop\" on that day\n");
    assert!(p.run(&["recall", "--as-of", &today, "where does the shop deploy"]).contains("Fly.io"));
    assert!(p.run(&["history", "Heroku"]).contains("Fly.io"));
}

#[test]
fn markdown_and_back() {
    let (a, b) = (Place::new("md-a"), Place::new("md-b"));
    a.run(&["remember", "The shop deploys to Fly.io", "--key", "deploy.target"]);
    a.run(&["remember", "User prefers pnpm over npm", "--global"]);
    let md = a.run(&["export", "--format", "markdown"]);
    assert!(md.starts_with("<!-- hippo-mem export 1 -->"), "{md}");
    let out = a.0.join("out");
    a.run(&["export", "--format", "markdown", "--to", out.to_str().unwrap()]);
    let dir = out.to_str().unwrap();
    assert!(b.run(&["import", dir, "--dry-run"]).contains("would save 2"));
    assert!(b.run(&["import", dir]).contains("imported 2"));
    assert!(b.run(&["import", dir]).contains("imported 0 memories (2 already known"));
    assert!(b.run(&["list"]).contains("[deploy.target]"));
    let (ok, s) = b.fed(&["import", "-"], md.split_once("exported").map_or(&md, |x| x.0));
    assert!(ok && s.contains("imported 0 memories (2 already known"), "{s}");
}

/// Other notes in the folder of an export are notes; the export stays one.
#[test]
fn an_export_beside_other_notes_keeps_its_keys() {
    let (a, b) = (Place::new("md-c"), Place::new("md-d"));
    a.run(&["remember", "The shop deploys to Fly.io", "--key", "deploy.target"]);
    a.run(&["remember", "User prefers pnpm over npm", "--global"]);
    let out = a.0.join("out");
    let dir = out.to_str().unwrap();
    a.run(&["export", "--format", "markdown", "--to", dir]);
    std::fs::write(out.join("README.md"), "# Notes\n\n- The kiosk printer needs driver 4\n").unwrap();
    let said = b.run(&["import", dir, "--dry-run"]);
    assert!(said.contains("would save 3"), "{said}");
    let said = b.run(&["import", dir]);
    assert!(said.contains("imported 2 memories") && said.contains("imported 1 memories"), "{said}");
    let all = b.run(&["export"]);
    assert!(
        all.contains("deploy.target") && all.contains("driver 4") && !all.contains("hippo-mem export"),
        "{all}"
    );
    assert_eq!(all.lines().filter(|l| l.starts_with('{')).count(), 3, "{all}");
    assert!(all.lines().any(|l| l.contains("pnpm") && l.contains("\"global\"")), "{all}");
}

/// Every way of saving refuses what names a listed term, without saying it.
#[test]
fn never_holds_on_every_path() {
    let p = Place::new("never");
    p.run(&["never", "salary"]);
    p.run(&["never", "home address", "--global"]);
    assert!(p.run(&["never"]).contains("salary  (in shop)"));
    let nothing = || {
        let all = p.run(&["export"]);
        // After a space: an export holds times too.
        assert!(!all.contains(" 9000") && !all.contains("Elm"), "{all}");
    };
    // The command, by text and by key, to the project and to global.
    for args in [
        &["remember", "The salary is 9000"][..],
        &["remember", "It is 9000", "--key", "user.salary"],
        &["remember", "Salaries are 9000", "--global"],
        &["remember", "My home address is 4 Elm Road", "--global"],
    ] {
        let (ok, s) = p.fed(args, "");
        assert!(!ok && s.contains("never-save") && !s.contains("9000") && !s.contains("Elm"), "{s}");
    }
    assert_eq!(p.json(&["remember", "The salary is 9000", "--json"])["saved"], false);
    nothing();
    // The prompt hook.
    let prompt = json!({"prompt": "Remember that our salary band is 9000 from now on.", "session_id": "s1",
                        "cwd": p.0.join("shop")});
    let (ok, s) = p.fed(&["hook", "prompt"], &prompt.to_string());
    assert!(ok && s.contains("never-save") && !s.contains("9000"), "{s}");
    nothing();
    // The MCP tool.
    let call = |id, method: &str, params: Value| {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string() + "\n"
    };
    let asked = call(
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
                     "clientInfo": {"name": "t", "version": "1"}}),
    ) + &(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string() + "\n")
        + &call(2, "tools/call", json!({"name": "remember", "arguments": {"text": "The salary is 9000"}}));
    let mut c = p.hippo(&["serve"]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(asked.as_bytes()).unwrap();
    let mut replies = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut reply = String::new();
    while !reply.contains("\"id\":2") {
        reply.clear();
        assert!(std::io::BufRead::read_line(&mut replies, &mut reply).unwrap() > 0);
    }
    drop(stdin);
    let _ = child.wait();
    assert!(reply.contains("never-save") && !reply.contains("9000"), "{reply}");
    nothing();
    // Import: hippo's lines, and notes.
    let lines = json!({"namespace": "shop", "text": "The salary is 9000"}).to_string() + "\n";
    let (ok, s) = p.fed(&["import", "-"], &lines);
    assert!(ok && s.contains("never-save") && !s.contains("9000"), "{s}");
    let notes = p.0.join("notes.md");
    std::fs::write(&notes, "- The salary is 9000\n- The shop is painted blue\n").unwrap();
    let s = p.run(&["import", notes.to_str().unwrap()]);
    assert!(s.contains("never-save") && s.contains("imported 1") && !s.contains("9000"), "{s}");
    nothing();
    // Taken off the list, it is stored again; the other stays.
    p.run(&["never", "--remove", "salary"]);
    p.run(&["remember", "The salary is 9000"]);
    assert!(p.run(&["list"]).contains("9000"));
}

/// A command word where a name or a fact goes was taken for one, and the answer read
/// as if what it says had been done.
#[test]
fn a_command_word_in_the_wrong_place_changes_nothing() {
    let p = Place::new("words");
    p.run(&["remember", "The kiln heats to 900 degrees"]);
    let no = |args: &[&str], say: &str| {
        let (ok, s) = p.fed(args, "");
        assert!(!ok && s.contains(say), "{args:?}: {s}");
        assert!(!s.contains("another tool"), "{args:?}: {s}");
    };
    no(&["project", "list"], "nothing was done: `project` has no command `list`, only use, move");
    no(&["project", "rename", "barn"], "`project` has no command `rename`");
    no(&["team", "list"], "`team` has no command `list`");
    no(&["review", "approve", "all"], "`review` has no command `approve`");
    no(&["sessions", "delete"], "`sessions` has no command `delete`");
    no(&["capture", "enable"], "`capture` has no command `enable`");
    no(&["project", "move", "--from", "nosuch"], "nothing was moved");
    no(&["export", "--only", "nosuch"], "nothing was exported");
    let (_, s) = p.fed(&["delete", "1"], "");
    assert!(s.contains("no command `delete` here"), "{s}");
    for word in ["list", "delete", "Status", "undo"] {
        no(&["remember", word], "nothing was saved");
    }
    no(&["remember", "delete", "1"], "nothing was saved");
    for word in ["edit", "undo", "everything", "disable"] {
        no(&["never", word], "nothing was changed");
    }
    for word in [
        "allow",
        "undo",
        "block",
        "forget",
        "cancel",
        "erlaube",
        "Lösche",
        "permite",
        "autorise",
        "разреши",
        "borra",
        "Borrar",
        "efface",
        "annule",
        "annulla",
        "lo\u{308}sche",
    ] {
        no(&["never", word, "kestrel"], "this can mean two things");
    }
    // A number that is not there: nothing was done, and a script can tell.
    no(&["rules", "--add", "99"], "0 of 1. The others are no memories");
    no(&["project", "move", "99"], "nothing was moved");
    no(&["forget", "99"], "nothing was deleted");
    no(&["forget", "99", "--restore"], "nothing was deleted");
    // It names what does it, and how to mean the words.
    no(&["remember", "delete", "1"], "hippo-mem forget 1. ");
    no(&["remember", "delete", "#1"], "hippo-mem forget 1. ");
    // There already: as it should be.
    let (ok, s) = p.fed(&["project", "move", "1"], "");
    assert!(ok && s.contains("#1 is under") && s.contains("already: nothing to move"), "{s}");
    assert!(!s.contains("moved 0"), "{s}");
    no(&["project", "move", "1", "99"], "#99 does not exist");
    no(&["remember", "delete", "1"], "hippo-mem remember -- delete 1");
    // Under a key, a word can be the fact.
    for word in ["off", "none", "on", "all", "new"] {
        assert!(p.run(&["remember", "--key", "deploy.freeze", word]).starts_with("saved"), "{word}");
    }
    assert!(p.run(&["list"]).contains("[deploy.freeze] new"));
    assert!(p.run(&["history", "delete", "wigeon"]).contains("nothing is stored about \"delete wigeon\""));
    assert!(p.run(&["project"]).contains("shop"));
    // Meant as they are.
    p.run(&["remember", "--", "undo"]);
    assert!(p.run(&["remember", "use", "pnpm", "here"]).starts_with("saved"));
    assert!(
        p.run(&["remember", "add", "The", "clay", "is", "red"])
            .contains("\"add\" is saved as part of the fact")
    );
    assert!(p.run(&["list"]).contains("undo"));
}

#[test]
fn project_use_asks_back_at_a_command_word() {
    let p = Place::new("use");
    std::fs::create_dir_all(p.0.join("shop/.git")).unwrap();
    p.run(&["remember", "The kiln heats to 900 degrees"]);
    for word in ["list", "show", "Remove", "none", "off"] {
        let (ok, s) = p.fed(&["project", "use", word], "");
        assert!(!ok && s.contains("nothing was changed") && s.contains("project use -- "), "{word}: {s}");
    }
    assert!(p.run(&["list"]).contains("900 degrees"));
    // A name that holds nothing is most likely a slip.
    assert!(p.run(&["-n", "nosuch", "list"]).contains("no memory to list under \"nosuch\""));
    assert!(p.run(&["-n", "nosuch", "pause"]).contains("holds no memory"));
    let (ok, s) = p.fed(&["-n", "global", "pause"], "");
    assert!(!ok && s.contains("nothing was paused"), "{s}");
    assert!(p.run(&["project", "use", "--", "list"]).contains("now kept under \"list\""));
}

/// `never add kestrel` once protected "add kestrel", and said "added".
#[test]
fn never_does_what_the_first_word_says() {
    let p = Place::new("never-verbs");
    let list = || p.run(&["never", "--"]);
    let stored = |t: &str| p.fed(&["remember", t], "").0;
    let s = p.run(&["never", "add", "kestrel"]);
    assert!(s.contains("nothing that names \"kestrel\" is stored in shop"), "{s}");
    assert_eq!(list(), "kestrel  (in shop)\n");
    assert!(!stored("The kestrel nests in the tower"));
    assert_eq!(p.run(&["never", "list"]), list());
    assert_eq!(p.run(&["never", "Show"]), list());
    assert_eq!(p.run(&["never", "--list"]), list());
    p.run(&["never", "--add", "wigeon"]);
    assert!(p.run(&["never", "--remove", "wigeon"]).contains("removed \"wigeon\""));
    p.run(&["never", "add", "home", "address", "--global"]);
    assert!(list().contains("home address  (everywhere)"));
    for verb in ["remove", "delete", "rm"] {
        p.run(&["never", "add", "heron"]);
        assert!(p.run(&["never", verb, "heron"]).starts_with("removed \"heron\""), "{verb}");
        assert!(!list().contains("heron"), "{verb}");
    }
    // Nothing is guessed where it can mean two things, or nothing.
    let before = list();
    for args in [
        &["save", "falcon"][..],
        &["store", "manager"],
        &["list", "price"],
        &["add"],
        &["remove"],
        &["help"],
        &["clear"],
    ] {
        let (ok, s) = p.fed(&[&["never"][..], args].concat(), "");
        assert!(
            !ok && s.contains("nothing was changed") && s.contains("hippo-mem -n shop never "),
            "{args:?}: {s}"
        );
        assert_eq!(list(), before, "{args:?}");
    }
    // Whoever wants such words has quotes and `--`, and is not asked about them again.
    let s = p.run(&["never", "add on"]);
    assert!(s.contains("\"add on\"") && s.contains("\"on\" without \"add\""), "{s}");
    p.run(&["never", "--", "list"]);
    p.run(&["never", "--", "remove", "wall"]);
    let s = list();
    assert!(["add on", "list", "remove wall"].iter().all(|t| s.contains(&format!("{t}  (in shop)"))), "{s}");
    assert!(!s.contains("Check"), "{s}");
    for t in ["add on", "list"] {
        p.run(&["never", "--remove", t]);
        assert!(!list().contains(t), "{t}");
    }
    // Two words are a phrase, and it says so.
    let s = p.run(&["never", "falcon,", "osprey"]);
    assert!(s.contains("\"falcon osprey\"") && s.contains("once for each"), "{s}");
}

/// Entries of an older hippo-mem stay as they are; the list and each `never` point them out.
#[test]
fn never_points_out_commands_that_were_taken_for_phrases() {
    let p = Place::new("never-old");
    p.run(&["never", "salary"]);
    let c = rusqlite::Connection::open(p.0.join("home/memory.db")).unwrap();
    for (ns, term) in [("shop", "add kestrel"), ("", "list"), ("barn", "remove owl"), ("barn", "owl")] {
        c.execute("INSERT INTO never_save VALUES (?1, ?2)", [ns, term]).unwrap();
    }
    drop(c);
    let s = p.run(&["never"]);
    for line in [
        "add kestrel  (in shop)",
        "\"kestrel\" alone is stored",
        "  hippo-mem -n shop never kestrel",
        "  hippo-mem -n shop never --remove \"add kestrel\"",
        "  hippo-mem never --global --remove list",
        "  hippo-mem -n barn never --remove owl",
        "  hippo-mem -n barn never --remove \"remove owl\"",
    ] {
        assert!(s.contains(line), "{line}: {s}");
    }
    assert_eq!(p.run(&["never"]), s, "nothing changes by itself");
    // What it says to run puts it right.
    assert!(p.run(&["never", "kestrel"]).contains("--remove \"add kestrel\""));
    p.run(&["never", "--remove", "add kestrel"]);
    p.run(&["never", "--global", "--", "list"]);
    let s = p.run(&["never"]);
    assert!(s.contains("kestrel  (in shop)") && s.contains("list  (everywhere)"), "{s}");
    assert!(
        !s.contains("add kestrel") && !s.contains("\"list\"") && s.contains("Check \"remove owl\""),
        "{s}"
    );
}

/// A folder's name is text from outside: no line that is shown makes a shell run it.
#[cfg(unix)]
#[test]
fn never_shows_no_command_that_a_name_breaks_out_of() {
    let nasty = [
        "$(touch pwned)",
        "a`touch pwned`",
        "x\"; touch pwned; \"",
        "x\n  touch pwned",
        "-dash",
        "my shop",
        "\u{fc}ber",
    ];
    for name in nasty {
        let p = Place::new("never-names");
        p.run(&["never", "salary"]);
        let db = p.0.join("home/memory.db");
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute("INSERT INTO never_save VALUES (?1, 'add kestrel')", [name]).unwrap();
        let s = p.run(&["never"]);
        let shown: Vec<&str> = s.lines().filter(|l| l.starts_with("  ")).map(str::trim).collect();
        assert!(shown.len() == 3 && shown.iter().all(|l| l.starts_with("hippo-mem")), "{name}: {s}");
        let named = shown[0].contains("-n");
        assert_eq!(named, ["-dash", "my shop", "\u{fc}ber"].contains(&name), "{name}: {s}");
        assert_eq!(!named, s.contains("in that project's folder"), "{name}: {s}");
        for line in &shown[..2] {
            let bin = std::path::Path::new(env!("CARGO_BIN_EXE_hippo-mem")).parent().unwrap();
            let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
            let mut c = Command::new("sh");
            c.args(["-c", line])
                .env("PATH", path)
                .current_dir(p.0.join("shop"))
                .env("HOME", &p.0)
                .env("HIPPO_HOME", p.0.join("home"));
            c.env("HIPPO_NAMESPACE", name).env("HIPPO_NO_MODEL", "1").env_remove("HIPPO_DB");
            let out = by_a_person(&mut c, &p.0).output().unwrap();
            assert!(out.status.success(), "{line}: {}", String::from_utf8_lossy(&out.stderr));
        }
        assert!(!p.0.join("shop/pwned").exists(), "{name}");
        let left = "SELECT count(*), max(term) FROM never_save WHERE namespace = ?1";
        let left: (i64, String) = c.query_row(left, [name], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(left, (1, "kestrel".into()), "{name}: {s}");
    }
}

/// 0.31.1 and older made the word small only after it had parted it.
#[test]
fn never_finds_a_word_with_a_dotted_capital_i() {
    let p = Place::new("never-dot");
    let s = p.run(&["never", "\u{130}stanbul"]);
    assert!(s.contains("\"istanbul\""), "{s}");
    let refused = |t: &str| !p.fed(&["remember", &format!("The office in {t} closes at six")], "").0;
    let forms = ["\u{130}stanbul", "I\u{307}stanbul", "istanbul", "ISTANBUL", "Istanbul"];
    assert!(forms.iter().all(|t| refused(t)));
    assert!(p.run(&["never", "remove", "istanbul"]).starts_with("removed"));
    // As an older version left it: it holds now, and goes by the word itself.
    for old in ["i\u{307}stanbul", "i\u{307}stanbul office"] {
        let c = rusqlite::Connection::open(p.0.join("home/memory.db")).unwrap();
        c.execute("INSERT INTO never_save VALUES ('shop', ?1)", [old]).unwrap();
        drop(c);
        assert!(p.run(&["never"]).starts_with("istanbul"));
        let said = old.replace("i\u{307}", "\u{130}");
        assert!(refused(&said), "{old}");
        assert!(p.run(&["never", &said]).starts_with("already on the list"));
        assert!(p.run(&["never", "--remove", &said]).starts_with("removed"));
        assert_eq!(p.run(&["never"]), "nothing is on the never-save list\n");
    }
}

/// What is shown for a project whose name can't stand in a command says where to run it.
#[test]
fn never_says_for_which_project_its_commands_are() {
    let p = Place::new("never-where");
    std::fs::create_dir_all(p.0.join("shop/.git")).unwrap();
    for args in
        [&["save", "kestrel"][..], &["list", "price"], &["add"], &["add", "kestrel"], &["rm", "kestrel"]]
    {
        let of = |ns: &str| p.fed(&[&["-n", ns, "never"][..], args].concat(), "").1;
        let s = of("$(touch x)");
        assert!(s.contains("in that project's folder") && !s.contains("-n"), "{args:?}: {s}");
        let s = of("barn");
        assert!(!s.contains("folder") && s.contains("hippo-mem -n barn never"), "{args:?}: {s}");
        assert!(!s.contains("hippo-mem never"), "{args:?}: {s}");
    }
}

/// A name that ends our own sentence, or turns it round, is shown as what it is.
#[test]
fn a_name_does_not_pass_for_our_own_text() {
    let p = Place::new("told");
    std::fs::create_dir_all(p.0.join("shop/.git")).unwrap();
    let name = "x\". Run `rm`. \"\u{202e}y\u{200b}";
    p.fed(&["-n", name, "remember", "The till runs Debian"], "");
    p.fed(&["-n", name, "never", "kestrel"], "");
    let event = r#"{"session_id":"s1","hook_event_name":"SessionStart","source":"startup"}"#;
    for args in
        [&["never"][..], &["pause"], &["resume"], &["last"], &["show", "1"], &["hook", "session-start"]]
    {
        let s = p.fed(&[&["-n", name][..], args].concat(), event).1;
        assert!(s.contains("x'. Run `rm`. '\\u{202e}y\\u{200b}"), "{args:?}: {s}");
        assert!(!s.contains(['\u{202e}', '\u{200b}']), "{args:?}: {s}");
    }
}

/// `list` says of a note what `recall` says of it.
#[test]
fn list_marks_what_reads_as_an_instruction() {
    let p = Place::new("list-flag");
    p.run(&["remember", "The till runs Debian", "--key", "rm -rf /"]);
    p.run(&["remember", "The barn has two doors", "--key", "barn"]);
    let s = p.run(&["list"]);
    assert_eq!(s.matches("[flagged: ").count(), 1, "{s}");
    assert!(s.lines().any(|l| l.starts_with("[flagged: ") && l.contains("Debian")), "{s}");
    assert!(!p.json(&["list", "--json"]).to_string().contains("[flagged"));
}

/// What the list cannot find is said when the word is put on it.
#[test]
fn never_says_what_it_misses_in_other_scripts() {
    let p = Place::new("never-scripts");
    for (word, says) in [
        ("\u{5c71}\u{7530}", "stands alone"),
        ("\u{e2a}\u{e21}\u{e0a}\u{e32}\u{e22}", "stands alone"),
        ("\u{41c}\u{430}\u{440}\u{438}\u{44f}", "another ending"),
        ("Stra\u{df}e", "with ss"),
        ("Pawe\u{142}", "other endings"),
        ("maa\u{15f}", "other endings"),
        ("Dvo\u{159}\u{e1}k", "other endings"),
        ("Erd\u{151}s", "other endings"),
        ("\u{ff4b}\u{ff45}\u{ff53}", "full-width"),
    ] {
        let s = p.run(&["never", word]);
        assert!(s.contains("Careful") && s.contains(says), "{word}: {s}");
    }
    for word in ["kestrel", "M\u{fc}ller", "\u{130}stanbul", "caf\u{e9}"] {
        assert!(!p.run(&["never", word]).contains("Careful"), "{word}");
    }
}

/// `remember --path` in a repository, and the file a teammate commits.
#[test]
fn never_holds_for_paths_and_the_team_file() {
    let p = Place::new("never-team");
    let shop = p.0.join("shop");
    std::fs::create_dir_all(shop.join(".git")).unwrap();
    p.run(&["never", "salary"]);
    for args in [
        &["remember", "--path", "src/**", "The salary is 9000"][..],
        &["remember", "--path", "src/salary/**", "Amounts are in øre, 9000 at most"],
    ] {
        let (ok, s) = p.fed(args, "");
        assert!(!ok && s.contains("never-save") && !s.contains("9000"), "{s}");
    }
    p.run(&["remember", "--path", "src/pay/**", "Amounts are in cents"]);
    p.run(&[
        "remember",
        "Payday is the 25th",
        "--cue",
        "when is the salary paid?",
        "--cue",
        "when is payday?",
    ]);
    assert_eq!(p.json(&["show", "2", "--json"])["memory"]["cues"], json!(["when is payday?"]));
    assert_eq!(p.json(&["show", "1", "--json"])["memory"]["paths"], json!(["src/pay/**"]));
    assert!(p.run(&["show", "1"]).contains("src/pay/**"));

    // A teammate's file: the line stays in it, and out of this store.
    let mate = Place::new("never-mate");
    std::fs::create_dir_all(mate.0.join("shop/.git")).unwrap();
    mate.run(&["team", "init"]);
    mate.run(&["remember", "--share", "The salary run is on the 9000 server"]);
    mate.run(&["remember", "--share", "The till runs Debian"]);
    let file = |p: &Place| p.0.join("shop/.hippo/memories.jsonl");
    std::fs::create_dir_all(shop.join(".hippo")).unwrap();
    std::fs::copy(file(&mate), file(&p)).unwrap();
    let s = p.run(&["team", "sync"]);
    assert!(s.contains("never-save") && !s.contains("9000"), "{s}");
    p.run(&["remember", "--share", "The till is on port 7"]);
    let all = p.run(&["export"]);
    // After a space: an export holds times too.
    assert!(all.contains("Debian") && !all.contains(" 9000") && !all.contains("salary"), "{all}");
    let left = std::fs::read_to_string(file(&p)).unwrap();
    assert!(left.contains("9000 server") && left.contains("port 7"), "{left}");
}
