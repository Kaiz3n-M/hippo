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
//! 5. under one key there is one lasting value.
//!
//! `HIPPO_STORES=2000 cargo test two_stores` runs more of them than the suite.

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
            shared: HashSet::new(),
            may: HashSet::new(),
            tidied: HashSet::new(),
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
        let live = self.live(false);
        for i in ids {
            // Unless they have said the same under another key too.
            let same = |t: &str| self.own.iter().any(|(o, x)| x == t && !ids.contains(o) && live.contains(o));
            if let Some(t) = self.own.get(i).filter(|t| !same(t)).cloned() {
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
        match d.below(33) {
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
                let before = p.rows();
                p.tidied = p.tagged();
                p.e.untidy().unwrap();
                p.holds_again(&before, &HashSet::new());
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
                let q = "SELECT memory_id FROM capture_saved WHERE run = ?1";
                let read = |r: &rusqlite::Row| r.get::<_, i64>(0);
                let c = p.e.conn();
                let its: HashSet<i64> = match c.prepare(q) {
                    Ok(mut q) => q.query_map([run], read).unwrap().map(Result::unwrap).collect(),
                    Err(_) => HashSet::new(),
                };
                let before = p.rows();
                undo(&mut p.e, Some(run), p.now).unwrap();
                p.holds_again(&before, &its);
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
                transfer::import(&mut p.e, &file[..], Some(NS)).unwrap();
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
            _ => {
                did("syncs".into());
                sync(p, q, &mut remote);
                if d.below(2) == 0 {
                    did("and then the other".into());
                    sync(q, p, &mut remote);
                }
            }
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
