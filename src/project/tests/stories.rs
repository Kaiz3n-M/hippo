//! Stories of folders, made at random from real git: no step may join what 0.43 kept
//! apart, and what is hidden that 0.43 showed is another repository's.
//!
//! The two versions decide apart for good after the first time they differ, so each step is
//! held against both: what 0.43 would do with this version's store as it is (run there and
//! undone), and what it did in a store of its own that had the whole story.
//!
//! `HIPPO_STORIES=400 HIPPO_SEED=9 cargo test stories` for more than the few of each run.

use super::{Dir, old};
use crate::engine::Engine;
use crate::project::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

struct Rng(u64);

impl Rng {
    fn of(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.of(of.len())]
    }
}

const PLACES: &[&str] = &["a/app", "b/app", "a/site-1", "a/site-2", "c/app"];
const ORIGINS: &[&str] = &[
    "",
    "",
    "https://github.com/acme/app",
    "https://github.com/initech/app",
    "https://github.com/acme/site",
];

fn git(dir: &Path, args: &[&str]) {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"])
        .args(["-c", "core.hooksPath=/dev/null", "-c", "init.defaultBranch=main", "-C"])
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn has(dir: &Path, commit: &str) -> bool {
    let mut c = std::process::Command::new("git");
    c.arg("-C").arg(dir).args(["cat-file", "-e", commit]).output().is_ok_and(|o| o.status.success())
}

fn copy(a: &Path, b: &Path) {
    fs::create_dir_all(b).unwrap();
    for e in fs::read_dir(a).unwrap().flatten() {
        let to = b.join(e.file_name());
        if e.path().is_dir() {
            copy(&e.path(), &to)
        } else {
            fs::write(to, fs::read(e.path()).unwrap()).unwrap()
        }
    }
}

/// The texts shown in `p`: under its names, but for `apart`.
fn shown(conn: &Connection, p: &Project, before: &[String], apart: &HashSet<i64>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for n in std::iter::once(&p.ns).chain(before) {
        for id in live(conn, n).unwrap().iter().filter(|id| !apart.contains(id)) {
            out.insert(
                conn.query_row("SELECT text FROM memories WHERE id = ?1", [id], |r| r.get(0)).unwrap(),
            );
        }
    }
    out
}

fn by_043(conn: &Connection, dir: &Path) -> (String, BTreeSet<String>) {
    let p = old::resolve(conn, dir);
    let v = old::View::of(conn, &p).unwrap();
    let apart = v.as_ref().map(|v| v.apart(conn).unwrap()).unwrap_or_default();
    let before = v.map(|v| v.before).unwrap_or_default();
    (p.ns.clone(), shown(conn, &p, &before, &apart))
}

fn save(e: &mut Engine, ns: &str, dir: &Path, text: &str) {
    e.code = crate::stale::Repo::detect(dir, ns);
    e.remember(ns, text, None, &[], None).unwrap();
}

struct Story {
    d: Dir,
    rng: Rng,
    log: Vec<String>,
    /// Which repository is in each folder; a copy is the same one.
    is: BTreeMap<&'static str, usize>,
    /// Which folder is at a path: one that is moved, restored or cloned again is the same.
    folder: BTreeMap<&'static str, usize>,
    /// Of which repository each note is, from which step, and saved in which folder, with
    /// what remote.
    notes: BTreeMap<String, (usize, usize, usize, String)>,
    made: usize,
    new: Engine,
    old: Engine,
    /// Up to here the store is 0.43's.
    upto: usize,
    /// At which step the repository in a folder, and the folder, was made.
    since: BTreeMap<&'static str, (usize, usize)>,
    /// The commits that were seen under each name.
    seen: BTreeMap<String, BTreeSet<String>>,
    faults: Vec<String>,
    hidden: usize,
}

impl Story {
    fn act(&mut self, step: usize) -> Option<&'static str> {
        let free: Vec<&'static str> = PLACES.iter().copied().filter(|p| !self.is.contains_key(p)).collect();
        let held: Vec<&'static str> = self.is.keys().copied().collect();
        let server = self.d.at("server");
        let what = self.rng.of(if held.is_empty() { 2 } else { 20 });
        let at = if held.is_empty() { PLACES[0] } else { self.rng.pick(&held) };
        let dir = self.d.at(at);
        let origin = self.rng.pick(ORIGINS);
        let set = |dir: &Path| {
            let _ = std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["remote", "remove", "origin"])
                .output();
            if !origin.is_empty() {
                git(dir, &["remote", "add", "origin", origin]);
            }
        };
        // A copy of one without a commit has nothing that says when it began.
        let blank = self.is.contains_key(at) && crate::stale::head(&dir).is_none();
        let commit = |dir: &Path, more: &[&str]| {
            fs::write(dir.join("run.sh"), format!("{step}")).unwrap();
            git(dir, &["add", "."]);
            git(dir, &[&["commit", "-q", "--allow-empty", "-m", &format!("step {step}")], more].concat());
        };
        let done = match what {
            0 | 1 if !free.is_empty() => {
                let to = self.rng.pick(&free);
                let (dir, started) = (self.d.at(to), self.d.at("starter"));
                self.made += 1;
                self.is.insert(to, self.made);
                self.since.insert(to, (step, step));
                self.folder.insert(to, step);
                if what == 0 && self.rng.of(2) == 0 {
                    fs::create_dir_all(&dir).unwrap();
                    git(&dir, &["init", "-q"]);
                    set(&dir);
                    if self.rng.of(3) > 0 {
                        commit(&dir, &[]);
                    }
                    format!("init {to}, origin {origin:?}")
                } else {
                    fs::create_dir_all(dir.parent().unwrap()).unwrap();
                    git(&self.d.0, &["clone", "-q", started.to_str().unwrap(), dir.to_str().unwrap()]);
                    set(&dir);
                    format!("clone starter {to}, origin {origin:?}")
                }
            }
            2 | 3 if !free.is_empty() => {
                let to = self.rng.pick(&free);
                let mv = what == 3;
                if mv {
                    fs::create_dir_all(self.d.at(to).parent().unwrap()).unwrap();
                    fs::rename(&dir, self.d.at(to)).unwrap();
                    let id = self.is.remove(at).unwrap();
                    self.is.insert(to, id);
                    let since = self.since.remove(at).unwrap();
                    self.since.insert(to, since);
                    let folder = self.folder.remove(at).unwrap();
                    self.folder.insert(to, folder);
                } else {
                    copy(&dir, &self.d.at(to));
                    self.is.insert(to, self.is[at]);
                    self.since.insert(to, (if blank { step } else { self.since[at].0 }, step));
                    self.folder.insert(to, step);
                }
                format!("{} {at} {to}", if mv { "mv" } else { "cp -R" })
            }
            4 | 5 => {
                fs::remove_dir_all(&dir).unwrap();
                self.is.remove(at);
                format!("rm -rf {at}")
            }
            6 => {
                let kept = self.d.at("kept");
                copy(&dir, &kept);
                fs::remove_dir_all(&dir).unwrap();
                copy(&kept, &dir);
                fs::remove_dir_all(&kept).unwrap();
                self.since.insert(at, (if blank { step } else { self.since[at].0 }, step));
                format!("restore {at}")
            }
            7 => {
                // The project is the folder's: this is the same one.
                self.since.get_mut(at).unwrap().0 = step;
                fs::remove_dir_all(dir.join(".git")).unwrap();
                git(&dir, &["init", "-q"]);
                set(&dir);
                commit(&dir, &[]);
                format!("rm {at}/.git, init, origin {origin:?}")
            }
            8 if crate::stale::head(&dir).is_some() => {
                let _ = fs::remove_dir_all(&server);
                git(&self.d.0, &["clone", "-q", "--bare", dir.to_str().unwrap(), "server"]);
                fs::remove_dir_all(&dir).unwrap();
                git(&self.d.0, &["clone", "-q", "server", dir.to_str().unwrap()]);
                set(&dir);
                self.since.insert(at, (step, step));
                format!("clone {at} again, origin {origin:?}")
            }
            9 => {
                set(&dir);
                format!("{at} origin {origin:?}")
            }
            10 => {
                commit(&dir, &[]);
                format!("commit {at}")
            }
            11 if crate::stale::head(&dir).is_some() => {
                commit(&dir, &["--amend"]);
                format!("amend {at}")
            }
            _ => {
                self.session(at, step);
                return None;
            }
        };
        self.log.push(done);
        None
    }

    fn session(&mut self, at: &'static str, step: usize) {
        let (dir, me) = (self.d.at(at), self.is[at]);
        let now_at = locate(&dir).unwrap().remote;
        let saves = self.rng.of(3) > 0;
        self.log.push(format!("session {at}{}", if saves { ", saves" } else { "" }));
        let text = format!("note {step}{}", if step.is_multiple_of(2) { " on `run.sh`" } else { "" });
        let (ns, own) = by_043(self.old.conn(), &dir);
        if step < self.upto {
            let ns = old::resolve(self.new.conn(), &dir).ns;
            self.new.conn().execute("UPDATE project_dirs SET told = 1", []).unwrap();
            if saves {
                save(&mut self.new, &ns, &dir, &text);
            }
        } else {
            let conn = self.new.conn();
            conn.execute_batch("SAVEPOINT s").unwrap();
            let (_, here) = by_043(conn, &dir);
            let old_news = old::news(conn, &old::resolve(conn, &dir)).unwrap().unwrap_or_default();
            conn.execute_batch("ROLLBACK TO s; RELEASE s").unwrap();
            let q = "SELECT namespace FROM project_dirs WHERE root = ?1";
            let was: Option<String> = conn.query_row(q, [path_text(&dir)], |r| r.get(0)).ok();
            let p = resolve(conn, &dir);
            let v = View::of(conn, &p).unwrap();
            let apart = v.as_ref().map(|v| v.apart(conn).unwrap()).unwrap_or_default();
            let now = shown(conn, &p, v.as_ref().map_or(&[], |v| &v.before), &apart);
            let news = news(conn, &p).unwrap().unwrap_or_default();
            let back = kept_back(conn, &p).unwrap();
            note(conn, &p).unwrap();
            // What the folder itself saved is its own, wherever it was moved.
            let apart =
                |t: &&String| !here.contains(*t) && !own.contains(*t) && self.notes[*t].2 != self.folder[at];
            let joined: Vec<&String> = now.iter().filter(apart).collect();
            if !joined.is_empty() {
                self.faults.push(format!("{at} ({}) is shown {joined:?}, which 0.43 kept apart", p.ns));
            }
            for t in here.union(&own).filter(|t| !now.contains(*t)) {
                // Its own is hidden only where nothing is left to know it by: the repository
                // and the folder made later than the note, and no commit that was seen.
                let (of, then, folder, ref remote) = self.notes[t];
                let later = self.since[at].0 > then && self.since[at].1 > then;
                let q = "SELECT namespace FROM memories WHERE text = ?1";
                let under: String = conn.query_row(q, [t], |r| r.get(0)).unwrap();
                let known = self.seen.get(&under).is_some_and(|s| s.iter().any(|c| has(&dir, c)));
                // In a store of its own 0.43 may show more: what was saved in this folder, unless
                // both remotes are known and differ.
                let here_too = here.contains(t) || folder == self.folder[at] && !differ(remote, &now_at);
                // A copy beside the original, which is there.
                let living = rows(conn).unwrap().iter().any(|r| r.ns == under && r.root != dir && r.alive());
                if of == me && (!later || known) && here_too && !living {
                    self.faults.push(format!("{at} ({}) is not shown {t:?}, its own", p.ns));
                }
                // Nothing was taken from one that kept its name: 0.43 would have given it
                // that of a third.
                if !here.contains(t) || was.as_ref() == Some(&p.ns) && folder != self.folder[at] {
                    continue;
                }
                self.hidden += 1;
                if back.is_none() {
                    self.faults.push(format!("{at} ({}) is not told of {t:?}", p.ns));
                }
            }
            self.seen.entry(p.ns.clone()).or_default().extend(crate::stale::head(&dir));
            let guess = |n: &str| n.contains("was taken for") || n.contains("still shown here");
            if guess(&old_news) && !now.is_empty() && !guess(&news) && back.is_none() {
                self.faults.push(format!("{at} ({}) is not told of a guess: {old_news}", p.ns));
            }
            if saves {
                save(&mut self.new, &p.ns, &dir, &text);
            }
        }
        if saves {
            save(&mut self.old, &ns, &dir, &text);
            let remote = now_at;
            self.notes.insert(text, (me, step, self.folder[at], remote));
        }
    }
}

fn story(seed: u64) -> (Vec<String>, Vec<String>, usize) {
    let d = Dir::new(&format!("story-{seed}"));
    let starter = d.at("starter");
    fs::create_dir_all(&starter).unwrap();
    git(&starter, &["init", "-q"]);
    fs::write(starter.join("run.sh"), "starter").unwrap();
    git(&starter, &["add", "."]);
    git(&starter, &["commit", "-q", "-m", "starter"]);
    let mut rng = Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ 0x5851f42d4c957f2d);
    let upto = if rng.of(3) == 0 { rng.of(10) } else { 0 };
    let engine = || Engine::in_memory(None).unwrap();
    let (new, old) = (engine(), engine());
    crate::stale::migrate(new.conn()).unwrap();
    crate::stale::migrate(old.conn()).unwrap();
    let mut s = Story {
        d,
        rng,
        log: vec![format!("store of 0.43 up to step {upto}")],
        is: BTreeMap::new(),
        notes: BTreeMap::new(),
        folder: BTreeMap::new(),
        made: 0,
        new,
        old,
        upto,
        since: BTreeMap::new(),
        seen: BTreeMap::new(),
        faults: vec![],
        hidden: 0,
    };
    for step in 0..20 {
        s.act(step);
        if !s.faults.is_empty() {
            break;
        }
        // Times are told apart by the second.
        std::thread::sleep(std::time::Duration::from_millis(1050));
    }
    (std::mem::take(&mut s.faults), std::mem::take(&mut s.log), s.hidden)
}

#[test]
fn no_story_joins_what_043_kept_apart() {
    if std::process::Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let of = |k: &str, or: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (n, from) = (of("HIPPO_STORIES", 48), of("HIPPO_SEED", 1000));
    let all: Vec<_> = std::thread::scope(|s| {
        let run: Vec<_> = (from..from + n).map(|i| (i, s.spawn(move || story(i)))).collect();
        run.into_iter().map(|(i, h)| (i, h.join().expect("a story"))).collect()
    });
    let hidden: usize = all.iter().map(|x| x.1.2).sum();
    println!("{n} stories; {hidden} times a note was hidden that 0.43 showed");
    let bad: Vec<String> = all
        .iter()
        .filter(|x| !x.1.0.is_empty())
        .map(|(i, (f, log, _))| format!("story {i}:\n  {}\n  => {}", log.join("\n  "), f.join("\n  => ")))
        .collect();
    assert!(bad.is_empty(), "{} stories are wrong\n{}", bad.len(), bad.join("\n\n"));
}
