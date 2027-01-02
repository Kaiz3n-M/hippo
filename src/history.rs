//! The line of values a fact had (`hippo-mem history`), and what was held as true
//! at the end of a past day (`--as-of`).
//!
//! Both read only rows that are in the database: a forgotten memory is
//! deleted with everything it replaced, so it cannot come back here.
//!
//! When a memory was replaced is taken from the note hippo made then
//! (`last`), and where that is gone, from when the replacement was saved.
//! These are the times hippo learnt things, not when they became true.

use crate::engine::{Engine, Memory, source};
use crate::{day, mcp, paths, secrets, text, tidy};
use anyhow::{Context, Result};
use rusqlite::params;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// A stored row, live or not.
#[derive(Clone)]
pub struct Row {
    pub memory: Memory,
    pub ns: String,
    pub by: Option<i64>,
    pub expires_at: Option<i64>,
    pub session: Option<String>,
    pub source: Option<String>,
}

/// How a replaced row went.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Replaced {
    pub by: i64,
    /// None when nothing says when (a tidy merge, or an older note kept).
    pub at: Option<i64>,
    pub tidied: bool,
}

pub struct Store {
    pub rows: HashMap<i64, Row>,
    noted: HashMap<i64, i64>,
    /// When hippo read it in an old session (`capture past`): its date is the
    /// day it was said.
    learnt: HashMap<i64, i64>,
}

impl Store {
    pub fn read(e: &Engine) -> Result<Store> {
        let mut q = e.conn().prepare(
            "SELECT id, text, key, tags, created_at, namespace, superseded_by, expires_at, session, source
             FROM memories",
        )?;
        let rows = q
            .query_map([], |r| {
                let tags: String = r.get(3)?;
                let memory = Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags: tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect(),
                    created_at: r.get(4)?,
                };
                Ok((
                    memory.id,
                    Row {
                        memory,
                        ns: r.get(5)?,
                        by: r.get(6)?,
                        expires_at: r.get(7)?,
                        session: r.get(8)?,
                        source: r.get(9)?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        // Only there once `last` has made its tables.
        let mut noted = HashMap::new();
        if let Ok(mut q) = e.conn().prepare("SELECT id, at FROM receipt_changes WHERE what = 'replaced'") {
            for r in q.query_map([], |r| Ok((r.get(0)?, r.get::<_, f64>(1)?)))? {
                let (id, at): (i64, f64) = r?;
                noted.insert(id, at as i64);
            }
        }
        let mut learnt = HashMap::new();
        if let Ok(mut q) = e.conn().prepare(
            "SELECT memory_id, at FROM capture_saved JOIN capture_past_runs USING (run) JOIN capture_runs ON id = run",
        ) {
            for r in q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? {
                let (id, at): (i64, i64) = r?;
                learnt.insert(id, at);
            }
        }
        Ok(Store { rows, noted, learnt })
    }

    pub fn replaced(&self, row: &Row) -> Option<Replaced> {
        let by = row.by?;
        let next = self.rows.get(&by);
        let tidied = row.memory.tags.iter().any(|t| t == tidy::TAG);
        let at = self.noted.get(&row.memory.id).copied().or_else(|| {
            let t = next?.memory.created_at;
            (!tidied && t >= row.memory.created_at).then_some(t)
        });
        Some(Replaced { by, at, tidied })
    }

    /// The last of the chain of replacements `id` is on.
    pub fn head(&self, id: i64) -> i64 {
        let mut at = id;
        let mut seen = BTreeSet::new();
        while seen.insert(at) {
            match self.rows.get(&at).and_then(|r| r.by).filter(|b| self.rows.contains_key(b)) {
                Some(next) => at = next,
                None => break,
            }
        }
        at
    }

    /// Where a row stands in its line: by its time, but never after what
    /// replaced it. A note accepted in `hippo-mem review` keeps the time it
    /// was suggested, and what it replaces may have been saved since.
    fn place(&self, row: &Row) -> (i64, Reverse<usize>, i64) {
        let (mut at, mut steps, mut r) = (row.memory.created_at, 0, row);
        while let Some(next) = r.by.and_then(|b| self.rows.get(&b)).filter(|_| steps < self.rows.len()) {
            at = at.min(next.memory.created_at);
            steps += 1;
            r = next;
        }
        (at, Reverse(steps), row.memory.id)
    }

    /// Every value on the line of each of `ids`, oldest first; one line for
    /// each last value.
    pub fn lines(&self, ids: &[i64]) -> Vec<Vec<&Row>> {
        let mut lines: BTreeMap<i64, Vec<&Row>> = ids.iter().map(|&i| (self.head(i), vec![])).collect();
        for r in self.rows.values() {
            if let Some(line) = lines.get_mut(&self.head(r.memory.id)) {
                line.push(r);
            }
        }
        lines.retain(|_, l| !l.is_empty());
        lines.values_mut().for_each(|l| l.sort_by_cached_key(|r| self.place(r)));
        lines.into_values().collect()
    }

    /// Whether hippo held `row` as true when `end` came (the first second
    /// after the day asked about).
    pub fn held(&self, row: &Row, end: i64) -> bool {
        let since = self.learnt.get(&row.memory.id).copied().unwrap_or(row.memory.created_at);
        let replaced = self.replaced(row).is_some_and(|r| {
            let at = self.learnt.get(&r.by).copied().or(r.at).unwrap_or_else(|| {
                let next = self.rows.get(&r.by).map_or(0, |n| n.memory.created_at);
                next.max(row.memory.created_at)
            });
            at < end
        });
        // A session's memories are not held past it.
        row.session.is_none() && since < end && !replaced && row.expires_at.is_none_or(|t| t >= end)
    }
}

/// The names a command looks through: the project's and global.
fn scope(e: &Engine, ns: &str) -> Vec<String> {
    e.scope(ns)
}

/// The rows here that have all the words of `what` in one value.
fn said<'a>(e: &Engine, store: &'a Store, ns: &str, what: &str) -> Result<Vec<&'a Row>> {
    let names = scope(e, ns);
    let apart = e.kept_apart()?;
    let asked = text::terms(what);
    let said = |r: &Row| {
        let have: BTreeSet<String> =
            text::terms(&format!("{} {}", r.memory.key.as_deref().unwrap_or(""), r.memory.text))
                .into_iter()
                .collect();
        !asked.is_empty() && asked.iter().all(|w| have.contains(w))
    };
    Ok(store
        .rows
        .values()
        .filter(|r| names.contains(&r.ns) && !apart.contains(&r.memory.id) && !e.hides_session(&r.session))
        .filter(|r| said(r))
        .collect())
}

/// The lines that words match, where they match more than one: those with
/// earlier values first. None for a number or a key, which name what they name.
pub fn several<'a>(e: &Engine, store: &'a Store, ns: &str, what: &str) -> Result<Vec<Vec<&'a Row>>> {
    let what = what.trim();
    let names = scope(e, ns);
    let keyed = |r: &Row| names.contains(&r.ns) && r.memory.key.as_deref() == Some(what);
    if what.trim_start_matches('#').parse::<i64>().is_ok() || store.rows.values().any(keyed) {
        return Ok(vec![]);
    }
    let ids: Vec<i64> = said(e, store, ns, what)?.iter().map(|r| r.memory.id).collect();
    let mut lines = store.lines(&ids);
    if lines.len() < 2 {
        return Ok(vec![]);
    }
    lines.sort_by_key(|l| {
        let head = store.head(l[0].memory.id);
        (l.len() == 1, std::cmp::Reverse(head))
    });
    Ok(lines)
}

/// Of `several`, how many are named.
const NAMED: usize = 10;

/// `several` in short lines, each with the command that shows it.
fn list(store: &Store, lines: &[Vec<&Row>], what: &str) -> String {
    let mut out = format!(
        "{} memories match \"{}\". To see the values of one:\n",
        lines.len(),
        crate::shell::seen(what)
    );
    for line in lines.iter().take(NAMED) {
        let id = store.head(line[0].memory.id);
        let (said, key, _) = clean(&store.rows[&id].memory);
        let key = key.map_or(String::new(), |k| format!("[{k}] "));
        let earlier = match line.len() - 1 {
            0 => String::new(),
            1 => " (1 earlier value)".into(),
            n => format!(" ({n} earlier values)"),
        };
        out.push_str(&format!("  hippo-mem history {id}    {key}{}{earlier}\n", mcp::brief_text(&said)));
    }
    if lines.len() > NAMED {
        out.push_str(&format!("  and {} more: give more words\n", lines.len() - NAMED));
    }
    out
}

/// The memories `what` names: a number, a key, or words.
pub fn find(e: &mut Engine, store: &Store, ns: &str, what: &str) -> Result<Vec<i64>> {
    let what = what.trim();
    if let Ok(id) = what.trim_start_matches('#').parse::<i64>() {
        return Ok(store.rows.contains_key(&id).then_some(id).into_iter().collect());
    }
    let names = scope(e, ns);
    let apart = e.kept_apart()?;
    let here =
        |r: &&Row| names.contains(&r.ns) && !apart.contains(&r.memory.id) && !e.hides_session(&r.session);
    let keyed: Vec<i64> = store
        .rows
        .values()
        .filter(here)
        .filter(|r| r.memory.key.as_deref() == Some(what))
        .map(|r| r.memory.id)
        .collect();
    if !keyed.is_empty() {
        return Ok(keyed);
    }
    // Words that are all in one value, replaced ones too, the latest first.
    let literal = said(e, store, ns, what)?.into_iter().max_by_key(|r| r.memory.id);
    if let Some(r) = literal {
        return Ok(vec![r.memory.id]);
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let was = std::mem::replace(&mut e.ended, true);
    let hits = e.recall(&names, what, 1);
    e.ended = was;
    Ok(hits?.first().map(|h| h.memory.id).into_iter().collect())
}

/// Text as it is printed: secrets masked, on one line.
pub fn clean(m: &Memory) -> (String, Option<String>, Vec<String>) {
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
    (c.text.replace(['\n', '\r'], " "), c.key, c.tags)
}

/// How a memory with `source` came to be.
pub fn how(source: Option<&str>) -> &'static str {
    match source {
        Some(source::AGENT) => "saved by an agent",
        Some(source::CAPTURE) => "picked from what you typed",
        Some(source::SESSION) => "read from a session by capture",
        Some(source::CORRECTED) => "saved by an agent after you sent its edit back",
        Some(source::CLI) => "saved by hand (hippo-mem remember)",
        Some(source::IMPORT) => "imported",
        Some(source::UI) => "edited in hippo-mem ui",
        _ => "how it was saved is not recorded",
    }
}

/// What became of a row, in words.
pub fn status(store: &Store, row: &Row, now: i64) -> String {
    if let Some(r) = store.replaced(row) {
        let next = store.rows.get(&r.by).map(|n| how(n.source.as_deref()));
        let when = r.at.map_or("on a day not recorded".into(), |t| format!("on {}", day::date(t)));
        if r.tidied {
            return format!("merged into #{} by hippo-mem tidy {when}", r.by);
        }
        return match next {
            Some(n) => format!("replaced {when} by #{}, which was {n}", r.by),
            None => format!("replaced {when} by #{}, which is gone", r.by),
        };
    }
    match row.expires_at {
        _ if row.session.is_some() => "for one session only".into(),
        Some(t) if t <= now => format!("ended {}", day::date(t - 1)),
        Some(t) => format!("current until {}", day::date(t - 1)),
        None => "current".into(),
    }
}

/// The days a value was held: "2026-01-03 to 2026-03-01".
fn days(store: &Store, row: &Row, now: i64) -> String {
    let from = day::date(row.memory.created_at);
    let to = match store.replaced(row) {
        Some(r) => r.at.map_or("?".into(), day::date),
        None => match row.expires_at {
            Some(t) if t <= now => day::date(t - 1),
            _ => "now".into(),
        },
    };
    format!("{from} to {to}")
}

/// `hippo-mem history`.
pub fn run(e: &mut Engine, ns: &str, what: &str) -> Result<String> {
    let store = Store::read(e)?;
    let matched = several(e, &store, ns, what)?;
    if !matched.is_empty() {
        return Ok(list(&store, &matched, what));
    }
    let ids = find(e, &store, ns, what)?;
    let now = e.clock();
    let mut out = String::new();
    let lines = store.lines(&ids);
    let only = paths::of_all(e.conn(), lines.iter().flatten().map(|r| &r.memory));
    for line in lines {
        let last = line.last().context("an empty line")?;
        let key = line.iter().rev().find_map(|r| clean(&r.memory).1);
        let head = key.map_or(String::new(), |k| format!("[{k}] "));
        out.push_str(&format!("{head}in {}\n", crate::shell::seen(&last.ns)));
        for r in line {
            out.push_str(&format!("  {}  {}\n", days(&store, r, now), mcp::brief_text(&clean(&r.memory).0)));
            out.push_str(&format!(
                "      #{}{}, {}; {}\n",
                r.memory.id,
                paths::after(&only, r.memory.id),
                how(r.source.as_deref()),
                status(&store, r, now)
            ));
        }
    }
    if out.is_empty() {
        out = format!(
            "nothing is stored about \"{}\", so there are no values to show. (Forgotten memories leave none.)\n",
            crate::shell::seen(what)
        );
    }
    Ok(out)
}

/// The end of the day `s` ("2026-03-01"), as the first second after it.
pub fn end_of(s: &str) -> Result<i64> {
    let n = crate::when::parse_day(s).with_context(|| format!("\"{s}\" is not a day like 2026-03-01"))?;
    Ok(day::start(n + 1))
}

/// An engine over what `e` held at the end of the day `day`: a copy in
/// memory of those rows as they stood, so that `recall` and `list` work on
/// it as they always do. The database at `db` is only read. None: `e` is a copy
/// itself, and is cut down.
pub fn as_of(e: &Engine, db: Option<&Path>, day: &str) -> Result<Engine> {
    let end = end_of(day)?;
    let store = Store::read(e)?;
    let ids: Vec<String> =
        store.rows.values().filter(|r| store.held(r, end)).map(|r| r.memory.id.to_string()).collect();
    let ids = ids.join(",");
    let Some(db) = db else {
        let mut past = e.copy()?;
        past.search_as(e);
        past.params.clock = Some(end - 1);
        past.conn().execute_batch(&format!(
            "DELETE FROM memories WHERE id NOT IN ({ids}); UPDATE memories SET superseded_by = NULL"
        ))?;
        return Ok(past);
    };
    let mut past = e.twin()?;
    past.params.clock = Some(end - 1);
    let conn = past.conn();
    conn.execute("ATTACH DATABASE ?1 AS real", params![db.to_string_lossy()])?;
    conn.execute_batch(&format!(
        "INSERT INTO main.memories (id, namespace, text, key, tags, created_at, embedding, model, source, cues,
                                    expires_at, session)
         SELECT id, namespace, text, key, tags, created_at, embedding, model, source, cues, expires_at, session
         FROM real.memories WHERE id IN ({ids}) ORDER BY id;"
    ))?;
    // The files a memory is for, as they are now: no record is kept of earlier ones.
    crate::paths::copy(conn, "real")?;
    conn.execute_batch("DETACH DATABASE real")?;
    Ok(past)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::DAY;

    fn save(e: &mut Engine, at: i64, text: &str, key: Option<&str>) -> i64 {
        let id = e.remember("shop", text, key, &[], None).unwrap().id;
        e.set_created_at("shop", id, at).unwrap();
        id
    }

    #[test]
    fn a_line_has_every_value_and_loses_the_forgotten() {
        let mut e = Engine::in_memory(None).unwrap();
        e.source = source::CLI;
        let a = save(&mut e, 100 * DAY, "The shop deploys to Heroku", Some("deploy.target"));
        let b = save(&mut e, 200 * DAY, "The shop deploys to Fly.io", Some("deploy.target"));
        for what in ["deploy.target", "Heroku", &format!("#{a}"), &b.to_string()] {
            let out = run(&mut e, "shop", what).unwrap();
            let (x, y) = (out.find("Heroku").unwrap(), out.find("Fly.io").unwrap());
            assert!(x < y && out.contains("saved by hand") && out.contains("; current"), "{what}: {out}");
        }
        e.forget(b).unwrap();
        for what in ["deploy.target", "Heroku", &a.to_string()] {
            let out = run(&mut e, "shop", what).unwrap();
            assert!(out.starts_with("nothing is stored about") && !out.contains("deploys"), "{what}: {out}");
        }
    }

    /// Accepted in a review: suggested before what it replaces was saved.
    #[test]
    fn what_was_replaced_comes_before_what_replaced_it() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = save(&mut e, 200 * DAY, "The shop deploys to Heroku", Some("deploy.target"));
        let b = save(&mut e, 300 * DAY, "The shop deploys to Fly.io", Some("deploy.target"));
        e.set_created_at("shop", b, 100 * DAY).unwrap();
        let store = Store::read(&e).unwrap();
        let ids: Vec<i64> = store.lines(&[b])[0].iter().map(|r| r.memory.id).collect();
        assert_eq!(ids, [a, b]);
    }

    #[test]
    fn words_that_match_several_name_them_all() {
        let mut e = Engine::in_memory(None).unwrap();
        e.source = source::CLI;
        save(&mut e, 100 * DAY, "We deploy the shop to Heroku from main", Some("deploy.target"));
        let b = save(&mut e, 200 * DAY, "We deploy the shop to Hetzner with Kamal", Some("deploy.target"));
        let c = save(&mut e, 300 * DAY, "The search is deployed separately with make deploy-search", None);
        let out = run(&mut e, "shop", "deploy").unwrap();
        let first = out.find(&format!("hippo-mem history {b} ")).expect(&out);
        let second = out.find(&format!("hippo-mem history {c} ")).expect(&out);
        assert!(out.starts_with("2 memories match") && first < second, "{out}");
        assert!(out.contains("(1 earlier value)") && !out.contains("Heroku"), "{out}");
        // One clear match, a number and a key are shown as ever.
        for what in ["Heroku", "deploy.target", &c.to_string()] {
            assert!(run(&mut e, "shop", what).unwrap().contains(", saved by hand"), "{what}");
        }
    }

    #[test]
    fn the_past_holds_what_was_held_then() {
        let dir = std::env::temp_dir().join(format!("hippo-asof-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("memory.db");
        let _ = std::fs::remove_file(&db);
        let mut e = Engine::open(&db, None).unwrap();
        let day = |d: &str| crate::when::parse_day(d).unwrap() * DAY + DAY / 2;
        save(&mut e, day("2026-01-10"), "The shop deploys to Heroku", Some("deploy.target"));
        save(&mut e, day("2026-03-02"), "The shop deploys to Fly.io", Some("deploy.target"));
        save(&mut e, day("2026-03-05"), "The shop has a blue logo", None);
        // The note of when Heroku was replaced says today: backdated too.
        let q = "UPDATE receipt_changes SET at = ?1";
        let _ = e.conn().execute(q, [day("2026-03-02")]);
        let texts = |e: &Engine, d: &str| {
            let mut p = as_of(e, Some(&db), d).unwrap();
            p.list("shop", 10, None).unwrap().into_iter().map(|m| m.text).collect::<Vec<_>>()
        };
        assert_eq!(texts(&e, "2026-01-09"), Vec::<String>::new());
        assert_eq!(texts(&e, "2026-03-01"), ["The shop deploys to Heroku"]);
        assert_eq!(texts(&e, "2026-03-02"), ["The shop deploys to Fly.io"]);
        assert_eq!(texts(&e, "2026-03-05").len(), 2);
        let mut p = as_of(&e, Some(&db), "2026-03-01").unwrap();
        let hits = p.recall(&["shop"], "where does the shop deploy", 3).unwrap();
        assert!(hits[0].memory.text.contains("Heroku"), "{hits:?}");
        drop(e);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
