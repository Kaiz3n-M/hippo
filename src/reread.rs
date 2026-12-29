//! Reading notes again that were imported before. What a file says now takes
//! the place of what it said then; what it no longer says is shown, and goes
//! only when the user says so.
//!
//! For that hippo writes down which file each imported note was read in
//! (`import_files`): its whole path, so that `CLAUDE.md` of one repository is
//! not taken for that of another. A note ends only if all of this holds:
//!
//! - an import made it, and nothing it replaced was anybody's own;
//! - nobody has said it in hippo-mem since, edited it, confirmed it as a rule or
//!   moved it to another project;
//! - no other file it was read in still says it;
//! - its file was read whole and has notes in it, or is gone from a folder
//!   that still has some. A folder that is missing or empty (a disk that is
//!   not there, a checkout half done) says nothing about its notes.
//!
//! And what a file says now is not saved where it is the new wording of a note
//! that the user forgot, changed, confirmed or saved in hippo: it is held back
//! and named. Of a forgotten note only the hash is left, so in a file with
//! many its new wording is known by its place: between the same two notes.
//!
//! Older versions wrote only the text's hash and the file as shown
//! (`imported`). That is enough where it can only be one file; elsewhere the
//! note is named and left alone. They ignore the table here and go on.

use crate::engine::{Behind, Engine, source};
use crate::mcp::GLOBAL;
use crate::{confirmed, rules, text};
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS import_files (
    path   TEXT NOT NULL,
    place  TEXT NOT NULL,
    hash   TEXT NOT NULL,
    memory INTEGER NOT NULL,
    at     INTEGER,
    PRIMARY KEY (path, place, hash)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS import_files_memory ON import_files(memory);
";

/// In place of a file: said in hippo itself.
const HIPPO: &str = "";

/// The memory a note of a file is, or will be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// The note of this number among the plan's new ones.
    New(usize),
    Stored(i64),
    /// None: not saved, as the user has decided about this memory in hippo (0:
    /// it is not known which).
    Held(i64),
    /// None: forgotten or replaced in hippo-mem since, and not saved again.
    No,
}

/// A note as its file has it.
#[derive(Debug, Clone)]
pub struct Said {
    pub hash: String,
    pub text: String,
    pub target: Target,
}

/// A file that was read.
#[derive(Debug, Clone, Default)]
pub struct Read {
    /// Without symlinks; empty for one that cannot be written down.
    pub path: String,
    /// `--into`, else empty: what was put elsewhere by hand is another copy.
    pub place: String,
    /// As shown, and as older versions wrote it down.
    pub shown: String,
    /// Where its notes go.
    pub ns: String,
    /// All it has was read, and it is a file of notes.
    pub whole: bool,
    /// There is not a word in it.
    pub blank: bool,
    /// It is one note, however long (Claude Code's memory folder).
    pub one: bool,
    pub notes: Vec<Said>,
}

/// Files that belong together: those of a folder, or an agent's own.
#[derive(Debug, Clone)]
pub struct Folder {
    pub shown: String,
    /// Files and folders.
    pub under: Vec<PathBuf>,
}

/// A stored note whose file says something else now.
#[derive(Debug, Clone, PartialEq)]
pub struct Old {
    pub id: i64,
    pub ns: String,
    pub text: String,
}

/// What reading again comes to.
#[derive(Debug, Default)]
pub struct Again {
    /// Each with what takes its place.
    pub replaced: Vec<(Old, Target)>,
    /// No longer in its file, or the file is gone.
    pub gone: Vec<Old>,
    /// The same, where an older version did not write down which file.
    pub unsure: Vec<Old>,
    /// Changed in the file, and left as it is in hippo, with the reason and
    /// which of the plan's new notes says it now.
    pub kept: Vec<(Old, String, Option<usize>)>,
    /// Of the plan's new notes, those that stand where a forgotten one was.
    pub forgotten: Vec<usize>,
    /// Folders and files that say nothing about their notes, and which.
    pub silent: Vec<(String, Vec<i64>)>,
    /// Notes the user said are no rules: so are those that take their place.
    pub no_rules: Vec<usize>,
    /// The files, as they are written down after the import.
    files: Vec<Read>,
}

impl Again {
    /// Which of the plan's new notes are held back.
    pub fn held(&self) -> HashSet<usize> {
        self.kept.iter().filter_map(|k| k.2).chain(self.forgotten.iter().copied()).collect()
    }

    /// The new notes are now numbered as `to` says, those held back on their own.
    pub fn renumber(&mut self, to: &[usize]) {
        let new = |t: &mut Target| {
            if let Target::New(n) = t {
                *n = to[*n];
            }
        };
        self.replaced.iter_mut().for_each(|(_, t)| new(t));
        self.files.iter_mut().flat_map(|f| &mut f.notes).for_each(|n| new(&mut n.target));
        self.no_rules.iter_mut().chain(&mut self.forgotten).for_each(|n| *n = to[*n]);
        self.kept.iter_mut().filter_map(|k| k.2.as_mut()).for_each(|n| *n = to[*n]);
    }
}

/// One line of what was read in a file before.
#[derive(Debug, Clone)]
struct Row {
    hash: String,
    memory: i64,
    at: Option<i64>,
}

pub fn prepare(c: &Connection) -> Result<()> {
    Ok(c.execute_batch(SCHEMA)?)
}

/// `path` without symlinks, also when it is not there: then by the part that is.
pub fn real(path: &Path) -> PathBuf {
    for d in path.ancestors() {
        if let (Ok(r), Ok(rest)) = (dunce::canonicalize(d), path.strip_prefix(d)) {
            return if rest.as_os_str().is_empty() { r } else { r.join(rest) };
        }
    }
    path.to_path_buf()
}

/// Whether nothing is at `path`. An error of any other kind (no permission, a
/// disk that does not answer) does not say so.
fn missing(path: &Path) -> bool {
    std::fs::metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

/// Note that memory `id` was said in hippo too: no file ends it any more.
/// Only for one that an import made.
pub fn said_here(c: &Connection, id: i64) {
    let sql = "INSERT OR IGNORE INTO import_files (path, place, hash, memory, at)
               SELECT ?1, ?2, '', ?3, NULL WHERE EXISTS (SELECT 1 FROM import_files WHERE memory = ?3)
                  OR EXISTS (SELECT 1 FROM imported WHERE memory = ?3)";
    // Without that table nothing was ever imported.
    let any = "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'imported')";
    let any = c.prepare_cached(any).and_then(|mut q| q.query_row([], |r| r.get::<_, bool>(0)));
    if any.unwrap_or(false) && prepare(c).is_ok() {
        let _ = c.prepare_cached(sql).and_then(|mut q| q.execute(params![HIPPO, id.to_string(), id]));
    }
}

/// The live memory that `path` said `hash` in before. Not one that only has
/// its id: those come back after a delete.
pub fn stored(c: &Connection, path: &str, place: &str, hash: &str) -> Result<Option<i64>> {
    let sql = "SELECT m.id, m.text FROM import_files f JOIN memories m ON m.id = f.memory
               WHERE f.path = ?1 AND f.place = ?2 AND f.hash = ?3 AND m.superseded_by IS NULL";
    let row: Option<(i64, String)> = c
        .prepare_cached(sql)?
        .query_row(params![path, place, hash], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    Ok(row.filter(|(_, text)| crate::import::hash(text) == hash).map(|(id, _)| id))
}

/// What may be done with a stored note.
enum Is {
    /// An import's alone.
    Ours(Old),
    /// Somebody's own, and why.
    Theirs(Old, &'static str),
    /// Not live: forgotten, or replaced by the memory given.
    Over(Option<i64>),
}

fn is(c: &Connection, id: i64, project: &str) -> Result<Is> {
    let sql = "SELECT namespace, text, tags, source, superseded_by FROM memories WHERE id = ?1";
    type Raw = (String, String, String, Option<String>, Option<i64>);
    let row: Option<Raw> = c
        .prepare_cached(sql)?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
        .optional()?;
    let Some((ns, text, tags, from, by)) = row else { return Ok(Is::Over(None)) };
    if by.is_some() {
        return Ok(Is::Over(by));
    }
    let old = Old { id, ns, text };
    if confirmed::ids(c)?.contains(&id) || tags.split(',').any(|t| rules::marks(t) == Some(true)) {
        return Ok(Is::Theirs(old, "a rule"));
    }
    let made: Option<String> = c
        .prepare_cached("SELECT namespace FROM imported WHERE memory = ?1 AND hash = ?2 LIMIT 1")?
        .query_row(params![id, crate::import::hash(&old.text)], |r| r.get(0))
        .optional()?;
    let Some(made) = made.filter(|_| from.as_deref() == Some(source::IMPORT)) else {
        return Ok(Is::Theirs(old, "saved in hippo"));
    };
    let has = |sql: &str| -> Result<bool> { Ok(c.prepare_cached(sql)?.query_row([id], |r| r.get(0))?) };
    if has("SELECT EXISTS (SELECT 1 FROM import_files WHERE memory = ?1 AND path = '')")? {
        return Ok(Is::Theirs(old, "said in hippo too"));
    }
    if has("WITH RECURSIVE was(id) AS (
                SELECT ?1 UNION SELECT m.id FROM memories m JOIN was w ON m.superseded_by = w.id)
            SELECT EXISTS (SELECT 1 FROM memories WHERE id IN (SELECT id FROM was) AND source IS NOT 'import')")?
    {
        return Ok(Is::Theirs(old, "it replaced a memory of your own"));
    }
    if old.ns != made && old.ns != project {
        return Ok(Is::Theirs(old, "moved to another project"));
    }
    Ok(Is::Ours(old))
}

/// Where an import runs.
pub struct Here<'a> {
    /// The current project's namespace.
    pub project: &'a str,
    pub root: Option<&'a Path>,
    /// Only one repository has that namespace.
    pub own: bool,
    pub home: &'a Path,
}

/// What the files read now, with `place` as in `Read`, say of what was
/// imported from them and from the others in `folders` before.
/// `again`: nothing is held back.
pub fn compare(
    c: &Connection,
    here: &Here,
    place: &str,
    again: bool,
    files: Vec<Read>,
    folders: &[Folder],
) -> Result<Again> {
    let project = here.project;
    let mut out = Again::default();
    // Every memory some file read now says, in whatever words.
    let said: HashSet<i64> = files
        .iter()
        .flat_map(|f| &f.notes)
        .filter_map(|n| if let Target::Stored(id) = n.target { Some(id) } else { None })
        .collect();
    let read: HashMap<&str, &Read> =
        files.iter().filter(|f| f.whole && !f.path.is_empty()).map(|f| (f.path.as_str(), f)).collect();
    // Another file that says `hash`, as far as is known.
    let elsewhere = |id: i64, path: &str, place: &str| -> Result<Option<String>> {
        let mut q = c.prepare_cached("SELECT path, place, hash, at FROM import_files WHERE memory = ?1")?;
        let rows = q.query_map([id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<i64>>(3)?,
            ))
        })?;
        for row in rows {
            let (p, pl, hash, at) = row?;
            // With no place in it: that file dropped it too, and nobody has
            // said what is to become of it.
            if p == HIPPO || at.is_none() || (p == path && pl == place) || missing(Path::new(&p)) {
                continue;
            }
            // The same file by another name: one written in capitals now.
            let now = dunce::canonicalize(&p).ok().and_then(|p| read.get(p.to_str()?).copied());
            if now.is_none_or(|f| f.notes.iter().any(|n| n.hash == hash)) {
                return Ok(Some(p));
            }
        }
        Ok(None)
    };
    let mut done: HashSet<i64> = HashSet::new();
    let mut read_now = Vec::new();
    // New notes to hold back, each with the memory it is about.
    let mut held: HashMap<usize, i64> = HashMap::new();
    for f in &files {
        let mut f = f.clone();
        if f.path.is_empty() || !f.whole {
            read_now.push(f);
            continue;
        }
        let mut before = rows(c, &f.path, &f.place)?;
        let (old, exact) = older(c, &f, here, &before)?;
        let tracked = before.len();
        before.extend(old);
        if f.blank {
            let ids = live(c, before.iter().map(|r| r.memory), project)?;
            if !ids.is_empty() {
                out.silent.push((f.shown.clone(), ids));
            }
            f.whole = false;
            read_now.push(f);
            continue;
        }
        let now: HashSet<&str> = f.notes.iter().map(|n| n.hash.as_str()).collect();
        // One that was gone and is back is new to the file.
        let was: HashSet<&str> = before.iter().filter(|r| r.at.is_some()).map(|r| r.hash.as_str()).collect();
        let gone: Vec<usize> =
            (0..before.len()).filter(|&i| !now.contains(before[i].hash.as_str())).collect();
        let fresh: Vec<usize> = (0..f.notes.len())
            .filter(|&i| !was.contains(f.notes[i].hash.as_str()) && f.notes[i].target != Target::No)
            .collect();
        let texts = gone.iter().map(|&i| text_of(c, before[i].memory)).collect::<Result<Vec<_>>>()?;
        let mut pairs =
            if f.one { whole_note(&texts, &f, &fresh) } else { pair(&before, &gone, &texts, &f, &fresh) };
        let mut lost = HashSet::new();
        for (k, &i) in gone.iter().enumerate() {
            if ended(c, before[i].memory)? {
                lost.insert(k);
            }
        }
        let new = |t: Option<Target>| if let Some(Target::New(n)) = t { Some(n) } else { None };
        if !f.one {
            for j in by_place(&before, &gone, &f, &fresh, &lost, &mut pairs) {
                if let Some(n) = new(Some(f.notes[fresh[j]].target)) {
                    held.insert(n, 0);
                    out.forgotten.push(n);
                }
            }
        }
        let mut open = Vec::new();
        for (k, &i) in gone.iter().enumerate() {
            let (r, to) = (&before[i], pairs[k].map(|j| f.notes[fresh[j]].target));
            if said.contains(&r.memory) {
                continue;
            }
            // Two files may both have a new wording of the user's note.
            let first = done.insert(r.memory);
            match is(c, r.memory, project)? {
                Is::Over(_) if lost.contains(&k) => {
                    if let Some(n) = new(to) {
                        held.insert(n, 0);
                        out.forgotten.push(n);
                    }
                }
                Is::Over(by) => {
                    // Edited in hippo, and now in the file: they may differ.
                    if let (Some(id), Some(_)) = (last(c, by)?, to)
                        && let Is::Theirs(old, _) = is(c, id, project)?
                    {
                        if let Some(n) = new(to) {
                            held.insert(n, r.memory);
                        }
                        if done.insert(id) && !said.contains(&id) || new(to).is_some() {
                            out.kept.push((old, "changed in hippo".into(), new(to)));
                        }
                    }
                }
                Is::Theirs(old, why) => {
                    if first && (to.is_some() || why == "a rule") || new(to).is_some() {
                        if let Some(n) = new(to) {
                            held.insert(n, old.id);
                        }
                        out.kept.push((old, why.into(), new(to)));
                    }
                }
                Is::Ours(_) if !first => {}
                Is::Ours(old) => {
                    if let Some(p) = elsewhere(old.id, &f.path, &f.place)? {
                        if to.is_some() {
                            out.kept.push((old, format!("still in {p}"), None));
                        }
                    } else if i >= tracked && !exact {
                        out.unsure.push(old);
                    } else if let Some(to) = to.filter(|t| *t != Target::Stored(old.id)) {
                        if let Target::New(n) = to
                            && marked_none(c, old.id)?
                        {
                            out.no_rules.push(n);
                        }
                        out.replaced.push((old, to));
                    } else {
                        open.push(Said {
                            hash: r.hash.clone(),
                            text: String::new(),
                            target: Target::Stored(old.id),
                        });
                        out.gone.push(old);
                    }
                }
            }
        }
        // What waits for the user's word stays written down, without a place.
        f.notes.iter_mut().for_each(|n| n.text.clear());
        // What was not saved before: the memory it is about stays known.
        for n in f.notes.iter_mut().filter(|n| n.target == Target::No) {
            let about = before.iter().find(|r| r.hash == n.hash).map_or(0, |r| r.memory);
            n.target = Target::Held(about);
        }
        f.notes.extend(open.into_iter().map(|n| Said { text: GONE.into(), ..n }));
        read_now.push(f);
    }
    // A note that another file goes on with is no new wording of the user's.
    let goes_on: HashSet<usize> = out
        .replaced
        .iter()
        .filter_map(|(_, t)| if let Target::New(n) = t { Some(*n) } else { None })
        .collect();
    held.retain(|n, _| !again && !goes_on.contains(n));
    out.forgotten.retain(|n| held.contains_key(n));
    out.forgotten.sort_unstable();
    out.forgotten.dedup();
    out.kept.iter_mut().for_each(|k| k.2 = k.2.filter(|n| held.contains_key(n)));
    for n in read_now.iter_mut().flat_map(|f| &mut f.notes) {
        if let Target::New(i) = n.target
            && let Some(id) = held.get(&i)
        {
            n.target = Target::Held(*id);
        }
    }
    // Files that are gone.
    let mut all = known_files(c)?;
    all.extend(older_files(c, here)?);
    for d in folders {
        let inside = |p: &Path| d.under.iter().any(|u| p.starts_with(u));
        let has_notes = files.iter().any(|f| f.whole && !f.blank && inside(Path::new(&f.path)));
        let mut ids = Vec::new();
        for (p, at, id) in &all {
            let path = Path::new(p);
            if at != place || !inside(path) || read.contains_key(p.as_str()) || !missing(path) {
                continue;
            }
            if said.contains(id) || done.contains(id) {
                continue;
            }
            let Is::Ours(old) = is(c, *id, project)? else { continue };
            if elsewhere(*id, p, at)?.is_some() {
                continue;
            }
            done.insert(*id);
            if has_notes { out.gone.push(old) } else { ids.push(*id) }
        }
        if !ids.is_empty() {
            out.silent.push((d.shown.clone(), ids));
        }
    }
    out.gone.sort_by_key(|o| o.id);
    out.files = read_now;
    Ok(out)
}

/// The mark of a note that waits for the user's word (see `compare`).
const GONE: &str = "gone";

fn rows(c: &Connection, path: &str, place: &str) -> Result<Vec<Row>> {
    let mut q = c.prepare_cached(
        "SELECT hash, memory, at FROM import_files WHERE path = ?1 AND place = ?2 ORDER BY at, memory",
    )?;
    let v = q.query_map([path, place], |r| Ok(Row { hash: r.get(0)?, memory: r.get(1)?, at: r.get(2)? }))?;
    Ok(v.collect::<rusqlite::Result<_>>()?)
}

/// What older versions imported from `f`, and whether it can only be `f` they
/// read it in: they wrote the path inside a repository without saying which.
fn older(c: &Connection, f: &Read, here: &Here, have: &[Row]) -> Result<(Vec<Row>, bool)> {
    let within = !(f.shown.starts_with("~/") || Path::new(&f.shown).is_absolute());
    let mut q = c.prepare_cached(
        "SELECT i.hash, i.memory, i.namespace, m.id IS NOT NULL AND m.superseded_by IS NULL
         FROM imported i LEFT JOIN memories m ON m.id = i.memory
         WHERE i.origin = ?1 AND i.memory > 0 ORDER BY i.memory",
    )?;
    let all = q.query_map([&f.shown], |r| {
        // Saved in the order of the file.
        Ok((Row { hash: r.get(0)?, memory: r.get(1)?, at: r.get(1)? }, r.get(2)?, r.get(3)?))
    })?;
    // What the user forgot or changed since is written down with the file once
    // it was read by this version; before that only here.
    let first = have.is_empty() && (!within || here.own);
    let mut out = Vec::new();
    for x in all {
        let (row, ns, live): (Row, String, bool) = x?;
        if !live && !first {
            continue;
        }
        let ours = if within { f.place.is_empty() && ns == here.project } else { ns == f.ns || ns == GLOBAL };
        if ours && have.iter().all(|h| h.memory != row.memory) && !tracked(c, row.memory)? {
            out.push(row);
        }
    }
    Ok((out, !within || here.own))
}

/// Whether a file that is there is written down for memory `id`.
fn tracked(c: &Connection, id: i64) -> Result<bool> {
    let mut q = c.prepare_cached("SELECT path FROM import_files WHERE memory = ?1 AND path <> ''")?;
    let paths: Vec<String> = q.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(paths.iter().any(|p| !missing(Path::new(p))))
}

/// Every file written down, with the live memories read in it.
fn known_files(c: &Connection) -> Result<Vec<(String, String, i64)>> {
    let mut q = c.prepare(
        "SELECT f.path, f.place, f.memory FROM import_files f JOIN memories m ON m.id = f.memory
         WHERE f.path <> '' AND m.superseded_by IS NULL ORDER BY f.memory",
    )?;
    let v = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(v.collect::<rusqlite::Result<_>>()?)
}

/// `known_files` of what only an older version wrote down.
fn older_files(c: &Connection, here: &Here) -> Result<Vec<(String, String, i64)>> {
    let project = here.project;
    let mut q = c.prepare(
        "SELECT i.origin, i.namespace, i.memory FROM imported i JOIN memories m ON m.id = i.memory
         WHERE m.superseded_by IS NULL AND NOT EXISTS (SELECT 1 FROM import_files f WHERE f.memory = i.memory)
         ORDER BY i.memory",
    )?;
    let all = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get(2)?)))?;
    let (home, root) = (real(here.home), here.root.map(real));
    let mut out = Vec::new();
    for x in all {
        let (origin, ns, id) = x?;
        // `--into` put it somewhere else: which is not written down.
        if ns != project && ns != GLOBAL {
            continue;
        }
        let path = match (origin.strip_prefix("~/"), &root) {
            (Some(rest), _) => home.join(rest),
            _ if Path::new(&origin).is_absolute() => PathBuf::from(&origin),
            (None, Some(root)) if here.own && ns == project && origin != "stdin" => root.join(&origin),
            _ => continue,
        };
        out.push((path.to_string_lossy().into_owned(), String::new(), id));
    }
    Ok(out)
}

fn text_of(c: &Connection, id: i64) -> Result<String> {
    let sql = "SELECT text FROM memories WHERE id = ?1";
    Ok(c.prepare_cached(sql)?.query_row([id], |r| r.get(0)).optional()?.unwrap_or_default())
}

fn marked_none(c: &Connection, id: i64) -> Result<bool> {
    let tags: String =
        c.prepare_cached("SELECT tags FROM memories WHERE id = ?1")?.query_row([id], |r| r.get(0))?;
    Ok(tags.split(',').any(|t| rules::marks(t) == Some(false)))
}

/// The live memory at the end of what replaced what, from `id` on.
fn last(c: &Connection, id: Option<i64>) -> Result<Option<i64>> {
    let mut at = id;
    for _ in 0..1000 {
        let Some(id) = at else { return Ok(None) };
        let by: Option<Option<i64>> = c
            .prepare_cached("SELECT superseded_by FROM memories WHERE id = ?1")?
            .query_row([id], |r| r.get(0))
            .optional()?;
        match by {
            None => return Ok(None),
            Some(None) => return Ok(at),
            Some(next) => at = next,
        }
    }
    Ok(None)
}

/// Whether nothing is left of memory `id`: it was forgotten, or what replaced
/// it was.
fn ended(c: &Connection, id: i64) -> Result<bool> {
    Ok(last(c, Some(id))?.is_none())
}

/// Those of `ids` an import may end, each once.
fn live(c: &Connection, ids: impl Iterator<Item = i64>, project: &str) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    for id in ids {
        if !out.contains(&id) && matches!(is(c, id, project)?, Is::Ours(_)) {
            out.push(id);
        }
    }
    out.sort_unstable();
    Ok(out)
}

/// The words two notes share, from 0 to 1. A word that other notes of the
/// file have too (their heading, the line above the list) counts for little.
fn alike(a: &HashSet<String>, b: &HashSet<String>, others: &HashMap<String, usize>) -> f32 {
    let weight = |w: &String| 1.0 / (1.0 + others.get(w).copied().unwrap_or(0) as f32);
    let sum = |s: &HashSet<String>| s.iter().map(weight).sum::<f32>();
    let both: f32 = a.intersection(b).map(weight).sum();
    let all = sum(a) + sum(b);
    if all > 0.0 { 2.0 * both / all } else { 0.0 }
}

/// Alike enough for a changed note: in the same place of its file, and
/// anywhere in it.
const SAME_PLACE: f32 = 0.5;
const ANYWHERE: f32 = 0.8;
/// A word in more old notes than this does not bring two together.
const COMMON: usize = 200;

/// For each note that is gone, the one of `fresh` that is its new wording, if
/// any: the likest first, each once.
fn pair(before: &[Row], gone: &[usize], texts: &[String], f: &Read, fresh: &[usize]) -> Vec<Option<usize>> {
    let mut out = vec![None; gone.len()];
    let words = |t: &str| -> HashSet<String> { text::terms(t).into_iter().collect() };
    let new: Vec<HashSet<String>> = fresh.iter().map(|&i| words(&f.notes[i].text)).collect();
    let old: Vec<HashSet<String>> = texts.iter().map(|t| words(t)).collect();
    let mut stay: HashMap<String, usize> = HashMap::new();
    for (i, n) in f.notes.iter().enumerate() {
        if fresh.binary_search(&i).is_err() {
            words(&n.text).into_iter().for_each(|w| *stay.entry(w).or_default() += 1);
        }
    }
    // Between which notes that stayed each stands.
    let then: HashSet<&str> = before.iter().filter(|r| r.at.is_some()).map(|r| r.hash.as_str()).collect();
    let now: HashSet<&str> = f.notes.iter().map(|n| n.hash.as_str()).collect();
    let olds: Vec<&str> = before.iter().filter(|r| r.at.is_some()).map(|r| r.hash.as_str()).collect();
    let news: Vec<&str> = f.notes.iter().map(|n| n.hash.as_str()).collect();
    let (old_at, new_at) = (between(&olds, &now), between(&news, &then));
    let mut with: HashMap<&String, Vec<usize>> = HashMap::new();
    old.iter().enumerate().for_each(|(k, w)| w.iter().for_each(|w| with.entry(w).or_default().push(k)));
    let mut found: Vec<(f32, usize, usize)> = Vec::new();
    for (j, w) in new.iter().enumerate() {
        let near: HashSet<usize> =
            w.iter().filter_map(|w| with.get(w)).filter(|v| v.len() <= COMMON).flatten().copied().collect();
        for k in near {
            let s = alike(&old[k], w, &stay);
            let place = old_at.get(before[gone[k]].hash.as_str());
            let here = &new_at[f.notes[fresh[j]].hash.as_str()];
            let same = place.is_some_and(|p| p.0 == here.0 || p.1 == here.1);
            if s >= if same { SAME_PLACE } else { ANYWHERE } {
                found.push((s, k, j));
            }
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut taken = HashSet::new();
    for (_, k, j) in found {
        if out[k].is_none() && taken.insert(j) {
            out[k] = Some(j);
        }
    }
    out
}

/// Give each of `lost`, the forgotten notes that nothing else is known of, the
/// one of `fresh` that stands where it stood: between the same two notes that
/// stayed or are known by their words. Where more than one went or came there, they go in order. With one
/// more or one less than went, it can be either of two: the other is returned.
fn by_place(
    before: &[Row],
    gone: &[usize],
    f: &Read,
    fresh: &[usize],
    lost: &HashSet<usize>,
    pairs: &mut [Option<usize>],
) -> Vec<usize> {
    // A note known by its words is a neighbour too, under the name it had.
    let was: HashMap<&str, &str> = pairs
        .iter()
        .enumerate()
        .filter_map(|(k, j)| Some((f.notes[fresh[(*j)?]].hash.as_str(), before[gone[k]].hash.as_str())))
        .collect();
    let olds: Vec<&str> = before.iter().filter(|r| r.at.is_some()).map(|r| r.hash.as_str()).collect();
    let news: Vec<&str> =
        f.notes.iter().map(|n| was.get(n.hash.as_str()).copied().unwrap_or(&n.hash)).collect();
    let (then, now): (HashSet<&str>, HashSet<&str>) =
        (olds.iter().copied().collect(), news.iter().copied().collect());
    let (old_at, new_at) = (between(&olds, &now), between(&news, &then));
    let taken: HashSet<usize> = pairs.iter().flatten().copied().collect();
    let mut places: HashMap<_, (Vec<usize>, Vec<usize>)> = HashMap::new();
    for (k, &i) in gone.iter().enumerate().filter(|(k, _)| pairs[*k].is_none()) {
        if let Some(at) = old_at.get(before[i].hash.as_str()) {
            places.entry(*at).or_default().0.push(k);
        }
    }
    for j in (0..fresh.len()).filter(|j| !taken.contains(j)) {
        places.entry(new_at[f.notes[fresh[j]].hash.as_str()]).or_default().1.push(j);
    }
    let mut other = Vec::new();
    for (went, came) in places.into_values().filter(|(_, came)| !came.is_empty()) {
        for (rank, k) in went.iter().enumerate().filter(|(_, k)| lost.contains(k)) {
            let at = match went.len().abs_diff(came.len()) {
                0 | 1 => rank,
                _ => rank * came.len() / went.len(),
            };
            pairs[*k] = came.get(at).or(came.last()).copied();
            if went.len() == came.len() + 1 && rank > 0 {
                other.push(came[rank - 1]);
            } else if came.len() == went.len() + 1 {
                other.push(came[rank + 1]);
            }
        }
    }
    other
}

/// For each of `hashes`, the nearest before and after it that are in `stay`.
fn between<'a>(
    hashes: &[&'a str],
    stay: &HashSet<&str>,
) -> HashMap<&'a str, (Option<&'a str>, Option<&'a str>)> {
    let mut out: HashMap<&str, (Option<&str>, Option<&str>)> = HashMap::new();
    let mut near = None;
    for h in hashes {
        out.entry(h).or_default().0 = near;
        near = if stay.contains(h) { Some(*h) } else { near };
    }
    near = None;
    for h in hashes.iter().rev() {
        out.entry(h).or_default().1 = near;
        near = if stay.contains(h) { Some(*h) } else { near };
    }
    out
}

/// A file that is one note: what it says now takes the place of all it said.
fn whole_note(texts: &[String], f: &Read, fresh: &[usize]) -> Vec<Option<usize>> {
    let words = |t: &str| -> HashSet<String> { text::terms(t).into_iter().collect() };
    let new: Vec<HashSet<String>> = fresh.iter().map(|&i| words(&f.notes[i].text)).collect();
    let likest = |t: &String| {
        let w = words(t);
        let score = |j: &usize| alike(&w, &new[*j], &HashMap::new());
        // The first of equals.
        (0..new.len()).rev().max_by(|a, b| score(a).total_cmp(&score(b)))
    };
    texts.iter().map(likest).collect()
}

/// Write down what was read, and put what changed in the place of what it was
/// before. `ids`: of the plan's new notes, in order. Looks again at each: the
/// user may have been in hippo-mem since. Returns the ids replaced.
pub fn apply(engine: &mut Engine, again: &Again, ids: &[i64], project: &str) -> Result<Vec<i64>> {
    prepare(engine.conn())?;
    let of = |t: Target| match t {
        Target::New(i) => ids.get(i).copied(),
        Target::Stored(id) => Some(id),
        Target::Held(_) | Target::No => None,
    };
    engine.write(&[], |e| {
        let mut done = Vec::new();
        for (old, to) in &again.replaced {
            let Some(new) = of(*to).filter(|n| *n != old.id) else { continue };
            // The new one may be gone by now too.
            if matches!(is(e.conn(), new, project)?, Is::Over(_)) {
                continue;
            }
            if let Is::Ours(_) = is(e.conn(), old.id, project)?
                && e.supersede(&old.ns, old.id, new)?
            {
                forget(e.conn(), old.id)?;
                done.push(old.id);
            }
        }
        let c = e.conn();
        for f in again.files.iter().filter(|f| !f.path.is_empty()) {
            if f.whole {
                c.prepare_cached("DELETE FROM import_files WHERE path = ?1 AND place = ?2")?
                    .execute([&f.path, &f.place])?;
            }
            let mut q = c.prepare_cached(
                "INSERT OR REPLACE INTO import_files (path, place, hash, memory, at) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for (i, n) in f.notes.iter().enumerate() {
                let about = if let Target::Held(id) = n.target { Some(id) } else { of(n.target) };
                let Some(id) = about else { continue };
                let at = (n.text != GONE).then_some(i as i64);
                q.execute(params![f.path, f.place, n.hash, id, at])?;
            }
        }
        Ok(done)
    })
}

/// Nothing says memory `id` was imported any more: should a file say it again,
/// it is new.
fn forget(c: &Connection, id: i64) -> Result<()> {
    c.prepare_cached("DELETE FROM imported WHERE memory = ?1")?.execute([id])?;
    c.prepare_cached("DELETE FROM import_files WHERE memory = ?1")?.execute([id])?;
    Ok(())
}

/// Delete `gone` for good, as the user asked: those that are still nobody's own.
pub fn remove(engine: &mut Engine, gone: &[Old], project: &str) -> Result<Vec<i64>> {
    let mut ids = Vec::new();
    for o in gone {
        if matches!(is(engine.conn(), o.id, project)?, Is::Ours(_)) {
            ids.push(o.id);
        }
    }
    let mut done = Vec::new();
    // Older wordings of the same note go with it, others do not.
    let wording = |b: &Behind| b.source.as_deref() == Some(source::IMPORT) && !b.tidied();
    for id in ids {
        if engine.forget_alone(&[id], wording)? > 0 {
            done.push(id);
        }
    }
    for id in &done {
        forget(engine.conn(), *id)?;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(notes: &[&str]) -> Read {
        let said = |t: &&str| Said { hash: t.to_string(), text: t.to_string(), target: Target::New(0) };
        Read { notes: notes.iter().map(said).collect(), whole: true, ..Default::default() }
    }

    /// What `now` says in place of each note of `then` it has no more.
    fn pairs(then: &[&str], now: &[&str]) -> Vec<(String, Option<String>)> {
        let row = |(i, t): (usize, &&str)| Row { hash: t.to_string(), memory: i as i64, at: Some(i as i64) };
        let before: Vec<Row> = then.iter().enumerate().map(row).collect();
        let gone: Vec<usize> = (0..then.len()).filter(|&i| !now.contains(&then[i])).collect();
        let fresh: Vec<usize> = (0..now.len()).filter(|&i| !then.contains(&now[i])).collect();
        let texts: Vec<String> = gone.iter().map(|&i| then[i].to_string()).collect();
        let to = pair(&before, &gone, &texts, &file(now), &fresh);
        texts.into_iter().zip(to.iter().map(|t| t.map(|j| now[fresh[j]].to_string()))).collect()
    }

    #[test]
    fn a_new_wording_is_told_from_another_note() {
        let then = ["Deploy: use Argo", "The API listens on port 8080", "Deploy: never on Fridays"];
        let one = |now: &[&str], i: usize| pairs(&then, now)[i].1.clone();
        // In its place, and moved.
        let new = "The API listens on port 9090";
        assert_eq!(one(&[then[0], new, then[2]], 0).as_deref(), Some(new));
        let long = ["The public API of the shop listens on port 8080", then[0], then[2]];
        let new = "The public API of the shop listens on port 9090";
        let moved = pairs(&long, &[then[0], then[2], "Logs go to Loki", new]);
        assert_eq!(moved[0].1.as_deref(), Some(new));
        // Elsewhere and with little in common: it is named, not ended.
        assert_eq!(one(&[then[0], then[2], "Logs go to Loki", "The API listens on port 9090"], 0), None);
        // Another note where it stood, or one that shares only the heading.
        assert_eq!(one(&[then[0], "Reports are written in Dutch", then[2]], 0), None);
        assert_eq!(one(&[then[0], then[1], "Deploy: ask Priya for the key"], 0), None);
        // One new note takes the place of one old note only.
        let two = pairs(&["Port of the API is 1", "Port of the API is 2"], &["Port of the API is 3"]);
        assert_eq!(two.iter().filter(|p| p.1.is_some()).count(), 1, "{two:?}");
    }

    #[test]
    fn only_a_yes_removes() {
        for (typed, sure) in [("yes\n", true), ("Y\n", true), ("no\n", false), ("\n", false), ("", false)] {
            let mut out = Vec::new();
            assert_eq!(
                crate::import::confirm(2, &mut typed.as_bytes(), &mut out).unwrap(),
                sure,
                "{typed:?}"
            );
            assert!(String::from_utf8(out).unwrap().contains("these 2 "));
        }
    }

    #[test]
    fn a_path_that_is_gone_is_still_the_same_path() {
        let d = std::env::temp_dir().join(format!("hippo-reread-{}", std::process::id()));
        std::fs::create_dir_all(d.join("notes")).unwrap();
        std::fs::write(d.join("notes/a.md"), "x").unwrap();
        let there = real(&d.join("notes/a.md"));
        std::fs::remove_dir_all(d.join("notes")).unwrap();
        assert_eq!(real(&d.join("notes/a.md")), there);
        assert!(missing(&there) && !missing(&d));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
