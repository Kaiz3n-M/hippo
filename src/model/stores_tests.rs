//! Two people with a store each and one team file, doing all that hippo can
//! do in any order. Whatever hippo deletes, puts behind something or brings
//! back by itself, after every step:
//!
//! 1. no lasting note that somebody wrote is gone, or stands behind a memory
//!    that will end, unless they forgot it themselves;
//! 2. nothing that its writer took back or replaced is live at the other, once
//!    the other has synced;
//! 3. what the manifests say is what the store says of them, but for a key
//!    under which somebody saved a note of their own;
//! 4. no text stands in the team file that nobody shared: neither the very
//!    note, nor a shared one that it was saved in place of;
//! 5. under one key there is one lasting value;
//! 6. what replaced something, once undone (a reading, a tidy, a note deleted so
//!    that the one before holds again), leaves both stores and the team file as
//!    they were, whoever wrote what and whatever was synced in between; and
//!    what is said to hold again does.
//!
//! 7. of what replaced one another in the file one holds, or was replaced or taken
//!    back since; after two did so, the same one at both and in the file;
//! 8. a sync or an undo that is killed at any point, or cannot write the file, and
//!    is done again, leaves store and file as if nothing had happened;
//! 9. what its writer deleted, unshared or replaced after two had replaced it and
//!    another by one another, whoever had synced by then, is not live for anyone
//!    again and not in the file, unless somebody saves or restores it. And nothing
//!    is there twice.
//!
//! And three people who replace each other's and undo it, their own and one another's,
//! and forget or unshare their own:
//!
//! 10. what nobody ended holds for the team, or something that replaced it and that
//!     nobody undid does, or was forgotten or unshared; and what somebody undid, forgot or
//!     unshared is not in the file again.
//!
//! `HIPPO_STORES=2000 cargo test two_stores` runs more of them than the suite;
//! `HIPPO_STORES_ALL=<folder>` keeps the story of each that fails.

use super::tests::{Dice, gave};
use super::*;
use crate::{stack, team, transfer};
use std::collections::BTreeMap;
use std::path::PathBuf;

const NS: &str = "shop";

struct Person {
    e: Engine,
    root: PathBuf,
    /// What they wrote or imported themselves, by number.
    own: BTreeMap<i64, String>,
    /// All that was ever said here, by them or read by capture.
    said: HashSet<String>,
    /// Lasting ones that they gave an end to what had replaced them.
    ended: HashSet<i64>,
    /// Theirs that they took back or replaced; the same when they last wrote
    /// the file; and of the other when they last read it.
    back: HashSet<String>,
    written: HashSet<String>,
    known: HashSet<String>,
    /// The lines of what they deleted so that the one before holds again.
    undone: HashSet<String>,
    /// Notes that are shared by the rule, and the texts that ever were.
    shared: HashSet<i64>,
    may: HashSet<String>,
    /// Merged by a tidy before the last step.
    tidied: HashSet<i64>,
    runs: i64,
    now: i64,
    at: i64,
    manifest: Option<u32>,
}

type Row = (i64, Option<i64>, bool, String, Option<String>);

impl Person {
    fn new(root: PathBuf) -> Person {
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let mut e = Engine::in_memory(None).unwrap();
        // Which of two at once is the later goes by a hash of the time: with another one, a
        // seed is another story. Later than the real one, which facts from manifests have.
        let given = std::env::var("HIPPO_STORES_AT").ok().and_then(|s| s.parse().ok());
        let now = given.unwrap_or(2_000_000_000);
        e.params.clock = Some(now);
        e.source = source::CLI;
        e.project = Some(NS.into());
        seen(e.conn(), "s", "/none", NS, now).unwrap();
        team::init(&mut e, NS, &root, false).unwrap();
        Person {
            e,
            root,
            own: BTreeMap::new(),
            said: HashSet::new(),
            ended: HashSet::new(),
            back: HashSet::new(),
            written: HashSet::new(),
            known: HashSet::new(),
            shared: HashSet::new(),
            may: HashSet::new(),
            tidied: HashSet::new(),
            runs: 0,
            now,
            at: now,
            manifest: None,
            undone: HashSet::new(),
        }
    }

    /// (id, by, whether it lasts, text, key)
    fn rows(&self) -> Vec<Row> {
        let q = "SELECT id, superseded_by, expires_at IS NULL, text, key FROM memories ORDER BY id";
        let mut q = self.e.conn().prepare(q).unwrap();
        let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?));
        q.query_map([], row).unwrap().map(Result::unwrap).collect()
    }

    /// Live notes: all, or those that last.
    fn live(&self, lasting: bool) -> Vec<i64> {
        let ok = |r: &Row| r.1.is_none() && (r.2 || !lasting) && !stack::is_fact(r.4.as_deref());
        self.rows().iter().filter(|r| ok(r)).map(|r| r.0).collect()
    }

    fn line(&self, id: i64) -> Vec<i64> {
        let rows = self.rows();
        let mut go = vec![id];
        let mut i = 0;
        while i < go.len() {
            let by = Some(go[i]);
            go.extend(rows.iter().filter(|r| r.1 == by).map(|r| r.0));
            i += 1;
        }
        go
    }

    /// They want `ids` gone, or replaced by something of their own.
    fn took_back(&mut self, ids: &[i64], gone: bool) {
        let live = self.live(false);
        let shared = team::shared_ids(&self.e, NS).unwrap();
        for i in ids {
            // Unless they have said the same under another key too, or share it as a
            // note that they gave an end.
            let same = |t: &str| {
                self.own.iter().any(|(o, x)| x == t && !ids.contains(o) && live.contains(o))
                    || shared.iter().any(|o| !ids.contains(o) && self.e.stored_text(*o).unwrap() == t)
            };
            if let Some(t) = self.own.get(i).filter(|t| !same(t)).cloned() {
                self.back.insert(t);
            }
            if gone {
                self.own.remove(i);
            }
        }
    }

    /// `undo` deletes memory `id` so that what it had replaced holds again. Its text, and theirs.
    fn undoes(&mut self, q: &mut Person, id: i64, undo: impl FnOnce(&mut Person)) -> (String, Vec<String>) {
        let text = self.e.stored_text(id).unwrap();
        self.took_back(&[id], true);
        let before = self.rows();
        let replaced = self.replaced_by(id);
        let lines = self.lines_of(id);
        self.undone.extend(lines);
        undo(self);
        // For the team too, whoever wrote it.
        let live = self.live(false);
        let held = before.iter().filter(|r| r.1.is_some() && live.contains(&r.0));
        // Or once they sync, if their store does not have it.
        let again: Vec<String> = held.map(|r| r.3.clone()).chain(replaced).collect();
        for t in &again {
            for back in [&mut q.back, &mut q.written, &mut self.known] {
                back.remove(t);
            }
        }
        // Its writer brought it back.
        for i in self.live(true) {
            if let Some(t) = self.own.get(&i) {
                self.back.remove(t);
            }
        }
        (text, again)
    }

    fn shares(&mut self, id: i64) {
        team::share(&mut self.e, NS, &[id]).unwrap();
        if let Some(t) = self.own.get(&id) {
            self.back.remove(t);
        }
        self.shared.insert(id);
        self.may.insert(self.e.stored_text(id).unwrap());
    }

    /// What was live in `before` and stands behind another now.
    fn over(&self, before: &[Row]) -> Vec<(i64, i64)> {
        let rows = self.rows();
        let by = |r: &Row| rows.iter().find(|n| n.0 == r.0).and_then(|n| n.1);
        before.iter().filter(|r| r.1.is_none()).filter_map(|r| Some((r.0, by(r)?))).collect()
    }

    /// They undid what had replaced some: these hold again, and are shared again.
    /// Only what stood behind `over`, or was merged by a tidy, can.
    fn holds_again(&mut self, before: &[Row], over: &HashSet<i64>) {
        let shared = team::shared_ids(&self.e, NS).unwrap();
        let live = self.live(false);
        for r in before.iter().filter(|r| live.contains(&r.0) && shared.contains(&r.0)) {
            if r.1.is_some_and(|by| over.contains(&by) || self.tidied.contains(&r.0)) {
                self.back.remove(&r.3);
            }
        }
    }

    fn tagged(&self) -> HashSet<i64> {
        let q = "SELECT id FROM memories WHERE ',' || tags || ',' LIKE '%,tidied,%'";
        self.e.conn().prepare(q).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    }

    /// The lines of memory `id`.
    fn lines_of(&self, id: i64) -> HashSet<String> {
        let c = self.e.conn();
        let q = "SELECT sid FROM team_memories WHERE memory_id = ?1";
        let again = format!("{q} UNION SELECT first FROM team_again WHERE memory_id = ?1");
        let Ok(mut q) = c.prepare(&again).or_else(|_| c.prepare(q)) else {
            return HashSet::new();
        };
        q.query_map([id], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    }

    /// What memory `id` had replaced, as their team file has it.
    fn replaced_by(&self, id: i64) -> Vec<String> {
        let sids = self.lines_of(id);
        let file = std::fs::read_to_string(team::file_in(&self.root)).unwrap();
        let lines = file.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok());
        let by = |l: &serde_json::Value| l["superseded_by"].as_str().is_some_and(|s| sids.contains(s));
        lines.filter(by).filter_map(|l| Some(l["text"].as_str()?.to_string())).collect()
    }

    /// Shared here: their own by their word, or a teammate's.
    fn team(&self) -> HashSet<i64> {
        let mut t = team::shared_ids(&self.e, NS).unwrap();
        t.retain(|i| self.shared.contains(i) || !self.own.contains_key(i));
        t
    }

    /// A lasting note saved for the first time in place of a shared one is shared.
    fn follows(&mut self, before: &[Row]) {
        let team = self.team();
        for (old, by) in self.over(before) {
            let new = before.iter().all(|r| r.0 != by) && self.live(true).contains(&by);
            // It is no longer live, so the store does not name it as shared.
            if new && (self.shared.contains(&old) || team.contains(&old)) {
                self.shared.insert(by);
                self.may.insert(self.e.stored_text(by).unwrap());
            }
        }
    }

    fn says(&mut self, text: &str, key: Option<&str>, old: Option<i64>, x: &Expiry) {
        let live = self.rows();
        self.shared.extend(self.team());
        self.said.insert(text.into());
        let Ok(o) = self.e.remember_until(NS, text, key, &[], old, x) else { return };
        let over: Vec<i64> = self.over(&live).into_iter().filter(|x| x.1 == o.id).map(|x| x.0).collect();
        self.took_back(&over, false);
        if o.duplicate_of.is_some() {
            return;
        }
        self.follows(&live);
        self.at += 10;
        self.e.set_created_at(NS, o.id, self.at).unwrap();
        if x.is_never() {
            self.own.insert(o.id, text.into());
            self.back.remove(text);
        }
    }
}

fn sync(p: &mut Person, other: &Person, remote: &mut String) {
    let file = team::file_in(&p.root);
    let before = p.rows();
    team::sync(&mut p.e, NS, &p.root).unwrap();
    // As git merges it: the lines of both.
    remote.push_str(&std::fs::read_to_string(&file).unwrap());
    std::fs::write(&file, &*remote).unwrap();
    team::sync(&mut p.e, NS, &p.root).unwrap();
    *remote = std::fs::read_to_string(&file).unwrap();
    // What they had replaced by a teammate's note, which its writer deleted, holds again.
    let after = p.rows();
    let there = |id: i64| after.iter().any(|r| r.0 == id);
    for r in before.iter().filter(|r| r.1.is_some_and(|by| !there(by))) {
        if after.iter().any(|a| a.0 == r.0 && a.1.is_none()) {
            p.back.remove(&r.3);
        }
    }
    p.written.clone_from(&p.back);
    p.known.clone_from(&other.written);
    // What the one deleted alone, the other had put in the place of this, which was read
    // only later: it holds again too.
    for e in team::parse(remote).0.into_values() {
        if e.superseded_by.is_some_and(|by| p.undone.contains(&by) || other.undone.contains(&by)) {
            p.known.remove(&e.text.unwrap_or_default());
        }
    }
}

/// Do `op` on a copy of what `p` has, and here, where it is stopped at some point
/// and done again. What is not the same then. `n`: what is written before the stop,
/// or 0: the file cannot be written.
fn stopped(
    p: &mut Person,
    dir: &Path,
    n: usize,
    op: &dyn Fn(&mut Engine, &Path) -> Result<()>,
) -> Option<String> {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join(team::DIR)).unwrap();
    let (file, copy) = (team::file_in(&p.root), team::file_in(dir));
    std::fs::copy(&file, &copy).unwrap();
    let db = dir.join("db");
    p.e.conn().execute("VACUUM INTO ?1", [db.to_string_lossy()]).unwrap();
    let mut e = Engine::open(&db, None).unwrap();
    e.conn().execute_batch("PRAGMA synchronous = OFF").unwrap();
    e.params.clock = p.e.params.clock;
    (e.source, e.project) = (source::CLI, Some(NS.into()));
    let holds = |e: &Engine, file: &Path| {
        let mut q = e.conn().prepare("SELECT key, text FROM memories WHERE superseded_by IS NULL").unwrap();
        let row = |r: &rusqlite::Row| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?));
        let mut v: Vec<_> = q.query_map([], row).unwrap().map(Result::unwrap).collect();
        v.sort();
        (v, std::fs::read_to_string(file).unwrap())
    };
    op(&mut e, dir).unwrap();
    team::sync(&mut e, NS, dir).unwrap();
    let want = holds(&e, &copy);
    drop(e);
    let _ = std::fs::remove_dir_all(dir);
    let there = |f: &Path| std::fs::read_to_string(f).unwrap();
    let before = there(&file);
    if n == 0 {
        let tmp = file.with_extension(format!("jsonl.tmp-{}", std::process::id()));
        std::fs::create_dir(&tmp).unwrap();
        let _ = op(&mut p.e, &p.root);
        std::fs::remove_dir(&tmp).unwrap();
        assert_eq!(there(&file), before);
    } else {
        p.e.stop_at(Some(n));
        let _ = op(&mut p.e, &p.root);
    }
    p.e.stop_at(None);
    if let Err(e) = op(&mut p.e, &p.root) {
        return Some(format!("8 NOT AGAIN #{e:#}"));
    }
    team::sync(&mut p.e, NS, &p.root).unwrap();
    let is = holds(&p.e, &file);
    if is.0 != want.0 {
        return Some(format!("8 STOPPED, IN THE STORE #at {n}: {:?} is {:?}", want.0, is.0));
    }
    (is.1 != want.1).then(|| format!("8 STOPPED, IN THE FILE #at {n}\n{}is\n{}", want.1, is.1))
}

/// A line whose way ends nowhere, each replaced by the next: nothing holds.
fn nowhere(file: &str) -> Option<String> {
    let lines = team::parse(file).0;
    // One memory: a line, and those that brought it back.
    let first = |e: &team::Entry| e.again.clone().unwrap_or_else(|| e.id.clone());
    let same = |e: &team::Entry| lines.values().filter(|x| first(x) == first(e)).collect::<Vec<_>>();
    for e in lines.values().filter(|e| e.superseded_by.is_some()) {
        let (mut look, mut seen) = (vec![e], HashSet::new());
        let ends = loop {
            let Some(e) = look.pop() else { break false };
            if !seen.insert(&e.id) {
                continue;
            }
            if e.superseded_by.is_none() {
                break true;
            }
            // Not in the file: on another branch, perhaps.
            let by: Option<Vec<_>> = e.superseded_by.iter().chain(&e.over).map(|s| lines.get(s)).collect();
            let Some(by) = by else { break true };
            look.extend(by);
            look.extend(same(e));
        };
        if !ends {
            return Some(format!("7 NOTHING HOLDS #{}", e.text.as_deref().unwrap_or_default()));
        }
    }
    None
}

/// How often `text` is live: at `p`, in the file.
fn times(p: &Person, remote: &str, text: &str) -> [usize; 2] {
    let live = |e: &&team::Entry| e.superseded_by.is_none() && !e.deleted && e.text.as_deref() == Some(text);
    [
        p.rows().iter().filter(|r| r.1.is_none() && r.3 == text).count(),
        team::parse(remote).0.values().filter(live).count(),
    ]
}

/// Whether every line of the file with `text` waits there for `p`: under its key they have
/// a value of their own that was said later, which holds until it ends or goes.
fn waits(p: &Person, remote: &str, text: &str) -> bool {
    // Their own, never shared.
    let newer = "SELECT 1 FROM memories WHERE key = ?1 AND superseded_by IS NULL AND created_at > ?2
                 AND id NOT IN (SELECT memory_id FROM team_memories WHERE state != 2)";
    let mut newer = p.e.conn().prepare(newer).unwrap();
    let live = |e: &team::Entry| e.superseded_by.is_none() && !e.deleted && e.text.as_deref() == Some(text);
    (team::parse(remote).0.into_values().filter(live))
        .all(|e| newer.exists(rusqlite::params![e.key, e.at]).unwrap())
}

/// What somebody ended: its text, who wrote it, whether they keep it, and by what new
/// note it was replaced, if it was that.
struct Ended {
    text: String,
    writer: usize,
    keeps: bool,
    by: Option<String>,
}

impl Ended {
    /// `who` undid something, and this holds again there (`back`: what they undid, and
    /// what held again): it was replaced by just that, or it is theirs and only the
    /// other had ended it. Nothing else that was ended comes back with an undo.
    fn is_back(&self, who: usize, back: &(String, Vec<String>)) -> bool {
        back.1.contains(&self.text) && (self.by.as_ref() == Some(&back.0) || self.keeps && self.writer == who)
    }
}

/// What was ended by its writer is live again.
fn back(two: [&Person; 2], remote: &str, ended: &[Ended]) -> Option<String> {
    for Ended { text, writer, keeps, .. } in ended {
        for (i, p) in two.iter().enumerate().filter(|(i, _)| i != writer || !keeps) {
            let [here, file] = times(p, remote, text);
            if file > 0 {
                return Some(format!("9 BACK IN THE FILE #{text}"));
            }
            if here > 0 {
                return Some(format!("9 BACK #{text}, at {}", ["ann", "bob"][i]));
            }
        }
    }
    None
}

fn wrong(p: &Person) -> Option<String> {
    let rows = p.rows();
    let get = |id: i64| rows.iter().find(|r| r.0 == id);
    for (id, text) in &p.own {
        let Some(mut r) = get(*id) else { return Some(format!("1 LOST #{id} {text}")) };
        let mut ended = p.ended.contains(id);
        while let Some(by) = r.1 {
            let Some(n) = get(by) else { return Some(format!("1 UNREACHABLE #{id} behind #{by}")) };
            if r.2 && !n.2 && !ended {
                return Some(format!("1 BEHIND WHAT ENDS #{} behind #{by}", r.0));
            }
            if stack::is_fact(r.4.as_deref()) && !n.3.starts_with("Note") {
                return Some(format!("1 HIDDEN #{id} behind the fact #{by}"));
            }
            ended |= p.ended.contains(&n.0);
            r = n;
        }
    }
    let mut keys: Vec<&String> =
        rows.iter().filter(|r| r.1.is_none() && r.2).filter_map(|r| r.4.as_ref()).collect();
    keys.sort();
    if let Some(k) = keys.windows(2).find(|k| k[0] == k[1]) {
        return Some(format!("5 TWO VALUES #{}", k[0]));
    }
    let mine = |t: &str| p.said.contains(t) || p.own.values().any(|o| o == t);
    if let Some(r) = rows.iter().find(|r| r.1.is_none() && p.known.contains(&r.3) && !mine(&r.3)) {
        return Some(format!("2 LIVE #{} {}, taken back by its writer", r.0, r.3));
    }
    if let Some(v) = p.manifest {
        let fact = rows.iter().find(|r| r.1.is_none() && r.4.as_deref() == Some("manifest.package-manager"));
        let want = (v > 0).then(|| format!("{v}.0.0"));
        let theirs = fact.is_some_and(|f| f.3.starts_with("Note"));
        if !theirs
            && fact.map(|f| want.as_ref().is_some_and(|w| f.3.contains(w))) != want.as_ref().map(|_| true)
        {
            return Some(format!("3 FACT {:?} for {want:?}", fact.map(|f| &f.3)));
        }
    }
    None
}

#[test]
fn two_stores_and_a_team_file_lose_nothing_and_bring_nothing_back() {
    many(false);
}

/// The same, where they mostly replace each other's by one another (9).
#[test]
fn what_replaced_one_another_is_not_back_once_its_writer_ended_it() {
    many(true);
}

/// Those that are known to fail, in 0.30 too, and why: they are run all the same, and may
/// fail in no other way.
const OPEN: [(u64, &str); 2] = [
    // A note that lasts stood behind one in the same words as a note of the reader's that
    // ends. Two in the same words are one memory in a store: so there it is behind what ends.
    (31201, "1 BEHIND WHAT ENDS"),
    // A private note was merged into a teammate's. That one is replaced, brought back and
    // merged anew by its writer, who undoes it: the private one is live again beside it.
    (51174, "6 NOT AS BEFORE at the other"),
];
/// The same of those who mostly replace each other's.
const OPEN_CROSSING: [(u64, &str); 0] = [];

fn many(crossing: bool) {
    let known: &[(u64, &str)] = if crossing { &OPEN_CROSSING } else { &OPEN };
    run(if crossing { "crossing" } else { "two" }, |seed, dir| one(seed, dir, crossing), known);
}

/// `HIPPO_STORES` stories told by `one`, from seed `HIPPO_STORES_FROM` on, and those that
/// are `open`.
fn run(name: &str, one: impl Fn(u64, &Path) -> Option<(String, String)>, open: &[(u64, &str)]) {
    let given = |k: &str| std::env::var(k).ok().and_then(|s| s.parse::<u64>().ok());
    let (first, stores) = (given("HIPPO_STORES_FROM").unwrap_or(1), given("HIPPO_STORES").unwrap_or(300));
    let dir = std::env::temp_dir().join(format!("hippo-stores-{name}-{}", std::process::id()));
    let mut kinds: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let known = open.iter().filter(|o| !(first..first + stores).contains(&o.0));
    for seed in (first..first + stores).chain(known.map(|o| o.0)) {
        if let Some((why, log)) = one(seed, &dir.join(seed.to_string())) {
            if let Ok(all) = std::env::var("HIPPO_STORES_ALL") {
                std::fs::write(Path::new(&all).join(seed.to_string()), &log).unwrap();
            }
            let kind = why.split(['#', '{']).next().unwrap().trim().to_string();
            if open.contains(&(seed, kind.as_str())) {
                continue;
            }
            let e = kinds.entry(kind).or_insert((0, log.clone()));
            e.0 += 1;
            if log.len() < e.1.len() {
                e.1 = log;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    let said: Vec<String> = kinds.iter().map(|(k, (n, l))| format!("{k}: {n} of {stores}\n{l}")).collect();
    assert!(kinds.is_empty(), "{}", said.join("\n"));
}

fn said(r: &crate::behind::Restored) -> Vec<i64> {
    r.again.iter().map(|m| m.id).collect()
}

/// What holds: at each of `two`, and in the file.
fn holds(two: &[&mut Person; 2], remote: &str) -> [Vec<String>; 3] {
    let at = |p: &Person| {
        let live = p.rows().into_iter().filter(|r| r.1.is_none());
        let mut v: Vec<String> = live.map(|r| format!("{:?} {}", r.4, r.3)).collect();
        // Two that say the same say no more than one.
        v.sort();
        v.dedup();
        v
    };
    let mut file: Vec<String> = team::parse(remote)
        .0
        .into_values()
        .filter(|e| e.superseded_by.is_none() && !e.deleted)
        .map(|e| format!("{:?} {}", e.key, e.text.unwrap()))
        .collect();
    file.sort();
    [at(two[0]), at(two[1]), file]
}

/// The first of `two` replaces something, once or twice, and it is undone, by the
/// other at times. What is not as before then.
fn undone(
    mut two: [&mut Person; 2],
    d: &mut Dice,
    remote: &mut String,
    text: &str,
    did: &mut impl FnMut(String),
) -> Option<String> {
    let mut level = |two: &mut [&mut Person; 2]| {
        for i in [0, 1, 0, 1, 0, 1] {
            let [a, b] = two;
            if i == 0 { sync(a, b, remote) } else { sync(b, a, remote) }
        }
        holds(two, remote)
    };
    let was = level(&mut two);
    let books = [0, 1].map(|i| (two[i].back.clone(), two[i].shared.clone()));
    let mut old = d.of(&two[0].live(true))?;
    if !two[0].tagged().is_empty() {
        two[0].e.conn().execute("UPDATE memories SET tags = ''", []).unwrap();
    }
    let mut new: Vec<(i64, String, usize, bool)> = Vec::new();
    did("(they sync)".into());
    for n in 0..1 + d.below(2) {
        let text = format!("{text} {n}");
        let way = d.below(4);
        let p = &mut *two[0];
        p.said.insert(text.clone());
        p.shared.extend(p.team());
        let teams = team::shared_ids(&p.e, NS).unwrap().contains(&old);
        let before = p.rows();
        did(format!(
            "{} {text:?} for #{old}, to be undone",
            ["says", "captures", "says", "merges it into"][way]
        ));
        match way {
            1 => {
                p.runs += 1;
                gave(&mut p.e, p.runs, text.clone(), Some(old), &[]);
            }
            3 => {
                let id = p.e.remember(NS, &text, None, &[], None).unwrap().id;
                if d.below(2) == 0 {
                    p.shares(id);
                }
                p.e.merge(id, &[old]).unwrap();
            }
            _ => drop(p.e.remember(NS, &text, None, &[], Some(old)).unwrap()),
        }
        let id = p.rows().into_iter().find(|r| r.3.contains(&text)).unwrap().0;
        // Said now, as a real clock has it: later than all that either has said.
        let at = two[0].at.max(two[1].at) + 10;
        two[0].at = at;
        two[0].e.set_created_at(NS, id, at).unwrap();
        let p = &mut *two[0];
        p.follows(&before);
        if way == 0 && d.below(2) == 0 && !p.shared.contains(&id) {
            p.shares(id);
        }
        new.push((id, text, way, teams));
        old = id;
        for _ in 0..d.below(4) {
            let [a, b] = &mut two;
            if d.below(2) == 0 {
                sync(a, b, remote)
            } else {
                sync(b, a, remote)
            }
            did("(one syncs)".into());
        }
    }
    let mut lies = None;
    while let Some((id, text, way, teams)) = new.pop() {
        let by = usize::from(teams && way != 1 && way != 3 && d.below(3) == 0);
        let at =
            |p: &Person| p.rows().into_iter().find(|r| r.3.contains(&text) && r.1.is_none()).map(|r| r.0);
        // What the other undid has to come first.
        let away = at(two[0]).is_none();
        for i in [1, 0].iter().filter(|_| away) {
            let [a, b] = &mut two;
            if *i == 0 { sync(a, b, remote) } else { sync(b, a, remote) }
        }
        if at(two[0]).is_none() {
            return Some(format!("6 NOT BACK #{text}"));
        }
        // Not there yet, the other cannot delete it.
        let by = if at(two[by]).is_some() { by } else { 0 };
        let p = &mut *two[by];
        did(format!("undoes {text:?}{}", ["", ", the other of them"][by]));
        match way {
            1 => {
                let run = "SELECT run FROM capture_saved WHERE memory_id = ?1";
                let run = p.e.conn().query_row(run, [id], |r| r.get(0)).unwrap();
                undo(&mut p.e, Some(run), p.now).unwrap();
            }
            3 => {
                p.e.untidy().unwrap();
                p.e.forget(id).unwrap();
            }
            _ => {
                let id = at(p).unwrap();
                let back = crate::behind::restore(&mut p.e, &[id]).unwrap();
                let live = p.live(false);
                lies = said(&back).into_iter().find(|i| !live.contains(i)).or(lies);
            }
        }
        for _ in 0..d.below(3) {
            let [a, b] = &mut two;
            if d.below(2) == 0 {
                sync(a, b, remote)
            } else {
                sync(b, a, remote)
            }
            did("(one syncs)".into());
        }
    }
    let mut level = |two: &mut [&mut Person; 2]| {
        for i in [0, 1, 0, 1, 0, 1] {
            let [a, b] = two;
            if i == 0 { sync(a, b, remote) } else { sync(b, a, remote) }
        }
        holds(two, remote)
    };
    let is = level(&mut two);
    for (p, (back, shared)) in two.iter_mut().zip(books) {
        (p.back, p.shared) = (back, shared);
        let there: HashSet<i64> = p.rows().iter().map(|r| r.0).collect();
        p.own.retain(|i, _| there.contains(i));
        p.written.clone_from(&p.back);
    }
    two[0].known = two[1].back.clone();
    two[1].known = two[0].back.clone();
    if let Some(i) = lies {
        return Some(format!("6 SAID TO HOLD #{i}"));
    }
    let who = ["at the one", "at the other", "in the file"];
    let i = (0..3).find(|i| was[*i] != is[*i])?;
    Some(format!("6 NOT AS BEFORE {} #{:?} is {:?}", who[i], was[i], is[i]))
}

/// What went wrong, and the steps to it.
fn one(seed: u64, dir: &Path, crossing: bool) -> Option<(String, String)> {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
    let mut two = [Person::new(dir.join("ann")), Person::new(dir.join("bob"))];
    let (mut remote, mut log) = (String::new(), String::new());
    let steps = if crossing { 1 + d.below(8) } else { 10 + d.below(36) };
    // Of its own, so that a seed goes on being the same story in all else.
    let mut between = Dice(0xD1B5_4A32_D192_ED03_u64.wrapping_mul(seed));
    let mut ended: Vec<Ended> = Vec::new();
    for n in 0..if crossing { 2 + between.below(2) } else { 0 } {
        let i = if n < 2 { n } else { between.below(2) };
        let p = &mut two[i];
        p.says(&format!("Note of {} {n}", ["ann", "bob"][i]), None, None, &Expiry::never());
        let id = *p.live(true).last().unwrap();
        p.shares(id);
        log.push_str(&format!("  {} says and shares #{id}\n", ["ann", "bob"][i]));
    }
    for step in 0..steps {
        let i = d.below(2);
        let (a, b) = two.split_at_mut(1);
        let (p, q) = if i == 0 { (&mut a[0], &mut b[0]) } else { (&mut b[0], &mut a[0]) };
        let text = format!("Note {step} says {}", ["ash", "birch", "cedar", "dogwood"][d.below(4)]);
        let key = (d.below(2) == 0).then(|| format!("k{}", d.below(2)));
        let (live, lasting) = (p.live(false), p.live(true));
        let some = d.of(&live);
        let mut stop: Option<String> = None;
        let mut did = |s: String| log.push_str(&format!("  {} {s}\n", ["ann", "bob"][i]));
        let way = if crossing && (step == 0 || d.below(3) == 0) { 41 } else { d.below(44) };
        // These can save or restore what was ended. What an undo brings back is told there.
        if !matches!(way, 0..=4 | 13 | 14 | 17 | 20 | 30..=32 | 38..=40 | 43) {
            ended.clear();
        }
        match way {
            0..=2 => {
                let old = some.filter(|_| key.is_none() && d.below(2) == 0);
                did(format!("says {text:?} {key:?} for {old:?}"));
                p.says(&text, key.as_deref(), old, &Expiry::never());
                if d.below(3) > 0
                    && let Some(id) = p.live(true).into_iter().next_back()
                {
                    did(format!("shares #{id}"));
                    p.shares(id);
                }
            }
            3 | 4 => {
                let x = if d.below(3) == 0 {
                    Expiry::session("s9", p.now)
                } else {
                    Expiry { at: Some(p.now + 1000), session: None }
                };
                let old = some.filter(|_| key.is_none() && d.below(2) == 0);
                did(format!("says {text:?} {key:?} for {old:?}, for a while"));
                p.says(&text, key.as_deref(), old, &x);
            }
            5 => {
                // Mostly one that has an end already.
                let ends: Vec<i64> = live.iter().filter(|i| !lasting.contains(i)).copied().collect();
                let id = if d.below(4) > 0 { d.of(&ends) } else { some };
                if let Some(id) = id {
                    did(format!("lets #{id} end"));
                    p.ended.extend(p.line(id));
                    p.own.remove(&id);
                    p.e.set_expiry(id, &Expiry { at: Some(p.now - 10), session: None }).unwrap();
                }
            }
            6 => {
                did("deletes what has ended".into());
                let before = p.rows();
                p.e.purge_expired(None).unwrap();
                // Their own that it stood in front of holds again, for the other too.
                let live = p.live(false);
                for r in before.iter().filter(|r| r.1.is_some() && live.contains(&r.0)) {
                    if p.own.contains_key(&r.0) {
                        for back in [&mut p.back, &mut p.written, &mut q.known] {
                            back.remove(&r.3);
                        }
                    }
                }
            }
            7 | 8 => {
                if let (Some(a), Some(b)) = (d.of(&live), d.of(&live)) {
                    did(format!("merges #{b} into #{a}"));
                    let _ = p.e.merge(a, &[b]);
                }
            }
            9 => {
                did("undoes the tidies".into());
                let before = p.rows();
                p.tidied = p.tagged();
                p.e.untidy().unwrap();
                p.holds_again(&before, &HashSet::new());
                // What they had merged themselves holds for the other too, who may have
                // replaced it by the same: not where the other had done so first.
                let live = p.live(false);
                for r in before.iter().filter(|r| r.1.is_some() && live.contains(&r.0)) {
                    let first = "SELECT 1 FROM team_others WHERE sid =
                        (SELECT sid FROM team_memories WHERE memory_id = ?1 ORDER BY rowid DESC LIMIT 1)";
                    let theirs = p.e.conn().prepare(first).is_ok_and(|mut q| q.exists([r.0]).unwrap());
                    if p.tidied.contains(&r.0) && !theirs {
                        for back in [&mut q.back, &mut q.written, &mut p.known] {
                            back.remove(&r.3);
                        }
                    }
                }
            }
            10 | 11 => {
                p.runs += 1;
                let old = d.of(&lasting).filter(|_| d.below(3) > 0);
                did(format!("captures {text:?} for {old:?}"));
                p.said.insert(text.clone());
                p.shared.extend(p.team());
                let before = p.rows();
                gave(&mut p.e, p.runs, text, old, &[]);
                p.follows(&before);
            }
            12 => {
                let run = 1 + d.below(p.runs.max(1) as usize) as i64;
                did(format!("undoes reading {run}"));
                p.tidied = p.tagged();
                let sql = "SELECT memory_id FROM capture_saved WHERE run = ?1";
                let read = |r: &rusqlite::Row| r.get::<_, i64>(0);
                let c = p.e.conn();
                let mut its: HashSet<i64> = match c.prepare(sql) {
                    Ok(mut s) => s.query_map([run], read).unwrap().map(Result::unwrap).collect(),
                    Err(_) => HashSet::new(),
                };
                let before = p.rows();
                undo(&mut p.e, Some(run), p.now).unwrap();
                // And what went along with them.
                let there: HashSet<i64> = p.rows().iter().map(|r| r.0).collect();
                its.extend(before.iter().map(|r| r.0).filter(|i| !there.contains(i)));
                p.holds_again(&before, &its);
                // For the team too, whoever wrote it, and whoever had replaced it by that.
                let live = p.live(false);
                for r in
                    before.iter().filter(|r| r.1.is_some_and(|by| its.contains(&by)) && live.contains(&r.0))
                {
                    // Theirs is shared with the next sync, if all is.
                    for back in [&mut p.back, &mut q.back, &mut q.written, &mut p.known] {
                        back.remove(&r.3);
                    }
                }
            }
            13 | 14 => {
                if let Some(id) = some {
                    if d.below(3) == 0 {
                        did(format!("forgets only #{id}"));
                        let restore = |e: &mut Engine, root: &Path| {
                            crate::behind::restore(e, &[id])?;
                            team::sync(e, NS, root).map(|_| ())
                        };
                        let back = p.undoes(q, id, |p| {
                            if d.below(2) == 0 {
                                let n = 1 + d.below(30);
                                did(format!("stopped at {n}, and again"));
                                stop = stopped(p, &dir.join("copy"), n, &restore);
                            } else {
                                crate::behind::restore(&mut p.e, &[id]).unwrap();
                            }
                        });
                        ended.retain(|x| !x.is_back(i, &back));
                        if !ended.is_empty() {
                            // As the command does: what the team has replaced since goes again.
                            team::sync(&mut p.e, NS, &p.root).unwrap();
                        }
                    } else {
                        let line = p.line(id);
                        did(format!("forgets #{id} with {line:?}"));
                        p.took_back(&line, true);
                        p.e.forget(id).unwrap();
                    }
                }
            }
            15 | 16 => {
                if let Some(id) = d.of(&lasting) {
                    did(format!("shares #{id}"));
                    p.shares(id);
                }
            }
            17 | 20 => {
                let mut shared: Vec<i64> = team::shared_ids(&p.e, NS).unwrap().into_iter().collect();
                shared.sort_unstable();
                // One that never was, at times.
                if d.below(4) == 0 {
                    shared.clone_from(&lasting);
                }
                if let Some(id) = d.of(&shared) {
                    did(format!("unshares #{id}"));
                    team::unshare(&mut p.e, NS, &[id]).unwrap();
                    p.shared.remove(&id);
                    let text = p.e.stored_text(id).unwrap();
                    let file = |p: &Person| std::fs::read_to_string(team::file_in(&p.root)).unwrap();
                    let file = file(p) + &file(q);
                    let other = p.shared.iter().any(|i| p.e.stored_text(*i).as_ref() == Some(&text));
                    if !other && !remote.contains(&text) && !file.contains(&text) {
                        p.may.remove(&text);
                    }
                    match p.own.get(&id).cloned() {
                        // Said and shared under another key too.
                        Some(_) if other => {}
                        Some(t) => drop(p.back.insert(t)),
                        None if p.said.contains(&p.e.stored_text(id).unwrap()) => {}
                        // It ends all the same.
                        None if !lasting.contains(&id) => {}
                        // Kept as their own from now on.
                        None => drop(p.own.insert(id, p.e.stored_text(id).unwrap())),
                    }
                    p.said.insert(p.e.stored_text(id).unwrap());
                }
            }
            18 if d.below(2) == 0 => {
                // The other's notes and facts, through an export.
                did("imports what the other has".into());
                let (mut file, before) = (Vec::new(), p.rows());
                transfer::export(&mut q.e, Some(NS), false, &mut file).unwrap();
                transfer::import(&mut p.e, &file[..], Some(NS), false).unwrap();
                for r in p.rows().iter().filter(|r| r.2 && before.iter().all(|b| b.0 != r.0)) {
                    if r.3.starts_with("Note") {
                        p.own.insert(r.0, r.3.clone());
                        p.said.insert(r.3.clone());
                    }
                }
                if d.below(3) == 0 {
                    // By a hippo that did not keep where they were from.
                    let _ = p.e.conn().execute("UPDATE memories SET source_there = NULL", []);
                }
                if p.manifest.is_some() {
                    stack::refresh(&mut p.e, NS, &p.root, false).unwrap();
                }
            }
            19 | 21 => {
                let v = d.below(4) as u32;
                did(format!("has pnpm {v} in package.json"));
                let f = p.root.join("package.json");
                if v == 0 {
                    let _ = std::fs::remove_file(&f);
                } else {
                    let said = format!("{{\"name\":\"shop\",\"packageManager\":\"pnpm@{v}.0.0\"}}");
                    std::fs::write(&f, said).unwrap();
                }
                stack::refresh(&mut p.e, NS, &p.root, true).unwrap();
                p.manifest = Some(v);
            }
            28 | 29 => {
                // What they have said before, now in place of another.
                if let (Some(a), Some(b)) = (d.of(&lasting), d.of(&live)) {
                    let text = p.e.stored_text(a).unwrap();
                    did(format!("says {text:?} again, for #{b}"));
                    p.says(&text, None, Some(b), &Expiry::never());
                }
            }
            30 => {
                let key = ["manifest.package-manager", "manifest.deploy"][d.below(2)];
                did(format!("says {text:?} {key:?}"));
                p.says(&text, Some(key), None, &Expiry::never());
            }
            31 | 32 => {
                // A note of their own that nobody is to see.
                did(format!("says {text:?}"));
                p.says(&text, None, None, &Expiry::never());
            }
            33..=37 => {
                if let Some(why) = undone([p, q], &mut d, &mut remote, &text, &mut did) {
                    let rows = |p: &Person| {
                        let v = p.rows().iter().map(|r| format!("    {r:?}\n")).collect::<String>();
                        let q = "SELECT memory_id || ' ' || t.sid || ' state ' || state || ' by ' || coalesce(by, '')
                                 FROM team_memories t LEFT JOIN team_over USING (sid) ORDER BY memory_id, t.rowid";
                        let mut q = p.e.conn().prepare(q).unwrap();
                        let q = q.query_map([], |r| r.get::<_, String>(0)).unwrap();
                        v + &q.map(|r| format!("      {}\n", r.unwrap())).collect::<String>()
                    };
                    let two = rows(&two[0]) + "    and bob\n" + &rows(&two[1]);
                    return Some((why.clone(), format!("  seed {seed}: {why}\n{log}{two}{remote}")));
                }
            }
            38..=40 => {
                let n = [0, 1 + d.below(6), 1 + d.below(40)][d.below(3)];
                let pulled = d.below(2) == 0;
                did(format!("{}syncs, stopped at {n}", if pulled { "pulls and " } else { "" }));
                if pulled {
                    let file = team::file_in(&p.root);
                    let all = remote.clone() + &std::fs::read_to_string(&file).unwrap();
                    std::fs::write(&file, all).unwrap();
                }
                let sync_it = |e: &mut Engine, root: &Path| team::sync(e, NS, root).map(|_| ());
                stop = stopped(p, &dir.join("copy"), n, &sync_it);
                sync(p, q, &mut remote);
            }
            41 | 42 => {
                // Each replaces the one by the other, and has not read that the other did.
                for i in [0, 1, 0, 1] {
                    if i == 0 { sync(p, q, &mut remote) } else { sync(q, p, &mut remote) }
                }
                let text = |p: &Person, i: i64| p.e.stored_text(i).unwrap();
                let shared = |p: &Person| {
                    let s = team::shared_ids(&p.e, NS).unwrap();
                    p.live(true).into_iter().filter(|i| s.contains(i)).map(|i| text(p, i)).collect::<Vec<_>>()
                };
                let (ps, qs) = (shared(p), shared(q));
                let both: Vec<&String> = ps.iter().filter(|t| qs.contains(t)).collect();
                if both.len() > 1 {
                    let one = d.below(both.len());
                    let (x, y) = (both[one], both[(one + 1) % both.len()]);
                    did(format!("says {x:?} for {y:?}, and the other the opposite"));
                    // With a private note of the same words, for the one or the other, it is not.
                    let mut opposite = true;
                    for (p, new, old) in [(&mut *p, x, y), (&mut *q, y, x)] {
                        let before = p.rows();
                        let mut team = team::shared_ids(&p.e, NS).unwrap();
                        team.retain(|i| {
                            let q = "SELECT count(*) FROM team_met WHERE memory_id = ?1";
                            p.e.conn().query_row(q, [i], |r| r.get::<_, i64>(0)).unwrap_or(0) == 0
                        });
                        let its = |i: &i64| p.e.stored_text(*i).as_ref() == Some(old);
                        let id = p.live(true).into_iter().find(its);
                        p.says(new, None, id, &Expiry::never());
                        opposite &= p.over(&before).into_iter().any(|(o, by)| {
                            Some(o) == id
                                && team.contains(&o)
                                && (team.contains(&by) || before.iter().all(|r| r.0 != by))
                        });
                    }
                    let was = [x, y].map(|t| [&*p, &*q].map(|p| times(p, &remote, t)));
                    // Before both have read it, or after: one of them ends what they wrote, or
                    // undoes what replaced something, and that may be ended then in turn.
                    let (mut news, mut undid): (Vec<(String, Option<i64>)>, _) = (Vec::new(), false);
                    for n in 0..between.below(10) {
                        let k = between.below(2);
                        let (r, o) = if k == 0 { (&mut *p, &mut *q) } else { (&mut *q, &mut *p) };
                        let who = if k == 0 { i } else { 1 - i };
                        let name = ["ann", "bob"][who];
                        let mine = |z: &&String| {
                            r.own.iter().any(|(id, t)| t == *z && r.shared.contains(id))
                                && !o.own.values().any(|t| t == *z)
                                // Not one of two in the same words, as with a key and without.
                                && r.rows().iter().filter(|l| l.3 == **z).count() == 1
                        };
                        let z = [x, y].into_iter().find(mine);
                        let id = z.and_then(|z| r.live(true).into_iter().find(|i| &text(r, *i) == z));
                        let end = |z: &String, keeps, by| Ended { text: z.clone(), writer: who, keeps, by };
                        // Theirs or not: of these, what stands in front of something.
                        let over: Vec<(i64, String, Option<i64>)> = r
                            .rows()
                            .iter()
                            .filter(|l| l.1.is_none() && l.2)
                            // Not of two in the same words, as with a key and without: which was
                            // undone is not to be seen.
                            .filter(|l| {
                                [&*r, &*o].iter().all(|p| p.rows().iter().filter(|b| b.3 == l.3).count() < 2)
                            })
                            .filter(|l| r.rows().iter().any(|b| b.1 == Some(l.0)))
                            .filter_map(|l| {
                                let run = news.iter().find(|n| n.0 == l.3);
                                let ok = run.is_some() || [x, y].contains(&&l.3);
                                ok.then(|| (l.0, l.3.clone(), run.and_then(|n| n.1)))
                            })
                            .collect();
                        match (between.below(9), z.zip(id)) {
                            (6 | 7, _) if !over.is_empty() => {
                                let (id, t, run) = over[between.below(over.len())].clone();
                                did(format!("({name} undoes #{id} {t:?})"));
                                let wrote = r.own.contains_key(&id);
                                let now = r.now;
                                // The reading that wrote it, if one did, and it is this one's.
                                let run = run.filter(|_| wrote);
                                let back = r.undoes(o, id, |r| match run {
                                    Some(run) => drop(undo(&mut r.e, Some(run), now).unwrap()),
                                    None => drop(crate::behind::restore(&mut r.e, &[id]).unwrap()),
                                });
                                ended.retain(|x| !x.is_back(who, &back));
                                let writer = if wrote { who } else { 1 - who };
                                // Not one that is said by another of theirs too, with a key and without.
                                let own = |p: &Person| p.own.values().any(|o| *o == t);
                                if !own(r) && !(wrote && own(o)) {
                                    ended.push(Ended { text: t, writer, keeps: !wrote, by: None });
                                }
                                undid = true;
                            }
                            (0, Some((z, id))) => {
                                did(format!("({name} forgets #{id} {z:?})"));
                                let line = r.line(id);
                                r.took_back(&line, true);
                                r.e.forget(id).unwrap();
                                ended.push(end(z, false, None));
                            }
                            (1, Some((z, id))) => {
                                did(format!("({name} unshares #{id} {z:?})"));
                                team::unshare(&mut r.e, NS, &[id]).unwrap();
                                r.shared.remove(&id);
                                r.back.insert(z.clone());
                                ended.push(end(z, true, None));
                            }
                            (2, Some((z, id))) => {
                                let new = format!("Note {step} in its place {n}");
                                did(format!("({name} says {new:?} for #{id} {z:?})"));
                                r.says(&new, None, Some(id), &Expiry::never());
                                news.push((new.clone(), None));
                                ended.push(end(z, false, Some(new)));
                            }
                            (5, Some((z, id))) => {
                                let new = format!("Note {step} read in its place {n}");
                                did(format!("({name} captures {new:?} for #{id} {z:?})"));
                                r.runs += 1;
                                r.said.insert(new.clone());
                                let team = r.team();
                                r.shared.extend(team);
                                let before = r.rows();
                                r.took_back(&[id], false);
                                gave(&mut r.e, r.runs, new.clone(), Some(id), &[]);
                                r.follows(&before);
                                news.push((new.clone(), Some(r.runs)));
                                ended.push(end(z, false, Some(new)));
                            }
                            (3, _) => {
                                did(format!("({name} syncs, and has not pulled)"));
                                team::sync(&mut r.e, NS, &r.root).unwrap();
                            }
                            _ => {
                                did(format!("({name} syncs)"));
                                sync(r, o, &mut remote);
                            }
                        }
                    }
                    for i in [0, 1, 0, 1, 0, 1] {
                        if i == 0 { sync(p, q, &mut remote) } else { sync(q, p, &mut remote) }
                    }
                    // Not said of what they see no more as they ended what stood before it.
                    let who = [i, 1 - i].map(|i| !ended.iter().any(|e| e.writer == i));
                    for (t, was) in [x, y].into_iter().zip(was) {
                        // The same under a key is another.
                        let most = was.map(|w| w[0]).into_iter().max().unwrap_or(0).max(1);
                        for (p, sees) in [&*p, &*q].into_iter().zip(who) {
                            let is = times(p, &remote, t);
                            if is.iter().any(|n| *n > most) {
                                stop = stop.or(Some(format!("9 TWICE #{t}: {is:?}")));
                            }
                            let missing = is[1] > 0 && is[0] == 0 && !waits(p, &remote, t);
                            if opposite && !undid && sees && missing {
                                stop = stop.or(Some(format!("9 ONLY IN THE FILE #{t}")));
                            }
                        }
                    }
                    // One holds, the same one for both and in the file.
                    let of = |v: Vec<String>| [x, y].map(|t| v.contains(t));
                    let live = |e: &team::Entry| e.superseded_by.is_none() && !e.deleted;
                    let file = team::parse(&remote).0.into_values().filter(live);
                    let file = of(file.filter_map(|e| e.text).collect());
                    let mut is = [of(shared(p)), of(shared(q)), file];
                    // Nor one that is not with them, as it waits in the file.
                    for (i, p) in [&*p, &*q].into_iter().enumerate() {
                        for (j, t) in [x, y].into_iter().enumerate() {
                            is[i][j] |= file[j] && !is[i][j] && waits(p, &remote, t);
                        }
                    }
                    if opposite && !undid && ended.is_empty() && (file == [false; 2] || is != [file; 3]) {
                        stop = stop.or(Some(format!("7 NOT ONE FOR ALL #{x} {y}: {is:?}")));
                    }
                }
            }
            _ => {
                did("syncs".into());
                sync(p, q, &mut remote);
                if d.below(2) == 0 {
                    did("and then the other".into());
                    sync(q, p, &mut remote);
                }
            }
        }
        let stop = stop.or_else(|| back([&two[0], &two[1]], &remote, &ended));
        if let Some(why) = stop.or_else(|| nowhere(&remote)) {
            let at = two[0].now;
            return Some((why.clone(), format!("  seed {seed} at {at}: {why}\n{log}{remote}")));
        }
        let files = two.iter().map(|p| std::fs::read_to_string(team::file_in(&p.root)).unwrap());
        let files = files.collect::<String>() + &remote;
        let of = |l: &str| Some(serde_json::from_str::<Value>(l).ok()?["text"].as_str()?.to_string());
        let leak = files.lines().filter_map(of).find(|t| two.iter().all(|p| !p.may.contains(t)));
        for i in 0..2 {
            let leak = leak.as_ref().map(|t| format!("4 LEAK #{t}"));
            if let Some(why) = wrong(&two[i]).or(leak) {
                let rows: Vec<String> = two[i].rows().iter().map(|r| format!("    {r:?}\n")).collect();
                let log =
                    format!("  seed {seed}: {why}, at {}\n{log}{}{remote}", ["ann", "bob"][i], rows.concat());
                return Some((why, log));
            }
        }
    }
    None
}

/// Every value that stood behind another, at one of them or in the file, by what replaced it.
type Behind = BTreeMap<String, HashSet<String>>;

fn note_behind(all: &mut Behind, people: &[Person], remote: &str) {
    for p in people {
        let rows = p.rows();
        for r in rows.iter().filter(|r| r.1.is_some()) {
            if let Some(by) = rows.iter().find(|n| Some(n.0) == r.1) {
                all.entry(r.3.clone()).or_default().insert(by.3.clone());
            }
        }
        let file = std::fs::read_to_string(team::file_in(&p.root)).unwrap();
        note_lines(all, &file);
    }
    note_lines(all, remote);
}

fn note_lines(all: &mut Behind, file: &str) {
    let lines = team::parse(file).0;
    for e in lines.values() {
        for by in e.superseded_by.iter().chain(&e.over).filter_map(|s| lines.get(s)) {
            if let (Some(old), Some(new)) = (&e.text, &by.text) {
                all.entry(old.clone()).or_default().insert(new.clone());
            }
        }
    }
}

/// Three people with one team's file: values that they say and share, in place of others
/// or not, and undo, whoever wrote them, before or after the others have read it (10).
fn three(seed: u64, dir: &Path) -> Option<(String, String)> {
    let mut d = Dice(0xA076_1D64_78BD_642F_u64.wrapping_mul(seed));
    let names = ["ann", "bob", "cyd"];
    let mut people: Vec<Person> = names.iter().map(|n| Person::new(dir.join(n))).collect();
    let (mut remote, mut log) = (String::new(), String::new());
    let (mut behind, mut ended, mut shared) = (Behind::new(), HashSet::new(), Vec::<(String, usize)>::new());
    // What was forgotten or unshared, and a teammate's that went with it: what it had
    // replaced may hold, and need not. Only an undo brings that back.
    let (mut went, mut with) = (HashSet::new(), HashSet::new());
    let mut pull = |p: &mut Person| {
        let file = team::file_in(&p.root);
        remote.push_str(&std::fs::read_to_string(&file).unwrap());
        std::fs::write(&file, &remote).unwrap();
        team::sync(&mut p.e, NS, &p.root).unwrap();
        remote = std::fs::read_to_string(&file).unwrap();
        remote.clone()
    };
    let keyed = d.below(2) == 0;
    let steps = 4 + d.below(14);
    for step in 0..=steps {
        let i = d.below(3);
        let p = &mut people[i];
        let mut did = |s: String| log.push_str(&format!("  {} {s}\n", names[i]));
        let live = p.live(true);
        let mut file = String::new();
        match if step == steps { 11 } else { d.below(12) } {
            // Mostly in place of another.
            0..=2 => {
                let text = format!("Note {step} says {}", ["ash", "birch", "cedar", "dogwood"][d.below(4)]);
                let key = (keyed && d.below(4) > 0).then_some("k");
                let old = d.of(&live).filter(|_| key.is_none() && d.below(5) > 0);
                did(format!("says and shares {text:?} {key:?} for {old:?}"));
                let o = p.e.remember(NS, &text, key, &[], old).unwrap();
                p.at += 10;
                p.e.set_created_at(NS, o.id, p.at).unwrap();
                team::share(&mut p.e, NS, &[o.id]).unwrap();
                // As the command does. One that is replaced before it was ever written is not.
                team::sync(&mut p.e, NS, &p.root).unwrap();
                shared.push((text, i));
            }
            3..=5 => {
                // Mostly one that stands in front of another.
                let rows = p.rows();
                let front = |i: &&i64| rows.iter().any(|r| r.1 == Some(**i));
                let front: Vec<i64> = live.iter().filter(front).copied().collect();
                let id = if d.below(6) > 0 { d.of(&front) } else { d.of(&live) };
                if let Some(id) = id {
                    let text = p.e.stored_text(id).unwrap();
                    did(format!("undoes #{id} {text:?}"));
                    crate::behind::restore(&mut p.e, &[id]).unwrap();
                    if d.below(4) > 0 {
                        team::sync(&mut p.e, NS, &p.root).unwrap();
                    }
                    ended.insert(text);
                }
            }
            6..=8 => {
                did("syncs".into());
                pull(p);
            }
            // They end what they wrote, with all that stands behind it, or keep it to themselves.
            n @ (9 | 10) => {
                let text = |id: i64| p.e.stored_text(id).unwrap();
                let wrote = |t: &String| shared.iter().any(|s| s.0 == *t && s.1 == i);
                let own: Vec<i64> = live.iter().copied().filter(|id| wrote(&text(*id))).collect();
                if let Some(id) = d.of(&own).filter(|_| d.below(2) == 0) {
                    did(format!("{} #{id} {:?}", ["forgets", "unshares"][n - 9], text(id)));
                    let its = if n == 9 { p.line(id) } else { vec![id] };
                    let (own, other) = its.into_iter().map(text).partition::<Vec<_>, _>(wrote);
                    ended.extend(own.iter().cloned());
                    went.extend(own);
                    with.extend(other);
                    if n == 9 {
                        p.e.forget(id).unwrap();
                    } else {
                        team::unshare(&mut p.e, NS, &[id]).unwrap();
                    }
                    team::sync(&mut p.e, NS, &p.root).unwrap();
                }
            }
            _ => {
                log.push_str("  (all sync)\n");
                for i in (0..3).chain(0..3).chain(0..3) {
                    file = pull(&mut people[i]);
                    note_behind(&mut behind, &people, &file);
                }
            }
        }
        note_behind(&mut behind, &people, &file);
        if file.is_empty() {
            continue;
        }
        let holds: HashSet<String> = team::parse(&file)
            .0
            .into_values()
            .filter(|e| e.superseded_by.is_none() && !e.deleted)
            .filter_map(|e| e.text)
            .collect();
        let why = shared.iter().map(|s| &s.0).filter(|t| !with.contains(*t)).find_map(|t| {
            if ended.contains(t) {
                return holds.contains(t).then(|| format!("10 BACK IN THE FILE #{t}"));
            }
            let (mut look, mut seen) = (vec![t], HashSet::new());
            while let Some(t) = look.pop() {
                if went.contains(t) || (holds.contains(t) || with.contains(t)) && !ended.contains(t) {
                    return None;
                }
                if seen.insert(t) && (seen.len() == 1 || !ended.contains(t)) {
                    look.extend(behind.get(t).into_iter().flatten());
                }
            }
            Some(format!("10 NOTHING HOLDS FOR THE TEAM #{t}"))
        });
        if let Some(why) = why {
            let rows = |(p, n): (&Person, &str)| {
                format!("  {n}\n{}", p.rows().iter().map(|r| format!("    {r:?}\n")).collect::<String>())
            };
            let rows: String = people.iter().zip(names).map(rows).collect();
            return Some((why.clone(), format!("  seed {seed}: {why}\n{log}{rows}{file}")));
        }
    }
    None
}

#[test]
fn what_nobody_ended_holds_for_the_team_after_any_undo() {
    run("three", three, &[]);
}
