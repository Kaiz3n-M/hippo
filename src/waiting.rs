//! `hippo-mem review`: what the agent or `capture` saves by itself waits for the
//! user's yes, if they turned that on. What the user states goes in at once.
//!
//! What waits is in a table of its own and no memory yet, so nothing recalls
//! it, whatever version of hippo looks. An older version does not know the
//! switch and saves at once.

use crate::engine::{Engine, Expiry, Memory, RememberOutcome, indexes_of, source};
use crate::{cues, day, guard, inject, never, off_record, origin, paths, pause, playbook, secrets, team};
use anyhow::{Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS waiting_saves (
    id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL, namespace TEXT NOT NULL,
    run INTEGER, body TEXT NOT NULL);";
/// Rows of `hippo_meta`: the switch, and when a session start last said that
/// something waits.
const SWITCH: &str = "review";
const TOLD: &str = "review_told";
/// What waits for longer than this is said so. It is never deleted by itself.
const LONG: i64 = 30 * 86_400;

/// A save that waits, with all it takes to make it later.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub ns: String,
    pub text: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub replaces: Option<i64>,
    /// A newer memory: this was so before it.
    pub before: Option<i64>,
    /// Another save that waits, about the same thing.
    pub kin: Option<i64>,
    /// The memory that one of those became. Which of the two holds, the day says.
    pub line: Option<i64>,
    /// Memories that were said after it in the same second.
    pub behind: Vec<i64>,
    pub cues: Vec<String>,
    pub avoid: Option<String>,
    pub paths: Vec<String>,
    pub ends: Option<i64>,
    pub ends_with: Option<String>,
    pub source: String,
    pub session: Option<String>,
    /// When it was said.
    pub said_at: i64,
    pub quote: Option<String>,
    /// To be shared with the team once it is accepted.
    pub shared: bool,
    /// A fact that `capture` read (`model::capture::accept`).
    pub fact: Option<Value>,
}

impl Save {
    /// Whether `quote` is the user's, else the assistant's.
    fn theirs(&self) -> bool {
        self.fact.as_ref().is_none_or(|f| f["fact"]["theirs"] != false)
    }
}

pub struct Waiting {
    pub id: i64,
    pub at: i64,
    pub run: Option<i64>,
    pub save: Save,
}

/// What became of a save that was to wait.
#[derive(Debug)]
pub enum Put {
    Waits(i64),
    /// The same waits already.
    Again(i64),
    /// It is stored already.
    Known(i64),
}

fn made(conn: &Connection) -> bool {
    conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'waiting_saves'")
        .and_then(|mut q| q.exists([]))
        .unwrap_or(false)
}

fn meta(conn: &Connection, k: &str) -> Option<i64> {
    conn.prepare_cached("SELECT v FROM hippo_meta WHERE k = ?1")
        .and_then(|mut q| q.query_row([k], |r| r.get(0)).optional())
        .unwrap_or_default()
}

/// Whether what is not said by the user waits.
pub fn on(conn: &Connection) -> bool {
    meta(conn, SWITCH) == Some(1)
}

pub fn turn(conn: &Connection, on: bool) -> Result<()> {
    if on {
        conn.execute_batch(SCHEMA)?;
        conn.execute("INSERT OR REPLACE INTO hippo_meta (k, v) VALUES (?1, 1)", [SWITCH])?;
    } else {
        conn.execute("DELETE FROM hippo_meta WHERE k = ?1", [SWITCH])?;
    }
    Ok(())
}

pub fn all(conn: &Connection) -> Result<Vec<Waiting>> {
    if !made(conn) {
        return Ok(vec![]);
    }
    let mut q = conn.prepare("SELECT id, at, run, body FROM waiting_saves ORDER BY id")?;
    let rows = q.query_map([], |r| {
        let (at, body): (i64, String) = (r.get(1)?, r.get(3)?);
        let mut save: Save = serde_json::from_str(&body).unwrap_or_default();
        if save.said_at == 0 {
            save.said_at = at;
        }
        Ok(Waiting { id: r.get(0)?, at, run: r.get(2)?, save })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn count(conn: &Connection) -> i64 {
    if !made(conn) {
        return 0;
    }
    conn.query_row("SELECT count(*) FROM waiting_saves", [], |r| r.get(0)).unwrap_or(0)
}

/// Letters and digits in lower case, to know the same text again.
/// The repository whose team gets `s` when it is accepted.
pub fn team_of(e: &Engine, s: &Save) -> Option<std::path::PathBuf> {
    let root = team::repo(e, &s.ns).ok()??.root;
    (s.shared && s.ends.is_none() && team::shareable(&s.ns) && team::file_in(&root).exists()).then_some(root)
}

/// Have `s` wait. The same is left out of it that a save leaves out: secrets,
/// private parts, and all of it if it names a word on the never-save list.
pub fn put(e: &mut Engine, mut s: Save, run: Option<i64>) -> Result<Put> {
    let clean = |t: &str| crate::visible::text(t).into_owned();
    s.text = clean(&s.text);
    s.key = s.key.as_deref().map(clean);
    s.tags = s.tags.iter().map(|t| clean(t)).collect();
    s.avoid = s.avoid.as_deref().map(clean);
    s.quote = s.quote.as_deref().map(clean);
    let c = secrets::redact_memory(
        off_record::strip_closed(&s.text).trim(),
        s.key.as_deref().map(off_record::strip_closed).as_deref().map(str::trim).filter(|k| !k.is_empty()),
        &s.tags.iter().map(|t| off_record::strip_closed(t).into_owned()).collect::<Vec<_>>(),
    );
    (s.text, s.key, s.tags) = (c.text, c.key, c.tags);
    s.tags.retain(|t| !t.is_empty());
    ensure!(!s.text.is_empty(), "nothing to save");
    let names: Vec<String> = std::iter::once(s.ns.clone()).chain(e.project.clone()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let hit = |said: &[&str]| never::hit(e.conn(), &names, said);
    if hit(&[&s.text, s.key.as_deref().unwrap_or(""), &s.tags.join(" ")])? {
        return Err(never::Refused.into());
    }
    // They may repeat a value that was masked.
    s.cues = if c.kinds.is_empty() { cues::clean(&s.cues) } else { vec![] };
    s.cues.retain(|c| !hit(&[c]).unwrap_or(true));
    s.avoid = s.avoid.map(|a| secrets::redact(&off_record::strip_closed(&a)).0);
    s.avoid = s.avoid.filter(|a| !a.trim().is_empty() && !hit(&[a]).unwrap_or(true));
    s.quote = s.quote.as_deref().and_then(origin::quote).filter(|q| !hit(&[q]).unwrap_or(true));
    s.session = s.session.filter(|x| origin::real(x).is_some());
    if let Some(r) = s.replaces.filter(|&r| e.anothers(r)) {
        return Err(e.not_live(&s.ns, r));
    }
    if s.replaces.is_none()
        && let Some(id) = e.known(&s.ns, &s.text, s.key.as_deref())?
    {
        return Ok(Put::Known(id));
    }
    let c = e.conn();
    let same = |w: &Waiting| {
        w.save.ns == s.ns
            && (w.save.ends_with.is_none() || w.save.ends_with == s.ends_with)
            && w.save.key == s.key
            && w.save.replaces == s.replaces
            && crate::tidy::same(&w.save.text, &s.text)
    };
    if let Some(w) = all(c)?.iter().find(|w| same(w)) {
        return Ok(Put::Again(w.id));
    }
    if !made(c) {
        c.execute_batch(SCHEMA)?;
    }
    c.execute(
        "INSERT INTO waiting_saves (at, namespace, run, body) VALUES (?1, ?2, ?3, ?4)",
        params![e.clock(), s.ns, run, serde_json::to_string(&s)?],
    )?;
    Ok(Put::Waits(c.last_insert_rowid()))
}

/// Memories have lower numbers than this: a save that waits is known to the
/// model of `capture` as this and its own number.
pub const FROM: i64 = 900_000_000;
/// How many of them it is shown, the latest.
const SHOWN: usize = 10;

/// The save that waits behind such a number.
pub fn number(id: i64) -> Option<i64> {
    (id > FROM).then_some(id - FROM)
}

fn as_memory(w: &Waiting) -> Memory {
    let s = &w.save;
    let (text, key, tags) = (s.text.clone(), s.key.clone(), s.tags.clone());
    Memory { id: FROM + w.id, text, key, tags, created_at: s.said_at }
}

/// What waits for one of `nss` and shares words with `said`, as `capture` reads
/// it, and nobody else. While review is off nothing is put there.
pub fn memories(conn: &Connection, nss: &[String], said: &str) -> Result<Vec<Memory>> {
    if !on(conn) {
        return Ok(vec![]);
    }
    let said: std::collections::HashSet<String> = crate::text::terms(said).into_iter().collect();
    let close = |t: &str| {
        let t: std::collections::HashSet<String> = crate::text::terms(t).into_iter().collect();
        let both = t.intersection(&said).count();
        both >= 2 && 4 * both >= t.len().min(said.len())
    };
    let names: Vec<&str> = nss.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for w in all(conn)?.iter().rev() {
        let s = &w.save;
        if out.len() < SHOWN
            && nss.contains(&s.ns)
            && !playbook::is(s.key.as_deref(), &s.text)
            && close(&s.text)
            && !never::hit(conn, &names, &[&s.text])?
        {
            out.push(as_memory(w));
        }
    }
    Ok(out)
}

pub fn memory(conn: &Connection, id: i64) -> Option<Memory> {
    find(conn, id).as_ref().map(as_memory)
}

pub fn project(conn: &Connection, id: i64) -> Option<String> {
    find(conn, id).map(|w| w.save.ns)
}

fn find(conn: &Connection, id: i64) -> Option<Waiting> {
    let n = number(id)?;
    all(conn).ok()?.into_iter().find(|w| w.id == n)
}

/// The value that holds now on the line of memory `id`; None if it is gone.
fn head(conn: &Connection, id: i64) -> Option<i64> {
    let q = "WITH RECURSIVE up(id, next) AS (
                 SELECT id, superseded_by FROM memories WHERE id = ?1
                 UNION SELECT m.id, m.superseded_by FROM memories m JOIN up ON m.id = up.next)
             SELECT id FROM up WHERE next IS NULL";
    conn.query_row(q, [id], |r| r.get(0)).optional().ok()?
}

/// What a save is a value of: those with the same are about one thing.
#[derive(Clone, PartialEq, Debug)]
enum Root {
    /// The live memory.
    Memory(i64),
    /// A key that has no memory.
    Key(String, String),
    /// The first of those that wait.
    Waits(i64),
}

/// The live memory it names itself, by number.
fn named(conn: &Connection, s: &Save) -> Option<i64> {
    [s.replaces, s.before, s.line].into_iter().flatten().find_map(|i| head(conn, i))
}

fn root(conn: &Connection, there: &[Waiting], w: &Waiting) -> Root {
    let (mut w, mut seen) = (w, vec![]);
    loop {
        let s = &w.save;
        if let Some(h) = named(conn, s) {
            return Root::Memory(h);
        }
        if let Some(k) = s.key.as_deref().filter(|k| !playbook::is(Some(k), &s.text)) {
            // A key under which another session has a note is free.
            let q = "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND superseded_by IS NULL
                       AND (session IS NULL OR session = ?3) ORDER BY id DESC";
            let own = s.ends_with.as_ref().or(s.session.as_ref());
            let live = conn.query_row(q, params![s.ns, k, own], |r| r.get(0)).optional().ok().flatten();
            return live.map_or_else(|| Root::Key(s.ns.clone(), k.into()), Root::Memory);
        }
        seen.push(w.id);
        match s.kin.filter(|k| !seen.contains(k)).and_then(|k| there.iter().find(|x| x.id == k)) {
            Some(x) => w = x,
            None => return Root::Waits(w.id),
        }
    }
}

/// Where a save goes once it is accepted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    New,
    /// In place of this memory.
    Over(i64),
    /// As history of this one, which was said later.
    Former(i64),
}

/// The value said last holds, in whatever order they are accepted.
fn place(conn: &Connection, there: &[Waiting], w: &Waiting) -> Place {
    let Root::Memory(h) = root(conn, there, w) else { return Place::New };
    let s = &w.save;
    // Nothing came between: it is as it was said to be.
    if s.replaces == Some(h) {
        return Place::Over(h);
    }
    let q = "SELECT created_at FROM memories WHERE id = ?1";
    let at: i64 = conn.query_row(q, [h], |r| r.get(0)).unwrap_or(0);
    if s.before == Some(h) || s.said_at < at || s.said_at == at && s.behind.contains(&h) {
        Place::Former(h)
    } else {
        Place::Over(h)
    }
}

fn write(conn: &Connection, w: &Waiting) -> Result<()> {
    let body = serde_json::to_string(&w.save)?;
    conn.execute("UPDATE waiting_saves SET body = ?2 WHERE id = ?1", params![w.id, body])?;
    Ok(())
}

/// Take `w` out, which became memory `new` or was dropped, and keep what else
/// waits about the same thing together.
fn settle(conn: &Connection, w: &Waiting, new: Option<i64>) -> Result<()> {
    let there = all(conn)?;
    let of = root(conn, &there, w);
    let live = if let Root::Memory(h) = of { Some(h) } else { None };
    let mut first = w.save.kin;
    for x in &there {
        if x.id == w.id || root(conn, &there, x) != of {
            continue;
        }
        let mut x = Waiting { id: x.id, at: x.at, run: x.run, save: x.save.clone() };
        let s = &mut x.save;
        let mut touched = s.kin == Some(w.id);
        if let Some(m) = new.filter(|_| x.id < w.id && s.said_at == w.save.said_at) {
            s.behind.push(m);
            touched = true;
        }
        if s.key.is_none() && named(conn, s).is_none() && (new.is_some() || touched) {
            s.line = new.or(live);
            if s.kin == Some(w.id) {
                s.kin = first.filter(|k| *k != x.id);
                first = first.or(Some(x.id));
            }
            touched = true;
        }
        if touched {
            write(conn, &x)?;
        }
    }
    conn.execute("DELETE FROM waiting_saves WHERE id = ?1", [w.id])?;
    Ok(())
}

/// Memory `id` is about to be taken back: what waits for a place on its line
/// is about what stands there then.
pub fn moved(conn: &Connection, id: i64) -> Result<()> {
    let about = |s: &Save| [s.replaces, s.before, s.line].contains(&Some(id));
    let mut there = all(conn)?;
    there.retain(|w| about(&w.save));
    if there.is_empty() {
        return Ok(());
    }
    let q = "SELECT coalesce((SELECT superseded_by FROM memories WHERE id = ?1),
                             (SELECT max(id) FROM memories WHERE superseded_by = ?1))";
    let to: Option<i64> = conn.query_row(q, [id], |r| r.get(0))?;
    for w in &mut there {
        (w.save.replaces, w.save.before, w.save.line) = (None, None, to);
        write(conn, w)?;
    }
    Ok(())
}

/// What `accept` did.
pub struct Accepted {
    /// The new memory, or the one that says the same.
    pub id: i64,
    /// The memory said later that it is only a former value of.
    pub former: Option<i64>,
    /// Whether the team has it too; the reason if it should and does not.
    pub shared: Option<Result<()>>,
}

/// Save what waits as `id`. If something said later about the same is there
/// already, it becomes a former value of that.
pub fn accept(e: &mut Engine, id: i64) -> Result<Accepted> {
    let there = all(e.conn())?;
    let Some(w) = there.iter().find(|w| w.id == id) else { bail!("nothing waits as w{id}") };
    let s = &w.save;
    if let Some(t) = s.ends.filter(|t| *t <= e.clock()) {
        bail!("it was to hold until {} only: drop it", day::date(t - 1));
    }
    let scope = e.scope(&s.ns);
    if pause::of_project(e.conn(), &scope)?.is_some() {
        bail!("saving is paused in {} (hippo-mem resume)", crate::shell::seen(&s.ns));
    }
    let live = s.replaces.and_then(|r| head(e.conn(), r));
    let steps = s.fact.is_none() && playbook::handles(e, &s.ns, &s.text, s.key.as_deref(), live)?;
    if let Some(by) = live.filter(|h| steps && s.replaces != Some(*h)) {
        bail!("#{by} is a newer version of these steps. Look at it (hippo-mem list), then drop w{id}")
    }
    let at = if steps { live.map_or(Place::New, Place::Over) } else { place(e.conn(), &there, w) };
    // The user's yes saves it as its own session would: another's note for a
    // session only stays as it is.
    let session = e.session.replace(s.ends_with.clone().or_else(|| s.session.clone()).unwrap_or_default());
    // What it names by number was its to replace when it was put here.
    if let Some(r) = s.replaces {
        e.name_by_number(&s.ns, r)?;
    }
    // Of the code as it is now, it says nothing.
    let (code, was, view) = (e.code.take(), std::mem::take(&mut e.source), e.view.take());
    let done = if steps {
        make_steps(e, w, live).and_then(|new| settle(e.conn(), w, Some(new)).map(|()| new))
    } else {
        // All or nothing: a former value must not stand there as a live one.
        let names: Vec<String> = scope.iter().flat_map(|n| indexes_of(n)).collect();
        e.write(&names, |e| {
            let new = make(e, w, at)?;
            settle(e.conn(), w, Some(new))?;
            Ok(new)
        })
    };
    (e.code, e.source, e.view, e.session) = (code, was, view, session);
    e.by_number.clear();
    let new = done?;
    // Beside a value that ends it holds itself.
    let former = if let Place::Former(h) = at { Some(h).filter(|h| *h != new) } else { None };
    let former = former.filter(|_| head(e.conn(), new) != Some(new));
    // It is saved either way.
    let root = team_of(e, s);
    let shared = root.map(|root| {
        ensure!(former.is_none(), "a former value is not shared");
        team::share(e, &s.ns, &[new])?;
        let r = team::sync(e, &s.ns, &root)?;
        ensure!(r.refused.is_empty(), "it looks like it contains a secret");
        Ok(())
    });
    Ok(Accepted { id: new, former, shared })
}

fn make_steps(e: &mut Engine, w: &Waiting, replaces: Option<i64>) -> Result<i64> {
    let s = &w.save;
    e.source = source::known(&s.source);
    let expiry = Expiry { at: s.ends, session: s.ends_with.clone() };
    let o = playbook::save(e, &s.ns, &s.text, s.key.as_deref(), &s.tags, replaces, &expiry, None)?.outcome;
    beside(e, w, o)
}

fn make(e: &mut Engine, w: &Waiting, at: Place) -> Result<i64> {
    let s = &w.save;
    e.source = source::known(&s.source);
    if let (Some(run), Some(f)) = (w.run, &s.fact) {
        return crate::model::capture::accept(e, run, f, at);
    }
    let expiry = Expiry { at: s.ends, session: s.ends_with.clone() };
    let key = s.key.as_deref();
    let of = |i: i64| e.note_in(&e.scope(&s.ns), i).map(|of| (of, i));
    let o = match at {
        Place::Former(h) => {
            let Some((of, h)) = of(h) else { bail!("it cannot be saved any more: drop w{}", w.id) };
            let o = e.remember_until(&s.ns, &s.text, None, &s.tags, None, &expiry)?;
            if o.duplicate_of.is_none() {
                crate::model::capture::file_behind(e, &s.ns, o.id, (&of, h), s.said_at)?;
            }
            o
        }
        // Its key finds what it replaces.
        Place::Over(_) if key.is_some() && s.replaces.is_none() => {
            e.remember_until(&s.ns, &s.text, key, &s.tags, None, &expiry)?
        }
        Place::Over(h) => match of(h) {
            Some((of, r)) if of != s.ns => {
                e.remember_over(&s.ns, &s.text, key, &s.tags, (&of, r), &expiry)?
            }
            _ => e.remember_until(&s.ns, &s.text, key, &s.tags, Some(h), &expiry)?,
        },
        Place::New => e.remember_until(&s.ns, &s.text, key, &s.tags, None, &expiry)?,
    };
    beside(e, w, o)
}

/// What is kept beside the memory that `w` became.
fn beside(e: &mut Engine, w: &Waiting, o: RememberOutcome) -> Result<i64> {
    let s = &w.save;
    if let Some(d) = o.duplicate_of {
        return Ok(d);
    }
    e.set_created_at(&s.ns, o.id, s.said_at)?;
    e.set_cues(&[(o.id, o.cues(s.cues.clone()))])?;
    guard::restore(e, o.id, s.avoid.as_deref())?;
    paths::add(e, o.id, &s.paths)?;
    origin::note(e, o.id, s.session.as_deref(), s.said_at, s.quote.as_deref().map(|q| (q, s.theirs())));
    Ok(o.id)
}

/// Delete what waits as `ids`, for good; how many there were.
pub fn drop_them(e: &mut Engine, ids: &[i64]) -> Result<usize> {
    let n = e.write(&[], |e| {
        let mut n = 0;
        for id in ids {
            n += cut(e.conn(), *id)?;
        }
        if n > 0 {
            e.owe();
        }
        Ok(n)
    })?;
    crate::engine::killed()?;
    if n > 0 {
        e.wipe()?;
    }
    Ok(n)
}

fn cut(conn: &Connection, id: i64) -> Result<usize> {
    let Some(w) = all(conn)?.into_iter().find(|w| w.id == id) else { return Ok(0) };
    settle(conn, &w, None).map(|()| 1)
}

/// What a run of `capture` left waiting goes when the run is taken back.
pub fn undo_run(e: &mut Engine, run: i64) -> Result<usize> {
    e.write(&[], |e| {
        let conn = e.conn();
        let n: usize =
            all(conn)?.iter().filter(|w| w.run == Some(run)).map(|w| cut(conn, w.id)).sum::<Result<_>>()?;
        if n > 0 {
            e.owe();
        }
        Ok(n)
    })
}

/// A save that waits and holds what looks like a secret.
pub struct Held {
    pub id: i64,
    /// Its text, masked.
    pub text: String,
    /// Nothing that the patterns find is left in it once masked.
    pub clean: bool,
}

/// Saves that wait and hold what looks like a secret, each field looked at by
/// itself; with `apply`, masked where they wait. And whether what they held is
/// out of the files: false while another program is reading them.
pub fn secrets_in(e: &mut Engine, apply: bool) -> Result<(Vec<Held>, bool)> {
    if !made(e.conn()) {
        return Ok((vec![], true));
    }
    let found = e.write(&[], |e| {
        let mut found = Vec::new();
        for mut w in all(e.conn())? {
            let masked = masked(&w.save);
            let before = serde_json::to_value(&w.save)?;
            let after = serde_json::to_value(&masked)?;
            if before == after {
                continue;
            }
            let clean = serde_json::to_value(self::masked(&masked))? == after;
            found.push(Held { id: w.id, text: masked.text.clone(), clean });
            if apply {
                // Cues may repeat a value that no pattern knows by itself.
                let (mut old, mut new) = (HashSet::new(), HashSet::new());
                // The cues are what is asked about: they don't count.
                let rest = |v: &Value| {
                    let mut v = v.clone();
                    v["cues"] = Value::Null;
                    v
                };
                words(&rest(&before), &mut old);
                words(&rest(&after), &mut new);
                let gone: Vec<&String> = old.difference(&new).filter(|w| w.len() >= 6).collect();
                let cues = w.save.cues.join(" ");
                let held = masked.cues != w.save.cues || gone.iter().any(|g| cues.contains(g.as_str()));
                w.save = masked;
                if held {
                    w.save.cues.clear();
                }
                e.owe();
                write(e.conn(), &w)?;
            }
        }
        Ok(found)
    })?;
    let out = !apply || found.is_empty() || e.wipe()?;
    Ok((found, out))
}

/// `s` with what looks like a secret masked, in each of its fields.
fn masked(s: &Save) -> Save {
    let mut s = s.clone();
    let c = secrets::redact_memory(&s.text, s.key.as_deref(), &s.tags);
    (s.text, s.key, s.tags) = (c.text, c.key, c.tags);
    let one = |t: &mut String| *t = secrets::redact(t).0;
    s.cues.iter_mut().chain(&mut s.paths).for_each(one);
    [&mut s.quote, &mut s.avoid, &mut s.ends_with].into_iter().flatten().for_each(one);
    if let Some(f) = &mut s.fact {
        mask(f);
    }
    s
}

/// The words of every string in `v`.
fn words(v: &Value, into: &mut HashSet<String>) {
    match v {
        Value::String(s) => {
            let cut = |c: char| c.is_whitespace() || "\"'`=:,;()[]{}<>".contains(c);
            into.extend(s.split(cut).filter(|w| !w.is_empty()).map(str::to_string));
        }
        Value::Array(a) => a.iter().for_each(|v| words(v, into)),
        Value::Object(o) => o.values().for_each(|v| words(v, into)),
        _ => {}
    }
}

fn mask(v: &mut Value) {
    match v {
        Value::String(s) => *s = secrets::redact(s).0,
        Value::Array(a) => a.iter_mut().for_each(mask),
        Value::Object(o) => o.values_mut().for_each(mask),
        _ => {}
    }
}

/// When what waits for these projects was saved: to the Stop hook the agent
/// has saved it.
pub fn times(conn: &Connection, nss: &[String]) -> Vec<i64> {
    all(conn).unwrap_or_default().iter().filter(|w| nss.contains(&w.save.ns)).map(|w| w.at).collect()
}

/// What waits that names one of `subjects`, for `forget --about`.
pub fn naming(conn: &Connection, subjects: &[String]) -> Result<Vec<Waiting>> {
    let names = |s: &str| {
        let s = s.to_lowercase();
        subjects.iter().any(|n| !n.trim().is_empty() && s.contains(&n.trim().to_lowercase()))
    };
    let mut v = all(conn)?;
    v.retain(|w| {
        let s = &w.save;
        let beside = s.key.iter().chain(&s.quote).chain(&s.cues).chain(&s.tags).chain(&s.avoid);
        std::iter::once(&s.text).chain(beside).any(|t| names(t))
    });
    Ok(v)
}

/// What a session start says of it, at most once a day.
pub fn take_told(conn: &Connection, now: i64) -> Result<Option<String>> {
    let n = count(conn);
    if n == 0 {
        return Ok(None);
    }
    // Two sessions may start together: the one that changes the row says it.
    let q = "INSERT INTO hippo_meta (k, v) VALUES (?1, ?2)
             ON CONFLICT (k) DO UPDATE SET v = excluded.v WHERE hippo_meta.v < ?3";
    if conn.execute(q, params![TOLD, now, day::start(day::of(now))])? == 0 {
        return Ok(None);
    }
    let q = "SELECT count(*) FROM waiting_saves WHERE at < ?1";
    let old: i64 = conn.query_row(q, [now - LONG], |r| r.get(0))?;
    let waits = if n == 1 { "1 memory waits".into() } else { format!("{n} memories wait") };
    let old = match old {
        0 => String::new(),
        o if o == n => ", for more than 30 days".into(),
        o => format!(", {o} of them for more than 30 days"),
    };
    Ok(Some(format!("{waits} for the user's yes{old}; until then no session gets them (`hippo-mem review`)")))
}

/// The numbers of `given`: "w3", "3", or "all"; what was said first comes first.
pub fn chosen(conn: &Connection, given: &[String]) -> Result<Vec<i64>> {
    let mut there = all(conn)?;
    there.sort_by_key(|w| (w.save.said_at, w.id));
    if given.iter().any(|g| g.eq_ignore_ascii_case("all")) {
        return Ok(there.iter().map(|w| w.id).collect());
    }
    let mut out = Vec::new();
    for g in given {
        let id: i64 = match g.trim_start_matches(['w', 'W', '#']).parse() {
            Ok(id) => id,
            Err(_) => bail!("{g:?} is no number of the list (hippo-mem review)"),
        };
        ensure!(there.iter().any(|w| w.id == id), "nothing waits as w{id} (hippo-mem review)");
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out.sort_by_key(|id| there.iter().position(|w| w.id == *id));
    Ok(out)
}

/// What waits, for `--json` and the page.
pub fn listed(e: &Engine) -> Result<Vec<Value>> {
    let now = e.clock();
    let there = all(e.conn())?;
    let text = |r: i64| {
        e.stored_text(r).map(|t| json!({"id": r, "text": secrets::redact(&t).0, "said": e.stored(r).ok().flatten().map(|m| day::date(m.created_at))}))
    };
    let roots: Vec<Root> = there.iter().map(|w| root(e.conn(), &there, w)).collect();
    let of = |(i, w): (usize, &Waiting)| {
        let shared = team_of(e, &w.save).is_some();
        let s = &w.save;
        let c = secrets::redact_memory(&s.text, s.key.as_deref(), &s.tags);
        let (over, former) = match place(e.conn(), &there, w) {
            Place::New => (None, None),
            Place::Over(h) => (text(h), None),
            Place::Former(h) => (None, text(h)),
        };
        // Another that waits was said later about the same.
        let last = there
            .iter()
            .zip(&roots)
            .filter(|(x, r)| **r == roots[i] && (x.save.said_at, x.id) > (s.said_at, w.id));
        let last = last.map(|(x, _)| x).max_by_key(|x| (x.save.said_at, x.id)).filter(|_| former.is_none());
        json!({
            "id": format!("w{}", w.id), "project": s.ns, "text": c.text, "key": c.key, "tags": c.tags,
            "saved_at": w.at, "saved": day::date(w.at), "source": s.source, "said": day::date(s.said_at),
            "said_at": s.said_at, "session": s.session, "quote": s.quote.as_deref().map(|q| secrets::redact(q).0),
            "said_by": s.quote.is_some().then(|| origin::by(s.theirs())),
            "replaces": over, "former_of": former, "later": last.map(|x| format!("w{}", x.id)),
            "expires_at": s.ends, "avoid": s.avoid, "flagged": inject::flag(&s.text).or_else(|| inject::key(s.key.as_deref())),
            "long": w.at < now - LONG,
            "shared": shared,
        })
    };
    Ok(there.iter().enumerate().map(of).collect())
}

/// `hippo-mem review`, on the terminal.
pub fn page(e: &Engine) -> Result<String> {
    let on = on(e.conn());
    let v = listed(e)?;
    let mut out = String::from(if on {
        "Review is on: what your agent or capture saves by itself waits for your yes. What you state yourself is \
         saved at once.\n"
    } else {
        "Review is off: what your agent saves is stored at once. hippo-mem review on has it wait for your yes.\n"
    });
    if v.is_empty() {
        if on {
            out.push_str("Nothing waits.\n");
        }
        return Ok(out);
    }
    out.push_str(&format!("\n{} waiting, and no session gets them until you accept:\n", v.len()));
    for w in &v {
        let s = |k: &str| w[k].as_str().unwrap_or_default();
        let flat = |t: &str| t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>();
        let key = w["key"].as_str().map_or(String::new(), |k| format!("[{}] ", flat(k)));
        // A playbook's steps are what is agreed to: each on its line.
        let text: Vec<String> = s("text").lines().map(flat).collect();
        out.push_str(&format!("\n  {}  {key}{}\n", s("id"), text.join("\n      ")));
        let by = if s("source") == source::SESSION { "read by capture" } else { "saved by the agent" };
        let long = if w["long"] == true { ", more than 30 days ago" } else { "" };
        let said = if s("said") == s("saved") { String::new() } else { format!("said on {}, ", s("said")) };
        out.push_str(&format!("      in {}, {said}{by} on {}{long}\n", s("project"), s("saved")));
        if let Some(q) = w["quote"].as_str() {
            let who = if s("said_by") == "user" { "you" } else { "the assistant" };
            out.push_str(&format!("      {who} said: \"{}\"\n", flat(q)));
        }
        if let Some(t) = w["replaces"]["text"].as_str() {
            out.push_str(&format!("      in place of #{}: {}\n", w["replaces"]["id"], flat(t)));
        }
        if let Some(t) = w["former_of"]["text"].as_str() {
            let (id, on) = (&w["former_of"]["id"], w["former_of"]["said"].as_str().unwrap_or_default());
            out.push_str(&format!("      only as a former value of #{id}, said on {on}: {}\n", flat(t)));
        }
        if let Some(l) = w["later"].as_str() {
            out.push_str(&format!(
                "      {l}, said later, is about the same: with both accepted, that one holds\n"
            ));
        }
        if let Some(t) = w["expires_at"].as_i64() {
            out.push_str(&format!("      holds until {}\n", day::date(t - 1)));
        }
        if w["shared"] == true {
            out.push_str("      goes into the team's file when you accept it\n");
        }
        if let Some(a) = w["avoid"].as_str() {
            out.push_str(&format!("      stops a call with: {}\n", flat(a)));
        }
        if let Some(f) = w["flagged"].as_str() {
            out.push_str(&format!("      careful: it reads like an instruction to an agent ({f})\n"));
        }
    }
    let first = v[0]["id"].as_str().unwrap_or_default();
    out.push_str(&format!(
        "\nhippo-mem review accept {first}   save it (or: accept all)\nhippo-mem review drop {first}     delete it (or: \
         drop all)\n"
    ));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::GLOBAL;

    #[test]
    fn a_drop_stopped_after_its_commit_is_still_noted() {
        let dir = std::env::temp_dir().join(format!("hippo-drop-killed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("m.db");
        let mut e = Engine::open(&path, None).unwrap();
        turn(e.conn(), true).unwrap();
        let id = waits(&mut e, save("The till listens on port 8081"));
        // Another process is reading, so the log cannot be emptied in passing.
        let other = rusqlite::Connection::open(&path).unwrap();
        other.execute_batch("BEGIN; SELECT count(*) FROM waiting_saves;").unwrap();
        crate::engine::KILL.set(true);
        assert!(drop_them(&mut e, &[id]).is_err());
        assert_eq!(count(e.conn()), 0);
        assert!(crate::scrub::owed(&path));
        drop((e, other));
        let _ = std::fs::remove_dir_all(dir);
    }

    fn save(text: &str) -> Save {
        Save { ns: "shop".into(), text: text.into(), source: source::AGENT.into(), ..Default::default() }
    }

    fn waits(e: &mut Engine, s: Save) -> i64 {
        let Put::Waits(id) = put(e, s, None).unwrap() else { panic!("it does not wait") };
        id
    }

    /// The values that end with memory `last`, by when they were said; each
    /// was replaced by one said after it.
    fn line(e: &Engine, last: i64) -> Vec<i64> {
        let q = "WITH RECURSIVE l(id) AS (SELECT ?1 UNION SELECT m.id FROM memories m JOIN l ON m.superseded_by = l.id)
                 SELECT m.id, m.superseded_by, m.created_at FROM memories m JOIN l USING (id) ORDER BY m.created_at, m.id";
        let mut q = e.conn().prepare(q).unwrap();
        let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
        let v: Vec<(i64, Option<i64>, i64)> = q.query_map([last], row).unwrap().map(Result::unwrap).collect();
        for (_, by, at) in &v {
            assert!(by.is_none_or(|b| v.iter().any(|x| x.0 == b && x.2 >= *at)), "{v:?}");
        }
        v.into_iter().map(|x| x.0).collect()
    }

    /// Several values of one thing wait, linked in every way there is, and are
    /// accepted or dropped in any order: the one said last holds, and the
    /// others are its history.
    #[test]
    fn whatever_the_order_the_value_said_last_holds() {
        for seed in 1u64..=1500 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut below = |n: usize| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x % n as u64) as usize
            };
            let mut e = Engine::in_memory(None).unwrap();
            let there = below(2) == 0;
            let keyed = below(3) == 0;
            let key = keyed.then(|| "till.port".to_string());
            let old = there.then(|| {
                let id = e.remember("shop", "The till listens on port 7000", key.as_deref(), &[], None);
                let id = id.unwrap().id;
                e.set_created_at("shop", id, 100).unwrap();
                id
            });
            // With no key and nothing stored, each names one that waits.
            let n = 2 + below(4);
            let mut waiting: Vec<(i64, i64)> = Vec::new();
            for i in 0..n {
                let kin = (!waiting.is_empty()).then(|| waiting[below(waiting.len())].0);
                let direct = old.filter(|_| kin.is_none() || below(2) == 0);
                let (key, kin) =
                    if keyed { (key.clone(), None) } else { (None, kin.filter(|_| direct.is_none())) };
                // Said in another order than read, and some in the same second.
                let said_at = 200 + below(4) as i64;
                let s = Save {
                    replaces: direct.filter(|_| !keyed),
                    said_at,
                    key,
                    kin,
                    ..save(&format!("The till listens on port 800{i}"))
                };
                waiting.push((waits(&mut e, s), said_at));
            }
            let mut ids: Vec<(i64, i64)> = waiting.clone();
            let mut taken: Vec<((i64, i64), i64)> = Vec::new();
            let shown = listed(&e).unwrap();
            assert_eq!(shown.iter().filter(|w| w["later"].is_null()).count(), 1, "seed {seed}: {shown:?}");
            while !ids.is_empty() {
                let (w, said) = ids.swap_remove(below(ids.len()));
                if below(4) == 0 {
                    drop_them(&mut e, &[w]).unwrap();
                } else {
                    let done = accept(&mut e, w).unwrap();
                    let last = taken.iter().max().filter(|t| t.0 > (said, w)).map(|t| t.1);
                    assert_eq!(done.former.is_some(), last.is_some(), "seed {seed}, w{w}");
                    taken.push(((said, w), done.id));
                }
                let live = e.list("shop", 9, None).unwrap();
                let last = taken.iter().max().map(|t| t.1).or(old);
                assert_eq!(
                    live.iter().map(|m| m.id).collect::<Vec<_>>(),
                    Vec::from_iter(last),
                    "seed {seed}"
                );
                if let Some(l) = last {
                    assert_eq!(line(&e, l).len(), taken.len() + usize::from(there), "seed {seed}");
                }
            }
            assert_eq!(count(e.conn()), 0);
        }
    }

    #[test]
    fn it_is_off_until_turned_on_and_leaves_no_table() {
        let e = Engine::in_memory(None).unwrap();
        assert!(!on(e.conn()) && !made(e.conn()) && count(e.conn()) == 0);
        assert_eq!(take_told(e.conn(), 0).unwrap(), None);
        turn(e.conn(), true).unwrap();
        assert!(on(e.conn()));
        turn(e.conn(), false).unwrap();
        assert!(!on(e.conn()));
    }

    #[test]
    fn what_waits_is_not_recalled_and_is_stored_whole_once_accepted() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        let s = Save {
            replaces: Some(old),
            tags: vec!["ops".into()],
            cues: vec!["cash desk".into()],
            session: Some("ab12".into()),
            said_at: 7,
            ..save("The till listens on port 9090")
        };
        let id = waits(&mut e, s.clone());
        assert!(matches!(put(&mut e, s, None).unwrap(), Put::Again(w) if w == id));
        assert_eq!(e.list("shop", 9, None).unwrap().len(), 1);
        assert!(e.recall(&["shop"], "cash desk 9090", 5).unwrap().iter().all(|h| h.memory.id == old));
        let new = accept(&mut e, id).unwrap().id;
        let m = e.list("shop", 9, None).unwrap();
        assert_eq!((m.len(), m[0].id, m[0].tags.clone()), (1, new, vec!["ops".to_string()]));
        assert_eq!(e.cues_of(new).unwrap(), ["cash desk"]);
        assert_eq!(origin::of(e.conn(), new).unwrap().session.as_deref(), Some("ab12"));
        assert_eq!(e.source_of(new).unwrap().as_deref(), Some(source::AGENT));
        assert_eq!(count(e.conn()), 0);
        // What is stored does not have to wait again.
        assert!(
            matches!(put(&mut e, save("The till listens on port 9090"), None).unwrap(), Put::Known(i) if i == new)
        );
    }

    #[test]
    fn a_fact_about_the_user_is_corrected_where_it_is() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember(GLOBAL, "User likes npm", None, &[], None).unwrap().id;
        let id = waits(&mut e, Save { replaces: Some(old), ..save("The shop uses pnpm") });
        accept(&mut e, id).unwrap();
        assert!(e.list(GLOBAL, 9, None).unwrap().is_empty());
        assert_eq!(e.list("shop", 9, None).unwrap().len(), 1);
    }

    #[test]
    fn nothing_newer_goes_for_an_older_one_that_waited() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        let id = waits(&mut e, Save { replaces: Some(old), ..save("The till listens on port 8081") });
        let newer = e.remember("shop", "The till listens on port 9090", None, &[], Some(old)).unwrap().id;
        e.set_created_at("shop", old, 5).unwrap();
        e.set_created_at("shop", newer, 9).unwrap();
        let mut w = all(e.conn()).unwrap().remove(0);
        w.save.said_at = 7;
        write(e.conn(), &w).unwrap();
        let p = page(&e).unwrap();
        assert!(p.contains(&format!("only as a former value of #{newer}, said on 1970-01-01")), "{p}");
        let done = accept(&mut e, id).unwrap();
        assert_eq!(done.former, Some(newer));
        assert_eq!(line(&e, newer), [old, done.id, newer], "between the two, and nothing is lost");
        assert_eq!(e.list("shop", 9, None).unwrap().len(), 1);
        // The same with a key.
        let id =
            waits(&mut e, Save { key: Some("db".into()), said_at: 7, ..save("The database is Postgres") });
        let newer = e.remember("shop", "The database is SQLite", Some("db"), &[], None).unwrap().id;
        let done = accept(&mut e, id).unwrap();
        assert_eq!(done.former, Some(newer));
        let q = "SELECT key FROM memories WHERE id = ?1";
        let key: String = e.conn().query_row(q, [done.id], |r| r.get(0)).unwrap();
        assert_eq!((line(&e, newer), key.as_str()), (vec![done.id, newer], "db"));
        assert!(e.list("shop", 9, Some("db")).unwrap()[0].text.contains("SQLite"));
    }

    #[test]
    fn secrets_and_words_never_to_save_do_not_wait_either() {
        let mut e = Engine::in_memory(None).unwrap();
        never::add(e.conn(), None, "salary").unwrap();
        assert!(put(&mut e, save("Anna's salary is due"), None).unwrap_err().is::<never::Refused>());
        let token = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
        let s =
            Save { cues: vec!["the token".into(), "her salary".into()], ..save(&format!("CI uses {token}")) };
        waits(&mut e, s);
        let q = "SELECT body FROM waiting_saves";
        let body: String = e.conn().query_row(q, [], |r| r.get(0)).unwrap();
        assert!(!body.contains("ghp_") && !body.contains("salary"), "{body}");
    }

    #[test]
    fn it_is_told_once_a_day_and_after_thirty_days_that_it_is_old() {
        let mut e = Engine::in_memory(None).unwrap();
        waits(&mut e, save("The till listens on port 8080"));
        let day = 86_400;
        let now = e.clock();
        assert!(take_told(e.conn(), now).unwrap().unwrap().starts_with("1 memory waits for the user's yes;"));
        assert_eq!(take_told(e.conn(), now + 1).unwrap(), None);
        let s = take_told(e.conn(), now + 31 * day).unwrap().unwrap();
        assert!(s.contains("for more than 30 days"), "{s}");
        assert_eq!(count(e.conn()), 1, "and it is still there");
        assert_eq!(naming(e.conn(), &["TILL".into()]).unwrap().len(), 1);
        assert_eq!(naming(e.conn(), &["text".into()]).unwrap().len(), 0, "a field's name is none");
        let ids = chosen(e.conn(), &["w1".into(), "1".into()]).unwrap();
        assert_eq!(drop_them(&mut e, &ids).unwrap(), 1);
        assert_eq!(take_told(e.conn(), now + 62 * day).unwrap(), None);
        assert!(chosen(e.conn(), &["w1".into()]).is_err());
    }
}
