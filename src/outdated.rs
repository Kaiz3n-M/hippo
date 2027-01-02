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

/// Memories by their text: under which key, and what became of it. None: it holds.
type Said = HashMap<String, Vec<(Option<String>, Option<Old>)>>;

/// The memories of each namespace asked for.
#[derive(Default)]
pub struct Outdated(HashMap<String, Said>);

impl Outdated {
    /// The memory of `ns` that said `text` and was replaced. Under another key the
    /// same words are another memory. With `from`, when a backup's memory was saved:
    /// one saved later than that is no old one. Without, it is a note in a file, and
    /// only what the user replaced is held against it.
    pub fn find(
        &mut self,
        c: &Connection,
        ns: &str,
        text: &str,
        key: Option<&str>,
        from: Option<i64>,
    ) -> Result<Option<Old>> {
        if !self.0.contains_key(ns) {
            self.0.insert(ns.to_string(), read(c, ns)?);
        }
        let text = secrets::redact_memory(text.trim(), None, &[]).text;
        let key = key.map(crate::limits::key);
        let same = |k: &Option<String>| match (k, &key) {
            (Some(a), Some(b)) => crate::limits::key(a) == *b,
            _ => true,
        };
        let all = self.0[ns].get(&plain(&text)).into_iter().flatten().filter(|x| same(&x.0));
        // The last time counts, of one that was replaced, said again and replaced.
        let mut last: Option<Old> = None;
        for (_, old) in all {
            let Some(o) = *old else { return Ok(None) };
            if last.is_none_or(|l| (l.at, l.id) < (o.at, o.id)) {
                last = Some(o);
            }
        }
        Ok(last.filter(|o| from.map_or(!o.filed, |t| t <= o.at)))
    }
}

struct Row {
    text: String,
    key: Option<String>,
    by: Option<i64>,
    at: i64,
    /// For good, not until a day.
    lasts: bool,
    filed: bool,
}

fn read(c: &Connection, ns: &str) -> Result<Said> {
    let q = "SELECT id, text, key, superseded_by, created_at, expires_at IS NULL, source IS ?2
             FROM memories WHERE namespace = ?1";
    let mut rows: HashMap<i64, Row> = HashMap::new();
    let mut s = c.prepare(q)?;
    let mut all = s.query([ns, crate::engine::source::IMPORT])?;
    while let Some(r) = all.next()? {
        let text = plain(&r.get::<_, String>(1)?);
        let row =
            Row { text, key: r.get(2)?, by: r.get(3)?, at: r.get(4)?, lasts: r.get(5)?, filed: r.get(6)? };
        rows.insert(r.get(0)?, row);
    }
    let mut out = Said::new();
    for (&id, row) in &rows {
        let old = match row.by {
            None => None,
            Some(by) => {
                let Some(at) = rows.get(&by).map(|n| n.at) else { continue };
                // To what holds now. Nothing may: it was forgotten, or is only for a while.
                let (mut now, mut steps) = (id, 0);
                while let Some(next) = rows.get(&now).and_then(|r| r.by).filter(|_| steps <= rows.len()) {
                    (now, steps) = (next, steps + 1);
                }
                match rows.get(&now) {
                    Some(r) if r.by.is_none() && r.lasts => Some(Old { id, now, at, filed: r.filed }),
                    _ => continue,
                }
            }
        };
        out.entry(row.text.clone()).or_default().push((row.key.clone(), old));
    }
    Ok(out)
}
