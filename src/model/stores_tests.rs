//! Two people with a store each and one team file, doing all that hippo can
//! do in any order. Whatever hippo deletes, puts behind something or brings
//! back by itself, after every step:
//!
//! 1. no lasting note that somebody wrote is gone, or stands behind a memory
//!    that will end, unless they forgot it themselves;
//! 2. nothing that its writer took back or replaced is live at the other, once
//!    the other has synced;
//! 3. what the manifests say is what the store says of them.
//!
//! `HIPPO_STORES=2000 cargo test two_stores` runs more of them than the suite.

use super::tests::{Dice, gave};
use super::*;
use crate::{stack, team};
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
        // The team file goes by the real time.
        let now =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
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
            runs: 0,
            now,
            at: now,
            manifest: None,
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
        for i in ids {
            if let Some(t) = self.own.get(i).cloned() {
                self.back.insert(t);
            }
            if gone {
                self.own.remove(i);
            }
        }
    }

    fn shares(&mut self, id: i64) {
        team::share(&mut self.e, NS, &[id]).unwrap();
        if let Some(t) = self.own.get(&id) {
            self.back.remove(t);
        }
    }

    fn says(&mut self, text: &str, key: Option<&str>, old: Option<i64>, x: &Expiry) {
        let live = self.rows();
        self.said.insert(text.into());
        let Ok(o) = self.e.remember_until(NS, text, key, &[], old, x) else { return };
        if o.duplicate_of.is_some() {
            return;
        }
        self.at += 10;
        self.e.set_created_at(NS, o.id, self.at).unwrap();
        if x.is_never() {
            self.own.insert(o.id, text.into());
            self.back.remove(text);
        }
        let over: Vec<i64> = live
            .iter()
            .filter(|r| r.1.is_none() && self.rows().iter().any(|n| n.0 == r.0 && n.1 == Some(o.id)))
            .map(|r| r.0)
            .collect();
        self.took_back(&over, false);
    }
}

fn sync(p: &mut Person, other: &Person, remote: &mut String) {
    let file = team::file_in(&p.root);
    team::sync(&mut p.e, NS, &p.root).unwrap();
    // As git merges it: the lines of both.
    remote.push_str(&std::fs::read_to_string(&file).unwrap());
    std::fs::write(&file, &*remote).unwrap();
    team::sync(&mut p.e, NS, &p.root).unwrap();
    *remote = std::fs::read_to_string(&file).unwrap();
    p.written.clone_from(&p.back);
    p.known.clone_from(&other.written);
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
            ended |= p.ended.contains(&n.0);
            r = n;
        }
    }
    let mine = |t: &str| p.said.contains(t) || p.own.values().any(|o| o == t);
    if let Some(r) = rows.iter().find(|r| r.1.is_none() && p.known.contains(&r.3) && !mine(&r.3)) {
        return Some(format!("2 LIVE #{} {}, taken back by its writer", r.0, r.3));
    }
    if let Some(v) = p.manifest {
        let fact = rows.iter().find(|r| r.1.is_none() && r.4.as_deref() == Some("manifest.package-manager"));
        let want = (v > 0).then(|| format!("{v}.0.0"));
        if fact.map(|f| want.as_ref().is_some_and(|w| f.3.contains(w))) != want.as_ref().map(|_| true) {
            return Some(format!("3 FACT {:?} for {want:?}", fact.map(|f| &f.3)));
        }
    }
    None
}

#[test]
fn two_stores_and_a_team_file_lose_nothing_and_bring_nothing_back() {
    let given = |k: &str| std::env::var(k).ok().and_then(|s| s.parse::<u64>().ok());
    let (first, stores) = (given("HIPPO_STORES_FROM").unwrap_or(1), given("HIPPO_STORES").unwrap_or(300));
    let dir = std::env::temp_dir().join(format!("hippo-stores-{}", std::process::id()));
    let mut kinds: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for seed in first..first + stores {
        if let Some((why, log)) = one(seed, &dir.join(seed.to_string())) {
            let kind = why.split(['#', '{']).next().unwrap().trim().to_string();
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

/// What went wrong, and the steps to it.
fn one(seed: u64, dir: &Path) -> Option<(String, String)> {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
    let mut two = [Person::new(dir.join("ann")), Person::new(dir.join("bob"))];
    let (mut remote, mut log) = (String::new(), String::new());
    let steps = 10 + d.below(36);
    for step in 0..steps {
        let i = d.below(2);
        let (a, b) = two.split_at_mut(1);
        let (p, q) = if i == 0 { (&mut a[0], &mut b[0]) } else { (&mut b[0], &mut a[0]) };
        let text = format!("Note {step} says {}", ["ash", "birch", "cedar", "dogwood"][d.below(4)]);
        let key = (d.below(2) == 0).then(|| format!("k{}", d.below(2)));
        let (live, lasting) = (p.live(false), p.live(true));
        let some = d.of(&live);
        let mut did = |s: String| log.push_str(&format!("  {} {s}\n", ["ann", "bob"][i]));
        match d.below(28) {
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
                p.e.purge_expired(None).unwrap();
            }
            7 | 8 => {
                if let (Some(a), Some(b)) = (d.of(&live), d.of(&live)) {
                    did(format!("merges #{b} into #{a}"));
                    let _ = p.e.merge(a, &[b]);
                }
            }
            9 => {
                did("undoes the tidies".into());
                p.e.untidy().unwrap();
            }
            10 | 11 => {
                p.runs += 1;
                let old = d.of(&lasting).filter(|_| d.below(3) > 0);
                did(format!("captures {text:?} for {old:?}"));
                p.said.insert(text.clone());
                gave(&mut p.e, p.runs, text, old, &[]);
            }
            12 => {
                let run = 1 + d.below(p.runs.max(1) as usize) as i64;
                did(format!("undoes reading {run}"));
                undo(&mut p.e, Some(run), p.now).unwrap();
            }
            13 | 14 => {
                if let Some(id) = some {
                    if d.below(3) == 0 {
                        did(format!("forgets only #{id}"));
                        p.took_back(&[id], true);
                        crate::behind::restore(&mut p.e, &[id]).unwrap();
                        // Its writer brought it back.
                        for i in p.live(true) {
                            if let Some(t) = p.own.get(&i) {
                                p.back.remove(t);
                            }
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
                if let Some(id) = d.of(&shared) {
                    did(format!("unshares #{id}"));
                    team::unshare(&mut p.e, NS, &[id]).unwrap();
                    match p.own.get(&id).cloned() {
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
                let all: Vec<Memory> = q.e.list(NS, 99, None).unwrap();
                p.e.source = source::IMPORT;
                for m in all.iter().rev().filter(|m| q.e.expiry_of(m.id).unwrap().is_never()) {
                    let at = p.at.min(m.created_at);
                    let o = p.e.remember(NS, &m.text, m.key.as_deref(), &[], None).unwrap();
                    if o.duplicate_of.is_none() {
                        p.e.set_created_at(NS, o.id, at).unwrap();
                        if !stack::is_fact(m.key.as_deref()) {
                            p.own.insert(o.id, m.text.clone());
                            p.said.insert(m.text.clone());
                        }
                    }
                }
                p.e.source = source::CLI;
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
            _ => {
                did("syncs".into());
                sync(p, q, &mut remote);
                if d.below(2) == 0 {
                    did("and then the other".into());
                    sync(q, p, &mut remote);
                }
            }
        }
        for i in 0..2 {
            if let Some(why) = wrong(&two[i]) {
                let rows: Vec<String> = two[i].rows().iter().map(|r| format!("    {r:?}\n")).collect();
                let log =
                    format!("  seed {seed}: {why}, at {}\n{log}{}{remote}", ["ann", "bob"][i], rows.concat());
                return Some((why, log));
            }
        }
    }
    None
}
