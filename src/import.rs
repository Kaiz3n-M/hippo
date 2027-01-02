//! `hippo-mem import` from places other than hippo: agents' instruction files,
//! Claude Code's memory folder, and other memory servers' stores.
//!
//! A memory keeps the reach it had. A file in a repository goes to that
//! project, one in the user's own agent settings to `global`; a store every
//! project shared goes to `global`, one kept per project to each project.
//! Whatever is unclear stays in the project, where it can do least harm.
//!
//! Formats, as read on 2026-12-23: Claude Code's memory docs
//! (code.claude.com/docs/en/memory); mcp-memory-service 14.0.0 (`memories`,
//! storage/mixins/migrations.py, and its JSON export, sync/exporter.py);
//! claude-mem 17.20.1 (`observations`, services/sqlite/SessionStore.ts, and
//! scripts/export-memories.ts); mem0ai 2.2.1 (`get_all()` results).

use crate::engine::{Engine, Expiry, NewMemory, source};
use crate::mcp::GLOBAL;
use crate::notes::{self, Kind};
use crate::reread::{self, Again, Folder, Said, Target};
use crate::{capture, inject, off_record, project, secrets, setup, transfer};
use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Files larger than this are no notes.
const MAX_NOTES: u64 = 4 << 20;
/// Most files read from one folder.
const MAX_FILES: usize = 2000;

/// Said of a file, or of stdin, whose bytes are in another encoding.
pub const NOT_TEXT: &str = "not UTF-8 text: save it as UTF-8 in your editor, or convert it with \
    `iconv -f WINDOWS-1252 -t UTF-8 OLD > NEW`, and import that";

/// `bytes` as text, without a byte-order mark: UTF-8, or UTF-16 with its mark.
/// None for any other encoding, which would be read as garbled words.
pub fn text_of(bytes: &[u8]) -> Option<String> {
    let utf16 = |rest: &[u8], of: fn([u8; 2]) -> u16| {
        let (two, odd) = rest.as_chunks::<2>();
        let text = String::from_utf16(&two.iter().map(|b| of(*b)).collect::<Vec<_>>()).ok();
        // UTF-32 has the same first two bytes, and zeros where text has none.
        text.filter(|t| odd.is_empty() && !t.contains('\0'))
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => std::str::from_utf8(bytes).ok().map(|t| t.strip_prefix('\u{feff}').unwrap_or(t).to_string()),
    }
}

/// All of stdin, as text.
pub fn stdin_text(input: &mut dyn std::io::Read) -> Result<String> {
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes)?;
    text_of(&bytes).with_context(|| format!("stdin is {NOT_TEXT}"))
}

/// The text of the file at `path`.
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    text_of(&bytes).with_context(|| format!("{} is {NOT_TEXT}", path.display()))
}

/// What was imported from where, so that importing again brings back nothing
/// that was forgotten, replaced or merged since. Only a hash of the text.
const LEDGER: &str = "CREATE TABLE IF NOT EXISTS imported (
    namespace TEXT NOT NULL, hash TEXT NOT NULL, origin TEXT NOT NULL, memory INTEGER NOT NULL,
    PRIMARY KEY (namespace, hash, origin)) WITHOUT ROWID";

/// Where this runs, and what the user asked for.
pub struct Ask {
    /// The current project's namespace.
    pub project: String,
    /// The current repository, if in one.
    pub root: Option<PathBuf>,
    pub home: PathBuf,
    pub claude: PathBuf,
    pub codex: PathBuf,
    /// `--into`: everything goes here.
    pub into: Option<String>,
    /// `--again`: also what an earlier import saved and is gone since.
    pub again: bool,
    /// `--all`: every kind of claude-mem observation, and every Markdown file of a folder.
    pub all: bool,
}

impl Ask {
    pub fn new(project: String, root: Option<PathBuf>, into: Option<String>, again: bool, all: bool) -> Self {
        let home = setup::user_home();
        let dir = |var: &str, name: &str| {
            std::env::var_os(var)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(name))
        };
        let (claude, codex) = (dir("CLAUDE_CONFIG_DIR", ".claude"), dir("CODEX_HOME", ".codex"));
        Self { project, root, claude, codex, home, into, again, all }
    }

    /// `--into`, else empty.
    fn place(&self) -> String {
        self.into.clone().unwrap_or_default()
    }

    /// `file` as what was read in it is written down.
    fn source(&self, file: &Path) -> reread::Read {
        // A name that is no text would be another one when read back.
        let path = reread::real(file).to_str().unwrap_or_default().to_string();
        reread::Read { path, place: self.place(), ..Default::default() }
    }

    /// Whether `file` is among the user's own agent settings.
    fn is_personal(&self, file: &Path) -> bool {
        let dirs = [".gemini", ".cursor", ".copilot", ".config", ".factory"].map(|d| self.home.join(d));
        dirs.iter()
            .chain([&self.claude, &self.codex])
            .any(|d| file.starts_with(d) || dunce::canonicalize(d).is_ok_and(|d| file.starts_with(d)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub ns: String,
    pub text: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub cues: Vec<String>,
    /// What the mistake it is about looks like (see `guard`).
    pub avoid: Option<String>,
    /// The files it is for (see `paths`).
    pub paths: Vec<String>,
    pub created_at: Option<i64>,
    pub expires_at: Option<i64>,
    /// Where it is from, as shown and remembered.
    pub origin: String,
    /// Its source in the store that it is from, as an export of hippo's says.
    pub source: Option<String>,
    pub line: Option<usize>,
}

/// What an import would do, or did.
#[derive(Debug, Default)]
pub struct Plan {
    pub new: Vec<Note>,
    /// Already stored.
    pub known: usize,
    /// Imported before and forgotten or replaced since.
    pub gone: usize,
    /// What was not taken: from where, and why.
    pub left: Vec<(String, String)>,
    /// Not taken: what the user replaced in hippo since, as it is shown.
    pub replaced: Vec<(String, crate::outdated::Old)>,
    /// What was imported before, and what its files say now.
    pub again: Again,
    /// Notes held back, as the user has decided about them in hippo.
    pub held: Vec<Note>,
    /// Things to say about the sources.
    pub notes: Vec<String>,
}

/// The notes read from one or more sources.
#[derive(Debug, Default)]
struct Found {
    notes: Vec<Note>,
    left: Vec<(String, String)>,
    say: Vec<String>,
    /// The file they were read in.
    from: reread::Read,
    /// hippo's own export: restoring brings back what was forgotten.
    restore: bool,
}

pub enum Source {
    /// A file or folder, or - for stdin.
    Path(PathBuf),
    /// JSON read from stdin.
    Text(String),
}

/// The import of `sources`, or of what agents keep for this project and user.
pub fn plan(engine: &mut Engine, ask: &Ask, sources: Vec<Source>) -> Result<Plan> {
    let mut found = Vec::new();
    let mut files = Vec::new();
    let mut folders = Vec::new();
    if sources.is_empty() {
        let (own, say, looked) = discover(ask);
        folders = looked;
        found.push(Found { say, ..Default::default() });
        files.extend(own.into_iter().map(|f| (f, true)));
    }
    for s in sources {
        let p = match s {
            Source::Text(s) => {
                found.push(json(ask, &s, "stdin")?);
                continue;
            }
            Source::Path(p) if p.as_os_str() == "-" => {
                let s = stdin_text(&mut std::io::stdin())?;
                found.push(json(ask, &s, "stdin")?);
                continue;
            }
            Source::Path(p) => p,
        };
        let real = dunce::canonicalize(&p).with_context(|| format!("opening {}", p.display()))?;
        if !real.is_dir() {
            files.push((real, false));
            continue;
        }
        let inside = folder(&real, ask.all)?;
        folders.push(Folder { shown: named(ask, &real), under: vec![real.clone()] });
        let mut left = left_out(&p, &real, &inside);
        // Never said when something was left out, and an export is read by itself.
        if inside.files.is_empty() && left.is_empty() && inside.exports == 0 {
            left.push("no notes found in it".into());
        }
        let at = named(ask, &real);
        let left = left.into_iter().map(|why| (at.clone(), why)).collect();
        found.push(Found { left, ..Default::default() });
        files.extend(inside.files.into_iter().map(|f| (f, true)));
    }
    let mut seen = HashSet::new();
    for (f, notes) in files {
        // CLAUDE.md is often a link to AGENTS.md.
        if seen.insert(dunce::canonicalize(&f).unwrap_or_else(|_| f.clone())) {
            let c = engine.conn();
            found.push(if notes { markdown(c, ask, &f)? } else { file(c, ask, &f)? });
        }
    }
    sort(engine, ask, found, &folders)
}

/// Keep what is new, and compare with what was imported before.
fn sort(engine: &mut Engine, ask: &Ask, found: Vec<Found>, folders: &[Folder]) -> Result<Plan> {
    engine.conn().execute_batch(LEDGER)?;
    reread::prepare(engine.conn())?;
    let mut plan = Plan::default();
    let mut batch: HashMap<(String, Option<String>, String), Target> = HashMap::new();
    let mut files = Vec::new();
    let mut old = crate::outdated::Outdated::default();
    for f in found {
        plan.left.extend(f.left);
        plan.notes.extend(f.say);
        let mut from = f.from;
        for mut n in f.notes {
            off_record::scrub_closed(&mut n.text);
            if n.text.is_empty() {
                continue;
            }
            let h = hash(&n.text);
            if n.expires_at.is_some_and(|t| t <= engine.clock()) {
                plan.left.push((n.origin, "expired".into()));
                continue;
            }
            let same = (n.ns.clone(), n.key.clone(), crate::tidy::plain(&n.text));
            let mut said = Said { hash: h, text: n.text.clone(), target: Target::No };
            let known = match batch.get(&same) {
                Some(t) => Some(*t),
                None => match engine.known(&n.ns, &n.text, n.key.as_deref())? {
                    // As this file said it before, wherever it was put since.
                    None if !from.path.is_empty() => {
                        reread::stored(engine.conn(), &from.path, &from.place, &said.hash)?
                    }
                    id => id,
                }
                .map(Target::Stored),
            };
            if let Some(t) = known {
                plan.known += 1;
                said.target = t;
            } else if !f.restore && !ask.again && before(engine.conn(), &n.ns, &said.hash)? {
                plan.gone += 1;
            } else if f.restore
                && crate::transfer::older(engine, &n.ns, n.key.as_deref(), &n.text, n.created_at)?
            {
                plan.left.push((n.origin.clone(), crate::transfer::OLDER.into()));
            } else if !ask.again
                && let Some(o) = old.find(
                    engine.conn(),
                    &n.ns,
                    &n.text,
                    n.key.as_deref(),
                    n.created_at.filter(|_| f.restore),
                )?
            {
                plan.replaced.push((held(&n), o));
            } else if crate::never::hit(
                engine.conn(),
                &[&n.ns, &ask.project],
                &[&n.text, n.key.as_deref().unwrap_or(""), &n.tags.join(" ")],
            )? {
                plan.left.push((n.origin.clone(), crate::never::SAID.into()));
            } else {
                said.target = Target::New(plan.new.len());
                plan.new.push(n);
            }
            batch.insert(same, said.target);
            from.notes.push(said);
        }
        files.push(from);
    }
    let own = project::is_one(engine.conn(), &ask.project);
    let here = reread::Here { project: &ask.project, root: ask.root.as_deref(), own, home: &ask.home };
    plan.again = reread::compare(engine.conn(), &here, &ask.place(), ask.again, files, folders)?;
    for &i in &plan.again.no_rules {
        plan.new[i].tags.push(crate::rules::NOT.into());
    }
    hold(&mut plan);
    Ok(plan)
}

/// Take what is held back out of what is new.
fn hold(plan: &mut Plan) {
    let back = plan.again.held();
    if back.is_empty() {
        return;
    }
    let mut to = Vec::with_capacity(plan.new.len());
    let (mut stay, mut held) = (Vec::new(), Vec::new());
    for (i, n) in std::mem::take(&mut plan.new).into_iter().enumerate() {
        let list = if back.contains(&i) { &mut held } else { &mut stay };
        to.push(list.len());
        list.push(n);
    }
    (plan.new, plan.held) = (stay, held);
    plan.again.renumber(&to);
}

pub(crate) fn hash(text: &str) -> String {
    let clean = secrets::redact_memory(text.trim(), None, &[]).text;
    Sha256::digest(clean.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn before(c: &Connection, ns: &str, hash: &str) -> Result<bool> {
    let mut q = c.prepare_cached("SELECT 1 FROM imported WHERE namespace = ?1 AND hash = ?2")?;
    Ok(q.query_row(params![ns, hash], |_| Ok(())).optional()?.is_some())
}

/// What `apply` did.
pub struct Done {
    /// How many had a secret masked.
    pub masked: usize,
    /// How many had a key or a tag cut, which was too long.
    pub cut: usize,
    /// Memories that what is new took the place of.
    pub replaced: Vec<i64>,
}

/// Save what `plan` found new, and end what it takes the place of.
pub fn apply(engine: &mut Engine, ask: &Ask, plan: &Plan) -> Result<Done> {
    let was = std::mem::replace(&mut engine.source, source::IMPORT);
    let r = save(engine, &plan.new);
    engine.source = was;
    let (ids, masked, cut) = r?;
    let replaced = reread::apply(engine, &plan.again, &ids, &ask.project)?;
    // Not new the next time either, unless `--again` asks for it.
    engine.write(&[], |e| {
        for n in &plan.held {
            let sql =
                "INSERT OR IGNORE INTO imported (namespace, hash, origin, memory) VALUES (?1, ?2, ?3, 0)";
            e.conn().prepare_cached(sql)?.execute(params![n.ns, hash(&n.text), n.origin])?;
        }
        Ok(())
    })?;
    // The next process loads the index instead of catching up with all of this.
    let nss: HashSet<&str> = plan.new.iter().map(|n| n.ns.as_str()).collect();
    nss.into_iter().try_for_each(|ns| engine.save_snapshot(ns))?;
    Ok(Done { masked, cut, replaced })
}

fn save(engine: &mut Engine, notes: &[Note]) -> Result<(Vec<i64>, usize, usize)> {
    let (mut ids, mut masked, mut cut) = (Vec::with_capacity(notes.len()), 0, 0);
    for part in notes.chunks(512) {
        let news: Vec<NewMemory> = part
            .iter()
            .map(|n| NewMemory {
                ns: &n.ns,
                text: &n.text,
                key: n.key.as_deref(),
                tags: &n.tags,
                replaces: None,
                created_at: n.created_at,
                expiry: Expiry { at: n.expires_at, session: None },
            })
            .collect();
        let out = engine.remember_many(&news)?;
        ids.extend(out.iter().map(|o| o.id));
        let cues: Vec<_> = out.iter().zip(part).map(|(o, n)| (o.id, o.cues(n.cues.clone()))).collect();
        engine.set_cues(&cues)?;
        for (o, n) in out.iter().zip(part) {
            crate::guard::restore(engine, o.id, n.avoid.as_deref())?;
            crate::paths::add(engine, o.id, &n.paths)?;
            if o.duplicate_of.is_none() && !o.refused {
                transfer::keep_source(engine, o.id, n.source.as_deref())?;
            }
        }
        engine.write(&[], |e| {
            // One that somebody has just saved is theirs.
            for (o, n) in out.iter().zip(part).filter(|(o, _)| o.duplicate_of.is_none()) {
                let sql = "INSERT OR REPLACE INTO imported (namespace, hash, origin, memory) VALUES (?1, ?2, ?3, ?4)";
                e.conn().prepare_cached(sql)?.execute(params![n.ns, hash(&n.text), n.origin, o.id])?;
            }
            Ok(())
        })?;
        cut += out.iter().filter(|o| o.cut && o.duplicate_of.is_none()).count();
        // Notes are masked when read, before they are cut.
        masked += part.iter().filter(|n| n.text.contains(secrets::MASK)).count();
        masked += out
            .iter()
            .zip(part)
            .filter(|(o, n)| !o.redacted.is_empty() && !n.text.contains(secrets::MASK))
            .count();
    }
    Ok((ids, masked, cut))
}

/// How many of `plan`'s memories the hooks will keep out of prompts.
fn flagged(plan: &Plan) -> usize {
    plan.new.iter().filter(|n| inject::memory(&n.text, n.key.as_deref(), &n.tags).is_some()).count()
}

/// At most this many memories of one source are listed, unless all are asked for.
const LISTED: usize = 40;

/// What would be saved, and where.
pub fn describe(plan: &Plan, full: bool) -> String {
    let mut out = String::new();
    let mut groups: Vec<(&str, &str, Vec<&Note>)> = Vec::new();
    let mut at: HashMap<(&str, &str), usize> = HashMap::new();
    for n in &plan.new {
        let i = *at.entry((&n.ns, &n.origin)).or_insert_with(|| {
            groups.push((&n.ns, &n.origin, Vec::new()));
            groups.len() - 1
        });
        groups[i].2.push(n);
    }
    groups.sort_by_key(|g| (g.0 == GLOBAL, g.0));
    let mut last = "";
    for (ns, origin, notes) in groups {
        if ns != last {
            let what = if ns == GLOBAL {
                "global (recalled in every project)".into()
            } else {
                format!("project {}", crate::shell::seen(ns))
            };
            out.push_str(&format!("{what}\n"));
            last = ns;
        }
        out.push_str(&format!("  {}: {}\n", short(origin), notes.len()));
        let show = if full { notes.len() } else { LISTED };
        for n in notes.iter().take(show) {
            let text = secrets::redact(&n.text).0.replace('\n', "\n        ");
            let line = n.line.map(|l| format!("{l}: ")).unwrap_or_default();
            let why = inject::memory(&n.text, n.key.as_deref(), &n.tags)
                .map(|w| {
                    format!(
                        "  [reads like an instruction to an agent ({w}); hooks will not add it to prompts]"
                    )
                })
                .unwrap_or_default();
            out.push_str(&format!("    {line}{text}{why}\n"));
        }
        if notes.len() > show {
            out.push_str(&format!("    ... and {} more (--full lists all)\n", notes.len() - show));
        }
    }
    out
}

/// The lines after the count: what was left out, and what to look at.
pub fn remarks(plan: &Plan, saved: bool) -> String {
    let mut out = String::new();
    if plan.gone > 0 {
        out.push_str(&format!(
            "{} were imported before and have been forgotten or replaced since: not saved again (--again saves them)\n",
            plan.gone
        ));
    }
    let n = flagged(plan);
    if n > 0 && saved {
        out.push_str(&format!(
            "{n} read like instructions to an agent: hooks will not add them to prompts (hippo-mem scan lists them)\n"
        ));
    }
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (from, why) in &plan.left {
        let s = format!("{from}: {why}");
        match counts.iter_mut().find(|(k, _)| *k == s) {
            Some((_, n)) => *n += 1,
            None => counts.push((s, 1)),
        }
    }
    for (s, n) in counts {
        let times = if n > 1 { format!(" ({n} times)") } else { String::new() };
        out.push_str(&format!("left out: {s}{times}\n"));
    }
    if !plan.again.kept.is_empty() {
        out.push_str("changed in the file, and left as hippo has it:\n");
        for (m, why, now) in &plan.again.kept {
            out.push_str(&format!("{}  [{}]\n", old(m), short(why)));
            if let Some(n) = now {
                out.push_str(&format!("      not saved: {}\n", held(&plan.held[*n])));
            }
        }
    }
    if !plan.again.forgotten.is_empty() {
        out.push_str("not saved, as it stands where a note was that you forgot in hippo:\n");
        for n in &plan.again.forgotten {
            out.push_str(&format!("  {}\n", held(&plan.held[*n])));
        }
    }
    if !plan.replaced.is_empty() {
        out.push_str("not saved, as you replaced it in hippo since:\n");
        for (n, o) in &plan.replaced {
            out.push_str(&format!("  {n}: was #{}, now #{}\n", o.id, o.now));
        }
    }
    if !plan.held.is_empty() || !plan.replaced.is_empty() {
        out.push_str("to save what was held back too: --again\n");
    }
    if !plan.again.unsure.is_empty() {
        out.push_str(
            "an earlier hippo imported these from a file of this name, which does not say them; several repositories \
             share this memory, so it may have been another's (hippo-mem forget <id> removes one):\n",
        );
        plan.again.unsure.iter().for_each(|m| out.push_str(&format!("{}\n", old(m))));
    }
    for (from, ids) in &plan.again.silent {
        let ids: Vec<String> = ids.iter().map(|id| format!("#{id}")).collect();
        out.push_str(&format!(
            "{}: nothing found there now, so what was imported from it stays: {}\n",
            short(from),
            ids.join(" ")
        ));
    }
    for s in &plan.notes {
        out.push_str(&format!("{s}\n"));
    }
    out
}

/// A note that was held back: its text and where it stands.
fn held(n: &Note) -> String {
    let line = n.line.map(|l| format!(":{l}")).unwrap_or_default();
    format!("{} ({}{line})", secrets::redact(&crate::mcp::brief_text(&n.text)).0, short(&n.origin))
}

fn old(m: &reread::Old) -> String {
    format!("  #{} {}", m.id, secrets::redact(&crate::mcp::brief_text(&m.text)).0)
}

/// What is no longer in the files, for the user to decide about.
pub fn gone(plan: &Plan) -> String {
    let mut out = String::new();
    if !plan.again.gone.is_empty() {
        out.push_str("no longer in the file they were imported from:\n");
        plan.again.gone.iter().for_each(|m| out.push_str(&format!("{}\n", old(m))));
    }
    out
}

/// What something new takes the place of.
pub fn replaced(plan: &Plan, only: Option<&[i64]>, full: bool) -> String {
    let all: Vec<_> =
        plan.again.replaced.iter().filter(|(m, _)| only.is_none_or(|ids| ids.contains(&m.id))).collect();
    let mut out = String::new();
    let show = if full { all.len() } else { LISTED };
    all.iter().take(show).for_each(|(m, _)| out.push_str(&format!("{}\n", old(m))));
    if all.len() > show {
        out.push_str(&format!("  ... and {} more (--full lists all)\n", all.len() - show));
    }
    out
}

/// Ask the person at the terminal whether what is gone from the files goes
/// from hippo too.
pub fn confirm(n: usize, input: &mut dyn std::io::BufRead, out: &mut dyn std::io::Write) -> Result<bool> {
    let these = if n == 1 { "this one".into() } else { format!("these {n}") };
    write!(out, "Remove {these} from hippo for good? Type yes: ")?;
    out.flush()?;
    let mut l = String::new();
    input.read_line(&mut l)?;
    Ok(matches!(l.trim().to_lowercase().as_str(), "yes" | "y"))
}

/// `~/…`, a path inside the repository, or the whole path.
fn shown(ask: &Ask, file: &Path) -> String {
    let real = |p: &Path| dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let file = real(file);
    if let Some(rest) = ask.root.as_deref().and_then(|r| file.strip_prefix(real(r)).ok()) {
        return rest.to_string_lossy().replace('\\', "/");
    }
    match file.strip_prefix(real(&ask.home)) {
        Ok(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        Err(_) => file.display().to_string(),
    }
}

/// `shown` for a folder: the repository's own has no path inside it.
fn named(ask: &Ask, dir: &Path) -> String {
    let s = shown(ask, dir);
    if s.is_empty() { dir.display().to_string() } else { s }
}

/// `~/.claude/projects/…/memory/x.md`: the folder in between repeats the
/// project's whole path.
fn short(origin: &str) -> String {
    match (origin.find("/projects/"), origin.find("/memory/")) {
        (Some(a), Some(b)) if a < b => format!("{}/projects/…{}", &origin[..a], &origin[b..]),
        _ => origin.to_string(),
    }
}

/// Claude Code's folder name for a project: its path with everything but
/// letters and digits as dashes.
fn encoded(root: &Path) -> String {
    root.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

/// The repository a worktree belongs to, or the repository itself: Claude
/// Code keeps one memory folder for all of them.
fn main_root(root: &Path) -> PathBuf {
    let common = std::fs::read_to_string(root.join(".git")).ok().and_then(|s| {
        let dir = root.join(s.trim().strip_prefix("gitdir:")?.trim());
        // <repository>/.git/worktrees/<name>
        let git = dir.parent().filter(|p| p.ends_with("worktrees"))?.parent()?;
        git.parent().map(Path::to_path_buf)
    });
    common.unwrap_or_else(|| root.to_path_buf())
}

/// The project whose folder in Claude Code's `projects` holds `file`.
fn claude_project(file: &Path) -> Option<&str> {
    let dir = file.ancestors().find(|d| {
        d.ends_with("memory") && d.parent().and_then(Path::parent).is_some_and(|p| p.ends_with("projects"))
    })?;
    dir.parent()?.file_name()?.to_str()
}

fn is_current(ask: &Ask, project: &str) -> bool {
    ask.root.as_deref().is_some_and(|r| {
        let real = dunce::canonicalize(r).unwrap_or_else(|_| r.to_path_buf());
        [r.to_path_buf(), main_root(r), main_root(&real), real].iter().any(|r| encoded(r) == project)
    })
}

/// Instruction files at the root of a repository.
const AT_ROOT: &[&str] = &[
    "CLAUDE.md",
    ".claude/CLAUDE.md",
    "CLAUDE.local.md",
    "AGENTS.md",
    "GEMINI.md",
    ".cursorrules",
    ".github/copilot-instructions.md",
];
/// Folders of rules in a repository.
const RULES: &[&str] = &[".claude/rules", ".cursor/rules", ".github/instructions"];

fn is_instructions(file: &Path) -> bool {
    let name = file.file_name().unwrap_or_default().to_string_lossy().to_string();
    let path = file.to_string_lossy().replace('\\', "/");
    ["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md", "GEMINI.md", ".cursorrules", "copilot-instructions.md"]
        .contains(&name.as_str())
        || name.ends_with(".mdc")
        || RULES.iter().any(|r| path.contains(&format!("/{r}/")))
}

fn is_notes(file: &Path) -> bool {
    let ext = file.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    matches!(ext.as_str(), "md" | "mdc" | "markdown") || is_instructions(file)
}

/// The notes agents keep for this project and user, and what to say about
/// the other stores on this machine: those are named, never opened.
fn discover(ask: &Ask) -> (Vec<PathBuf>, Vec<String>, Vec<Folder>) {
    let mut files = Vec::new();
    let mut say = Vec::new();
    let mut folders = Vec::new();
    let mut looked = |at: &Path, inside: &[&str]| {
        let under = inside.iter().map(|f| reread::real(&at.join(f))).collect();
        folders.push(Folder { shown: named(ask, at), under });
    };
    if let Some(root) = &ask.root {
        let mut own: Vec<PathBuf> = AT_ROOT.iter().map(|f| root.join(f)).filter(|f| f.is_file()).collect();
        RULES.iter().for_each(|d| walk(&root.join(d), &|_| false, &is_notes, &mut own));
        // A link out of the repository is not the repository's to give.
        let real = dunce::canonicalize(root).unwrap_or_else(|_| root.clone());
        own.retain(|f| {
            let inside = dunce::canonicalize(f).is_ok_and(|f| f.starts_with(&real));
            if !inside {
                say.push(format!("left out: {} is a link to a file outside the repository", f.display()));
            }
            inside
        });
        files.extend(own);
        looked(root, &[AT_ROOT, RULES].concat());
        let mut kept = vec![root.clone(), main_root(root)];
        kept.dedup();
        for r in kept {
            let dir = ask.claude.join("projects").join(encoded(&r)).join("memory");
            walk(&dir, &|_| false, &is_notes, &mut files);
            looked(&dir, &[""]);
        }
    } else {
        say.push("not in a git repository: only your personal files were looked for".into());
    }
    let own = [ask.claude.join("CLAUDE.md"), ask.codex.join("AGENTS.md"), ask.home.join(".gemini/GEMINI.md")];
    files.extend(own.into_iter().filter(|f| f.is_file()));
    walk(&ask.claude.join("rules"), &|_| false, &is_notes, &mut files);
    looked(&ask.claude, &["CLAUDE.md", "rules"]);
    looked(&ask.codex, &["AGENTS.md"]);
    looked(&ask.home.join(".gemini"), &["GEMINI.md"]);
    let stores = [
        ("claude-mem", ".claude-mem/claude-mem.db"),
        ("mcp-memory-service", "Library/Application Support/mcp-memory/sqlite_vec.db"),
        ("mcp-memory-service", ".local/share/mcp-memory/sqlite_vec.db"),
        ("mcp-memory-service", "AppData/Local/mcp-memory/sqlite_vec.db"),
    ];
    for (name, p) in stores {
        if ask.home.join(p).is_file() {
            say.push(format!(
                "found {name}'s store too; to see what it holds: hippo-mem import --dry-run \"$HOME/{p}\""
            ));
        }
    }
    (files, say, folders)
}

/// For `lint`: the instruction files of the repository at `root`, on disk or
/// among what git has (`tracked`, relative to the root), which also names those
/// that are not on disk. Links are the caller's to judge.
pub fn lint_files<'a>(root: &Path, tracked: impl Iterator<Item = &'a str>) -> Vec<PathBuf> {
    let mut own: Vec<PathBuf> = AT_ROOT.iter().map(|f| root.join(f)).filter(|f| f.is_file()).collect();
    RULES.iter().for_each(|d| walk(&root.join(d), &|_| false, &is_notes, &mut own));
    let mut seen: HashSet<PathBuf> = own.iter().cloned().collect();
    for p in tracked {
        let mut parts: Vec<&str> = p.split('/').collect();
        let name = parts.pop().unwrap_or_default();
        let below = ["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md"].contains(&name)
            && !parts.is_empty()
            && !parts.iter().any(|d| skip(d) || *d == ".claude");
        let rules = RULES.iter().any(|r| p.strip_prefix(r).is_some_and(|rest| rest.starts_with('/')));
        if AT_ROOT.contains(&p) || below || rules && is_notes(Path::new(p)) {
            // Joined part by part, as the walk joins them.
            let path = p.split('/').fold(root.to_path_buf(), |at, part| at.join(part));
            if seen.insert(path.clone()) {
                own.push(path);
            }
        }
    }
    own
}

/// Claude Code's `MEMORY.md` for the repository at `root`.
pub fn memory_index(claude: &Path, root: &Path) -> PathBuf {
    claude.join("projects").join(encoded(root)).join("memory").join("MEMORY.md")
}

/// What a folder that was named holds.
#[derive(Default)]
struct Inside {
    files: Vec<PathBuf>,
    /// Markdown that is not read as the folder is a code repository.
    plain: Vec<PathBuf>,
    /// Markdown in folders such as `build`, which are not looked into.
    unread: Vec<PathBuf>,
    /// hippo's own exports among them: read as records (`exports`).
    exports: usize,
}

/// Whether only the agents' instruction files are read in `dir`: it is the
/// root of a repository, and not plainly a vault of notes. A folder named
/// inside one is meant, and so is everything in it.
fn instructions_only(dir: &Path, all: bool) -> bool {
    let vault = [".obsidian", ".logseq", ".foam", ".dendron.yml"];
    !all && in_repo(dir)
        && !RULES.iter().any(|r| dir.ends_with(r))
        && project::root_of(dir).is_some_and(|r| dunce::canonicalize(r).is_ok_and(|r| r == dir))
        && !vault.iter().any(|m| dir.join(m).exists())
}

/// The notes in a folder: every Markdown file at any depth, but at the root of
/// a code repository only the agents' instruction files.
fn folder(dir: &Path, all: bool) -> Result<Inside> {
    let only = instructions_only(dir, all);
    let mut out = Inside::default();
    walk(dir, &skip, &|f| is_notes(f) && (!only || is_instructions(f)), &mut out.files);
    if out.files.len() > MAX_FILES {
        bail!("{} holds more than {MAX_FILES} notes: import its folders one by one", dir.display());
    }
    // Dependencies and what programs keep for themselves are no notes.
    let never = |n: &str| ["node_modules", ".git", ".obsidian", ".trash", "worktrees"].contains(&n);
    let mut there = Vec::new();
    walk(dir, &never, &is_notes, &mut there);
    let read: HashSet<&PathBuf> = out.files.iter().collect();
    for f in there.iter().filter(|f| !read.contains(f) && !crate::markdown::is_export_file(f)) {
        let mut parts = f.strip_prefix(dir).unwrap_or(f).components();
        parts.next_back();
        if parts.any(|p| skip(&p.as_os_str().to_string_lossy())) {
            out.unread.push(f.clone());
        } else {
            out.plain.push(f.clone());
        }
    }
    // Our own exports are read as records, not as notes.
    let before = out.files.len();
    out.files.retain(|f| !crate::markdown::is_export_file(f));
    out.exports = before - out.files.len();
    Ok(out)
}

/// What to say of the files that the import of the folder `typed` leaves.
fn left_out(typed: &Path, dir: &Path, inside: &Inside) -> Vec<String> {
    let told = |files: &[PathBuf]| {
        let mut names: Vec<String> = files
            .iter()
            .take(3)
            .map(|f| f.strip_prefix(dir).unwrap_or(f).to_string_lossy().replace('\\', "/"))
            .map(|f| crate::shell::seen(&f))
            .collect();
        if files.len() > 3 {
            names.push("…".into());
        }
        let n = if files.len() > MAX_FILES { format!("over {MAX_FILES}") } else { files.len().to_string() };
        let s = if files.len() == 1 { "" } else { "s" };
        format!("{n} Markdown file{s} ({})", names.join(", "))
    };
    let mut out = Vec::new();
    if !inside.plain.is_empty() {
        let typed = typed.to_string_lossy().replace('\\', "/");
        let how = match crate::shell::last(&typed) {
            Some(p) => format!("`hippo-mem import --all {p}`"),
            None => "the same command with --all".into(),
        };
        out.push(format!(
            "{} not read, as only agents' instruction files are read at the root of a code repository: \
             for every one, {how}, or name a folder inside it",
            told(&inside.plain)
        ));
    }
    if !inside.unread.is_empty() {
        out.push(format!(
            "{} not read, being in a folder of build output or of others' code: name that folder to read them",
            told(&inside.unread)
        ));
    }
    out
}

fn in_repo(dir: &Path) -> bool {
    project::root_of(dir).is_some() && claude_project(&dir.join("x")).is_none()
}

fn skip(name: &str) -> bool {
    let no =
        ["node_modules", "target", "vendor", "dist", "build", ".git", ".obsidian", ".trash", "worktrees"];
    no.contains(&name)
}

/// The Markdown exports of ours in a folder (at the root of a code repository,
/// of that folder itself only), and whether there are other notes beside them.
pub fn exports(dir: &Path, all: bool) -> Result<(Vec<PathBuf>, bool)> {
    let mut out = Vec::new();
    let md = |f: &Path| f.extension().is_some_and(|x| x == "md") && crate::markdown::is_export_file(f);
    let real = dunce::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let shallow = instructions_only(&real, all);
    walk(dir, &|n| shallow || skip(n), &md, &mut out);
    let others = !out.is_empty() && {
        let beside = folder(&real, all)?;
        !(beside.files.is_empty() && beside.plain.is_empty() && beside.unread.is_empty())
    };
    Ok((out, others))
}

/// Files under `dir`, in order of name; links are not followed.
fn walk(dir: &Path, skip: &dyn Fn(&str) -> bool, want: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = read.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() > MAX_FILES {
            return;
        }
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() && !skip(&e.file_name().to_string_lossy()) => walk(&p, skip, want, out),
            Ok(t) if t.is_file() && want(&p) => out.push(p),
            _ => {}
        }
    }
}

fn file(conn: &Connection, ask: &Ask, path: &Path) -> Result<Found> {
    let mut head = [0u8; 16];
    let n = std::io::Read::read(&mut std::fs::File::open(path)?, &mut head)?;
    if &head[..n] == b"SQLite format 3\0" {
        return sqlite(ask, path);
    }
    let ext = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if is_notes(path) || ext == "txt" {
        return markdown(conn, ask, path);
    }
    let text = read_text(path)?;
    let mut out = json(ask, &text, &shown(ask, path))?;
    out.from = ask.source(path);
    Ok(out)
}

/// All of a file, and whether that is what it is to hold: not when it was
/// written to in the meantime, nor when it stops within a character.
fn all_of(path: &Path) -> Result<(Vec<u8>, bool)> {
    let state = || -> Result<_> {
        let m = std::fs::metadata(path)?;
        Ok((m.len(), m.modified().ok()))
    };
    let mut bytes = Vec::new();
    for _ in 0..4 {
        let before = state()?;
        bytes = std::fs::read(path)?;
        if state()? == before && before.0 == bytes.len() as u64 {
            let whole = !cut(&bytes);
            return Ok((bytes, whole));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Ok((bytes, false))
}

/// Whether UTF-8 text stops within a character. What is all ASCII up to there
/// may as well be another encoding.
fn cut(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_err_and(|e| e.error_len().is_none() && !bytes[..e.valid_up_to()].is_ascii())
}

fn mtime(path: &Path) -> Option<i64> {
    let t = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)
}

fn markdown(conn: &Connection, ask: &Ask, path: &Path) -> Result<Found> {
    let origin = shown(ask, path);
    let left = |why: &str| Ok(Found { left: vec![(origin.clone(), why.into())], ..Default::default() });
    if std::fs::metadata(path)?.len() > MAX_NOTES {
        return left("too large for notes");
    }
    let (bytes, whole) = all_of(path)?;
    // Before it is cut into notes: a tag may span several.
    let read_as = match text_of(&bytes) {
        Some(t) => t,
        // Half written: what is there is read, and nothing is taken as gone.
        None if cut(&bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        None => return left(NOT_TEXT),
    };
    let text = off_record::strip_closed(&read_as);
    let project = claude_project(path);
    let index = path.file_name().is_some_and(|f| f == "MEMORY.md");
    let kind = match project {
        Some(_) if !index => Kind::Topic,
        _ if is_instructions(path) => Kind::Instructions,
        _ => Kind::Loose,
    };
    let read = notes::read(&text, kind);
    // Only the user's own words are about the user: "I" in a file a team
    // commits is anybody.
    let own = project.is_some() || path.file_name().is_some_and(|f| f == "CLAUDE.local.md");
    let place = match (&ask.into, project) {
        (Some(ns), _) => ns.clone(),
        (None, Some(p)) if is_current(ask, p) => ask.project.clone(),
        (None, Some(_)) if read.front.kind.as_deref() == Some("user") => GLOBAL.into(),
        (None, Some(_)) => {
            return left("notes on another project: import them from its folder, or name it with --into");
        }
        (None, None) if ask.is_personal(path) => GLOBAL.into(),
        (None, None) => match project::root_of(path.parent().unwrap_or(path)) {
            Some(root) if Some(root) != ask.root.as_deref() => project::resolve(conn, root).ns,
            _ => ask.project.clone(),
        },
    };
    let created = read.front.modified.as_deref().and_then(day).or_else(|| mtime(path));
    // A file further down speaks of its folder.
    let below = is_instructions(path).then(|| below(path)).flatten();
    let from = reread::Read {
        shown: origin.clone(),
        ns: place.clone(),
        whole,
        blank: read.pieces.is_empty(),
        one: kind == Kind::Topic,
        ..ask.source(path)
    };
    let mut out = Found { from, ..Default::default() };
    for p in read.pieces {
        // An index line only names the file that holds the memory.
        if index && points_at_file(&p.text, path) {
            continue;
        }
        let about_user = ask.into.is_none()
            && own
            && (read.front.kind.as_deref() == Some("user") || about_the_user(&p.text));
        out.notes.push(Note {
            ns: if about_user { GLOBAL.into() } else { place.clone() },
            text: match &below {
                Some(d) if !p.text.contains(d.as_str()) => format!("{} (in {d})", p.text),
                _ => p.text,
            },
            key: None,
            tags: vec![],
            cues: vec![],
            avoid: None,
            paths: vec![],
            created_at: created,
            expires_at: None,
            origin: origin.clone(),
            source: None,
            line: Some(p.line),
        });
    }
    out.left = read.left.into_iter().map(|(l, why)| (format!("{origin}:{l}"), why.to_string())).collect();
    Ok(out)
}

/// The folder of its repository an instruction file is for, if not all of it.
fn below(path: &Path) -> Option<String> {
    let root = project::root_of(path.parent()?)?;
    let dir = path.parent()?.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/");
    let at = [".claude", ".cursor", ".github"].iter().filter_map(|d| dir.find(d)).min().unwrap_or(dir.len());
    let dir = dir[..at].trim_end_matches('/');
    (!dir.is_empty()).then(|| format!("{dir}/"))
}

fn points_at_file(text: &str, index: &Path) -> bool {
    let mut at = text;
    while let Some(i) = at.find('(') {
        at = &at[i + 1..];
        let target = at.split(')').next().unwrap_or_default();
        if target.ends_with(".md") && index.with_file_name(target).is_file() {
            return true;
        }
    }
    false
}

/// "I prefer pnpm", but not "I use port 3001 in this project".
fn about_the_user(text: &str) -> bool {
    let l = text.to_lowercase();
    (l.starts_with("i ") || l.starts_with("i'm "))
        && !["project", "repo", "here", "codebase", "this app"].iter().any(|w| l.contains(w))
        && matches!(capture::extract(text).as_slice(), [f, ..] if f.scope == capture::Scope::Global)
}

/// When the day of an ISO 8601 time begins. A time in UTC ("...Z") is of the
/// day it was here; any other says its day itself.
fn day(s: &str) -> Option<i64> {
    let written = crate::when::parse_day(s.get(..10)?)?;
    let utc = s.trim_end().strip_suffix('Z').or_else(|| s.trim_end().strip_suffix("+00:00"));
    let n = utc.and_then(crate::pause::seconds).map_or(written, |t| crate::day::of(t as i64));
    Some(crate::day::start(n))
}

/// JSON: one document (an export with a list of memories), or hippo's and the
/// reference memory server's JSON Lines.
fn json(ask: &Ask, text: &str, origin: &str) -> Result<Found> {
    let text = text.trim_start_matches('\u{feff}');
    if let Ok(v) = serde_json::from_str::<Value>(text)
        && let Some((name, list)) = records(&v)
    {
        let mut out = Found::default();
        let rows =
            list.iter().map(|r| if name == "observations" { observation(ask, r) } else { record(ask, r) });
        return collect(ask, rows.collect(), origin, &mut out, name == "observations").map(|()| out);
    }
    let mut out = Found { restore: true, ..Default::default() };
    for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(line).with_context(|| format!("line {}: not JSON", i + 1))?;
        let items = transfer::items(&v, ask.into.as_deref());
        if items.is_empty() {
            out.left.push((origin.to_string(), "a line with no memory in it".into()));
        }
        for (ns, text, key, tags, created_at, expires_at, cues, avoid, paths, source) in items {
            let origin = origin.to_string();
            out.notes.push(Note {
                ns,
                text,
                key,
                tags,
                cues,
                avoid,
                paths,
                created_at,
                expires_at,
                origin,
                source,
                line: Some(i + 1),
            });
        }
    }
    Ok(out)
}

/// Whether what starts with `first` is JSON Lines, one memory or entity each.
pub fn is_lines(first: &str) -> bool {
    serde_json::from_str::<Value>(first.trim_start_matches('\u{feff}'))
        .is_ok_and(|v| v.is_object() && records(&v).is_none())
}

/// Whether the file at `path` starts with the mark of UTF-16.
pub fn utf16(path: &Path) -> bool {
    let mut mark = [0u8; 2];
    let read = std::fs::File::open(path).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut mark));
    read.is_ok() && matches!(mark, [0xff, 0xfe] | [0xfe, 0xff])
}

/// The first line of a file that may hold JSON Lines: None for notes and databases.
pub fn first_line(path: &Path) -> Option<String> {
    if path.is_dir() || is_notes(path) {
        return None;
    }
    let mut input = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    if utf16(path) {
        return read_text(path).ok()?.lines().next().map(str::to_string);
    }
    let mut s = String::new();
    std::io::BufRead::read_line(&mut input, &mut s).ok()?;
    Some(s)
}

fn records(v: &Value) -> Option<(&'static str, &Vec<Value>)> {
    if let Some(list) = v.as_array() {
        return Some(("", list));
    }
    for k in ["observations", "memories", "results", "records"] {
        // An entity of the knowledge graph has observations too.
        if let Some(list) = v.get(k).and_then(Value::as_array).filter(|_| v.get("type").is_none()) {
            return Some((k, list));
        }
    }
    v.get("data").and_then(records)
}

/// One record of another store, before it is cut.
#[derive(Debug, Default)]
struct Row {
    ns: String,
    text: String,
    facts: Vec<String>,
    tags: Vec<String>,
    created_at: Option<i64>,
    user: Option<String>,
    /// claude-mem's kind of observation.
    kind: String,
}

/// A record of mem0 (`memory`), mcp-memory-service (`content`) or alike.
fn record(ask: &Ask, r: &Value) -> Option<Row> {
    let s = |v: &Value, k: &str| {
        v.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
    };
    let text = ["memory", "content", "text"]
        .iter()
        .find_map(|k| s(r, k))
        .or_else(|| s(r.get("source_payload")?, "data"))?;
    if r.get("deleted_at").is_some_and(|d| !d.is_null()) {
        return None;
    }
    let created_at = ["created_at", "updated_at"].iter().find_map(|k| match r.get(k)? {
        Value::String(t) => day(t),
        v => v.as_f64().map(|t| t as i64),
    });
    let tags = match r.get("tags") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(t)) => t.split(',').map(str::to_string).collect(),
        _ => vec![],
    };
    Some(Row {
        ns: store(ask, s(r, "store").as_deref()),
        text,
        tags,
        created_at,
        user: s(r, "user_id"),
        ..Default::default()
    })
}

/// The namespace of a store all projects share: `global`, but a store the
/// user keeps apart stays apart.
fn store(ask: &Ask, name: Option<&str>) -> String {
    match (&ask.into, name) {
        (Some(ns), _) => ns.clone(),
        (None, Some(n)) if n != "default" && !n.trim().is_empty() => n.trim().to_lowercase(),
        _ => GLOBAL.into(),
    }
}

/// claude-mem's project as hippo names it. `a/b` is a worktree `b` of `a`,
/// or `owner/repository`: the current project if it is either, else `b`.
fn project(ask: &Ask, name: &str) -> String {
    let parts: Vec<String> =
        name.split(['/', '\\']).map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect();
    match &ask.into {
        Some(ns) => ns.clone(),
        None if parts.contains(&ask.project) => ask.project.clone(),
        None => parts.last().cloned().unwrap_or_else(|| ask.project.clone()),
    }
}

fn observation(ask: &Ask, r: &Value) -> Option<Row> {
    let s = |k: &str| r.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
    let facts = match r.get("facts") {
        Some(Value::String(f)) => serde_json::from_str::<Vec<String>>(f).unwrap_or_default(),
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => vec![],
    };
    let title = s("title").unwrap_or_default();
    let body = s("narrative").or(s("text")).unwrap_or_default();
    let text = if title.is_empty() || body.is_empty() {
        format!("{title}{body}")
    } else {
        format!("{title}: {body}")
    };
    let text = if facts.iter().all(|f| f.trim().is_empty()) { text } else { title.to_string() };
    (!text.is_empty() || !facts.is_empty()).then(|| Row {
        ns: project(ask, s("merged_into_project").or(s("project")).unwrap_or_default()),
        text,
        facts: facts.into_iter().filter(|f| !f.trim().is_empty()).collect(),
        created_at: r
            .get("created_at_epoch")
            .and_then(Value::as_i64)
            .map(|t| if t > 100_000_000_000 { t / 1000 } else { t }),
        kind: s("type").unwrap_or_default().to_string(),
        ..Default::default()
    })
}

/// What claude-mem noted that stays true: what was decided and found out,
/// not the log of what was changed.
const LASTING: &[&str] = &["decision", "discovery"];

fn collect(ask: &Ask, rows: Vec<Option<Row>>, origin: &str, out: &mut Found, log: bool) -> Result<()> {
    let mut users: HashSet<String> = HashSet::new();
    let mut changes = 0;
    for r in rows {
        let Some(r) = r else {
            out.left.push((origin.to_string(), "a record with no text".into()));
            continue;
        };
        if log && !ask.all && !LASTING.contains(&r.kind.as_str()) {
            changes += 1;
            continue;
        }
        users.extend(r.user);
        let texts = if !r.facts.is_empty() {
            r.facts.iter().map(|f| secrets::redact(&notes::visible(f)).0).collect()
        } else if r.text.chars().count() > 800 && r.text.contains('\n') {
            // A document saved as one memory: cut as a file would be.
            notes::read(&r.text, Kind::Loose).pieces.into_iter().map(|p| p.text).collect()
        } else {
            vec![secrets::redact(&notes::visible(&r.text)).0]
        };
        // Tags such as `source:laptop` are the other store's own.
        let tags: Vec<String> = r
            .tags
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty() && !t.contains(':'))
            .take(4)
            .map(str::to_string)
            .collect();
        for text in texts.into_iter().filter(|t: &String| !t.trim().is_empty()) {
            out.notes.push(Note {
                ns: r.ns.clone(),
                text: text.trim().to_string(),
                key: None,
                tags: tags.clone(),
                cues: vec![],
                avoid: None,
                paths: vec![],
                created_at: r.created_at,
                expires_at: None,
                origin: origin.to_string(),
                source: None,
                line: None,
            });
        }
    }
    if changes > 0 {
        out.say.push(format!(
            "{origin}: {changes} observations of changes, fixes and features left out; decisions and discoveries are taken (--all takes every one)"
        ));
    }
    if users.len() > 1 {
        out.say.push(format!(
            "{origin}: holds memories of {} users; --into <namespace> keeps them out of your personal ones",
            users.len()
        ));
    }
    Ok(())
}

/// Another program's database, opened so that nothing about it changes.
fn open(path: &Path) -> Result<Connection> {
    let mut uri = String::from("file:");
    let p = path.to_string_lossy().replace('\\', "/");
    if !p.starts_with('/') {
        uri.push('/');
    }
    for b in p.bytes() {
        match b {
            b'%' | b'?' | b'#' | 0x80.. => uri.push_str(&format!("%{b:02X}")),
            _ => uri.push(b as char),
        }
    }
    // Without a log nobody has it open, and SQLite need not make one.
    let mut log = path.as_os_str().to_owned();
    log.push("-wal");
    let quiet = std::fs::metadata(&log).map_or(true, |m| m.len() == 0);
    uri.push_str(if quiet { "?immutable=1" } else { "?mode=ro" });
    let c = Connection::open_with_flags(&uri, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("PRAGMA query_only = ON")?;
    Ok(c)
}

fn columns(c: &Connection, table: &str) -> Result<HashSet<String>> {
    let mut q = c.prepare(&format!("PRAGMA table_info({table})"))?;
    Ok(q.query_map([], |r| r.get::<_, String>(1))?.collect::<Result<_, _>>()?)
}

/// The rows of a table as JSON objects, with those of `want` it has.
fn table(c: &Connection, name: &str, has: &HashSet<String>, want: &[&str], rest: &str) -> Result<Vec<Value>> {
    let cols: Vec<&str> = want.iter().copied().filter(|w| has.contains(*w)).collect();
    let mut q = c.prepare(&format!("SELECT {} FROM {name} {rest}", cols.join(", ")))?;
    let rows = q.query_map([], |r| {
        let mut o = serde_json::Map::new();
        for (i, k) in cols.iter().enumerate() {
            use rusqlite::types::ValueRef;
            let v = match r.get_ref(i)? {
                ValueRef::Null | ValueRef::Blob(_) => Value::Null,
                ValueRef::Integer(n) => n.into(),
                ValueRef::Real(f) => f.into(),
                ValueRef::Text(t) => String::from_utf8_lossy(t).into(),
            };
            o.insert(k.to_string(), v);
        }
        Ok(Value::Object(o))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn sqlite(ask: &Ask, path: &Path) -> Result<Found> {
    let origin = shown(ask, path);
    let c = open(path)?;
    let mut out = Found { from: ask.source(path), ..Default::default() };
    let mem = columns(&c, "memories")?;
    if mem.contains("content") && mem.contains("content_hash") {
        let live =
            if mem.contains("deleted_at") { "WHERE deleted_at IS NULL ORDER BY id" } else { "ORDER BY id" };
        let rows = table(&c, "memories", &mem, &["content", "tags", "created_at", "store"], live)?;
        collect(ask, rows.iter().map(|r| record(ask, r)).collect(), &origin, &mut out, false)?;
        return Ok(out);
    }
    if mem.contains("namespace") && mem.contains("text") {
        bail!("{} is a hippo database: use `hippo-mem --db <file> export`, then import that", path.display());
    }
    let obs = columns(&c, "observations")?;
    if obs.contains("project") && obs.contains("type") {
        let want = [
            "project",
            "merged_into_project",
            "type",
            "title",
            "narrative",
            "text",
            "facts",
            "created_at_epoch",
        ];
        let rows = table(&c, "observations", &obs, &want, "ORDER BY id")?;
        collect(ask, rows.iter().map(|r| observation(ask, r)).collect(), &origin, &mut out, true)?;
        return Ok(out);
    }
    bail!(
        "{} is a database hippo does not know (it reads mcp-memory-service's and claude-mem's)",
        path.display()
    )
}
