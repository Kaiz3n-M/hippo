//! Whose memories a folder shows, when what is in it was restored, moved, cloned again or
//! replaced: real git, the real binary, one folder and one store per row. Each row says
//! whether the person's own notes are shown, whether another repository's are, whether the
//! person is told, and whether the command they are told works as written. Skipped without
//! git; a way to copy that the system does not have is left out.
//!
//! `cargo test --test restore -- --nocapture` prints the table.

use serde_json::json;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const ACME: &str = "https://github.com/acme/app";
const INITECH: &str = "https://github.com/initech/other";

struct World {
    root: PathBuf,
    /// Commits are from January 2026: what a person restores is older than today.
    past: bool,
    path: Option<std::ffi::OsString>,
}

impl World {
    fn new(n: usize) -> World {
        let root = std::env::temp_dir().join(format!("hippo-restore-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("w")).unwrap();
        World { root: dunce::canonicalize(&root).unwrap(), past: true, path: None }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.root.join("w").join(rel)
    }

    fn git(&self, dir: &Path, args: &[&str]) {
        let mut c = Command::new("git");
        c.args(["-c", "user.name=T", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"])
            .args(["-c", "init.defaultBranch=main", "-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        if self.past {
            c.env("GIT_AUTHOR_DATE", "2026-01-05T10:00:00Z")
                .env("GIT_COMMITTER_DATE", "2026-01-05T10:00:00Z");
        }
        let out = c.output().expect("git runs");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// A repository with one commit, which no other has.
    fn repo(&self, rel: &str, origin: &str, text: &str) {
        let d = self.at(rel);
        fs::create_dir_all(&d).unwrap();
        self.git(&d, &["init", "-q"]);
        if !origin.is_empty() {
            self.git(&d, &["remote", "add", "origin", origin]);
        }
        self.commit(rel, text);
    }

    fn commit(&self, rel: &str, text: &str) {
        fs::write(self.at(rel).join("run.sh"), text).unwrap();
        self.git(&self.at(rel), &["add", "."]);
        self.git(&self.at(rel), &["commit", "-q", "-m", text]);
    }

    fn env<'a>(&self, c: &'a mut Command, dir: &Path) -> &'a mut Command {
        for (k, _) in std::env::vars_os() {
            let k2 = k.to_string_lossy();
            if k2.starts_with("CLAUDE")
                || k2.starts_with("HIPPO")
                || k2.starts_with("GIT_")
                || k2 == "AI_AGENT"
            {
                c.env_remove(&k);
            }
        }
        let home = self.root.join("home");
        fs::create_dir_all(&home).unwrap();
        c.current_dir(dir)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("XDG_CONFIG_HOME", home.join("cfg"))
            .env("CLAUDE_CONFIG_DIR", home.join("claude"))
            .env("HIPPO_HOME", home.join("hippo"))
            .env("HIPPO_NO_MODEL", "1");
        if let Some(p) = &self.path {
            c.env("PATH", p);
        }
        c
    }

    fn hippo(&self, rel: &str, args: &[&str], stdin: &str) -> String {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        self.env(c.args(args), &self.at(rel))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
    }

    fn session(&self, rel: &str) -> String {
        let input = json!({"cwd": self.at(rel), "session_id": "s", "source": "startup",
                           "hook_event_name": "SessionStart"});
        self.hippo(rel, &["hook", "session-start"], &input.to_string())
    }

    fn save(&self, rel: &str, text: &str) {
        let out = self.hippo(rel, &["remember", text], "");
        assert!(out.contains("saved"), "{out}");
    }

    /// Windows gives a folder the creation time of one of its name that was deleted less
    /// than 15 seconds ago: what is made in it then is not known as another.
    fn without(&self, rel: &str) {
        fs::remove_dir_all(self.at(rel)).unwrap();
        if cfg!(windows) {
            std::thread::sleep(Duration::from_secs(16));
        }
    }

    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.root.join("home/hippo/memory.db")).unwrap()
    }

    /// The store as a hippo before 0.44 left it, which noted nothing of a repository.
    fn before_044(&self) {
        self.db()
            .execute_batch("DROP TABLE IF EXISTS project_marks; UPDATE project_dirs SET told = 1")
            .unwrap();
    }

    /// What 0.43 wrote when it met the repository that is at `rel` now: over the row of
    /// the one before.
    fn met_by_043(&self, rel: &str, ns: &str) {
        let other = self.root.join("other.db");
        self.hippo(rel, &["--db", other.to_str().unwrap(), "project"], "");
        let db = self.db();
        db.execute("ATTACH ?1 AS o", [other.to_str().unwrap()]).unwrap();
        db.execute_batch(&format!(
            "DELETE FROM project_dirs WHERE root IN (SELECT root FROM o.project_dirs);
             INSERT INTO project_dirs SELECT root, git, birth, remote, base, was, alias, '{ns}', 1 FROM o.project_dirs;
             UPDATE project_names SET upto = (SELECT max(id) FROM memories);
             INSERT OR IGNORE INTO project_names SELECT '{ns}', coalesce(max(id), 0) FROM memories;
             DROP TABLE IF EXISTS project_marks;"
        ))
        .unwrap();
    }

    /// Another repository or folder that is made now, after the last note.
    fn later(&mut self) {
        self.past = false;
        std::thread::sleep(Duration::from_millis(1100));
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Copy folder `a` to `b`, which is not there. None where the system can't.
type Copy = (&'static str, fn(&Path, &Path) -> Option<()>);

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Option<()> {
    Command::new(program).args(args).output().ok()?.status.success().then_some(())
}

fn slash(p: &Path) -> std::ffi::OsString {
    let mut s = p.as_os_str().to_os_string();
    s.push("/");
    s
}

fn by_hand(a: &Path, b: &Path) -> Option<()> {
    fs::create_dir_all(b).ok()?;
    for e in fs::read_dir(a).ok()?.flatten() {
        let to = b.join(e.file_name());
        if e.path().is_dir() {
            by_hand(&e.path(), &to)?;
        } else {
            fs::write(to, fs::read(e.path()).ok()?).ok()?;
        }
    }
    Some(())
}

const COPIES: &[Copy] = &[
    ("copied file by file", by_hand),
    ("cp -R", |a, b| cfg!(unix).then(|| run("cp", &["-R".as_ref(), a.as_os_str(), b.as_os_str()]))?),
    ("cp -pR", |a, b| cfg!(unix).then(|| run("cp", &["-pR".as_ref(), a.as_os_str(), b.as_os_str()]))?),
    ("ditto", |a, b| cfg!(target_os = "macos").then(|| run("ditto", &[a.as_os_str(), b.as_os_str()]))?),
    ("rsync -a", |a, b| cfg!(unix).then(|| run("rsync", &["-a".as_ref(), &slash(a), &slash(b)]))?),
    ("rsync -r", |a, b| cfg!(unix).then(|| run("rsync", &["-r".as_ref(), &slash(a), &slash(b)]))?),
    ("tar", |a, b| {
        let t = b.with_extension("tar");
        fs::create_dir_all(b).ok()?;
        run("tar", &["-cf".as_ref(), t.as_os_str(), "-C".as_ref(), a.as_os_str(), ".".as_ref()])?;
        run("tar", &["-xf".as_ref(), t.as_os_str(), "-C".as_ref(), b.as_os_str()])
    }),
];

#[derive(Debug, PartialEq, Clone, Copy)]
enum Own {
    Shown,
    /// Not shown, and the person is told.
    Told,
    None,
}

struct Want {
    own: Own,
    strange: bool,
    /// What the command they are told gives back.
    command: Option<&'static str>,
}

const SHOWN: Want = Want { own: Own::Shown, strange: false, command: None };
/// The whole folder made anew, or a copy beside the original: kept apart, told, and one
/// command takes it over.
const TOLD: Want = Want { own: Own::Told, strange: false, command: Some("OWN") };
const APART_UNTOLD: Want = Want { own: Own::None, strange: false, command: None };
/// Another repository: its own notes only.
const APART: Want = Want { own: Own::None, strange: false, command: Some("STRANGE") };

type Row = (String, Want, Box<dyn Fn(&mut World) -> Option<String> + Send + Sync>);

fn row(
    name: impl Into<String>,
    want: Want,
    f: impl Fn(&mut World) -> Option<String> + Send + Sync + 'static,
) -> Row {
    (name.into(), want, Box::new(f))
}

/// `app` with a note of its own, as 0.44 knows it or as a hippo before it left it.
fn start(w: &World, origin: &str, code: bool, old: bool) {
    w.repo("app", origin, "mine");
    // The note is from later than the folder.
    std::thread::sleep(Duration::from_millis(1100));
    w.session("app");
    w.save(
        "app",
        if code { "OWN note: start it with `run.sh`" } else { "OWN note: the till is on port 7001" },
    );
    if old {
        w.before_044();
    }
}

fn app() -> Option<String> {
    Some("app".into())
}

fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    let store = |old: bool| if old { "store of 0.43" } else { "store of 0.44" };
    for old in [false, true] {
        for origin in ["", ACME] {
            for code in [false, true] {
                let what = format!(
                    "{}, {}, {}",
                    if origin.is_empty() { "no remote" } else { "remote" },
                    if code { "code note" } else { "plain note" },
                    store(old)
                );
                for (name, copy) in COPIES {
                    rows.push(row(format!("restored with {name}: {what}"), SHOWN, move |w| {
                        start(w, origin, code, old);
                        w.later();
                        copy(&w.at("app"), &w.at("kept"))?;
                        fs::remove_dir_all(w.at("app")).unwrap();
                        copy(&w.at("kept"), &w.at("app"))?;
                        app()
                    }));
                }
                rows.push(row(format!("unchanged: {what}"), SHOWN, move |w| {
                    start(w, origin, code, old);
                    app()
                }));
                rows.push(row(format!("renamed: {what}"), SHOWN, move |w| {
                    start(w, origin, code, old);
                    fs::rename(w.at("app"), w.at("shop")).unwrap();
                    Some("shop".into())
                }));
                rows.push(row(format!("on a new computer, in another folder: {what}"), SHOWN, move |w| {
                    fs::create_dir_all(w.at("a")).unwrap();
                    w.repo("a/app", origin, "mine");
                    w.session("a/app");
                    w.save("a/app", if code { "OWN: `run.sh` starts it" } else { "OWN: port 7001" });
                    if old {
                        w.before_044();
                    }
                    w.later();
                    fs::create_dir_all(w.at("b")).unwrap();
                    by_hand(&w.at("a/app"), &w.at("b/app"))?;
                    fs::remove_dir_all(w.at("a")).unwrap();
                    Some("b/app".into())
                }));
            }
        }
        for (name, from, git) in [
            ("remote added", "", &["remote", "add", "origin", ACME][..]),
            ("remote removed", ACME, &["remote", "remove", "origin"]),
            ("remote changed", ACME, &["remote", "set-url", "origin", INITECH]),
        ] {
            for copied in [false, true] {
                let then = if copied { ", then restored" } else { "" };
                rows.push(row(format!("{name}{then}: {}", store(old)), SHOWN, move |w| {
                    start(w, from, false, old);
                    w.git(&w.at("app"), git);
                    if copied {
                        w.later();
                        by_hand(&w.at("app"), &w.at("kept"))?;
                        fs::remove_dir_all(w.at("app")).unwrap();
                        by_hand(&w.at("kept"), &w.at("app"))?;
                    }
                    app()
                }));
            }
        }
        for (name, squash) in [("amended", false), ("squashed, its log cut", true)] {
            rows.push(row(format!("{name}, then restored: {}", store(old)), SHOWN, move |w| {
                start(w, "", true, old);
                let d = w.at("app");
                if squash {
                    w.commit("app", "more");
                    w.git(&d, &["checkout", "-q", "--orphan", "one"]);
                    w.git(&d, &["commit", "-q", "-m", "all of it"]);
                    w.git(&d, &["branch", "-D", "main"]);
                    w.git(&d, &["reflog", "expire", "--expire=now", "--all"]);
                } else {
                    w.git(&d, &["commit", "-q", "--amend", "-m", "better"]);
                    w.git(&d, &["reflog", "expire", "--expire=now", "--expire-unreachable=now", "HEAD"]);
                }
                w.git(&d, &["gc", "-q", "--prune=now"]);
                w.later();
                by_hand(&d, &w.at("kept"))?;
                fs::remove_dir_all(&d).unwrap();
                by_hand(&w.at("kept"), &d)?;
                app()
            }));
        }
        rows.push(row(format!("cloned again, same origin: {}", store(old)), SHOWN, move |w| {
            start(w, "", false, old);
            clone_again(w, ACME, ACME);
            app()
        }));
        rows.push(row(format!("cloned again under a new owner: {}", store(old)), SHOWN, move |w| {
            start(w, "", true, old);
            clone_again(w, ACME, "https://github.com/newco/app");
            app()
        }));
        rows.push(row(format!("git deleted and made anew in the folder: {}", store(old)), SHOWN, move |w| {
            start(w, "", false, old);
            w.later();
            fs::remove_dir_all(w.at("app/.git")).unwrap();
            w.repo("app", "", "anew");
            app()
        }));
        rows.push(row(
            format!("taken over with `project use`, then restored: {}", store(old)),
            SHOWN,
            move |w| {
                start(w, "", false, old);
                w.later();
                w.without("app");
                w.repo("app", "", "anew");
                w.session("app");
                w.hippo("app", &["project", "use", "app"], "");
                by_hand(&w.at("app"), &w.at("kept"))?;
                fs::remove_dir_all(w.at("app")).unwrap();
                by_hand(&w.at("kept"), &w.at("app"))?;
                app()
            },
        ));
        rows.push(row(format!("a copy beside the original: {}", store(old)), TOLD_IN_WORDS, move |w| {
            start(w, "", false, old);
            fs::create_dir_all(w.at("x")).unwrap();
            by_hand(&w.at("app"), &w.at("x/app"))?;
            Some("x/app".into())
        }));
        rows.push(row(format!("restored while git is missing: {}", store(old)), SHOWN, move |w| {
            start(w, "", false, old);
            // Without its log, only git can say how old it is.
            let _ = fs::remove_dir_all(w.at("app/.git/logs"));
            w.later();
            by_hand(&w.at("app"), &w.at("kept"))?;
            fs::remove_dir_all(w.at("app")).unwrap();
            by_hand(&w.at("kept"), &w.at("app"))?;
            w.path = Some("".into());
            assert!(w.session("app").contains("OWN"), "without git");
            w.path = None;
            app()
        }));
        for (was, is) in [(ACME, INITECH), (ACME, ""), ("", ACME), ("", "")] {
            let o = |x: &str| if x.is_empty() { "none" } else { "one" };
            let two = !was.is_empty() && !is.is_empty();
            rows.push(row(
                format!("another repository in the folder, origins {} and {}: {}", o(was), o(is), store(old)),
                APART,
                move |w| {
                    strange(w, was);
                    if old {
                        w.before_044();
                    }
                    other(w, is);
                    w.session("app");
                    w.save("app", "OWN note: see `run.sh`");
                    w.before_told();
                    app()
                },
            ));
            if old {
                // Without two origins 0.43 kept both under one name: shown, as they may be its own.
                let want = if two { APART } else { Want { own: Own::None, strange: true, command: None } };
                rows.push(row(
                    format!("the same, mixed by 0.43: {} and {}", o(was), o(is)),
                    want,
                    move |w| {
                        strange(w, was);
                        other(w, is);
                        w.met_by_043("app", if two { "initech/app" } else { "app" });
                        w.save("app", "OWN note: see `run.sh`");
                        app()
                    },
                ));
            }
        }
    }
    // What 0.43 kept apart stays so, whatever the two have in common.
    for origin in ["", INITECH] {
        rows.push(row(
            format!("copied under another name, the first moved, origin {origin:?}"),
            APART_UNTOLD,
            move |w| {
                w.repo("site-2026", ACME, "theirs");
                w.session("site-2026");
                w.save("site-2026", "STRANGE fact: `run.sh`");
                by_hand(&w.at("site-2026"), &w.at("site-2027"))?;
                fs::create_dir_all(w.at("archive")).unwrap();
                fs::rename(w.at("site-2026"), w.at("archive/site-2026")).unwrap();
                if !origin.is_empty() {
                    w.git(&w.at("site-2027"), &["remote", "set-url", "origin", origin]);
                }
                w.session("site-2027");
                w.save("site-2027", "OWN note");
                assert!(!w.hippo("archive/site-2026", &["list"], "").contains("OWN"));
                Some("site-2027".into())
            },
        ));
    }
    rows.push(row("two projects from one starter, the first deleted", APART_UNTOLD, |w| {
        w.repo("starter", "", "starter");
        for (owner, text) in [("clienta", "STRANGE fact: `run.sh`"), ("clientb", "OWN note")] {
            fs::create_dir_all(w.at(owner)).unwrap();
            w.git(&w.at(""), &["clone", "-q", "starter", &format!("{owner}/app")]);
            let app = format!("{owner}/app");
            w.git(&w.at(&app), &["remote", "set-url", "origin", &format!("https://github.com/{owner}/app")]);
            w.session(&app);
            w.save(&app, text);
            let _ = fs::remove_dir_all(w.at("clienta"));
            w.later();
        }
        Some("clientb/app".into())
    }));
    rows.push(row("a folder that becomes a repository", TOLD, |w| {
        fs::create_dir_all(w.at("app")).unwrap();
        w.later();
        w.save("app", "OWN note from before");
        w.later();
        w.repo("app", "", "first");
        app()
    }));
    rows.push(row("the same with 30 notes", TOLD, |w| {
        fs::create_dir_all(w.at("app")).unwrap();
        w.later();
        let notes: String = (0..30)
            .map(|i| json!({"text": format!("OWN note {i} of plate {i}")}).to_string() + "\n")
            .collect();
        let file = w.root.join("notes.jsonl");
        fs::write(&file, notes).unwrap();
        w.hippo("app", &["import", file.to_str().unwrap()], "");
        w.later();
        w.repo("app", "", "first");
        app()
    }));
    // Two with signs that a shell acts on within quotes: the command is told in words.
    let odd = ["a (1)", "it's", "a#b", "my app", "-dash", "\u{fc}ber"];
    let unix = ["a&b", "a$b", "100%", "a;b"];
    for name in odd.into_iter().chain(unix.into_iter().filter(|_| cfg!(unix))) {
        rows.push(row(
            format!("made anew in a folder called {name}"),
            if name.contains(['$', '%']) { TOLD_IN_WORDS } else { TOLD },
            move |w| {
                w.repo(name, "", "mine");
                w.save(name, "OWN note");
                w.later();
                w.without(name);
                w.repo(name, "", "anew");
                Some(name.to_string())
            },
        ));
    }
    rows
}

/// Told without a command that can be run as it stands. Of a copy's original, which is there,
/// no number is told either.
const TOLD_IN_WORDS: Want = Want { own: Own::Told, strange: false, command: None };

fn strange(w: &World, origin: &str) {
    w.repo("app", origin, "theirs");
    w.session("app");
    w.save("app", "STRANGE plain fact");
    w.save("app", "STRANGE fact with code: `run.sh`");
}

fn other(w: &mut World, origin: &str) {
    w.later();
    w.without("app");
    w.repo("app", origin, "another");
    w.later();
}

/// `app` pushed to a server, deleted, and cloned from it as from `origin`.
fn clone_again(w: &mut World, was: &str, origin: &str) {
    let (app, server) = (w.at("app"), w.root.join("server"));
    w.git(&app, &["remote", "add", "origin", was]);
    w.session("app");
    w.git(&w.root, &["clone", "-q", "--bare", app.to_str().unwrap(), "server"]);
    w.later();
    fs::remove_dir_all(&app).unwrap();
    w.git(&w.at(""), &["clone", "-q", server.to_str().unwrap(), "app"]);
    w.git(&app, &["remote", "set-url", "origin", origin]);
}

impl World {
    /// The test's own session has heard the news: let it be told again.
    fn before_told(&self) {
        self.db().execute("UPDATE project_dirs SET told = 0", []).unwrap();
    }
}

/// The command in what the person is told, run as they would.
fn run_told(w: &World, rel: &str, said: &str) -> Option<String> {
    let at = said.find("`hippo-mem project use ").or_else(|| said.find("`hippo-mem project move "))?;
    let command = said[at + 1..].split('`').next()?;
    let bin = Path::new(env!("CARGO_BIN_EXE_hippo-mem")).parent().unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())),
    );
    let mut c = if cfg!(windows) { Command::new("powershell") } else { Command::new("sh") };
    c.args(if cfg!(windows) { &["-NoProfile", "-Command"][..] } else { &["-c"] }).arg(command);
    let out = w.env(&mut c, &w.at(rel)).env("PATH", path.unwrap()).output().ok()?;
    assert!(out.status.success(), "{command}: {}", String::from_utf8_lossy(&out.stderr));
    Some(w.hippo(rel, &["list"], ""))
}

fn check(n: usize, (name, want, make): &Row) -> Result<Option<String>, String> {
    let mut w = World::new(n);
    let Some(rel) = make(&mut w) else { return Ok(None) };
    let said = w.session(&rel);
    let list = w.hippo(&rel, &["list"], "");
    let (mut own, strange) = (list.contains("OWN"), list.contains("STRANGE"));
    // What only the folder before had is told with a command that moves it.
    own |= said.lines().any(|l| l.contains("OWN"));
    let told = ["not shown here", "is another repository"].iter().any(|t| said.contains(t));
    let after = if want.command.is_some() { run_told(&w, &rel, &said) } else { None };
    let works = want.command.map(|c| after.as_ref().is_some_and(|a| a.contains(c)));
    let yes = |b: bool| if b { "yes" } else { "no" };
    let line = format!(
        "{name:<90} | {:<3} | {:<3} | {:<3} | {}",
        yes(own),
        yes(strange || said.contains("STRANGE")),
        yes(told),
        works.map_or("-", yes)
    );
    // A list and a search say it too, for who never saw the session's news.
    let lists =
        !said.contains("not shown here; if it is the same") || list.contains("`hippo-mem project use");
    let good = lists
        && match want.own {
            Own::Shown => own && !told,
            Own::Told => !own && told,
            Own::None => own && (told || want.command.is_none()),
        }
        && (strange || said.contains("STRANGE")) == want.strange
        && works != Some(false);
    if good { Ok(Some(line)) } else { Err(format!("{line}\n{said}\n{list}")) }
}

/// Nor does a search of sessions show those of the repository before.
#[test]
fn sessions_of_the_repository_before_are_not_found() {
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return;
    }
    let mut w = World::new(9999);
    strange(&w, ACME);
    let talk = |w: &World, id: &str, what: &str| {
        let cwd = w.at("app");
        let name: String =
            cwd.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let dir = w.root.join("home/claude/projects").join(name);
        fs::create_dir_all(&dir).unwrap();
        let now: String =
            w.db().query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ')", [], |r| r.get(0)).unwrap();
        let line = |who: &str, uuid: &str, content: &str| {
            json!({"type": who, "cwd": cwd, "sessionId": id, "uuid": uuid, "timestamp": now,
                   "message": {"role": who, "content": content}})
            .to_string()
        };
        let text = format!("{}\n{}\n", line("user", "a", what), line("assistant", "b", "ok then"));
        fs::write(dir.join(format!("{id}.jsonl")), text).unwrap();
    };
    talk(&w, "11111111-1111-4111-8111-111111111111", "the zebra of theirs");
    other(&mut w, INITECH);
    w.met_by_043("app", "initech/app");
    talk(&w, "22222222-2222-4222-8222-222222222222", "the zebra of mine");
    let out = w.hippo("app", &["sessions", "search", "zebra"], "");
    assert!(out.contains("of mine") && !out.contains("of theirs"), "{out}");
}

#[test]
fn whose_memories_a_folder_shows() {
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let rows = rows();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(r) = rows.get(i) else { break };
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(i, r)))
                        .unwrap_or_else(|_| Err(format!("{:<90} | a step failed, see above", r.0)));
                    out.lock().unwrap().push((i, got));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|x| x.0);
    println!("{:<90} | own | str | told | command works", "");
    let mut bad = Vec::new();
    for (_, r) in out {
        match r {
            Ok(Some(l)) => println!("{l}"),
            Ok(None) => {}
            Err(l) => bad.push(l),
        }
    }
    assert!(bad.is_empty(), "{} rows are wrong:\n{}", bad.len(), bad.join("\n\n"));
}
