//! `hippo-mem pause` and `hippo-mem resume`: a switch the user sets in exact words.
//! Typed in a session it holds for that session, in a shell for the project.
//! Meanwhile nothing is stored; recall goes on.
//!
//! Kept in the database, in a table that is only there once it was used, so
//! that every process sees it at once and an older hippo that rewrites a
//! session's file cannot lose it. While a project is paused a trigger refuses
//! its new memories: an older hippo keeps to that too.
//!
//! Rows are kept after the pause: what a transcript has from that time is not
//! read later either (`heard`).

use crate::{last, session};
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// A paused session that hooks saw this long ago may still be open: the
/// agent may work for hours on one message.
const LATELY: i64 = 12 * 3600;
/// How long to wait for a call to show up in its session's transcript, and
/// how much of the transcript's end is searched.
const WRITTEN: Duration = Duration::from_millis(1500);
const TAIL: u64 = 2 << 20;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS paused (
    namespace TEXT NOT NULL,
    session   TEXT NOT NULL DEFAULT '',
    since     REAL NOT NULL,
    until     REAL,
    passed_on INTEGER NOT NULL DEFAULT 0
);";
const GUARD: &str = "
CREATE TRIGGER IF NOT EXISTS paused_project BEFORE INSERT ON memories
WHEN EXISTS (SELECT 1 FROM paused WHERE namespace = NEW.namespace AND session = '' AND until IS NULL)
BEGIN SELECT RAISE(ABORT, 'the user paused saving for this project; only they turn it on again, with hippo-mem resume'); END;";
const UNGUARD: &str = "DROP TRIGGER IF EXISTS paused_project;";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Pause,
    Resume,
}

/// The switch, if the whole prompt is nothing else.
pub fn command(prompt: &str) -> Option<Command> {
    let p = prompt.trim().trim_end_matches(['.', '!', '?', ',', ';', ':', '\u{2026}', '\u{3002}']).trim_end();
    let mut words = p.split([' ', '\t']).filter(|w| !w.is_empty());
    let (a, b) = (words.next()?, words.next()?);
    if words.next().is_some() || !["hippo-mem", "hippo"].iter().any(|n| a.eq_ignore_ascii_case(n)) {
        return None;
    }
    match b.to_ascii_lowercase().as_str() {
        "pause" => Some(Command::Pause),
        "resume" => Some(Command::Resume),
        _ => None,
    }
}

/// A pause that holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Pause {
    pub ns: String,
    /// The session's file name; None for a whole project.
    pub session: Option<String>,
    pub since: f64,
}

impl Pause {
    fn what(&self) -> &'static str {
        if self.session.is_some() { "this session" } else { "this project" }
    }

    /// For the user, who may not see what the agent is told.
    pub fn sign(&self) -> String {
        format!(
            "hippo-mem: saving is paused for {}. Type \"hippo-mem resume\" to turn it on again.",
            self.what()
        )
    }

    /// For the agent.
    pub fn told(&self) -> String {
        format!(
            "hippo-mem: the user paused saving for {}. Nothing from now on is stored; recall works as usual. Don't \
             call remember, and don't keep notes elsewhere in its place. Only the user turns it on again, by \
             typing \"hippo-mem resume\".\n",
            self.what()
        )
    }

    pub fn refusal(&self) -> String {
        format!(
            "Not saved: the user paused saving for {} ({}). Only they can turn it on again, by typing \"hippo-mem \
             resume\". Don't keep it elsewhere; if they asked you to save it, tell them.",
            self.what(),
            when(self.since)
        )
    }

    /// The same in a shell, where a person may read it, or an agent.
    fn in_shell(&self) -> String {
        let how = match &self.session {
            None => "`hippo-mem resume` turns it on again".to_string(),
            Some(s) => format!(
                "it was typed in session {}, and a shell cannot tell whether an agent there runs this. Type \"hippo-mem \
                 resume\" in that session, or run `hippo-mem resume` here to turn saving on in all sessions of this \
                 project",
                s.chars().take(8).collect::<String>()
            ),
        };
        format!(
            "not saved: saving is paused for {} {}; {how}. Then run this again. (If you are an agent: only the \
             user decides that. Don't resume, and don't keep it elsewhere; tell them.)",
            if self.session.is_some() { "a session of this project" } else { "this project" },
            when(self.since)
        )
    }
}

fn when(at: f64) -> String {
    let t = at as i64;
    format!("since {} {}", crate::day::date(t), crate::day::clock(t))
}

fn used(conn: &Connection) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'paused'";
    Ok(conn.prepare_cached(q)?.exists([])?)
}

/// Every pause that holds, the oldest first.
pub fn all(conn: &Connection) -> Result<Vec<Pause>> {
    if !used(conn)? {
        return Ok(vec![]);
    }
    let mut st = conn
        .prepare_cached("SELECT namespace, session, since FROM paused WHERE until IS NULL ORDER BY since")?;
    let rows = st.query_map([], |r| {
        let s: String = r.get(1)?;
        Ok(Pause { ns: r.get(0)?, session: Some(s).filter(|s| !s.is_empty()), since: r.get(2)? })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The pause of the project with these names.
pub fn of_project(conn: &Connection, names: &[String]) -> Result<Option<Pause>> {
    Ok(all(conn)?.into_iter().find(|p| p.session.is_none() && names.contains(&p.ns)))
}

/// What holds in session `id` of that project: its own pause first.
pub fn of(conn: &Connection, names: &[String], id: Option<&str>) -> Result<Option<Pause>> {
    let id = id.and_then(session::name);
    let mut all = all(conn)?;
    if let Some(i) = all.iter().position(|p| p.session.is_some() && p.session == id) {
        return Ok(Some(all.swap_remove(i)));
    }
    Ok(all.into_iter().find(|p| p.session.is_none() && names.contains(&p.ns)))
}

fn write<T>(conn: &Connection, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
    let out = f(&tx)?;
    let project = "SELECT 1 FROM paused WHERE session = '' AND until IS NULL";
    let held = tx.prepare(project)?.exists([])?;
    tx.execute_batch(if held { GUARD } else { UNGUARD })?;
    tx.commit()?;
    Ok(out)
}

/// Pause session `id`, or the project without one. The pause, and whether it
/// is new.
pub fn pause(conn: &Connection, ns: &str, id: Option<&str>) -> Result<(Pause, bool)> {
    let session = id.and_then(session::name);
    write(conn, |c| {
        c.execute_batch(SCHEMA)?;
        let s = session.clone().unwrap_or_default();
        let q =
            "SELECT since FROM paused WHERE session = ?1 AND until IS NULL AND (?1 != '' OR namespace = ?2)";
        let had: Option<f64> = c.query_row(q, params![s, ns], |r| r.get(0)).optional()?;
        let since = had.unwrap_or_else(last::clock);
        if had.is_none() {
            let q = "INSERT INTO paused (namespace, session, since) VALUES (?1, ?2, ?3)";
            c.execute(q, params![ns, s, since])?;
        }
        Ok((Pause { ns: ns.to_string(), session, since }, had.is_none()))
    })
}

/// Pause `to` too if one of `from` is: part of the caller's transaction. The trigger is
/// there since the first was paused.
pub fn carry(conn: &Connection, from: &[&str], to: &str) -> Result<()> {
    if !used(conn)? {
        return Ok(());
    }
    if let Some(p) = all(conn)?.iter().find(|p| p.session.is_none() && from.contains(&p.ns.as_str())) {
        let q = "INSERT INTO paused (namespace, since) VALUES (?1, ?2)";
        conn.execute(q, params![to, p.since])?;
    }
    Ok(())
}

/// Lift the project's pause, and that of session `id`, or of every session of
/// the project without one. What was lifted.
pub fn resume(conn: &Connection, names: &[String], id: Option<&str>) -> Result<Vec<Pause>> {
    if !used(conn)? {
        return Ok(vec![]);
    }
    let session = id.and_then(session::name);
    write(conn, |c| {
        let holds = |p: &Pause| match &p.session {
            Some(s) if session.is_some() => session.as_ref() == Some(s),
            _ => names.contains(&p.ns),
        };
        let lifted: Vec<Pause> = all(c)?.into_iter().filter(holds).collect();
        let q = "UPDATE paused SET until = ?1 WHERE namespace = ?2 AND session = ?3 AND until IS NULL";
        for p in &lifted {
            c.execute(q, params![last::clock(), p.ns, p.session.as_deref().unwrap_or("")])?;
        }
        Ok(lifted)
    })
}

/// Whether hooks saw session `id` lately, in this work tree.
fn lately(home: &Path, id: &str, root: &str, now: i64) -> bool {
    let st = session::load(home, id, now);
    let elsewhere = !root.is_empty() && !st.root.is_empty() && st.root != root;
    !elsewhere && now - st.seen <= LATELY
}

/// Session `id` starts by `/clear` or as a fork. No agent but Factory says of
/// which one, so it stays paused if one of this work tree was: each pause goes
/// on once, and again only when its session is heard of again (`alive`).
pub fn go_on(
    conn: &Connection,
    home: &Path,
    names: &[String],
    root: &str,
    id: &str,
    (source, before): (Option<&str>, Option<&str>),
    now: i64,
) -> Result<()> {
    let fork = source == Some("fork");
    if !(fork || source == Some("clear")) || !used(conn)? {
        return Ok(());
    }
    let Some(name) = session::name(id) else { return Ok(()) };
    if fork {
        // Its transcript begins with a copy of the other's.
        for n in names {
            // Nothing to pass on: no write, and no wait for one.
            let any = "SELECT 1 FROM paused
                       WHERE namespace = ?2 AND session != '' AND session != ?1 AND until IS NOT NULL
                         AND passed_on < 2";
            if !conn.prepare(any)?.exists([&name, n])? {
                continue;
            }
            let q = "INSERT INTO paused SELECT namespace, ?1, since, until, 2 FROM paused
                     WHERE namespace = ?2 AND session != '' AND session != ?1 AND until IS NOT NULL
                       AND passed_on < 2";
            conn.execute(q, params![name, n])?;
        }
    }
    if all(conn)?.iter().any(|p| p.session.as_deref() == Some(&name)) {
        return Ok(());
    }
    let mut st = conn.prepare(
        "SELECT rowid, namespace, session, since FROM paused
         WHERE session != '' AND until IS NULL AND (passed_on = 0 OR session = ?1) ORDER BY since",
    )?;
    let before = before.and_then(session::name).unwrap_or_default();
    let rows = st.query_map([&before], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, f64>(3)?))
    })?;
    let rows = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let found = rows.into_iter().find(|(_, ns, s, _)| match before.as_str() {
        "" => names.contains(ns) && lately(home, s, root, now),
        b => b == s,
    });
    let Some((row, ns, _, since)) = found else { return Ok(()) };
    write(conn, |c| {
        c.execute("UPDATE paused SET passed_on = 1 WHERE rowid = ?1", [row])?;
        let q = "INSERT INTO paused (namespace, session, since) VALUES (?1, ?2, ?3)";
        c.execute(q, params![ns, name, since])?;
        Ok(())
    })
}

/// A hook of session `id` ran: a pause it passed on is its own still.
pub fn alive(conn: &Connection, p: &Pause) -> Result<()> {
    let q = "UPDATE paused SET passed_on = 0 WHERE session = ?1 AND until IS NULL AND passed_on = 1";
    if let Some(s) = &p.session {
        conn.execute(q, [s])?;
    }
    Ok(())
}

/// Why something must not be saved now, if so. A server and a shell are not
/// told whose call it is.
pub enum Whose<'a> {
    /// A call of a tool, by the id the agent gave it, if any.
    Call(Option<&'a str>),
    /// A command, in the session its environment names, if any.
    Shell(Option<&'a str>),
}

/// The sessions of this project that are paused and may be the one calling.
fn may_be(all: Vec<Pause>, home: &Path, names: &[String], root: &str, now: i64) -> Vec<Pause> {
    let open =
        |p: &Pause| names.contains(&p.ns) && p.session.as_deref().is_some_and(|s| lately(home, s, root, now));
    all.into_iter().filter(open).collect()
}

/// What stands against saving for the project or any session that may be the
/// caller's, without looking for which.
pub fn maybe(conn: &Connection, home: Option<&Path>, names: &[String], root: &str) -> Result<Option<Pause>> {
    let all = all(conn)?;
    if let Some(p) = all.iter().find(|p| p.session.is_none() && names.contains(&p.ns)) {
        return Ok(Some(p.clone()));
    }
    let Some(home) = home else { return Ok(None) };
    Ok(may_be(all, home, names, root, last::clock() as i64).pop())
}

pub fn refuses(
    conn: &Connection,
    home: &Path,
    names: &[String],
    root: &str,
    who: Whose,
) -> Result<Option<String>> {
    let Some(first) = maybe(conn, Some(home), names, root)? else {
        return Ok(None);
    };
    let shell = matches!(who, Whose::Shell(_));
    if first.session.is_none() {
        return Ok(Some(if shell { first.in_shell() } else { first.refusal() }));
    }
    let now = last::clock() as i64;
    let paused = may_be(all(conn)?, home, names, root, now);
    let is_paused = |id: &str| paused.iter().any(|p| p.session.as_deref() == Some(id));
    let others: Vec<(String, PathBuf)> = session::seen(home, names, root, now - LATELY)
        .into_iter()
        .filter(|(id, _)| !is_paused(id))
        .filter_map(|(id, st)| Some((id, PathBuf::from(st.transcript?))))
        .collect();
    let unknown = match who {
        Whose::Shell(Some(id)) => match session::name(id) {
            Some(id) if !is_paused(&id) => return Ok(None),
            Some(id) => {
                return Ok(paused.iter().find(|p| p.session.as_ref() == Some(&id)).map(Pause::in_shell));
            }
            None => true,
        },
        Whose::Shell(None) => true,
        // Only one that is not paused must be sure of it.
        Whose::Call(Some(call)) if !others.is_empty() => {
            let until = Instant::now() + WRITTEN;
            let mine: Vec<PathBuf> = session::seen(home, names, root, now - LATELY)
                .into_iter()
                .filter(|(id, _)| is_paused(id))
                .filter_map(|(_, st)| st.transcript.map(PathBuf::from))
                .collect();
            loop {
                if others.iter().any(|(_, t)| made(t, call)) {
                    return Ok(None);
                }
                if mine.iter().any(|t| made(t, call)) {
                    break false;
                }
                if Instant::now() > until {
                    break true;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        Whose::Call(_) => {
            !others.is_empty() || session::seen(home, names, root, now - LATELY).len() > paused.len()
        }
    };
    Ok(Some(if shell {
        first.in_shell()
    } else if unknown {
        format!(
            "Not saved: the user paused saving in a session of this project ({}), and hippo cannot tell whether \
             it is this one. Don't keep it elsewhere; if they asked you to save it, tell them: `hippo-mem resume` in \
             a shell turns saving on for all sessions of this project.",
            when(first.since)
        )
    } else {
        first.refusal()
    }))
}

/// Whether the session with this transcript, or a subagent of it, made the call.
fn made(transcript: &Path, call: &str) -> bool {
    let holds = |p: &Path| {
        let mut buf = Vec::new();
        let read = std::fs::File::open(p).and_then(|mut f| {
            let len = f.metadata()?.len();
            f.seek(SeekFrom::Start(len.saturating_sub(TAIL)))?;
            f.take(TAIL).read_to_end(&mut buf)
        });
        let call = format!("\"{call}\"");
        read.is_ok()
            && String::from_utf8_lossy(&buf).lines().any(|l| l.contains("\"tool_use\"") && l.contains(&call))
    };
    let agents = std::fs::read_dir(transcript.with_extension("").join("subagents"));
    holds(transcript) || agents.into_iter().flatten().flatten().any(|e| holds(&e.path()))
}

// -------------------------------------------------------------- transcripts

/// The times that were paused, of this process's project: session, or all of
/// them, from, to.
static DEAF: RwLock<Vec<(String, f64, f64)>> = RwLock::new(Vec::new());
static ANY: AtomicBool = AtomicBool::new(false);

/// Read them, before a transcript is.
pub fn learn(conn: &Connection, names: &[String]) -> Result<()> {
    if !used(conn)? {
        return Ok(());
    }
    let mut st = conn.prepare_cached("SELECT namespace, session, since, until FROM paused")?;
    let rows = st.query_map([], |r| {
        let until: Option<f64> = r.get(3)?;
        Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, until.unwrap_or(f64::INFINITY))))
    })?;
    let mut deaf = Vec::new();
    for r in rows {
        let (ns, t): (String, (String, f64, f64)) = r?;
        if !t.0.is_empty() || names.contains(&ns) {
            deaf.push(t);
        }
    }
    ANY.store(!deaf.is_empty(), Ordering::Release);
    *DEAF.write().unwrap_or_else(|p| p.into_inner()) = deaf;
    Ok(())
}

/// Whether a line of a transcript is hippo's to read: not one from a time that
/// was paused, nor a summary, which may tell of it.
pub fn heard(transcript: &Path, line: &str) -> bool {
    if !ANY.load(Ordering::Acquire) {
        return true;
    }
    let deaf = DEAF.read().unwrap_or_else(|p| p.into_inner());
    let file = transcript.file_stem().unwrap_or_default().to_string_lossy();
    let mut mine = deaf.iter().filter(|(s, _, _)| s.is_empty() || *s == file).peekable();
    if mine.peek().is_none() {
        return true;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { return false };
    let Some(at) = v["timestamp"].as_str().and_then(seconds) else { return false };
    v["isCompactSummary"] != true && !mine.any(|(_, from, to)| (*from..=*to).contains(&at))
}

/// "2026-12-25T10:11:12.345Z" in unix seconds.
pub fn seconds(s: &str) -> Option<f64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (h, min) = (n(11, 13)?, n(14, 16)?);
    let sec: f64 = s.get(17..)?.trim_end_matches('Z').parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let yoe = y.rem_euclid(400);
    let days = y.div_euclid(400) * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((days * 86_400 + h * 3600 + min * 60) as f64 + sec)
}

// ------------------------------------------------------------------- hooks

/// The database if anything in it is paused, for a hook that needs no more.
pub fn quickly(db: &Path) -> Result<Option<Connection>> {
    if !db.exists() {
        return Ok(None);
    }
    let conn = Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    crate::busy::wait(&conn, Duration::from_millis(500))?;
    Ok((!all(&conn)?.is_empty()).then_some(conn))
}

/// What the switch did, for the agent and for the user.
pub fn switch(conn: &Connection, names: &[String], c: Command, id: Option<&str>) -> Result<(String, String)> {
    let done = "The user's message was only this switch: confirm it in one sentence and do nothing else.\n";
    Ok(match c {
        Command::Pause => {
            let (p, _) = pause(conn, &names[0], id)?;
            (format!("{}{done}", p.told()), p.sign())
        }
        Command::Resume => {
            let lifted = resume(conn, names, id)?;
            let what = match lifted.iter().any(|p| p.session.is_none()) {
                _ if lifted.is_empty() => "hippo-mem: saving is on; it was not paused here.",
                true => "hippo-mem: saving is on again for this project.",
                false => "hippo-mem: saving is on again for this session.",
            };
            (format!("{what} {AGAIN}\n{done}"), what.to_string())
        }
    })
}

/// For the agent, which still has it all in its context.
pub const AGAIN: &str = "Don't save what was said while it was paused, unless the user asks for that.";

/// For the model of an agent whose hooks may not have heard the switch.
pub const UNHEARD: &str = " If the user types \"hippo-mem pause\" or \"hippo-mem resume\" and no message from hippo confirms it, \
     do not say it is done: `hippo-mem pause` in a shell does it, and `hippo-mem doctor` shows whether saving is paused.";

/// It could not be switched: never silently.
pub fn failed(c: Command, x: &anyhow::Error) -> String {
    let (word, still) = match c {
        Command::Pause => ("pause", "NOT paused: what is said may still be stored"),
        Command::Resume => ("resume", "still paused if it was"),
    };
    let why: String = x.to_string().chars().take(300).collect();
    format!(
        "hippo-mem: \"hippo {word}\" failed, so saving is {still}. Try again, or `hippo {word}` in a shell. ({why})"
    )
}

// ------------------------------------------------------------------- shell

pub fn in_shell(conn: &Connection, names: &[String], c: Command) -> Result<String> {
    let ns = &names[0];
    let told = crate::shell::told(ns);
    Ok(match c {
        Command::Pause => {
            let (p, new) = pause(conn, ns, None)?;
            let was = if new { String::new() } else { format!(" It was already, {}.", when(p.since)) };
            format!(
                "Saving is paused for project {told}, in all its sessions, until `hippo-mem resume`.{was}\nWhat is \
                 stored stays, and recall goes on."
            )
        }
        Command::Resume => {
            let lifted = resume(conn, names, None)?;
            let n = lifted.iter().filter(|p| p.session.is_some()).count();
            let sessions = match n {
                0 => String::new(),
                1 => " One session had it paused for itself: on there too.".into(),
                n => format!(" {n} sessions had it paused for themselves: on there too."),
            };
            match lifted.is_empty() {
                true => format!("Saving was not paused for project {told}."),
                false => format!("Saving is on again for project {told}.{sessions}"),
            }
        }
    })
}

/// For `hippo-mem doctor`.
pub fn status(conn: &Connection, names: &[String]) -> Result<Vec<String>> {
    let all = all(conn)?;
    Ok(all
        .iter()
        .map(|p| {
            let here = names.contains(&p.ns);
            let turn_on = if here { "hippo-mem resume" } else { "hippo-mem resume, in that project" };
            match &p.session {
                None => format!("saving is PAUSED for project {} {} (on again: {turn_on})", crate::shell::told(&p.ns), when(p.since)),
                Some(s) => format!(
                    "saving is PAUSED in session {} of {} {} (on again: \"hippo-mem resume\" typed there; for all \
                     sessions: {turn_on})",
                    s.chars().take(8).collect::<String>(),
                    crate::shell::told(&p.ns),
                    when(p.since)
                ),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    fn names() -> Vec<String> {
        vec!["shop".into()]
    }

    #[test]
    fn only_the_exact_words_are_the_switch() {
        for p in [
            "hippo-mem pause",
            "Hippo Pause.",
            " HIPPO  PAUSE!\n",
            "hippo-mem pause\u{2026}",
            "hippo-mem pause .",
        ] {
            assert_eq!(command(p), Some(Command::Pause), "{p}");
        }
        assert_eq!(command("hippo-mem resume"), Some(Command::Resume));
        for p in [
            "",
            "hippo",
            "pause",
            "/hippo pause",
            "`hippo-mem pause`",
            "hippo-mem pause please",
            "hippo\npause",
            "hippo-pause",
            "hippopause",
            "how do I pause hippo?",
            "hippo-mem pause the build",
            "!hippo-mem pause",
            "hippo-mem: pause",
            "hippo paused",
        ] {
            assert_eq!(command(p), None, "{p}");
        }
    }

    #[test]
    fn a_paused_project_takes_no_memory_from_anybody() {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("shop", "Tills close at six", None, &[], None).unwrap();
        pause(e.conn(), "shop", None).unwrap();
        // What an older hippo would do, too: nothing in the engine asks.
        let x = e.remember("shop", "Tills close at seven", None, &[], None).unwrap_err();
        assert!(format!("{x:#}").contains("hippo-mem resume"), "{x:#}");
        e.remember("other", "Trains run hourly", None, &[], None).unwrap();
        assert_eq!(resume(e.conn(), &names(), None).unwrap().len(), 1);
        e.remember("shop", "Tills close at seven", None, &[], None).unwrap();
        let left = "SELECT count(*) FROM sqlite_master WHERE name = 'paused_project'";
        assert_eq!(e.conn().query_row(left, [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    }

    #[test]
    fn a_session_and_its_project_are_paused_apart() {
        let e = Engine::in_memory(None).unwrap();
        let c = e.conn();
        assert!(of(c, &names(), Some("a")).unwrap().is_none());
        assert!(!used(c).unwrap());
        pause(c, "shop", Some("a")).unwrap();
        assert!(!pause(c, "shop", Some("a")).unwrap().1);
        assert!(of(c, &names(), Some("a")).unwrap().is_some());
        assert!(of(c, &names(), Some("b")).unwrap().is_none());
        pause(c, "shop", None).unwrap();
        assert!(of(c, &names(), Some("b")).unwrap().unwrap().session.is_none());
        // Typed in b: the project is on again, a stays as it is.
        assert_eq!(resume(c, &names(), Some("b")).unwrap().len(), 1);
        assert!(of(c, &names(), Some("a")).unwrap().is_some());
        assert_eq!(resume(c, &names(), None).unwrap().len(), 1);
        assert!(all(c).unwrap().is_empty());
    }

    #[test]
    fn times_in_transcripts_are_read() {
        assert_eq!(seconds("1970-01-01T00:00:00.000Z"), Some(0.0));
        assert_eq!(seconds("2026-12-25T10:11:12.500Z"), Some(1_798_193_472.5));
        assert_eq!(seconds("2024-02-29T00:00:00Z"), Some(1_709_164_800.0));
        assert_eq!(seconds("soon"), None);
    }
}
