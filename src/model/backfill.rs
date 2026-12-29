//! `hippo-mem capture past`: the sessions Claude Code had before capture was
//! there are read like any other, once the user has seen what that sends.
//!
//! Which part of a session is still to be read is known by bytes: what an
//! earlier `capture past` read ends at `capture_past.read_to`, and what the hooks
//! have capture read begins at `capture_before.until`. The rows are of their
//! own, so that no background run goes on with what the user started here.
//!
//! What is read is older than much of what is stored. So a fact that a newer
//! memory has overtaken goes in as its former value (`Reading::place`), and one
//! that is known, or was known and replaced since, not at all.

use super::{Config, Limited, Stage, hold, note_failure, read, take_back};
use super::{Fact, MIN_WORDS, Memory, No, Piece, Report, TABLES, Who, entries, fit, held, kept, used};
use crate::engine::Engine;
use crate::transcripts::Past;
use crate::{day, mcp, pause, project, waiting};
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// Sessions read unless told otherwise.
pub const LIMIT: usize = 30;
/// Tokens of one call, on average and at most, and what they cost at Haiku's
/// list price (eval/capture2).
const TOKENS: (usize, usize) = (16_500, 26_000);
const USD: (f64, f64) = (0.006, 0.010);
/// Replaced memories looked at for each fact, those with most of its words.
const LOOKED_AT: usize = 20;

/// One line of a transcript that would be sent.
struct Line {
    end: u64,
    size: usize,
    /// The user's: how many words, and what it is known by in a copy.
    words: usize,
    key: Option<u64>,
}

/// A session, or what is still to be read of it.
pub struct Session {
    pub id: String,
    path: PathBuf,
    cwd: String,
    own: bool,
    names: Vec<String>,
    from: u64,
    until: u64,
    pub first: i64,
    pub last: i64,
    pub calls: usize,
    lines: Vec<Line>,
}

impl Session {
    /// The calls it takes to read it, as `read` makes them.
    fn count(&mut self) {
        let l: Vec<&Line> = self.lines.iter().filter(|l| l.end > self.from).collect();
        let (mut at, mut calls) = (0, 0);
        while at < l.len() {
            let n = fit(l.len() - at, |i| l[at + i].key.is_some(), |i| l[at + i].size);
            let words: usize = l[at..at + n].iter().map(|x| x.words).sum();
            calls += usize::from(words >= MIN_WORDS || calls > 0);
            at += n;
        }
        self.calls = calls;
    }

    /// Pass over the start that was `heard` in another session: one that was
    /// resumed or forked may begin with a copy of the first.
    fn skip(&mut self, heard: &HashSet<u64>) {
        let mut end = self.from;
        for l in self.lines.iter().filter(|l| l.end > self.from) {
            if l.key.is_some_and(|k| !heard.contains(&k)) {
                break;
            }
            end = l.end;
        }
        let any = |s: &Session| s.lines.iter().any(|l| l.end > s.from && l.end <= end && l.key.is_some());
        if any(self) {
            self.from = end;
            self.count();
        }
    }

    fn keys(&self, from: u64, until: u64) -> impl Iterator<Item = u64> + '_ {
        self.lines.iter().filter(move |l| l.end > from && l.end <= until).filter_map(|l| l.key)
    }
}

pub struct Ask {
    /// The sessions there are.
    pub sessions: Vec<Past>,
    /// No session that ended before this day (counted from 1970-01-01).
    pub since: Option<i64>,
    pub limit: Option<usize>,
}

/// What would be read, the oldest first.
#[derive(Default)]
pub struct Plan {
    pub sessions: Vec<Session>,
    /// How many of the last time are left, if this goes on with them.
    pub again: bool,
    /// Others that could be read.
    pub others: usize,
    /// Those of a project where saving is paused, and of folders that are gone
    /// and that hippo does not know.
    pub paused: usize,
    pub nowhere: usize,
    /// Left out of this, to be forgotten as unfinished.
    dropped: Vec<String>,
}

impl Plan {
    pub fn calls(&self) -> usize {
        self.sessions.iter().map(|s| s.calls).sum()
    }

    /// "30 sessions, from 2026-03-01 to 2026-12-20, in 31 calls to the model: …"
    pub fn cost(&self, haiku: bool) -> String {
        let n = self.calls();
        let k = |t: usize| {
            let t = (n * t).div_ceil(1000);
            if t < 1000 { format!("{t},000") } else { format!("{:.1} million", t as f64 / 1000.0) }
        };
        let price = if haiku {
            format!(", ${:.2} to ${:.2} at Haiku's list price", n as f64 * USD.0, n as f64 * USD.1)
        } else {
            "; the price is that of the model you chose".into()
        };
        format!(
            "about {n} call{} to the model, {} to {} tokens in all{price}",
            if n == 1 { "" } else { "s" },
            k(TOKENS.0),
            k(TOKENS.1)
        )
    }
}

/// What to read. Changes nothing.
pub fn plan(e: &Engine, ask: Ask, now: i64) -> Result<Plan> {
    let mut p = Plan::default();
    let rows = Rows::of(e.conn())?;
    let mut best: HashMap<String, (u64, Past)> = HashMap::new();
    for s in ask.sessions {
        if !s.own && s.names == [project::DEFAULT] && !Path::new(&s.cwd).is_dir() {
            p.nowhere += 1;
            continue;
        }
        if pause::of_project(e.conn(), &s.names)?.is_some() {
            p.paused += 1;
            continue;
        }
        // In two of Claude Code's folders: the longer copy stands for it.
        let len = std::fs::metadata(&s.path).map_or(0, |m| m.len());
        if best.get(&s.id).is_none_or(|b| b.0 < len) {
            best.insert(s.id.clone(), (len, s));
        }
    }
    let mut heard: HashSet<u64> = HashSet::new();
    let mut all: Vec<Session> = Vec::new();
    for (_, s) in best.into_values() {
        pause::learn(e.conn(), &s.names)?;
        let Some(mut x) = scan(s) else { continue };
        let read_to = rows.past.get(&x.id).map_or(0, |r| r.0);
        let hooks = rows.hooks.contains(&x.id);
        // Before hippo noted where the hooks began, all of it counts as read.
        let until = if hooks { rows.before.get(&x.id).copied().unwrap_or(0) } else { x.until };
        heard.extend(x.keys(0, read_to));
        if hooks {
            heard.extend(x.keys(until, u64::MAX));
        }
        (x.from, x.until) = (read_to, until.min(x.until));
        x.lines.retain(|l| l.end <= x.until);
        // Going on now, or a moment ago: not over.
        if x.from < x.until && x.last < now - super::IDLE_SECS {
            all.push(x);
        }
    }
    all.iter_mut().for_each(|s| {
        s.skip(&heard);
        s.count();
    });
    all.retain(|s| s.calls > 0 && ask.since.is_none_or(|d| day::of(s.last) >= d));
    all.sort_by(|a, b| (b.last, &b.id).cmp(&(a.last, &a.id)));
    let open = |s: &Session| rows.past.get(&s.id).is_some_and(|r| r.1);
    p.again = ask.since.is_none() && ask.limit.is_none() && all.iter().any(open);
    let limit = ask.limit.unwrap_or(LIMIT);
    let (mut chosen, mut rest): (Vec<Session>, Vec<Session>) = (Vec::new(), Vec::new());
    for s in all {
        let take = if p.again { open(&s) } else { chosen.len() < limit };
        if take { &mut chosen } else { &mut rest }.push(s);
    }
    chosen.sort_by(|a, b| (a.first, a.last, &a.id).cmp(&(b.first, b.last, &b.id)));
    for s in &mut chosen {
        s.skip(&heard);
        heard.extend(s.keys(s.from, s.until));
    }
    chosen.retain(|s| s.calls > 0);
    rest.iter_mut().for_each(|s| s.skip(&heard));
    p.dropped = rest.iter().filter(|s| open(s)).map(|s| s.id.clone()).collect();
    p.others = rest.iter().filter(|s| s.calls > 0).count();
    p.sessions = chosen;
    Ok(p)
}

/// What is known of the sessions that were read, or that the hooks saw.
#[derive(Default)]
struct Rows {
    /// Read up to here by `capture past`; whether it is to go on.
    past: HashMap<String, (u64, bool)>,
    before: HashMap<String, u64>,
    hooks: HashSet<String>,
}

fn there(conn: &Connection, table: &str) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1";
    Ok(conn.prepare_cached(q)?.exists([table])?)
}

impl Rows {
    fn of(conn: &Connection) -> Result<Rows> {
        let mut r = Rows::default();
        if there(conn, "capture_sessions")? {
            let mut q = conn.prepare("SELECT session FROM capture_sessions")?;
            r.hooks = q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        }
        if there(conn, "capture_past")? {
            let mut q = conn.prepare("SELECT session, read_to, open FROM capture_past")?;
            let row = |r: &rusqlite::Row| Ok((r.get(0)?, (r.get::<_, i64>(1)? as u64, r.get(2)?)));
            r.past = q.query_map([], row)?.collect::<rusqlite::Result<_>>()?;
            let mut q = conn.prepare("SELECT session, until FROM capture_before")?;
            let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64));
            r.before = q.query_map([], row)?.collect::<rusqlite::Result<_>>()?;
        }
        Ok(r)
    }
}

/// The lines of a transcript that would be sent, without what was said while
/// saving was paused or is marked private.
fn scan(s: Past) -> Option<Session> {
    let (all, until) = entries(&s.path, 0, u64::MAX)?;
    let times = || all.iter().map(|e| e.at).filter(|&t| t > 0);
    let written = std::fs::metadata(&s.path).ok()?.modified().ok()?;
    let written = written.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (first, last) = (times().min().unwrap_or(written), times().max().unwrap_or(written));
    let line = |e: &super::Entry| {
        let user = e.who == Who::User;
        let max = match e.who {
            Who::User => super::USER_CHARS,
            Who::Assistant => super::OTHER_CHARS,
            Who::Tool => 160,
        };
        let mut h = DefaultHasher::new();
        (e.at, &e.text).hash(&mut h);
        Line {
            end: e.end,
            size: e.text.chars().take(max).count() + 40,
            words: if user { e.text.split_whitespace().count() } else { 0 },
            key: user.then(|| h.finish()),
        }
    };
    Some(Session {
        id: s.id,
        path: s.path,
        cwd: s.cwd,
        own: s.own,
        names: s.names,
        from: 0,
        until,
        first,
        last,
        calls: 0,
        lines: all.iter().map(line).collect(),
    })
}

/// A session of a batch while it is read.
pub struct Reading {
    batch: i64,
    pub(super) until: u64,
    ended: i64,
}

impl Reading {
    /// The run that began with this session, if it was cut off.
    pub(super) fn run(&self, conn: &Connection, id: &str) -> Result<Option<i64>> {
        let q = "SELECT id FROM capture_runs JOIN capture_past_runs ON run = id
                 WHERE batch = ?1 AND session = ?2 AND undone IS NULL ORDER BY id DESC LIMIT 1";
        Ok(conn.query_row(q, params![self.batch, id], |r| r.get(0)).optional()?)
    }

    pub(super) fn began(&self, conn: &Connection, run: i64) -> Result<()> {
        conn.execute("INSERT INTO capture_past_runs (run, batch) VALUES (?1, ?2)", [run, self.batch])?;
        Ok(())
    }

    /// Where a fact of the past belongs beside what is stored: not at all, if
    /// that is known or was replaced since; before a memory that is newer.
    pub(super) fn place(
        &self,
        e: &Engine,
        mut f: Fact,
        near: &[Memory],
        own: &HashSet<i64>,
    ) -> std::result::Result<Fact, No> {
        if f.at == 0 {
            f.at = self.ended;
        }
        if near.iter().any(|m| Some(m.id) != f.replaces && kept::same(e, &f.text, &m.text))
            || replaced_since(e, &f).unwrap_or(false)
        {
            return Err(No::Settled);
        }
        let newer = |m: &&Memory| Some(m.id) == f.replaces && !own.contains(&m.id) && m.created_at > f.at;
        if let Some(m) = near.iter().find(newer) {
            if kept::same(e, &f.text, &m.text) {
                return Err(No::Settled);
            }
            (f.replaces, f.was) = (None, None);
            // Another person's day, say: both can be true.
            f.before = crate::past::beside(&f.text, &m.text).is_none().then_some(m.id);
        }
        Ok(f)
    }
}

/// Whether hippo held this once, and something later than `f` took its place.
fn replaced_since(e: &Engine, f: &Fact) -> Result<bool> {
    let project = e.project.clone().unwrap_or_default();
    let mut q = e.conn().prepare_cached(
        "SELECT m.text FROM memories m JOIN memories n ON n.id = m.superseded_by
         WHERE m.namespace = ?1 AND n.created_at >= ?2",
    )?;
    let mine = kept::words(&f.text);
    let mut close: Vec<(usize, String)> = Vec::new();
    for ns in e.scope(&project) {
        for t in q.query_map(params![ns, f.at], |r| r.get::<_, String>(0))? {
            let t = t?;
            let both = kept::words(&t).iter().filter(|w| mine.contains(w)).count();
            if both > 0 {
                close.push((both, t));
            }
        }
    }
    close.sort_by_key(|c| std::cmp::Reverse(c.0));
    Ok(close.iter().take(LOOKED_AT).any(|(_, t)| kept::same(e, &f.text, t)))
}

/// Said to the model when it is shown memories that are newer than the piece.
pub(super) fn note(p: &Piece, near: &[Memory]) -> &'static str {
    let at = p.entries.iter().map(|e| e.at).find(|&t| t > 0);
    if near.iter().any(|m| at.is_some_and(|t| m.created_at > t)) {
        "This session is older than the stored memories with a later date. Where one of those has another value for \
         the same thing, write the fact down as it was then, with the id of that memory as \"replaces\".\n\n"
    } else {
        ""
    }
}

/// The first value after `at` on the line that ends with memory `last`: what
/// was so at `at` was so until then.
pub(super) fn follows(conn: &Connection, last: i64, at: i64) -> Result<i64> {
    let q = "WITH RECURSIVE line(id) AS (
                 SELECT ?1 UNION SELECT m.id FROM memories m JOIN line ON m.superseded_by = line.id)
             SELECT m.id FROM memories m JOIN line USING (id) WHERE m.created_at > ?2 ORDER BY m.created_at, m.id LIMIT 1";
    Ok(conn.query_row(q, [last, at], |r| r.get(0)).optional()?.unwrap_or(last))
}

/// How it went.
#[derive(Default, Debug)]
pub struct Done {
    pub report: Report,
    /// Read to their end, and not.
    pub read: usize,
    pub left: usize,
    /// Why it stopped before the end.
    pub stopped: Option<String>,
}

/// Read what was planned. `tell`: after each session, with the number of its
/// reading if there is one.
pub fn run(
    e: &mut Engine,
    cfg: &Config,
    ns: &str,
    plan: &Plan,
    mut tell: impl FnMut(&Session, &str, Option<i64>, &Report, bool),
) -> Result<Done> {
    let mut done = Done { left: plan.sessions.len(), ..Done::default() };
    if !cfg.uses(Stage::Capture) || plan.sessions.is_empty() {
        return Ok(done);
    }
    let batch = begin(e, ns, plan)?;
    let mut row = 0;
    for s in &plan.sessions {
        let now = e.clock();
        if let Some(why) = capped(cfg) {
            done.stopped = Some(why);
            break;
        }
        let past = Reading { batch, until: s.until, ended: s.last };
        let of = "SELECT namespace FROM capture_past WHERE session = ?1";
        let ns: String = e.conn().query_row(of, [&s.id], |r| r.get(0))?;
        e.project = Some(ns.clone());
        if pause::of_project(e.conn(), &e.scope(&ns))?.is_some() {
            continue; // Paused since: it is left for the next time.
        }
        let mut r = Report::default();
        let mut at = s.from;
        let tried = loop {
            let tried = read(e, cfg, &s.id, Some(&past), now, &mut r);
            let q = "SELECT read_to FROM capture_past WHERE session = ?1";
            let to = e.conn().query_row(q, [&s.id], |r| r.get::<_, i64>(0))? as u64;
            // A very long one takes more than one round.
            if tried.is_err() || to >= s.until || to <= at || held(e.conn(), now)?.is_some() {
                at = to;
                break tried;
            }
            at = to;
        };
        let over = at >= s.until;
        // Nothing more to be had of it: its file is gone, or was written anew.
        let stuck = tried.is_ok() && !over && held(e.conn(), now)?.is_none();
        if over || stuck {
            e.conn().execute("UPDATE capture_past SET open = 0 WHERE session = ?1", [&s.id])?;
            done.left -= 1;
            done.read += usize::from(over);
        }
        let limited = tried.as_ref().err().and_then(|x| x.downcast_ref::<Limited>()).map(|l| l.0);
        row = if tried.is_ok() { 0 } else { row + 1 };
        if let Some(until) = limited {
            hold(e.conn(), until, "the usage limit is reached", now)?;
        } else if let Err(x) = &tried
            && capped(cfg).is_none()
        {
            eprintln!("hippo-mem capture: {x:#}");
            r.failed += 1;
            note_failure(e.conn(), &format!("{x:#}"), now)?;
        }
        tell(s, &ns, past.run(e.conn(), &s.id)?, &r, over || stuck);
        done.report.add(&r);
        if let Some((until, why)) = held(e.conn(), now)? {
            if done.left > 0 {
                let at = format!("{} {}", mcp::date(until), day::clock(until));
                done.stopped = Some(format!("{why}; there is room again at {at}"));
            }
            break;
        }
        if row >= super::MAX_IN_A_ROW {
            done.stopped = Some(format!("{row} calls failed one after another"));
            break;
        }
    }
    Ok(done)
}

impl Report {
    fn add(&mut self, r: &Report) {
        self.sessions += r.sessions;
        self.calls += r.calls;
        self.failed += r.failed;
        self.saved += r.saved;
        self.waiting += r.waiting;
        self.replaced += r.replaced;
        self.former += r.former;
        self.dropped += r.dropped;
        self.refused += r.refused;
    }
}

/// Why no call can be made any more today.
fn capped(cfg: &Config) -> Option<String> {
    let left = calls_left(cfg)?;
    (left == 0).then(|| {
        format!(
            "the {} model calls of today (--llm-max-calls) are used up; they count from 0:00 UTC",
            cfg.max_calls
        )
    })
}

/// How many calls may be made today, if that is counted.
pub fn calls_left(cfg: &Config) -> Option<u64> {
    let used = super::super::usage::load(cfg.home.as_deref()?).today.calls;
    Some(u64::from(cfg.max_calls).saturating_sub(used))
}

/// Write down what is to be read, so that it can go on after any stop.
fn begin(e: &mut Engine, ns: &str, plan: &Plan) -> Result<i64> {
    e.conn().execute_batch(TABLES)?;
    super::go_on(e.conn())?;
    let batch = |q: &str| -> Result<i64> { Ok(e.conn().query_row(q, [], |r| r.get(0))?) };
    let n = if plan.again {
        batch("SELECT max(batch) FROM capture_past WHERE open = 1")?
    } else {
        1 + batch(
            "SELECT max(coalesce((SELECT max(batch) FROM capture_past), 0),
                        coalesce((SELECT max(batch) FROM capture_past_runs), 0))",
        )?
    };
    let mut rows = Vec::new();
    for s in &plan.sessions {
        let of = if s.own {
            ns.to_string()
        } else if Path::new(&s.cwd).is_dir() {
            project::resolve(e.conn(), Path::new(&s.cwd)).ns
        } else {
            s.names.first().cloned().unwrap_or_else(|| project::DEFAULT.into())
        };
        rows.push((s, of));
    }
    let tx = e.conn().unchecked_transaction()?;
    for id in &plan.dropped {
        tx.execute("UPDATE capture_past SET open = 0 WHERE session = ?1", [id])?;
    }
    for (s, of) in rows {
        tx.execute(
            "INSERT INTO capture_past (session, namespace, transcript, read_to, until, ended, batch)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (session) DO UPDATE SET namespace = ?2, transcript = ?3, read_to = ?4, until = ?5,
                 ended = ?6, batch = ?7, open = 1",
            params![s.id, of, s.path.to_string_lossy(), s.from as i64, s.until as i64, s.last, n],
        )?;
    }
    tx.commit()?;
    Ok(n)
}

/// Changes with every step of a `capture past`: a plan holds while this is the same.
pub fn stamp(conn: &Connection) -> Result<(i64, i64)> {
    if !there(conn, "capture_past")? {
        return Ok((0, 0));
    }
    let q = "SELECT count(*), coalesce(sum(read_to + batch), 0) FROM capture_past";
    Ok(conn.query_row(q, [], |r| Ok((r.get(0)?, r.get(1)?)))?)
}

/// How many sessions a batch that was stopped has left.
pub fn left(conn: &Connection) -> Result<usize> {
    if !there(conn, "capture_past")? {
        return Ok(0);
    }
    let q = "SELECT count(*) FROM capture_past WHERE open = 1";
    Ok(conn.query_row(q, [], |r| r.get::<_, i64>(0))? as usize)
}

/// Take back all that the last batch saved: how many sessions gave something,
/// and how many memories went. What it had not read yet is left alone.
pub fn undo(e: &mut Engine, now: i64) -> Result<Option<(usize, usize)>> {
    if !used(e.conn())? {
        return Ok(None);
    }
    e.conn().execute_batch(TABLES)?;
    e.conn().execute_batch(waiting::SCHEMA)?;
    let q = "SELECT max(batch) FROM capture_past_runs JOIN capture_runs ON id = run
             WHERE undone IS NULL AND (EXISTS (SELECT 1 FROM capture_saved s WHERE s.run = capture_past_runs.run)
                                       OR EXISTS (SELECT 1 FROM waiting_saves w WHERE w.run = capture_past_runs.run))";
    let Some(batch) = e.conn().query_row(q, [], |r| r.get::<_, Option<i64>>(0))? else { return Ok(None) };
    // The last saved first, across the sessions: each stands on those before.
    let ids: Vec<(i64, i64)> = {
        let mut q = e.conn().prepare(
            "SELECT memory_id, run FROM capture_saved JOIN capture_past_runs USING (run) WHERE batch = ?1
             ORDER BY memory_id DESC",
        )?;
        q.query_map([batch], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
    };
    let mut sessions: HashSet<i64> = ids.iter().map(|i| i.1).collect();
    let runs: Vec<i64> = {
        let mut q = e.conn().prepare("SELECT run FROM capture_past_runs WHERE batch = ?1")?;
        q.query_map([batch], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
    };
    let mut n = 0;
    for run in runs {
        let waited = waiting::undo_run(e.conn(), run)?;
        if waited > 0 {
            sessions.insert(run);
            n += waited;
        }
    }
    if n > 0 {
        e.wipe()?;
    }
    for (id, _) in ids {
        n += usize::from(take_back(e, id)?);
    }
    let c = e.conn();
    let q = "UPDATE capture_runs SET undone = ?2 WHERE id IN (SELECT run FROM capture_past_runs WHERE batch = ?1)";
    c.execute(q, [batch, now])?;
    c.execute("UPDATE capture_past SET open = 0 WHERE batch = ?1", [batch])?;
    Ok(Some((sessions.len(), n)))
}

#[cfg(test)]
#[path = "backfill_tests.rs"]
mod tests;
