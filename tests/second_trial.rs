//! Text that acts on a terminal or hides in it is not kept or shown, what
//! replaces a note keeps its key and takes effect, and `forget --about` finds
//! all that is stored of a subject.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A repository with a store of its own.
fn dir(name: &str) -> Dir {
    let d = std::env::temp_dir().join(format!("hippo-second-trial-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("shop/.git")).unwrap();
    Dir(dunce::canonicalize(&d).unwrap())
}

fn run_as(d: &Path, agent: bool, args: &[&str]) -> String {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
    c.args(args)
        .current_dir(d.join("shop"))
        .env("HOME", d)
        .env("USERPROFILE", d)
        .env("HIPPO_HOME", d.join("store"))
        .env("CLAUDE_CONFIG_DIR", d.join("claude"))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("CLAUDE_CODE_SESSION_ID");
    common::by_a_person(&mut c, d);
    if agent {
        c.env("CLAUDECODE", "1");
    }
    let out = c.output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {said}");
    said
}

fn run(d: &Path, args: &[&str]) -> String {
    run_as(d, false, args)
}

fn db(d: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(d.join("store/memory.db")).unwrap()
}

fn acts(c: char) -> bool {
    c.is_control() && c != '\n' && c != '\t' || matches!(c, '\u{202e}' | '\u{200b}' | '\u{e0041}')
}

const LINE: &str = concat!(
    r#"{"id":"6b000000-000000000001","at":1,"key":"c\u001bk","tags":["t\u0007g"],"#,
    r#""text":"The colour is \u001b]0;TITLE\u0007\u001b[2Jred \u202e"}"#,
    "\n"
);

#[test]
fn a_team_file_brings_nothing_that_acts_and_is_left_as_it_is() {
    let d = dir("team");
    let d = &d.0;
    let file = d.join("shop/.hippo/memories.jsonl");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, LINE).unwrap();
    run(d, &["team", "sync"]);
    let stored: (String, String, String) = db(d)
        .query_row("SELECT text, key, tags FROM memories", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap();
    assert!(!format!("{stored:?}").contains("\\u{"), "{stored:?}");
    let listed = run(d, &["list"]);
    assert!(listed.contains("TITLE") && !listed.chars().any(acts), "{listed:?}");
    let before = std::fs::read_to_string(&file).unwrap();
    for _ in 0..2 {
        assert!(run(d, &["team", "sync"]).contains("up to date"));
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    assert_eq!(db(d).query_row("SELECT COUNT(*) FROM memories", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
}

#[test]
fn what_an_older_version_stored_goes_out_clean() {
    let d = dir("old");
    let d = &d.0;
    run(d, &["remember", "The colour is red"]);
    let old = "The colour is \u{1b}[2J\u{9b}red\u{202e}\u{200b}\u{e0041}";
    db(d).execute("UPDATE memories SET text = ?1", [old]).unwrap();
    for args in [&["list"][..], &["recall", "colour"], &["list", "--json"], &["forget", "--about", "colour"]]
    {
        let said = run(d, args);
        assert!(said.contains("[2J"), "{args:?}: {said:?}");
        assert!(!said.chars().any(acts) && !said.contains("\\u001b"), "{args:?}: {said:?}");
    }
    let brief = run(d, &["hook", "session-start"]);
    assert!(brief.contains("[2J"), "{brief:?}");
    assert!(!brief.chars().any(acts) && !brief.contains("\\u001b"), "{brief:?}");
}

#[test]
fn nothing_that_acts_is_stored() {
    let d = dir("intake");
    let d = &d.0;
    run(
        d,
        &["remember", "--key", "paint\u{1b}", "--cue", "what\u{7} colour", "Paint is \u{1b}[31mred\u{200b}"],
    );
    let stored: String =
        db(d).query_row("SELECT text || key || tags FROM memories", [], |r| r.get(0)).unwrap();
    assert!(!stored.chars().any(acts), "{stored:?}");
}

#[test]
fn what_replaces_a_note_keeps_its_key() {
    let d = dir("key");
    let d = &d.0;
    run(d, &["remember", "--key", "deploy.target", "We deploy to Fly.io"]);
    run(d, &["remember", "--replaces", "1", "We deploy to Railway"]);
    run(d, &["remember", "--key", "deploy.target", "We deploy to Render"]);
    let listed = run(d, &["list"]);
    assert!(listed.contains("Render") && !listed.contains("Railway") && !listed.contains("Fly"), "{listed}");

    // A key that is given wins, and a note saved without one first leaves one.
    run(d, &["remember", "--replaces", "3", "--key", "deploy.host", "We deploy to Koyeb"]);
    run(d, &["remember", "Backups go to the Dublin bucket"]);
    let bucket = db(d).query_row("SELECT MAX(id) FROM memories", [], |r| r.get::<_, i64>(0)).unwrap();
    run(d, &["remember", "--key", "backups", "Backups go to the Leeds bucket"]);
    run(d, &["remember", "--replaces", &(bucket + 1).to_string(), "--key", "backups", "Backups go to Cork"]);
    let listed = run(d, &["list"]);
    assert!(listed.contains("[deploy.host] We deploy to Koyeb"), "{listed}");
    assert!(listed.contains("[backups] Backups go to Cork") && !listed.contains("Leeds"), "{listed}");
}

#[test]
fn an_edit_by_a_full_stop_takes_effect() {
    let d = dir("stop");
    let d = &d.0;
    run(d, &["remember", "We deploy on Fridays"]);
    run(d, &["remember", "--replaces", "1", "We deploy on Fridays."]);
    let listed = run(d, &["list"]);
    assert!(listed.contains("#2 We deploy on Fridays."), "{listed}");
    // A new note that differs only so is still already known.
    assert!(run(d, &["remember", "We  deploy on Fridays"]).contains("#2"));
    assert_eq!(run(d, &["list"]), listed);
}

#[test]
fn forget_about_finds_what_ended_and_what_waits_and_leaves_no_trace() {
    let d = dir("about");
    let d = &d.0;
    run(d, &["remember", "Marnie Okafor pays late"]);
    run(d, &["remember", "--key", "contact", "The contact is Marnie"]);
    run(d, &["remember", "--key", "contact", "The contact is Bo, after Marnie"]);
    db(d).execute("UPDATE memories SET expires_at = 100 WHERE id = 1", []).unwrap();
    run(d, &["review", "on"]);
    run_as(d, true, &["remember", "Marnie ships on Mondays"]);
    let listed = run(d, &["forget", "--about", "Marnie"]);
    assert!(listed.contains("#1 Marnie Okafor pays late") && listed.contains("(ended "), "{listed}");
    assert!(listed.contains("w1 Marnie ships on Mondays"), "{listed}");
    assert!(!listed.contains("What waits for your yes"), "{listed}");
    run(d, &["forget", "1", "3", "--with-older"]);
    run(d, &["review", "drop", "w1"]);
    let c = db(d);
    let tables: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for t in tables {
        let Ok(mut q) = c.prepare(&format!("SELECT * FROM \"{t}\"")) else { continue };
        let n = q.column_count();
        let mut rows = q.query([]).unwrap();
        while let Some(r) = rows.next().unwrap() {
            for i in 0..n {
                let v = format!("{:?}", r.get_ref(i).unwrap());
                assert!(!v.to_lowercase().contains("marnie"), "{t}: {v}");
            }
        }
    }
}

/// `from`'s team file, in `to`'s repository.
fn hand_over(from: &Path, to: &Path) {
    let file = |d: &Path| d.join("shop/.hippo/memories.jsonl");
    std::fs::create_dir_all(file(to).parent().unwrap()).unwrap();
    std::fs::copy(file(from), file(to)).unwrap();
    run(to, &["team", "sync"]);
}

#[test]
fn a_teammate_gets_an_edit_by_a_full_stop_and_two_who_replace_a_keyed_note_agree() {
    let (a, b) = (dir("ana"), dir("ben"));
    let (a, b) = (&a.0, &b.0);
    run(a, &["team", "init"]);
    run(a, &["remember", "--share", "We deploy on Fridays"]);
    run(a, &["remember", "--share", "--key", "deploy.target", "We deploy to Fly.io"]);
    hand_over(a, b);
    run(a, &["remember", "--replaces", "1", "We deploy on Fridays."]);
    hand_over(a, b);
    let listed = run(b, &["list"]);
    assert!(listed.contains("We deploy on Fridays."), "{listed}");

    let fly = |d: &Path| {
        let q = "SELECT id FROM memories WHERE key = 'deploy.target' AND superseded_by IS NULL";
        db(d).query_row(q, [], |r| r.get::<_, i64>(0)).unwrap().to_string()
    };
    run(b, &["remember", "--replaces", &fly(b), "We deploy to Render"]);
    // Said a second later, so that it is the newer.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(a, &["remember", "--replaces", &fly(a), "We deploy to Railway"]);
    let theirs = std::fs::read_to_string(b.join("shop/.hippo/memories.jsonl")).unwrap();
    let mine = a.join("shop/.hippo/memories.jsonl");
    let mut lines: Vec<String> =
        theirs.lines().chain(std::fs::read_to_string(&mine).unwrap().lines()).map(String::from).collect();
    lines.sort();
    lines.dedup();
    // As git's union of the two would have it.
    std::fs::write(&mine, lines.join("\n") + "\n").unwrap();
    run(a, &["team", "sync"]);
    hand_over(a, b);
    for d in [a, b] {
        let listed = run(d, &["list"]);
        assert!(listed.contains("Railway") && !listed.contains("Render"), "{listed}");
    }
}
