//! `hippo-mem last`: what the latest session in a project got from hippo, when
//! and by which path; for one memory (`#12`), whether it was shown, or why
//! not; and for a rule in the user's words, the same of the memories closest
//! to it. Which of them is the rule, or whether any is, the user says:
//! hippo does not decide that.
//!
//! Hooks and the MCP server note, once their output is made, which memories
//! it holds and which matched and were left out, each with the reason. A note
//! has ids, times and reasons: no text of a memory, a prompt or a question.
//! It lives in the database, so that forgetting a memory takes its number out
//! of every note in the same transaction (a trigger, which an older hippo
//! fires too). At most `KEEP` notes, none older than `KEEP_SECS`. A prompt
//! for which nothing matched names no memory: it is a line in the session's
//! state, which the prompt hook writes anyway (`session::Quiet`).
//!
//! What is not in a note follows from what is: a prompt's note lists every
//! memory that matched, so one that is not there did not match, unless it was
//! not there to be found (another project's, expired, replaced, saved later).
//! For those, triggers note when a memory was replaced, moved or given another
//! expiry. Where all this leaves a question open, `last` says so.

use crate::engine::{Engine, lock};
use crate::mcp::GLOBAL;
use crate::sentence::{Encode, Sentences};
use crate::{cues, embed, glossary, hook, inject, paths, playbook, secrets, session, stack, text};
use anyhow::Result;
use regex::Regex;
use rusqlite::{Connection, params};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Notes kept, over all projects, and for how long.
const KEEP: i64 = 2000;
const KEEP_SECS: f64 = 7.0 * 86_400.0;
/// A note that waited longer than this to be written is dropped.
const LATE_SECS: f64 = 3600.0;
/// Memories in one note: those shown, and those left out.
const MOST_SHOWN: usize = 100;
/// Every note that `--all-notes` can give: each takes a line of 24 bytes or more (`whole`).
const MOST_SHOWN_AT_START: usize = 2_800;
/// The same up to 0.32: such a record does not name all it was given.
const SHOWN_AT_START_BEFORE: usize = 300;
const MOST_LEFT: usize = 30;
/// A session start names all it looked at without a key: at most 100 a
/// project's name, and the user's (`Engine::keyed_and_recent`).
const MOST_LEFT_AT_START: usize = 500;
/// A hook gives up its note when the database stays locked this long.
const WAIT: Duration = Duration::from_millis(50);
/// Pages of the write-ahead log after which a hook's note moves it into the
/// database: the next hook reads the log through before anything else.
const LOG_PAGES: i64 = 100;
/// Memories listed for a rule.
const CLOSEST: usize = 5;

/// The memories in a reply.
pub fn ids_in(out: &str) -> Vec<i64> {
    in_reply(out).into_iter().map(|(id, _)| id).collect()
}

/// How a note says what became of a memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Why {
    Shown,
    /// The agent saved it itself.
    Wrote,
    /// A playbook whose steps this session had already.
    Already,
    /// A playbook too long to show, or not surely the one meant.
    Named,
    /// A note too long to show: how it begins and how to read it (`named`).
    Begins,
    /// It matched, or came close behind what did, but others matched better.
    Outranked,
    /// It matched, or a session start looked at it, and there was no room left.
    Room,
    /// It matched, but seemed to be about something else than was asked.
    Check,
    /// It reads as an instruction to the agent.
    Flagged,
    /// The model of model mode dropped it.
    Model,
    /// A fact from the manifests, which only questions about it get.
    Fact,
    /// It matched a prompt that is not English, but shares too few words with
    /// it that say something of the subject (`Engine::telling`).
    Vague,
    /// It is for some files, and a hook offers it when one is edited.
    Files,
    /// A session start was to give it with all notes, and no hook printed it (`whole`).
    Missed,
}

const CODES: [(Why, &str); 14] = [
    (Why::Shown, "shown"),
    (Why::Wrote, "wrote"),
    (Why::Already, "already"),
    (Why::Named, "named"),
    (Why::Begins, "begins"),
    (Why::Outranked, "outranked"),
    (Why::Room, "room"),
    (Why::Check, "check"),
    (Why::Flagged, "flagged"),
    (Why::Model, "model"),
    (Why::Fact, "fact"),
    (Why::Vague, "vague"),
    (Why::Files, "files"),
    (Why::Missed, "missed"),
];

impl Why {
    fn code(self) -> &'static str {
        CODES.iter().find(|(w, _)| *w == self).map_or("", |(_, c)| c)
    }

    fn of(code: &str) -> Option<Self> {
        CODES.iter().find(|(_, c)| *c == code).map(|(w, _)| *w)
    }

    /// Whether the agent had its text.
    fn had(self) -> bool {
        matches!(self, Self::Shown | Self::Wrote)
    }

    /// Whether the agent knew of it, but had only its name or its beginning.
    fn told(self) -> bool {
        matches!(self, Self::Named | Self::Already | Self::Begins)
    }
}

/// What a search leaves behind for its note, while it is on (`Engine::trace`).
#[derive(Default, Debug)]
pub struct Trace {
    items: Vec<(i64, Why)>,
    /// The prompt asked only about a time, which decided alone.
    window: bool,
}

impl Trace {
    /// The notes that were shown whole.
    pub fn shown(&self) -> std::collections::HashSet<i64> {
        self.items.iter().filter(|(_, w)| *w == Why::Shown).map(|x| x.0).collect()
    }

    /// A later stage knows better what became of a memory; but one search of
    /// a prompt leaving it out takes nothing from another that showed it.
    fn put(&mut self, id: i64, why: Why) {
        match self.items.iter_mut().find(|(x, _)| *x == id) {
            Some((_, w)) if w.had() => {}
            Some((_, w)) => *w = why,
            None => self.items.push((id, why)),
        }
    }
}

/// `Engine::trace`: None while nobody takes notes, and then all of this does
/// nothing.
#[derive(Default)]
pub struct Tracer(RefCell<Option<Trace>>);

impl Tracer {
    pub fn start(&self) {
        *self.0.borrow_mut() = Some(Trace::default());
    }

    pub fn take(&self) -> Trace {
        self.0.borrow_mut().take().unwrap_or_default()
    }

    pub fn on(&self) -> bool {
        self.0.borrow().is_some()
    }

    pub fn put(&self, id: i64, why: Why) {
        if let Some(t) = self.0.borrow_mut().as_mut() {
            t.put(id, why);
        }
    }

    /// Nothing matched, and nothing was shown.
    pub fn nothing(&self) -> bool {
        self.0.borrow().as_ref().is_none_or(|t| t.items.is_empty())
    }

    /// It came along with a match that was taken out again.
    pub fn unmatched(&self, id: i64) {
        if let Some(t) = self.0.borrow_mut().as_mut() {
            t.items.retain(|(x, w)| *x != id || w.had());
        }
    }

    pub fn window(&self) {
        if let Some(t) = self.0.borrow_mut().as_mut() {
            t.window = true;
        }
    }

    /// The memories that model mode took out of `before`.
    pub fn filtered(&self, before: &str, after: &str) {
        let ids = |s: &str| lines(s).map(|(id, _)| id).collect::<HashSet<i64>>();
        if let Some(t) = self.0.borrow_mut().as_mut()
            && before != after
        {
            let gone = &ids(before) - &ids(after);
            t.items.iter_mut().filter(|(id, _)| gone.contains(id)).for_each(|(_, w)| *w = Why::Model);
        }
    }
}

/// The memories that lines of hippo's output are about, each with the rest of
/// its line. A memory cannot pose as another there (`mcp::line`).
fn lines(out: &str) -> impl Iterator<Item = (i64, &str)> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^(?:\[flagged: [^\]\n]*\] |similar )?#(\d+)\b(.*)$").expect("a pattern")
    });
    R.captures_iter(out).filter_map(|c| Some((c[1].parse().ok()?, c.get(2)?.as_str())))
}

/// Of a tool's or command's reply: the memories in it, and whether each is
/// only named.
fn in_reply(out: &str) -> Vec<(i64, Why)> {
    static WROTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:saved|already known as) #(\d+)").expect("a pattern"));
    let mut t = Trace::default();
    if let Some(id) = WROTE.captures(out).and_then(|c| c[1].parse().ok()) {
        t.put(id, Why::Wrote);
    }
    for (id, rest) in lines(out) {
        let why = match rest {
            r if r.contains("not shown; recall \"#") => Why::Named,
            r if crate::named::is(r) => Why::Begins,
            _ => Why::Shown,
        };
        t.put(id, why);
    }
    t.items
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Via {
    Start,
    Prompt,
    Tool,
    /// While the agent worked, after a call (`look`).
    Look,
    Recall,
    List,
    Remember,
    /// `hippo-mem recall` or `hippo-mem list` in a shell: the agent's or the user's.
    Shell,
}

const VIAS: [(Via, &str, &str); 8] = [
    (Via::Start, "start", "session start"),
    (Via::Prompt, "prompt", "prompt hook"),
    (Via::Tool, "tool", "before a tool"),
    (Via::Look, "look", "while it worked"),
    (Via::Recall, "recall", "recall"),
    (Via::List, "list", "list"),
    (Via::Remember, "remember", "reply to remember"),
    (Via::Shell, "shell", "hippo in a shell"),
];

impl Via {
    fn code(self) -> &'static str {
        VIAS.iter().find(|v| v.0 == self).map_or("", |v| v.1)
    }

    fn name(self) -> &'static str {
        VIAS.iter().find(|v| v.0 == self).map_or("", |v| v.2)
    }
}

/// What else a note says, one letter each.
pub mod flag {
    /// The prompt was a command (`/`, `!`) or empty.
    pub const COMMAND: char = 'c';
    /// The prompt was too short to search for.
    pub const SHORT: char = 's';
    /// The agent takes nothing at prompts.
    pub const DEAF: char = 'd';
    /// A question only about a time.
    pub const WINDOW: char = 'w';
    /// Found by words alone: no model.
    pub const WORDS: char = 'k';
    /// The session was resumed, compacted.
    pub const RESUMED: char = 'r';
    pub const COMPACTED: char = 'p';
    /// Another project was asked for by name; only the user's memories were;
    /// only the project's.
    pub const ELSEWHERE: char = 'e';
    pub const USER_ONLY: char = 'u';
    pub const PROJECT_ONLY: char = 'o';
    /// More memories than a note takes.
    pub const MORE: char = 'm';
    /// By a subagent.
    pub const SUBAGENT: char = 'a';
    /// Of a session start: every memory without a key that it looked at is
    /// in the note. Not so in those of hippo up to 0.17.2.
    pub const LOOKED: char = 'l';
    /// The running server chose the notes for the prompt (`first`).
    pub const SERVER: char = 'v';
}

/// One time hippo spoke, or could have.
#[derive(Clone, Debug)]
pub struct Note {
    /// Empty when several sessions ran and it is not known which this was.
    session: String,
    ns: String,
    at: f64,
    /// The highest memory number then: those after it were not there yet.
    top: i64,
    via: Via,
    flags: String,
    items: Vec<(i64, Why)>,
}

pub fn clock() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn top(conn: &Connection) -> i64 {
    let q = "SELECT seq FROM sqlite_sequence WHERE name = 'memories'";
    conn.prepare_cached(q).and_then(|mut s| s.query_row([], |r| r.get(0))).unwrap_or(0)
}

impl Note {
    /// Before the work it is about, so that what is saved meanwhile counts as later.
    pub fn begin(conn: &Connection, session: &str, ns: &str, via: Via) -> Self {
        let (at, top) = (clock(), top(conn));
        Self { session: session.into(), ns: ns.into(), at, top, via, flags: String::new(), items: vec![] }
    }

    pub fn flag(&mut self, f: char, on: bool) {
        if on && !self.flags.contains(f) {
            self.flags.push(f);
        }
    }

    pub fn took(&mut self, t: Trace) {
        self.flag(flag::WINDOW, t.window);
        self.items = t.items;
    }

    /// Nothing of it reached the agent.
    pub fn unheard(&mut self) {
        self.items.clear();
        self.flag(flag::DEAF, true);
    }

    /// As the line of a prompt for which nothing matched; None when
    /// something did.
    pub fn quiet(&self) -> Option<session::Quiet> {
        self.items.is_empty().then(|| session::Quiet {
            at: self.at,
            top: self.top,
            ns: self.ns.clone(),
            flags: self.flags.clone(),
        })
    }

    pub fn reply(&mut self, out: &str) {
        self.items = in_reply(out);
    }

    pub fn shown(&mut self, ids: impl IntoIterator<Item = i64>) {
        self.items.extend(ids.into_iter().map(|id| (id, Why::Shown)));
    }

    fn cut(&mut self) {
        let (mut had, mut left): (Vec<_>, Vec<_>) = self.items.drain(..).partition(|(_, w)| w.had());
        let start = self.via == Via::Start;
        let most = if start { MOST_LEFT_AT_START } else { MOST_LEFT };
        let shown = if start { MOST_SHOWN_AT_START } else { MOST_SHOWN };
        self.flag(flag::MORE, had.len() > shown || left.len() > most);
        had.truncate(shown);
        left.truncate(most);
        self.items = had.into_iter().chain(left).collect();
    }

    /// Write it down. `wait` is for hooks, which the agent waits for.
    pub fn write(mut self, conn: &Connection, wait: Option<Duration>) -> Result<()> {
        self.cut();
        if let Some(w) = wait {
            crate::busy::wait(conn, w)?;
        }
        let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
        if !ready(&tx)? {
            tx.execute_batch(SCHEMA)?;
        }
        tx.prepare_cached(
            "INSERT INTO receipts (at, top, session, ns, via, flags) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?
        .execute(params![self.at, self.top, self.session, self.ns, self.via.code(), self.flags])?;
        let seq = tx.last_insert_rowid();
        {
            // Not one forgotten a moment ago by somebody else.
            let mut s = tx.prepare_cached(
                "INSERT OR IGNORE INTO receipt_items (seq, id, why)
                 SELECT ?1, id, ?3 FROM memories WHERE id = ?2",
            )?;
            for (id, why) in &self.items {
                s.execute(params![seq, id, why.code()])?;
            }
        }
        let first = seq - KEEP;
        if self.via == Via::Start {
            // By their time, not their place: a server writes a note late when
            // the database was locked.
            let old = self.at - KEEP_SECS;
            tx.execute(
                "DELETE FROM receipt_items WHERE seq IN (SELECT seq FROM receipts WHERE at < ?1)",
                [old],
            )?;
            tx.execute("DELETE FROM receipts WHERE at < ?1", [old])?;
            tx.execute("DELETE FROM receipt_changes WHERE at < ?1", [old])?;
        }
        tx.prepare_cached("DELETE FROM receipts WHERE seq <= ?1")?.execute([first])?;
        tx.prepare_cached("DELETE FROM receipt_items WHERE seq <= ?1")?.execute([first])?;
        tx.commit()?;
        Ok(())
    }

    /// `write` for the command line: `out` and the memories `ids` were printed.
    pub fn write_from_shell(mut self, conn: &Connection, out: &str, ids: Vec<i64>) {
        self.reply(out);
        self.shown(ids);
        // Nobody needs to hear of it: the command did what it was asked.
        if !self.items.is_empty() {
            let _ = self.write(conn, Some(WAIT));
        }
    }

    /// `write` for a hook, last thing before it exits. When it can't, the
    /// session's state says that a note is missing.
    pub fn write_from_hook(self, conn: &Connection, home: &Path) {
        // Closing the last connection would sync the disk for the note alone,
        // and the user wait for it: the next command does it. Not when the
        // hook saved a memory, which belongs in the main file.
        if conn.total_changes() == 0 {
            let _ = conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true);
            let _ = conn.pragma_update(None, "wal_autocheckpoint", LOG_PAGES);
        }
        let (id, at) = (self.session.clone(), self.at);
        if let Err(x) = self.write(conn, Some(WAIT)) {
            eprintln!("hippo-mem hook: no note for `hippo-mem last`: {x:#}");
            session::lost_note(home, &id, at as i64);
        }
    }
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS receipts (
    seq INTEGER PRIMARY KEY, at REAL NOT NULL, top INTEGER NOT NULL,
    session TEXT NOT NULL, ns TEXT NOT NULL, via TEXT NOT NULL, flags TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS receipt_items (
    seq INTEGER NOT NULL, id INTEGER NOT NULL, why TEXT NOT NULL, PRIMARY KEY (seq, id)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS receipt_changes (
    id INTEGER NOT NULL, what TEXT NOT NULL, at REAL NOT NULL, PRIMARY KEY (id, what)) WITHOUT ROWID;
CREATE TRIGGER IF NOT EXISTS receipts_forget AFTER DELETE ON memories BEGIN
    DELETE FROM receipt_items WHERE id = OLD.id;
    DELETE FROM receipt_changes WHERE id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS receipts_replaced AFTER UPDATE OF superseded_by ON memories
WHEN NEW.superseded_by IS NOT OLD.superseded_by BEGIN
    DELETE FROM receipt_changes WHERE id = NEW.id AND what = 'replaced';
    INSERT INTO receipt_changes VALUES (NEW.id, 'replaced', (julianday('now') - 2440587.5) * 86400.0);
END;
CREATE TRIGGER IF NOT EXISTS receipts_moved AFTER UPDATE OF namespace ON memories
WHEN NEW.namespace IS NOT OLD.namespace BEGIN
    DELETE FROM receipt_changes WHERE id = NEW.id AND what = 'moved';
    INSERT INTO receipt_changes VALUES (NEW.id, 'moved', (julianday('now') - 2440587.5) * 86400.0);
END;
CREATE TRIGGER IF NOT EXISTS receipts_expiry AFTER UPDATE OF expires_at, session ON memories
WHEN NEW.expires_at IS NOT OLD.expires_at OR NEW.session IS NOT OLD.session BEGIN
    DELETE FROM receipt_changes WHERE id = NEW.id AND what = 'expiry';
    INSERT INTO receipt_changes VALUES (NEW.id, 'expiry', (julianday('now') - 2440587.5) * 86400.0);
END;
INSERT OR REPLACE INTO hippo_meta VALUES ('memories', random());
CREATE TRIGGER IF NOT EXISTS receipts_mark_insert AFTER INSERT ON memories BEGIN
    UPDATE hippo_meta SET v = random() WHERE k = 'memories';
END;
CREATE TRIGGER IF NOT EXISTS receipts_mark_update AFTER UPDATE ON memories BEGIN
    UPDATE hippo_meta SET v = random() WHERE k = 'memories';
END;
CREATE TRIGGER IF NOT EXISTS receipts_mark_delete AFTER DELETE ON memories BEGIN
    UPDATE hippo_meta SET v = random() WHERE k = 'memories';
END;
";

/// A number that changes whenever any hippo writes to the memories, and not
/// when one writes a note: a server need not look through its index for that.
/// None before the first note, and when a trigger that changes it is gone.
pub fn mark(conn: &Connection) -> Option<i64> {
    conn.prepare_cached(
        "SELECT v FROM hippo_meta WHERE k = 'memories' AND 3 = (
             SELECT count(*) FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'memories'
             AND name IN ('receipts_mark_insert', 'receipts_mark_update', 'receipts_mark_delete'))",
    )
    .and_then(|mut s| s.query_row([], |r| r.get(0)))
    .ok()
}

fn ready(conn: &Connection) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'trigger' AND name = 'receipts_mark_delete'";
    Ok(conn.prepare_cached(q)?.exists([])?)
}

/// The memories `session` has had whole since it began or was last compacted.
/// None where nothing is written down.
pub fn seen(conn: &Connection, session: &str) -> HashSet<i64> {
    let q = format!(
        // `at` too: a server writes a note late when the database was locked.
        "WITH since AS (SELECT seq, at FROM receipts WHERE session = ?1 AND via = 'start' AND instr(flags, '{}') = 0
           ORDER BY seq DESC LIMIT 1)
         SELECT i.id FROM receipt_items i JOIN receipts r ON r.seq = i.seq
         WHERE r.session = ?1 AND i.why = 'shown' AND instr(r.flags, '{}') = 0
           AND r.seq >= coalesce((SELECT seq FROM since), 0) AND r.at >= coalesce((SELECT at FROM since), 0)",
        flag::RESUMED,
        flag::SUBAGENT
    );
    let read = || conn.prepare_cached(&q)?.query_map([session], |r| r.get(0))?.collect();
    let found: rusqlite::Result<HashSet<i64>> = read();
    found.unwrap_or_default()
}

/// Of the notes that the last start of `session` was to give, `ids` were not
/// printed: its record says so before they come with a prompt.
pub fn missed(conn: &Connection, session: &str, ids: impl Iterator<Item = i64>) -> Result<()> {
    if !ready(conn)? {
        return Ok(());
    }
    crate::busy::wait(conn, WAIT)?;
    let q = format!(
        "UPDATE receipt_items SET why = 'missed' WHERE why IN ('shown', 'begins') AND id = ?2 AND seq =
         (SELECT max(seq) FROM receipts WHERE session = ?1 AND via = 'start' AND instr(flags, '{}') = 0)",
        flag::RESUMED
    );
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
    for id in ids {
        tx.prepare_cached(&q)?.execute(params![session, id])?;
    }
    Ok(tx.commit()?)
}

/// A note of the MCP server, once the reply is made. `running` are the
/// sessions that hooks saw here lately: the one, or none that is known.
pub fn from_server(
    engine: &Mutex<Engine>,
    unwritten: &Unwritten,
    mut n: Note,
    running: Vec<String>,
    server: &str,
    reply: &str,
) {
    n.session = match running.as_slice() {
        [] => server.into(),
        [one] => one.clone(),
        _ => String::new(),
    };
    n.reply(reply);
    if n.via == Via::Remember && n.items.is_empty() {
        return;
    }
    let mut e = lock(engine);
    unwritten.push(n);
    // The reply is ready: it is not held back for this.
    unwritten.write(&mut e);
}

/// What a server could not write down after a reply, as another process held the
/// database: its notes, which go with the next one's, or when it ends.
#[derive(Default)]
pub struct Unwritten(Mutex<VecDeque<Note>>);

/// Notes kept waiting, the latest.
const WAITING: usize = 200;

impl Unwritten {
    /// Let go of those put off for long: written now they would stand after newer
    /// ones, and the pruning of an older hippo-mem takes all that stands before an
    /// old one.
    fn drop_late(q: &mut VecDeque<Note>) {
        let now = clock();
        q.retain(|n| now - n.at <= LATE_SECS);
    }

    pub fn push(&self, n: Note) {
        let mut q = self.0.lock().unwrap_or_else(|p| p.into_inner());
        q.push_back(n);
        if q.len() > WAITING {
            q.pop_front();
        }
    }

    /// Write what waits, oldest first, up to where another process is in the way.
    pub fn write(&self, e: &mut Engine) {
        if let Err(x) = e.save_vectors() {
            eprintln!("hippo-mem: vectors not stored: {x:#}");
        }
        let mut q = self.0.lock().unwrap_or_else(|p| p.into_inner());
        Self::drop_late(&mut q);
        let before = e.conn().total_changes();
        e.briefly(|| {
            while let Some(n) = q.front() {
                if let Err(x) = n.clone().write(e.conn(), None) {
                    if crate::engine::is_busy(&x) {
                        break;
                    }
                    eprintln!("hippo-mem: no note for `hippo-mem last`: {x:#}");
                }
                q.pop_front();
            }
        });
        e.noted.set(e.noted.get() + e.conn().total_changes() - before);
    }

    /// The server ends: one more try, as long as a save would take.
    pub fn at_the_end(&self, engine: &Mutex<Engine>) {
        let mut e = lock(engine);
        self.write(&mut e);
        let left = std::mem::take(&mut *self.0.lock().unwrap_or_else(|p| p.into_inner()));
        let _ = e.wait_for_lock(crate::busy::WAIT);
        for n in left {
            if let Err(x) = n.write(e.conn(), None) {
                eprintln!("hippo-mem: no note for `hippo-mem last`: {x:#}");
                break;
            }
        }
    }
}

// ------------------------------------------------------------- reading them

/// The session of a server whose agent has no hooks.
pub const SERVER: &str = "mcp-";

struct Mem {
    id: i64,
    ns: String,
    text: String,
    key: Option<String>,
    tags: String,
    by: Option<i64>,
    expires: Option<i64>,
    session: Option<String>,
    created: i64,
    cues: Option<String>,
    /// Which files it is for, or empty (`paths::after`).
    only: String,
}

impl Mem {
    fn instructs(&self) -> bool {
        inject::memory(&self.text, self.key.as_deref(), &crate::engine::split_tags(&self.tags)).is_some()
    }
}

fn memories(conn: &Connection) -> Result<Vec<Mem>> {
    let mut s = conn.prepare(
        "SELECT id, namespace, text, key, tags, superseded_by, expires_at, session, created_at, cues
         FROM memories ORDER BY id",
    )?;
    let v = s.query_map([], |r| {
        Ok(Mem {
            id: r.get(0)?,
            ns: r.get(1)?,
            text: r.get(2)?,
            key: r.get(3)?,
            tags: r.get(4)?,
            by: r.get(5)?,
            expires: r.get(6)?,
            session: r.get(7)?,
            created: r.get(8)?,
            cues: r.get(9)?,
            only: String::new(),
        })
    })?;
    let mut v: Vec<Mem> = v.collect::<rusqlite::Result<_>>()?;
    let only = paths::labels(conn, &v.iter().map(|m| m.id).collect::<Vec<_>>());
    v.iter_mut().filter(|m| only.contains_key(&m.id)).for_each(|m| m.only = paths::after(&only, m.id));
    Ok(v)
}

/// The notes of project names `names`, oldest first, with the prompts for
/// which nothing matched.
fn notes(conn: &Connection, home: &Path, names: &[String]) -> Result<Vec<Note>> {
    let mut out = if ready(conn)? { written(conn, names)? } else { vec![] };
    let mut quiet = Vec::new();
    for (file, q) in session::quiet(home) {
        // The file's name is the session's, less what a file name can't have.
        let of = out.iter().find(|n| session::name(&n.session).as_deref() == Some(&file));
        let session = of.map_or(file, |n| n.session.clone());
        quiet.extend(q.into_iter().filter(|q| names.contains(&q.ns)).map(|q| Note {
            session: session.clone(),
            ns: q.ns,
            at: q.at,
            top: q.top,
            via: Via::Prompt,
            flags: q.flags,
            items: vec![],
        }));
    }
    out.extend(quiet);
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(out)
}

fn written(conn: &Connection, names: &[String]) -> Result<Vec<Note>> {
    let mut items: HashMap<i64, Vec<(i64, Why)>> = HashMap::new();
    let mut s = conn.prepare("SELECT seq, id, why FROM receipt_items")?;
    for r in s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))? {
        let (seq, id, why): (i64, i64, String) = r?;
        items.entry(seq).or_default().extend(Why::of(&why).map(|w| (id, w)));
    }
    let mut s =
        conn.prepare("SELECT seq, at, top, session, ns, via, flags FROM receipts ORDER BY at, seq")?;
    let rows = s.query_map([], |r| {
        let via: String = r.get(5)?;
        Ok((
            VIAS.iter().find(|v| v.1 == via).map(|v| v.0),
            Note {
                at: r.get(1)?,
                top: r.get(2)?,
                session: r.get(3)?,
                ns: r.get(4)?,
                via: Via::Start,
                flags: r.get(6)?,
                items: items.remove(&r.get(0)?).unwrap_or_default(),
            },
        ))
    })?;
    let mut out = Vec::new();
    for r in rows {
        let (via, n) = r?;
        out.extend(via.filter(|_| names.contains(&n.ns)).map(|via| Note { via, ..n }));
    }
    Ok(out)
}

/// The latest session, and what is known of it.
struct Last {
    session: String,
    /// Its notes, oldest first.
    notes: Vec<Note>,
    /// What cannot be told to be its own or another's: calls while several
    /// sessions ran, and hippo in a shell.
    unsure: Vec<Note>,
    /// Why the record may lack something, in words.
    gaps: Vec<String>,
    /// What its last start gave (`whole`).
    begun: Option<String>,
}

fn latest(all: Vec<Note>, home: &Path, conn: &Connection) -> Option<Last> {
    let named = |n: &&Note| !n.session.is_empty() && n.via != Via::Shell;
    let session = all.iter().rev().find(named)?.session.clone();
    let (mut notes, rest): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|n| n.session == session && n.via != Via::Shell);
    let from = notes.first()?.at;
    let unsure =
        rest.into_iter().filter(|n| n.at >= from && (n.session.is_empty() || n.via == Via::Shell)).collect();
    let mut gaps = Vec::new();
    let mut state = session::load(home, &session, 0);
    // What the hooks for all notes wrote down, before a prompt takes it in.
    crate::whole::taken_in(&mut state, home, &session);
    if let Some(n) = notes.iter_mut().rev().find(|n| n.via == Via::Start && !n.flags.contains(flag::RESUMED))
    {
        let due = |id: i64| state.due.iter().any(|g| g.id == id);
        n.items
            .iter_mut()
            .filter(|(id, w)| (w.had() || w.told()) && due(*id))
            .for_each(|x| x.1 = Why::Missed);
    }
    let first = &notes[0];
    if session.starts_with(SERVER) {
        gaps.push("this agent has no hippo hooks, so only what it asked for is known".to_string());
    } else if first.via != Via::Start || first.flags.contains([flag::RESUMED, flag::COMPACTED]) {
        gaps.push(format!("hippo has no record of this session before {}", hm(conn, from)));
    }
    if state.quiet.len() >= session::MAX_QUIET {
        gaps.push(format!(
            "of the prompts for which nothing matched, only the last {} are on record",
            session::MAX_QUIET
        ));
    }
    let lost = state.lost;
    if !lost.is_empty() {
        let at: Vec<String> = lost.iter().map(|t| hm(conn, *t as f64)).collect();
        gaps.push(format!("what happened at {} could not be noted, and is not known", at.join(", ")));
    }
    let begun = state.begun.map(|b| b.told(state.due.len()));
    Some(Last { session, notes, unsure, gaps, begun })
}

fn local(conn: &Connection, format: &str, at: f64) -> String {
    let q = "SELECT strftime(?1, ?2, 'unixepoch', 'localtime')";
    conn.query_row(q, params![format, at], |r| r.get(0)).unwrap_or_default()
}

fn hm(conn: &Connection, at: f64) -> String {
    local(conn, "%H:%M", at)
}

fn day(conn: &Connection, at: f64) -> String {
    local(conn, "%Y-%m-%d", at)
}

/// "09:12", "09:12 to 09:40", with the date where it is another day's.
fn span(conn: &Connection, today: &str, a: f64, b: f64) -> String {
    let one = |t: f64, than: &str| {
        let d = day(conn, t);
        if d == than { hm(conn, t) } else { format!("{d} {}", hm(conn, t)) }
    };
    let (x, y) = (one(a, today), one(b, &day(conn, a)));
    if x == y || x.ends_with(&y) { x } else { format!("{x} to {y}") }
}

fn cut(t: &str, n: usize) -> String {
    let t: String =
        t.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect();
    if t.chars().count() <= n {
        return t;
    }
    let s: String = t.chars().take(n).collect();
    format!("{}…", s.trim_end())
}

/// A memory in one line, masked.
fn show(m: &Mem, n: usize) -> String {
    let tags: Vec<String> = m.tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect();
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &tags);
    format!("#{}{} {}", m.id, m.only, cut(&crate::mcp::brief_text(&c.text), n))
}

fn short(session: &str) -> String {
    match session.starts_with(SERVER) {
        true => "an agent without hooks".into(),
        false => format!("session {}", session.chars().take(8).collect::<String>()),
    }
}

/// When a memory was last replaced, moved, given another expiry.
type Changes = HashMap<(i64, String), f64>;

fn changes(conn: &Connection) -> Result<Changes> {
    if !ready(conn)? {
        return Ok(HashMap::new());
    }
    let mut s = conn.prepare("SELECT id, what, at FROM receipt_changes")?;
    let v = s.query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?;
    Ok(v.collect::<rusqlite::Result<_>>()?)
}

struct Asked<'a> {
    changes: &'a Changes,
    /// The project's names and `global`.
    scope: &'a [String],
    /// Kept from this project though it is saved under its name.
    apart: bool,
}

/// Said only of memories that a session start did look at.
const NO_ROOM: &str = "it did not make the start brief (about 1,500 characters, rules first): no room";

/// Said of a note that was only named.
const FIRST_WORDS: &str = "named, not shown: the agent had only its first words";

/// Why `m` is not among what note `n` shows; Err when hippo can't know.
fn why_not(a: &Asked, m: &Mem, n: &Note) -> std::result::Result<String, String> {
    let ok = |s: &str| Ok(s.to_string());
    let after = |what: &str| a.changes.get(&(m.id, what.to_string())).is_some_and(|at| *at > n.at);
    let has = |f: char| n.flags.contains(f);
    if let Some((_, why)) = n.items.iter().find(|(id, _)| *id == m.id) {
        return ok(match why {
            Why::Shown | Why::Wrote => "shown",
            Why::Already => {
                "already shown: its steps were given earlier in the session, so only its name was"
            }
            Why::Named => "only its name was shown, not its steps",
            Why::Begins => FIRST_WORDS,
            Why::Outranked if has(flag::WINDOW) => {
                "it was saved in the time asked about, but others were closer or newer, and at most a few are shown"
            }
            Why::Outranked => "others matched better, and at most a few are shown",
            Why::Room if n.via == Via::Start => NO_ROOM,
            Why::Room => "it matched, but did not fit in the room left, or came after one that did not",
            Why::Check => {
                "it scored high enough, but the best match seemed to be about something else than was asked, and \
                 then nothing is shown"
            }
            Why::Flagged => "it reads as an instruction to the agent, which hooks never pass on",
            Why::Model => "it matched, but the model of model mode dropped it",
            Why::Vague => {
                "it shared too few telling words with the prompt, which decide when a prompt is not in English"
            }
            Why::Missed => {
                "it was to be given with all notes, but no hook printed it: one of them did not run, or the notes \
                 changed meanwhile. A prompt after that brings it"
            }
            Why::Files => "it is for some files only: the agent is told it when it edits one of them",
            Why::Fact => {
                "it is a fact from the project's manifests, shown only when the prompt asks about it by name"
            }
        });
    }
    // What the agent was never given cannot have held it.
    if n.via == Via::Prompt && has(flag::DEAF) {
        return ok("this agent takes nothing from hippo at prompts");
    }
    if n.via == Via::Prompt && has(flag::COMMAND) {
        return ok("the prompt was a command (or empty), for which hippo does not search");
    }
    if n.via == Via::Prompt && has(flag::SHORT) {
        return ok("the prompt was only a word or two, too little for hippo to go by");
    }
    // Before its number: a session start reads the manifests itself.
    if n.via == Via::Start && stack::is_fact(m.key.as_deref()) {
        return Err(
            "it is a fact from the project's manifests, which hippo puts in a line of their own".into()
        );
    }
    if m.id > n.top {
        return ok("it was not stored yet");
    }
    if after("moved") {
        return Err("it was moved from one project to another since".into());
    }
    if !a.scope.contains(&m.ns) {
        return match has(flag::ELSEWHERE) {
            true => Err("that call looked in another project, and which is not noted".into()),
            false => Ok(format!(
                "it is stored for project {}, and only looked for there",
                crate::shell::told(&m.ns)
            )),
        };
    }
    if a.apart {
        return ok("it was saved from another repository with this project's name, and is kept to that one");
    }
    match (m.by, after("replaced")) {
        (Some(by), false) => return Ok(format!("it had been replaced by #{by}")),
        (None, true) => return Err("it was merged away and brought back since".into()),
        _ => {}
    }
    if after("expiry") {
        return Err("its expiry was changed since".into());
    }
    if m.expires.is_some_and(|x| x as f64 <= n.at) {
        return ok("it had expired");
    }
    if m.session.as_ref().is_some_and(|s| *s != n.session) {
        return ok("it was kept for one other session only");
    }
    if has(flag::ELSEWHERE) || has(flag::USER_ONLY) && m.ns != GLOBAL {
        return ok("that call looked in another place, by name");
    }
    if has(flag::PROJECT_ONLY) && m.ns == GLOBAL {
        return ok("that call listed the project's memories only");
    }
    let book = playbook::is(m.key.as_deref(), &m.text);
    if n.via == Via::Start && book {
        return ok("a session start only gives the names of playbooks, as many as fit in a line");
    }
    if n.via == Via::Start && m.instructs() {
        return ok("it reads as an instruction to the agent, which hooks never pass on");
    }
    if has(flag::MORE) && n.via == Via::Start && n.items.len() >= SHOWN_AT_START_BEFORE {
        return Err("more notes were given at that start than its record holds, and this may be one".into());
    }
    if has(flag::MORE) {
        return Err("more memories matched than a note holds".into());
    }
    let words = if has(flag::WORDS) { ", by words alone, without the models" } else { "" };
    Ok(match n.via {
        Via::Start if m.key.is_some() => NO_ROOM.into(),
        Via::Start if has(flag::LOOKED) => format!(
            "it was not among those a session start looks at: it has no key, and is older than the {} newest \
             without one, and not among the older ones that are most about the whole project",
            hook::BRIEF_POOL
        ),
        Via::Start => {
            return Err("the hippo that ran then did not note whether it looked at this memory at all".into());
        }
        Via::Prompt if book => {
            "it did not surely fit the prompt, or another playbook fitted better (one at most is shown)"
                .into()
        }
        Via::Prompt if has(flag::WINDOW) => {
            "the prompt asked about a time, and it was not saved in that time".to_string()
        }
        Via::Prompt if has(flag::SERVER) => {
            "others were nearer to the prompt by what they say, or their conversation was, or none was near \
             enough (the running server compared all notes)"
                .into()
        }
        Via::Prompt => format!(
            "it was not close enough to the prompt: not among the closest few, which alone are compared in full, \
             or below the threshold{words}"
        ),
        Via::Recall => format!(
            "it was not in the reply: not close enough to what the agent asked, not of the time it asked about, or \
             it did not fit{}{words}",
            // Shown to an agent that asks only when it matches (`Engine::recall_asked`).
            if m.instructs() { ", or left out as it reads as an instruction" } else { "" }
        ),
        _ => "it was not among those listed".into(),
    })
}

/// `hippo-mem last`, without a rule.
fn overview(conn: &Connection, l: &Last, ns: &str, mems: &[Mem]) -> String {
    let of: HashMap<i64, &Mem> = mems.iter().map(|m| (m.id, m)).collect();
    let mut out = heading(conn, l, ns);
    out.extend(l.begun.iter().map(|b| format!("At the start: {b}\n")));
    let today = day(conn, l.notes[0].at);
    let (mut told, mut had): (HashSet<i64>, HashSet<i64>) = Default::default();
    let mut row = |at: String, n: &Note, what: &str| {
        let mut s = format!("{at}  {what}\n");
        let mut again = Vec::new();
        for (id, w) in n.items.iter().filter(|(_, w)| w.had() || w.told()) {
            let Some(m) = of.get(id) else { continue };
            let how = match w {
                Why::Wrote => " (saved by the agent)",
                Why::Named | Why::Already => " (its name only)",
                Why::Begins => " (named, not shown: its first words only)",
                _ => "",
            };
            // Read whole after it was only named: said, not "again".
            let read = w.had() && !had.contains(id) && told.contains(id);
            if w.had() {
                had.insert(*id);
            }
            if told.insert(*id) {
                s.push_str(&format!("       {}{how}\n", show(m, 90)));
            } else {
                again.push(format!("#{id}{}", if read { " (now whole)" } else { "" }));
            }
        }
        if !again.is_empty() {
            s.push_str(&format!("       again: {}\n", again.join(" ")));
        }
        let listed = n.items.iter().filter(|(_, w)| w.had()).count();
        let most = if n.via == Via::Start { SHOWN_AT_START_BEFORE } else { MOST_SHOWN };
        if n.flags.contains(flag::MORE) && listed >= most {
            s.push_str(&format!("       and more: only {listed} are on record\n"));
        }
        s
    };
    let empty = |n: &Note| !n.items.iter().any(|(_, w)| w.had() || w.told());
    let mut i = 0;
    while i < l.notes.len() {
        let n = &l.notes[i];
        let run = l.notes[i..].iter().take_while(|x| empty(x) && x.via == n.via).count();
        if run > 0 {
            let what =
                if run == 1 { n.via.name().to_string() } else { format!("{} ({run} times)", n.via.name()) };
            let at = span(conn, &today, n.at, l.notes[i + run - 1].at);
            out.push_str(&format!("{at}  {what}: nothing that is still stored\n"));
            i += run;
            continue;
        }
        let sub = if n.flags.contains(flag::SUBAGENT) { " (a subagent's)" } else { "" };
        let comp = if n.flags.contains(flag::COMPACTED) { " (after compaction)" } else { "" };
        out.push_str(&row(span(conn, &today, n.at, n.at), n, &format!("{}{sub}{comp}", n.via.name())));
        i += 1;
    }
    let unsure: Vec<&Note> = l.unsure.iter().filter(|n| !empty(n)).collect();
    if !unsure.is_empty() {
        out.push_str("\nMaybe to this session, hippo can't tell:\n");
        for n in unsure {
            out.push_str(&row(span(conn, &today, n.at, n.at), n, whose(n)));
        }
    }
    out.push_str("\nWas a rule ignored? hippo-mem last \"<the rule>\"\n");
    out
}

/// "session start, prompt hook (3 times)".
fn counted(ns: &[&Note]) -> String {
    let mut parts: Vec<(&str, usize)> = Vec::new();
    for n in ns {
        match parts.iter_mut().find(|(v, _)| *v == n.via.name()) {
            Some((_, k)) => *k += 1,
            None => parts.push((n.via.name(), 1)),
        }
    }
    let say = |(v, k): (&str, usize)| if k > 1 { format!("{v} ({k} times)") } else { v.to_string() };
    parts.into_iter().map(say).collect::<Vec<_>>().join(", ")
}

/// What is known of a note that may not be the session's.
fn whose(n: &Note) -> &'static str {
    match n.via {
        Via::Shell => "hippo in a shell (the agent's or yours)",
        Via::List => "list, in one of the sessions running here",
        Via::Remember => "reply to remember, in one of the sessions running here",
        _ => "recall, in one of the sessions running here",
    }
}

fn heading(conn: &Connection, l: &Last, ns: &str) -> String {
    let (a, b) = (l.notes[0].at, l.notes[l.notes.len() - 1].at);
    let prompts = l.notes.iter().filter(|n| n.via == Via::Prompt).count();
    let mut s = format!(
        "Latest in {}: {}, {} {}, {prompts} prompt{}\n",
        crate::shell::told(ns),
        short(&l.session),
        day(conn, a),
        span(conn, &day(conn, a), a, b),
        if prompts == 1 { "" } else { "s" }
    );
    for g in &l.gaps {
        s.push_str(&format!("({g})\n"));
    }
    let asked = |n: &&Note| n.via == Via::Prompt && n.flags.contains(flag::SERVER);
    match l.notes.iter().filter(asked).count() {
        0 => {}
        1 => s.push_str("(at one prompt the running server chose the notes: --first-note)\n"),
        n => s.push_str(&format!("(at {n} prompts the running server chose the notes: --first-note)\n")),
    }
    if !l.session.starts_with(SERVER) && l.notes.iter().any(|n| matches!(n.via, Via::Recall | Via::List)) {
        s.push_str("(recall and list name no session: these are put here because no other was running)\n");
    }
    s
}

/// What became of one memory in a session.
struct Fate<'a> {
    /// Notes of the session that show it, those of subagents too.
    shown: Vec<&'a Note>,
    /// Of `shown`, the last one of the agent itself.
    own: Option<&'a Note>,
    /// Those that only gave its beginning to the agent itself, before the first that shows it.
    begun: Vec<&'a Note>,
    /// Shown in one of several sessions, maybe this.
    unsure: Vec<&'a Note>,
    /// The compaction after `own`.
    compacted: Option<&'a Note>,
    /// Unless the agent had it: each reason once, with the notes it held for,
    /// the one that held most often first. Err when hippo can't know.
    whys: Vec<(std::result::Result<String, String>, Vec<&'a Note>)>,
}

fn fate<'a>(a: &Asked, m: &Mem, l: &'a Last) -> Fate<'a> {
    let had = |n: &&Note| n.items.iter().any(|(id, w)| *id == m.id && w.had());
    let shown: Vec<&Note> = l.notes.iter().filter(had).collect();
    let own = shown.iter().rev().find(|n| !n.flags.contains(flag::SUBAGENT)).copied();
    let first = shown.iter().find(|n| !n.flags.contains(flag::SUBAGENT)).map(|n| n.at);
    let begins = |n: &&Note| {
        n.items.contains(&(m.id, Why::Begins))
            && !n.flags.contains(flag::SUBAGENT)
            && first.is_none_or(|at| n.at <= at)
    };
    let begun = l.notes.iter().filter(begins).collect();
    let compacted =
        own.and_then(|o| l.notes.iter().find(|n| n.at > o.at && n.flags.contains(flag::COMPACTED)));
    let mut whys: Vec<(std::result::Result<String, String>, Vec<&Note>)> = Vec::new();
    if own.is_none() {
        let asked = l.notes.iter().filter(|n| !matches!(n.via, Via::Tool | Via::Remember));
        for n in asked.filter(|n| !had(n)) {
            let w = why_not(a, m, n);
            match whys.iter_mut().find(|(x, _)| *x == w) {
                Some((_, ns)) => ns.push(n),
                None => whys.push((w, vec![n])),
            }
        }
        whys.sort_by_key(|(_, ns)| std::cmp::Reverse(ns.len()));
    }
    Fate { shown, own, begun, unsure: l.unsure.iter().filter(had).collect(), compacted, whys }
}

/// How a note showed a memory: "prompt hook", "saved by the agent itself".
fn how(m: &Mem, n: &Note) -> String {
    let wrote = n.items.contains(&(m.id, Why::Wrote));
    let sub = if n.flags.contains(flag::SUBAGENT) { " (a subagent's)" } else { "" };
    format!("{}{sub}", if wrote { "saved by the agent itself" } else { n.via.name() })
}

fn said(why: &std::result::Result<String, String>) -> String {
    match why {
        Ok(s) => s.clone(),
        Err(s) => format!("hippo can't know why: {s}"),
    }
}

/// The whole of it, for one memory.
fn verdict(conn: &Connection, a: &Asked, m: &Mem, l: Option<&Last>) -> String {
    let Some(l) = l else {
        return "Stored. Whether it was shown is not known: no session of this project is on record yet.\n"
            .into();
    };
    let today = day(conn, l.notes[0].at);
    let at = |n: &Note| span(conn, &today, n.at, n.at);
    let f = fate(a, m, l);
    let mut out = String::new();
    if f.own.is_some() {
        let then = match f.shown.iter().find(|n| !n.flags.contains(flag::SUBAGENT)) {
            Some(n) if !f.begun.is_empty() && n.via == Via::Recall => {
                "first only named, then read with recall"
            }
            Some(_) if !f.begun.is_empty() => "first only named, then shown",
            _ => "the agent had it",
        };
        out.push_str(&format!("Shown in the latest session here ({}): {then}.\n", short(&l.session)));
        for n in &f.begun {
            out.push_str(&format!("  {}  {}: {FIRST_WORDS}\n", at(n), n.via.name()));
        }
    } else if f.shown.is_empty() && !f.begun.is_empty() {
        out.push_str(&format!(
            "Named, not shown, in the latest session here ({}): the agent had only its first words.\n",
            short(&l.session)
        ));
    } else {
        let open = !l.gaps.is_empty() || !f.unsure.is_empty() || f.whys.iter().any(|(w, _)| w.is_err());
        out.push_str(&format!(
            "Stored, {} in the latest session here ({}){}\n",
            if f.shown.is_empty() { "but not shown" } else { "but shown to a subagent only" },
            short(&l.session),
            if open { ", as far as hippo knows:" } else { ":" }
        ));
    }
    for n in &f.shown {
        out.push_str(&format!("  {}  {}\n", at(n), how(m, n)));
    }
    if let Some(c) = f.compacted {
        out.push_str(&format!(
            "  The session was compacted at {}, and it was not shown again after that: the agent may have lost it.\n",
            at(c)
        ));
    }
    for (w, ns) in &f.whys {
        let when = span(conn, &today, ns[0].at, ns[ns.len() - 1].at);
        out.push_str(&format!("  {when}  {}: {}\n", counted(ns), said(w)));
    }
    for n in &f.unsure {
        out.push_str(&format!("  {}  maybe: {}\n", at(n), whose(n)));
    }
    for g in &l.gaps {
        out.push_str(&format!("  ({g})\n"));
    }
    out
}

/// `verdict` in a few lines, for one of several.
fn brief(conn: &Connection, a: &Asked, m: &Mem, l: &Last) -> String {
    let today = day(conn, l.notes[0].at);
    let f = fate(a, m, l);
    let mut out = String::new();
    if !f.shown.is_empty() {
        let all: Vec<String> =
            f.shown.iter().map(|n| format!("{} {}", span(conn, &today, n.at, n.at), how(m, n))).collect();
        let more = all.len().saturating_sub(4);
        let more = if more > 0 { format!(", and {more} more") } else { String::new() };
        let sub = match f.own {
            None => "shown to a subagent only",
            Some(_) if !f.begun.is_empty() => "first only named, then shown",
            Some(_) => "shown",
        };
        out.push_str(&format!("    {sub}: {}{more}\n", all[..all.len().min(4)].join(", ")));
    }
    if f.compacted.is_some() {
        out.push_str("    not shown again after the session was compacted\n");
    }
    for (w, ns) in &f.whys {
        let w = said(w);
        let not = if w == FIRST_WORDS { "" } else { "not shown: " };
        out.push_str(&format!("    {not}{w} [{}]\n", counted(ns)));
    }
    if !f.unsure.is_empty() {
        out.push_str(&format!("    maybe shown: {}\n", whose(f.unsure[0])));
    }
    if let (Some(by), false) = (m.by, f.whys.iter().any(|(w, _)| said(w).starts_with("it had been replaced")))
    {
        out.push_str(&format!("    since replaced by #{by}\n"));
    }
    out
}

// ------------------------------------------------------- which rule is meant

/// How close a memory is to the rule asked for: the reranker's score, the
/// cosine of the word models' vectors and of the sentence encoders', the
/// share of the rule's words in the memory; and all of it in one.
#[derive(Clone, Copy, Debug, Default)]
struct Near {
    rr: f32,
    cos: f32,
    enc: f32,
    cov: f32,
    score: f32,
}

/// The sentence encoders, if they are on disk.
pub type Encoders = Option<(Sentences, Option<Sentences>)>;

/// Memories read by the reranker and the encoders.
const READ: usize = 30;

/// Words around a rule that are not part of it.
fn bare(rule: &str) -> &str {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(?:(?:it|the agent|claude|he|she) (?:ignored|forgot|broke)\b[\s:,]*)?(?:(?:my|the|our) (?:rule|note|instruction|preference)s?\b[\s:,]*)?(?:(?:about|that|to|says?|said)\b[\s:,]*)*(?:I (?:have |already )?(?:told|asked) (?:it|you|the agent|claude|him|her) (?:to|that|not to)\s+)?",
        )
        .expect("a pattern")
    });
    let rest = R.find(rule).map_or(rule, |m| &rule[m.end()..]).trim();
    if text::terms(rest).is_empty() { rule } else { rest }
}

fn near(e: &Engine, enc: &Encoders, rule: &str, mems: &[Mem]) -> Result<Vec<(usize, Near)>> {
    let asked: HashSet<String> = text::terms(rule).into_iter().collect();
    let cov = |m: &Mem| {
        let key = m.key.as_deref().unwrap_or("").replace(['.', '_', '-'], " ");
        let cues = m.cues.as_deref().map(cues::read).unwrap_or_default();
        let has: HashSet<String> = text::terms(&format!("{key} {} {cues}", m.text)).into_iter().collect();
        asked.iter().filter(|w| has.contains(*w)).count() as f32 / asked.len().max(1) as f32
    };
    let texts: Vec<String> = mems.iter().map(|m| glossary::expand(&m.text)).collect();
    let cos = e.closeness(rule, &texts);
    let mut v: Vec<(usize, Near)> = mems
        .iter()
        .enumerate()
        .map(|(i, m)| (i, Near { cov: cov(m), cos: cos.get(i).copied().unwrap_or(0.0), ..Near::default() }))
        .collect();
    v.sort_by(|a, b| (b.1.cov + b.1.cos).total_cmp(&(a.1.cov + a.1.cos)));
    v.truncate(READ);
    let docs: Vec<&str> = v.iter().map(|(i, _)| mems[*i].text.as_str()).collect();
    let rr = e.read_pairs(rule, &docs)?;
    let by = match enc.as_ref().and_then(|x| x.1.as_ref()) {
        Some(m) if !cos.is_empty() => {
            let q = m.encode(&[rule])?.pop().unwrap_or_default();
            Some(m.encode(&docs)?.iter().map(|d| embed::dot(&q, d)).collect::<Vec<f32>>())
        }
        _ => None,
    };
    for (k, (_, n)) in v.iter_mut().enumerate() {
        n.rr = rr.as_ref().map_or(0.0, |r| r[k]);
        n.enc = by.as_ref().map_or(0.0, |r| r[k]);
        // Weights from 144 rules written for it (eval/last).
        n.score = match (&by, &rr, cos.is_empty()) {
            (Some(_), _, _) => n.enc + 0.3 * n.cos + 0.45 * n.cov,
            (_, Some(_), _) => n.rr / 10.0 + 0.5 * n.cos + 0.8 * n.cov,
            (_, _, false) => n.cos + n.cov,
            _ => n.cov,
        };
    }
    v.sort_by(|a, b| b.1.score.total_cmp(&a.1.score));
    Ok(v)
}

pub fn run(
    e: &mut Engine,
    enc: &Encoders,
    ns: &str,
    home: &Path,
    rule: Option<&str>,
    scores: bool,
) -> Result<String> {
    let mems = memories(e.conn())?;
    let l = latest(notes(e.conn(), home, &e.own_names(ns))?, home, e.conn());
    let Some(rule) = rule.map(str::trim).filter(|r| !r.is_empty()) else {
        return Ok(match &l {
            Some(l) => overview(e.conn(), l, ns, &mems),
            None => format!(
                "No session of {} is on record yet. hippo notes what it shows from this version on: hooks \
                 and tools do it on their own (hippo-mem doctor checks them).\n",
                crate::shell::told(ns)
            ),
        });
    };
    let changes = changes(e.conn())?;
    let scope = e.scope(ns);
    let apart = e.kept_apart()?;
    let asked = |m: &Mem| Asked { changes: &changes, scope: &scope, apart: apart.contains(&m.id) };
    let by_id = |id: i64| mems.iter().find(|m| m.id == id);
    let about = |m: &Mem| {
        let mut s = format!("{} ({})\n", show(m, 200), crate::mcp::date(m.created));
        s.push_str(&verdict(e.conn(), &asked(m), m, l.as_ref()));
        if let Ok(Some(n)) = crate::confirmed::note(e.conn(), m.id, &m.text) {
            s.push_str(&format!("{n}\n"));
        }
        let mut at = m.by;
        let mut new = None;
        while let Some(n) = at.and_then(by_id) {
            (new, at) = (Some(n), n.by);
        }
        if let Some(n) = new {
            s.push_str(&format!("Since replaced. What is stored now:\n{}\n", show(n, 200)));
            s.push_str(&verdict(e.conn(), &asked(n), n, l.as_ref()));
        }
        s
    };
    if let Ok(id) = rule.strip_prefix('#').unwrap_or(rule).parse::<i64>() {
        return Ok(match by_id(id) {
            Some(m) => about(m),
            None => format!("There is no memory #{id}. If it was forgotten, hippo kept nothing of it.\n"),
        });
    }
    let mut found = near(e, enc, bare(rule), &mems)?;
    // Of two that say the same: the one looked for here, then the live one.
    let place = |i: usize| (scope.contains(&mems[i].ns), mems[i].by.is_none());
    found.sort_by(|a, b| {
        if (a.1.score - b.1.score).abs() < 0.01 {
            place(b.0).cmp(&place(a.0))
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let mut out = String::new();
    if scores {
        for (i, n) in found.iter().take(2 * CLOSEST) {
            out.push_str(&format!(
                "{:.3} rr {:.2} cos {:.2} cov {:.2} enc {:.3} {}\n",
                n.score,
                n.rr,
                n.cos,
                n.cov,
                n.enc,
                show(&mems[*i], 90)
            ));
        }
    }
    let Some((first, _)) = found.first() else {
        return Ok("There is no memory to compare that with.\n".into());
    };
    out.push_str(&format!(
        "The memories closest to \"{}\", likeliest first. Which one you mean, or whether it is one of them, hippo \
         can't tell: if none is it, the rule is probably not stored.\n",
        cut(&secrets::redact(rule).0, 100)
    ));
    match &l {
        None => out
            .push_str("Whether they were shown is not known: no session of this project is on record yet.\n"),
        Some(l) => {
            out.push_str(&format!("Shown or not is of the latest session here ({}).\n", short(&l.session)));
            l.gaps.iter().for_each(|g| out.push_str(&format!("({g})\n")));
        }
    }
    for (i, _) in found.iter().take(CLOSEST) {
        let m = &mems[*i];
        out.push_str(&format!("\n{}\n", show(m, 200)));
        if let Some(l) = &l {
            out.push_str(&brief(e.conn(), &asked(m), m, l));
        } else if let Some(by) = m.by {
            out.push_str(&format!("    replaced by #{by}\n"));
        }
    }
    out.push_str(&format!("\nIn full, by its number: hippo-mem last \"#{}\"\n", mems[*first].id));
    out.push_str(&match crate::shell::sentence(&secrets::redact(rule).0) {
        Some(text) => format!("If none is it: hippo-mem remember {text}\n"),
        None => "If none is it, save it: `hippo-mem remember`, with the rule in quotes\n".into(),
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server's index is looked through again after another process wrote to
    /// the memories, whatever it wrote and how, and not after it wrote a note.
    #[test]
    fn a_note_leaves_the_index_of_a_server_alone() {
        let d = std::env::temp_dir().join(format!("hippo-last-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut server = Engine::open(&d.join("m.db"), None).unwrap();
        let id = server.remember("p", "Invoices are archived in the basement", None, &[], None).unwrap().id;
        let other = Connection::open(d.join("m.db")).unwrap();
        let note = |via: Via| {
            let mut n = Note::begin(&other, "s", "p", via);
            n.shown([id]);
            n.write(&other, None).unwrap();
        };
        note(Via::Start);
        server.recall(&["p"], "archived invoices", 5).unwrap();
        for _ in 0..3 {
            note(Via::Prompt);
            assert!(!server.looks_again("p").unwrap(), "after a note");
        }
        for sql in [
            "UPDATE memories SET text = 'Invoices are archived in the attic'",
            "INSERT OR IGNORE INTO memories (namespace, text, created_at) VALUES ('p', 'Badges are red', 1)",
            "UPDATE OR IGNORE memories SET superseded_by = 1 WHERE id = 2",
            "DELETE FROM memories WHERE id = 1",
        ] {
            other.execute(sql, []).unwrap();
            note(Via::Prompt);
            assert!(server.looks_again("p").unwrap(), "{sql}");
            assert!(!server.looks_again("p").unwrap());
        }
        assert!(server.recall(&["p"], "archived invoices", 5).unwrap().is_empty());
        drop(server);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Overwrites the database `to` with the file `from`, by SQLite's backup
    /// API, as `sqlite3 memory.db ".restore copy.db"` does while hippo runs.
    fn restore(from: &Path, to: &Path) {
        use rusqlite::ffi;
        let (from, to) = (Connection::open(from).unwrap(), Connection::open(to).unwrap());
        // SAFETY: both connections outlive the backup, which is finished here.
        unsafe {
            let b = ffi::sqlite3_backup_init(to.handle(), c"main".as_ptr(), from.handle(), c"main".as_ptr());
            assert!(!b.is_null());
            assert_eq!(ffi::sqlite3_backup_step(b, -1), ffi::SQLITE_DONE);
            assert_eq!(ffi::sqlite3_backup_finish(b), ffi::SQLITE_OK);
        }
    }

    /// The server writes to the memories itself, and the database comes back
    /// from a copy made before: the mark is the one it knew.
    #[test]
    fn a_copy_restored_over_the_servers_own_writes_is_seen() {
        for (what, looked) in ["save", "forget", "replace"].into_iter().flat_map(|w| [(w, false), (w, true)])
        {
            let d =
                std::env::temp_dir().join(format!("hippo-last-back-{what}-{looked}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            let (db, copy) = (d.join("m.db"), d.join("copy.db"));
            let mut server = Engine::open(&db, None).unwrap();
            let id =
                server.remember("p", "Invoices are archived in the basement", None, &[], None).unwrap().id;
            server.remember("global", "Prefers short answers", None, &[], None).unwrap();
            server.remember("q", "Badges are printed on Thursdays", None, &[], None).unwrap();
            let other = Connection::open(&db).unwrap();
            Note::begin(&other, "s", "p", Via::Start).write(&other, None).unwrap();
            let all = ["p", "global", "q"];
            server.recall(&all, "archived invoices", 5).unwrap();
            other.execute("VACUUM INTO ?1", [copy.to_str().unwrap()]).unwrap();
            let at_copy = mark(&other);
            assert!(at_copy.is_some());
            match what {
                "save" => {
                    drop(server.remember("p", "Parcels leave from the attic", None, &[], None).unwrap())
                }
                "forget" => assert!(server.forget(id).unwrap()),
                _ => drop(server.remember("p", "Invoices go to the attic", None, &[], Some(id)).unwrap()),
            }
            if looked {
                // It looks at its index in between, and finds nothing of anybody else.
                server.recall(&all, "archived invoices", 5).unwrap();
            }
            assert_ne!(mark(&other), at_copy);
            restore(&copy, &db);
            assert_eq!(mark(&other), at_copy);
            let texts = |e: &mut Engine, q: &str| -> Vec<String> {
                e.recall(&all, q, 5).unwrap().into_iter().map(|h| h.memory.text).collect()
            };
            assert!(texts(&mut server, "attic").is_empty(), "{what} {looked}: gone from the database");
            assert_eq!(
                texts(&mut server, "archived invoices"),
                ["Invoices are archived in the basement"],
                "{what} {looked}"
            );
            assert_eq!(texts(&mut server, "badges printed"), ["Badges are printed on Thursdays"]);
            drop(server);
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// The mark appears, loses a trigger, and goes, while a server runs; and
    /// its own notes do not make it look again.
    #[test]
    fn a_mark_that_comes_and_goes_is_no_reason_to_trust_the_index() {
        let d = std::env::temp_dir().join(format!("hippo-last-comes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let server = Mutex::new(Engine::open(&d.join("m.db"), None).unwrap());
        let other = Connection::open(d.join("m.db")).unwrap();
        let looks = || lock(&server).looks_again("p").unwrap();
        // As an older hippo saves: it knows nothing of the mark.
        let old = |t: &str| {
            let q = "INSERT INTO memories (namespace, text, created_at) VALUES ('p', ?1, 1)";
            other.execute(q, [t]).unwrap();
        };
        let finds = |t: &str| lock(&server).recall(&["p"], t, 5).unwrap().iter().any(|h| h.memory.text == t);
        let note = || Note::begin(&other, "s", "p", Via::Start).write(&other, None).unwrap();
        lock(&server).recall(&["p"], "anything", 5).unwrap();
        // No mark yet; then a hook's first note, after a save and before one.
        old("Tea is in the kitchen");
        assert!(mark(&other).is_none() && finds("Tea is in the kitchen"));
        old("Coffee is in the hall");
        note();
        assert!(mark(&other).is_some() && finds("Coffee is in the hall"));
        old("Water is in the cellar");
        note();
        assert!(finds("Water is in the cellar"));
        // The server's own notes, between those of a hook.
        for _ in 0..3 {
            let n = Note::begin(&other, "", "p", Via::Recall);
            from_server(&server, &Unwritten::default(), n, vec![], "mcp-1", "#1 Tea is in the kitchen");
            note();
            assert!(!looks());
        }
        // A trigger dropped: what it would have marked is found.
        for t in ["insert", "update", "delete"] {
            other.execute_batch(&format!("DROP TRIGGER receipts_mark_{t}")).unwrap();
            old(&format!("Juice number {t} is in the attic"));
            assert!(mark(&other).is_none() && finds(&format!("Juice number {t} is in the attic")));
        }
        // The next note makes them anew, with another mark.
        old("Milk is in the fridge");
        note();
        assert!(mark(&other).is_some() && finds("Milk is in the fridge"));
        other.execute("DELETE FROM hippo_meta WHERE k = 'memories'", []).unwrap();
        old("Bread is in the pantry");
        assert!(mark(&other).is_none() && finds("Bread is in the pantry"));
        // Without the table hippo makes it again, with another epoch.
        other.execute_batch("DROP TABLE hippo_meta").unwrap();
        assert!(mark(&other).is_none() && finds("Bread is in the pantry"));
        drop(server);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_note_written_late_is_not_taken_for_one_after_a_compaction() {
        let mut e = Engine::in_memory(None).unwrap();
        let id = e.remember("p", "Tea is in the kitchen", None, &[], None).unwrap().id;
        let mut late = Note::begin(e.conn(), "s", "p", Via::Recall);
        late.shown([id]);
        std::thread::sleep(Duration::from_millis(20));
        Note::begin(e.conn(), "s", "p", Via::Start).write(e.conn(), None).unwrap();
        late.clone().write(e.conn(), None).unwrap();
        assert!(seen(e.conn(), "s").is_empty());
        let mut after = Note::begin(e.conn(), "s", "p", Via::Recall);
        after.shown([id]);
        after.write(e.conn(), None).unwrap();
        assert!(seen(e.conn(), "s").contains(&id));
    }

    #[test]
    fn a_note_written_days_late_takes_no_newer_one_with_it() {
        let e = Engine::in_memory(None).unwrap();
        let note = |session: &str, ago: f64, via| {
            let mut n = Note::begin(e.conn(), session, "p", via);
            n.at -= ago;
            n
        };
        let kept = || -> Vec<String> {
            let q = "SELECT session FROM receipts ORDER BY seq";
            let mut s = e.conn().prepare(q).unwrap();
            s.query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap()
        };
        note("new", 60.0, Via::Recall).write(e.conn(), None).unwrap();
        // Put off for eight days: dropped, and even written it is the only one to go.
        let waiting = Unwritten::default();
        waiting.push(note("waited", 8.0 * 86_400.0, Via::Recall));
        waiting.write(&mut Engine::in_memory(None).unwrap());
        assert!(waiting.0.lock().unwrap().is_empty());
        note("old", 8.0 * 86_400.0, Via::Recall).write(e.conn(), None).unwrap();
        note("start", 0.0, Via::Start).write(e.conn(), None).unwrap();
        assert_eq!(kept(), ["new", "start"]);
    }
}
