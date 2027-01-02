//! What an import brings that the user has replaced since: a notes file nobody
//! corrected, or a backup from before. Saved again it would stand beside what
//! took its place, and be the newer of the two.

use crate::secrets;
use crate::tidy::plain;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

/// A memory that was replaced, what holds in its place now, and when it came to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Old {
    pub id: i64,
    pub now: i64,
    at: i64,
    /// What holds now is from an import: a file said so, and may say otherwise again.
    filed: bool,
}

/// The replaced memories of each namespace asked for, by their text.
#[derive(Default)]
pub struct Outdated(HashMap<String, HashMap<String, Old>>);

impl Outdated {
    /// The memory of `ns` that said `text` and was replaced. With `from`, when a
    /// backup's memory was saved: one saved later than that is no old one. Without, it
    /// is a note in a file, and only what the user replaced is held against it.
    pub fn find(&mut self, c: &Connection, ns: &str, text: &str, from: Option<i64>) -> Result<Option<Old>> {
        if !self.0.contains_key(ns) {
            self.0.insert(ns.to_string(), read(c, ns)?);
        }
        let text = secrets::redact_memory(text.trim(), None, &[]).text;
        Ok(self.0[ns].get(&plain(&text)).filter(|o| from.map_or(!o.filed, |t| t <= o.at)).copied())
    }
}

fn read(c: &Connection, ns: &str) -> Result<HashMap<String, Old>> {
    let q = "SELECT id, text, superseded_by, created_at, expires_at IS NULL, source IS ?2
             FROM memories WHERE namespace = ?1";
    let mut rows: HashMap<i64, (String, Option<i64>, i64, bool, bool)> = HashMap::new();
    let mut s = c.prepare(q)?;
    let mut all = s.query([ns, crate::engine::source::IMPORT])?;
    while let Some(r) = all.next()? {
        rows.insert(r.get(0)?, (plain(&r.get::<_, String>(1)?), r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?));
    }
    let mut out: HashMap<String, Old> = HashMap::new();
    for (&id, (text, by, ..)) in &rows {
        let Some(at) = by.and_then(|b| rows.get(&b)).map(|n| n.2) else { continue };
        // To what holds now. Nothing may: it was forgotten, or is only for a while.
        let (mut now, mut steps) = (id, 0);
        while let Some(next) = rows.get(&now).and_then(|r| r.1).filter(|_| steps <= rows.len()) {
            (now, steps) = (next, steps + 1);
        }
        let holds = rows.get(&now).is_some_and(|r| r.1.is_none() && r.3);
        // The last time counts, of one that was replaced, said again and replaced.
        if holds && out.get(text).is_none_or(|o| (o.at, o.id) < (at, id)) {
            out.insert(text.clone(), Old { id, now, at, filed: rows[&now].4 });
        }
    }
    for (text, ..) in rows.values().filter(|r| r.1.is_none()) {
        out.remove(text);
    }
    Ok(out)
}
