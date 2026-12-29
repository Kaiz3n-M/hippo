//! Team memory through git (`hippo-mem team`).
//!
//! Project memories a person chooses to share are written to
//! `.hippo/memories.jsonl` in the repository, which the team commits like any
//! other file. Every clone reads it back into its own store (the project's
//! namespace), so a decision one person saved is recalled by everyone's
//! agent after the next pull. There is no server: git carries the file.
//!
//! The file is built to merge well:
//! - one memory per line, sorted by a stable id that starts with the
//!   memory's time, so new memories are appended and two people adding
//!   memories touch different lines;
//! - nothing machine-specific (no local ids, paths, vectors or namespace),
//!   and text with its whitespace normalised, so two clones write the same
//!   bytes for the same memories;
//! - a memory never changes, it only ends: replacing one adds the new line
//!   and marks the old one `superseded_by`, forgetting one turns its line
//!   into `{"id":…,"deleted":true}`. Ends only move one way (live, then
//!   superseded, then deleted), so when a merge keeps two versions of a line
//!   the later stage wins, whatever the order. The one thing a line can
//!   still get is cues, once, if it was shared without any;
//! - `.hippo/.gitattributes` asks git for a union merge of the file, so
//!   concurrent appends never conflict. A conflict left in the file anyway
//!   (some hosts ignore merge drivers) is read with both sides kept, and the
//!   next sync writes the file back in order.
//!
//! Keyed facts converge the same way on every clone: of the live memories
//! under one key, the latest wins (ties go to the larger id), and the others
//! are marked as superseded by it.
//!
//! Personal (`global`) memories are never written. Nothing is shared unless
//! asked: by id (`hippo-mem team share`), at save time (`remember --share`,
//! `shared: true`), or for every project memory with `hippo-mem team init --all`.
//! Replacing or forgetting a shared memory is written back, as is a memory
//! saved later that replaces a shared one. Text that looks like a credential
//! is never written (`secret_reason`).

use crate::engine::{Engine, Memory};
use crate::mcp::GLOBAL;
use crate::playbook;
use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const DIR: &str = ".hippo";
pub const FILE: &str = "memories.jsonl";
const ATTRIBUTES: &str =
    "# Keep both sides' lines when branches add memories; `hippo-mem team sync` puts them back in order.
memories.jsonl merge=union
";

/// Local bookkeeping, beside (not inside) the memories table: which
/// repositories share, and which local memory each shared line is.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS team_repos (
    namespace TEXT PRIMARY KEY,
    root      TEXT    NOT NULL,
    share_all INTEGER NOT NULL DEFAULT 0,
    seen      INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS team_memories (
    namespace TEXT    NOT NULL,
    sid       TEXT    NOT NULL,
    memory_id INTEGER NOT NULL,
    state     INTEGER NOT NULL,
    synced_at INTEGER NOT NULL,
    PRIMARY KEY (namespace, sid)
);
CREATE INDEX IF NOT EXISTS team_memories_mem ON team_memories(memory_id);
CREATE TABLE IF NOT EXISTS team_all (
    namespace TEXT PRIMARY KEY,
    git       TEXT    NOT NULL,
    birth     TEXT    NOT NULL,
    paused    INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS team_told (git TEXT PRIMARY KEY);
CREATE TABLE IF NOT EXISTS team_wrote (memory_id INTEGER PRIMARY KEY, own INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS team_born (
    memory_id INTEGER NOT NULL,
    old       INTEGER NOT NULL,
    PRIMARY KEY (memory_id, old)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS team_alone (memory_id INTEGER PRIMARY KEY, namespace TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS team_taken (memory_id INTEGER PRIMARY KEY);
CREATE TABLE IF NOT EXISTS team_met (memory_id INTEGER PRIMARY KEY);
";

/// Marked for sharing, not written yet.
const PENDING: i64 = 0;
/// In the file (written from here, or read from it).
const SYNCED: i64 = 1;
/// Unshared: kept here, removed from the file, never shared again by `--all`.
const PRIVATE: i64 = 2;
/// A teammate's line that the file has as replaced or deleted, or that went
/// here with something else. It is not live here again, and nothing is written.
const OVER: i64 = 3;
/// Raised when `import` learns something new, so that every store syncs once.
const LOGIC: i64 = 1;

/// One line of the team file.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Entry {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
    /// How it may be asked for (see `cues`); after the other fields, where a
    /// version of hippo that does not know them writes them too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<String>,
    /// A playbook with its line breaks. `text` has it on one line: hippo
    /// 0.11 writes every text back that way, and keeps fields it does not
    /// know. Only read if it says the same as `text`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// The files it is for (see `paths`); a version that does not know the
    /// field keeps it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// Fields from newer versions of hippo, kept as they are.
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Entry {
    /// 0 live, 1 superseded, 2 deleted: a line only ever moves up.
    fn stage(&self) -> u8 {
        if self.deleted {
            2
        } else if self.superseded_by.is_some() {
            1
        } else {
            0
        }
    }

    fn live(&self) -> bool {
        self.stage() == 0
    }

    fn line(&self) -> String {
        serde_json::to_string(self).expect("plain data")
    }

    fn tombstone(id: &str) -> Self {
        Entry { id: id.to_string(), deleted: true, ..Default::default() }
    }

    fn of(sid: &str, m: &Memory) -> Self {
        Entry {
            id: sid.to_string(),
            at: Some(m.created_at),
            key: m.key.as_deref().map(normalise).filter(|k| !k.is_empty()),
            tags: tags(&m.tags),
            text: Some(normalise(&m.text)),
            form: Some(m.text.trim().to_string()).filter(|t| playbook::is_memory(m) && t.contains('\n')),
            ..Default::default()
        }
    }

    /// The text to store: a playbook in its form, as far as it can be told
    /// from one line when the file has no more.
    fn full_text(&self) -> String {
        let text = self.text.as_deref().unwrap_or_default();
        match (&self.form, playbook::parse(text)) {
            (Some(f), _) => f.clone(),
            (None, Some(p)) if playbook::is(self.key.as_deref(), text) => p.render(),
            _ => text.to_string(),
        }
    }
}

/// The cues of memory `id` that may go in the file.
fn shared_cues(engine: &Engine, id: i64) -> Result<Vec<String>> {
    Ok(engine.cues_of(id)?.into_iter().filter(|c| secret_reason(c).is_none()).collect())
}

/// Single spaces, no leading or trailing ones: the same memory is the same bytes.
pub fn normalise(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Sorted, unique, without hippo's internal markers.
fn tags(t: &[String]) -> Vec<String> {
    let mut v: Vec<String> = t
        .iter()
        .map(|t| normalise(t))
        .filter(|t| !t.is_empty() && t != crate::tidy::TAG)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    v.dedup();
    v
}

/// 64-bit FNV-1a: stable across platforms and versions, unlike `DefaultHasher`.
#[derive(Clone, Copy)]
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(mut self, b: &[u8]) -> Self {
        for &x in b {
            self.0 ^= u64::from(x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // A separator, so ("ab", "c") and ("a", "bc") differ.
        self.0 ^= 0xff;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        self
    }
    fn int(self, i: i64) -> Self {
        self.bytes(&i.to_le_bytes())
    }
}

/// The stable id of a shared memory: its time in hex (so the file is in
/// order of time and new lines go at the end), then a hash of what it says.
/// `n` > 0 when an earlier id for the same memory was deleted from the file.
fn sid(m: &Memory, n: i64) -> String {
    let h = Fnv::new()
        .bytes(normalise(&m.text).as_bytes())
        .bytes(normalise(m.key.as_deref().unwrap_or("")).as_bytes())
        .int(m.created_at)
        .int(n);
    format!("{:08x}-{:012x}", m.created_at.max(0), h.0 & 0xffff_ffff_ffff)
}

/// Why `m` must not be shared, if its text, key or a tag holds a credential.
/// A shared memory lands in git history, where a leaked key cannot be taken
/// back, so these are never written to the team file.
pub fn secret_in(m: &Memory) -> Option<&'static str> {
    if let Some(k) = crate::secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags).kinds.first() {
        return Some(k);
    }
    secret_reason(&m.text)
        .or_else(|| m.key.as_deref().and_then(secret_reason))
        .or_else(|| m.tags.iter().find_map(|t| secret_reason(t)))
}

/// Why `text` must not be shared, if it holds a secret: the redaction
/// module's detector first, then this list as a floor for what must never
/// reach a shared file.
pub fn secret_reason(text: &str) -> Option<&'static str> {
    if let Some(f) = crate::secrets::find(text).first() {
        return Some(f.kind);
    }
    if text.contains("PRIVATE KEY-----") || text.contains("PRIVATE KEY BLOCK-----") {
        return Some("a private key");
    }
    const PREFIXES: &[(&str, usize, &str)] = &[
        ("AKIA", 16, "an AWS access key"),
        ("ASIA", 16, "an AWS access key"),
        ("ghp_", 30, "a GitHub token"),
        ("gho_", 30, "a GitHub token"),
        ("ghu_", 30, "a GitHub token"),
        ("ghs_", 30, "a GitHub token"),
        ("ghr_", 30, "a GitHub token"),
        ("github_pat_", 20, "a GitHub token"),
        ("glpat-", 20, "a GitLab token"),
        ("xoxb-", 10, "a Slack token"),
        ("xoxp-", 10, "a Slack token"),
        ("xoxa-", 10, "a Slack token"),
        ("xoxr-", 10, "a Slack token"),
        ("xoxs-", 10, "a Slack token"),
        ("sk-", 20, "an API key"),
        ("sk_live_", 16, "a Stripe key"),
        ("rk_live_", 16, "a Stripe key"),
        ("AIza", 30, "a Google API key"),
        ("npm_", 30, "an npm token"),
        ("pypi-", 30, "a PyPI token"),
    ];
    const NAMES: &[&str] = &[
        "password",
        "passwd",
        "pwd",
        "secret",
        "token",
        "apikey",
        "api_key",
        "api-key",
        "access_key",
        "secret_key",
        "client_secret",
        "auth_token",
    ];
    let token_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || "\"'`()<>[]{},;".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    for (i, raw) in words.iter().enumerate() {
        let w = raw.trim_end_matches(['.', ':', '!', '?']);
        for (p, n, why) in PREFIXES {
            if let Some(rest) = w.strip_prefix(p)
                && rest.chars().take_while(|&c| token_char(c)).count() >= *n
            {
                return Some(why);
            }
        }
        if w.starts_with("eyJ") && w.matches('.').count() == 2 && w.len() > 30 {
            return Some("a JSON web token");
        }
        // user:password@host in a URL.
        if let Some((_, rest)) = w.split_once("://")
            && let Some((cred, _)) = rest.split_once('@')
            && cred.split_once(':').is_some_and(|(u, p)| !u.is_empty() && !p.is_empty() && !p.contains('/'))
        {
            return Some("a URL with a password");
        }
        // password=…, TOKEN: …
        let named = |name: &str| {
            let n = name.to_ascii_lowercase();
            NAMES.iter().any(|k| n == *k || n.ends_with(&format!("_{k}")) || n.ends_with(&format!("-{k}")))
        };
        let valued =
            |v: &str| v.len() >= 6 && v.chars().any(|c| c.is_ascii_digit() || c.is_ascii_punctuation());
        for sep in ['=', ':'] {
            if let Some((k, v)) = w.split_once(sep)
                && named(k)
                && valued(v)
            {
                return Some("a password or token");
            }
        }
        if raw.ends_with(':')
            && named(raw.trim_end_matches(':'))
            && words.get(i + 1).is_some_and(|v| valued(v.trim_end_matches('.')))
        {
            return Some("a password or token");
        }
        // A long random-looking token: letters of both cases and digits.
        if w.len() >= 32
            && w.chars().all(|c| c.is_ascii_alphanumeric() || "+/=_-".contains(c))
            && w.chars().any(|c| c.is_ascii_uppercase())
            && w.chars().any(|c| c.is_ascii_lowercase())
            && w.chars().any(|c| c.is_ascii_digit())
        {
            return Some("a long random token");
        }
    }
    None
}

/// Lines of the file by id, and how many lines could not be read. When a
/// merge left two versions of a line, the one further along wins (then the
/// larger line, so every clone picks the same one). Conflict markers are
/// skipped, which keeps both sides of a conflict.
pub fn parse(text: &str) -> (BTreeMap<String, Entry>, usize) {
    let mut out: BTreeMap<String, Entry> = BTreeMap::new();
    let mut skipped = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if ["<<<<<<<", "=======", ">>>>>>>", "|||||||"].iter().any(|m| line.starts_with(m)) {
            continue;
        }
        let Ok(mut e) = serde_json::from_str::<Entry>(line) else {
            skipped += 1;
            continue;
        };
        e.id = e.id.trim().to_string();
        if e.id.is_empty() {
            skipped += 1;
            continue;
        }
        if e.deleted {
            e = Entry::tombstone(&e.id);
        } else {
            e.key = e.key.as_deref().map(normalise).filter(|k| !k.is_empty());
            e.text = e.text.as_deref().map(normalise).filter(|t| !t.is_empty());
            let same = |f: &String| Some(normalise(f)) == e.text && playbook::is(e.key.as_deref(), f);
            e.form = e.form.take().filter(same);
            e.tags = tags(&e.tags);
            e.superseded_by = e.superseded_by.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            if e.text.is_none() || e.at.is_none() {
                skipped += 1;
                continue;
            }
        }
        // Of two alike, the one with cues: they may be added later.
        let rank = |e: &Entry| (e.stage(), !e.cues.is_empty(), e.line());
        match out.get(&e.id) {
            Some(old) if rank(old) >= rank(&e) => {}
            _ => {
                out.insert(e.id.clone(), e);
            }
        }
    }
    (out, skipped)
}

/// Settle what concurrent edits leave: the same unkeyed sentence shared
/// twice keeps its first line, and of the live memories under one key the
/// latest (then the larger id) wins. The others are marked superseded.
pub fn settle(entries: &mut BTreeMap<String, Entry>) {
    let mut first: HashMap<String, String> = HashMap::new();
    let mut by_key: HashMap<String, Vec<(i64, String)>> = HashMap::new();
    let mut retire: Vec<(String, String)> = Vec::new();
    for (id, e) in entries.iter().filter(|(_, e)| e.live()) {
        let text = e.text.clone().unwrap_or_default();
        match &e.key {
            Some(k) => by_key.entry(k.clone()).or_default().push((e.at.unwrap_or(0), id.clone())),
            None => match first.get(&text) {
                Some(f) => retire.push((id.clone(), f.clone())),
                None => {
                    first.insert(text, id.clone());
                }
            },
        }
    }
    for (_, mut v) in by_key {
        v.sort();
        let (_, winner) = v.pop().expect("non-empty");
        retire.extend(v.into_iter().map(|(_, id)| (id, winner.clone())));
    }
    for (id, by) in retire {
        if let Some(e) = entries.get_mut(&id) {
            e.superseded_by = Some(by);
        }
    }
}

/// The file's bytes: one line per entry, in id order.
pub fn render(entries: &BTreeMap<String, Entry>) -> String {
    let mut s = String::new();
    for e in entries.values() {
        s.push_str(&e.line());
        s.push('\n');
    }
    s
}

pub fn file_in(root: &Path) -> PathBuf {
    root.join(DIR).join(FILE)
}

/// Namespaces that can never be shared: personal memory, and memories made
/// outside any repository.
pub fn shareable(ns: &str) -> bool {
    ns != GLOBAL && ns != "default"
}

#[derive(Debug, Default)]
pub struct Report {
    /// Memories read from the file into this store.
    pub imported: usize,
    /// Local memories forgotten or replaced because the file says so.
    pub removed: usize,
    /// Local memories newly written to the file.
    pub written: Vec<Memory>,
    /// Lines ended (superseded or deleted) by edits made here.
    pub ended: usize,
    /// Memories not written because they look like they hold a secret.
    pub refused: Vec<(Memory, &'static str)>,
    /// Your own that a teammate took back, or replaced by what is gone: they
    /// stay here and are no longer shared.
    pub kept: Vec<i64>,
    /// Took the place of a shared one, and the user did not share them: only
    /// the old line went.
    pub alone: Vec<i64>,
    /// Team memories not taken because a newer memory of yours holds the same key.
    pub shadowed: usize,
    /// Not taken: they name something on your never-save list.
    pub never: usize,
    /// Lines that could not be read.
    pub skipped_lines: usize,
    pub file_changed: bool,
}

impl Report {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        let mut add = |n: usize, what: &str| {
            if n > 0 {
                parts.push(format!("{n} {what}"));
            }
        };
        add(self.imported, "imported");
        add(self.removed, "removed or replaced here");
        add(self.written.len(), "shared");
        add(self.ended, "replaced or forgotten in the team file");
        add(self.refused.len(), "not shared (looks like a secret)");
        add(self.shadowed, "shadowed by your newer value");
        add(self.never, "not taken (never-save list)");
        add(self.skipped_lines, "unreadable lines skipped");
        if !self.kept.is_empty() {
            let ids: Vec<String> = self.kept.iter().map(|i| format!("#{i}")).collect();
            parts.push(format!(
                "{} taken back by a teammate but not deleted here, as you wrote {} or it was read by an older \
                 hippo-mem: no longer shared (to delete: hippo-mem forget <id>)",
                ids.join(", "),
                if ids.len() == 1 { "it" } else { "them" }
            ));
        }
        for i in &self.alone {
            parts.push(not_shared(*i));
        }
        if parts.is_empty() { "up to date".to_string() } else { parts.join(", ") }
    }
}

struct Mapped {
    sid: String,
    mid: i64,
    state: i64,
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn ensure_schema(engine: &Engine) -> Result<()> {
    engine.conn().execute_batch(SCHEMA)?;
    Ok(())
}

fn has_schema(engine: &Engine) -> Result<bool> {
    Ok(engine
        .conn()
        .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_repos'")?
        .exists([])?)
}

/// (namespace, memory, superseded_by) of any row, live or not.
fn row(engine: &Engine, id: i64) -> Result<Option<(String, Memory, Option<i64>)>> {
    Ok(engine
        .conn()
        .query_row(
            "SELECT namespace, id, text, key, tags, created_at, superseded_by FROM memories WHERE id = ?1",
            [id],
            |r| {
                let tags: String = r.get(4)?;
                Ok((
                    r.get(0)?,
                    Memory {
                        id: r.get(1)?,
                        text: r.get(2)?,
                        key: r.get(3)?,
                        tags: tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect(),
                        created_at: r.get(5)?,
                    },
                    r.get(6)?,
                ))
            },
        )
        .optional()?)
}

fn mapped(engine: &Engine, ns: &str) -> Result<Vec<Mapped>> {
    let mut s = engine.conn().prepare_cached(
        "SELECT sid, memory_id, state FROM team_memories WHERE namespace = ?1 ORDER BY sid",
    )?;
    let v = s
        .query_map([ns], |r| Ok(Mapped { sid: r.get(0)?, mid: r.get(1)?, state: r.get(2)? }))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

fn set_mapping(engine: &Engine, ns: &str, sid: &str, mid: i64, state: i64) -> Result<()> {
    engine.conn().execute(
        "INSERT INTO team_memories (namespace, sid, memory_id, state, synced_at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (namespace, sid) DO UPDATE SET memory_id = ?3, state = ?4",
        params![ns, sid, mid, state, now()],
    )?;
    Ok(())
}

/// Whether memory `mid` was written here or read from the file. Unknown for
/// what an older hippo synced: then it counts as the user's.
fn wrote(engine: &Engine, mid: i64, own: bool) -> Result<()> {
    let q = "INSERT OR IGNORE INTO team_wrote (memory_id, own) VALUES (?1, ?2)";
    engine.conn().prepare_cached(q)?.execute(params![mid, own])?;
    Ok(())
}

fn knows(conn: &Connection) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_wrote'";
    Ok(conn.prepare_cached(q)?.exists([])?)
}

fn theirs(conn: &Connection, mid: i64) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM team_wrote WHERE memory_id = ?1 AND own = 0")?.exists([mid])?)
}

fn own(conn: &Connection, mid: i64) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM team_wrote WHERE memory_id = ?1 AND own = 1")?.exists([mid])?)
}

/// Whether memory `mid` is a teammate's that no longer holds for the team: it
/// is not to be live again here.
pub fn over(conn: &Connection, mid: i64) -> Result<bool> {
    let q = "SELECT 1 FROM team_memories t WHERE memory_id = ?1 AND state = ?2 AND NOT EXISTS
                 (SELECT 1 FROM team_memories WHERE memory_id = ?1 AND state != ?2)";
    Ok(knows(conn)? && theirs(conn, mid)? && conn.prepare_cached(q)?.exists([mid, OVER])?)
}

/// `gone` are about to be deleted: `asked` as the user said so, the others as
/// they stand behind it. For a teammate's among those the line stays as it is.
pub fn along(conn: &Connection, gone: &[i64], asked: Option<i64>) -> Result<()> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_memories'";
    if !conn.prepare_cached(q)?.exists([])? {
        return Ok(());
    }
    conn.execute_batch(SCHEMA)?;
    let q = "UPDATE team_memories SET state = ?2 WHERE memory_id = ?1 AND state = ?3
               AND NOT EXISTS (SELECT 1 FROM team_wrote WHERE memory_id = ?1 AND own = 1)";
    for g in gone.iter().filter(|g| Some(**g) != asked) {
        conn.prepare_cached(q)?.execute([*g, OVER, SYNCED])?;
    }
    Ok(())
}

/// Memory `mid` was just saved for the first time, in place of `old`: if that
/// is shared, the new value is too. Nothing else is taken for one: a note that
/// was there before, or that `tidy` or an import put in that place. A note of
/// the user's with the words of a teammate's line is not shared by that, nor
/// is what they make of it.
pub fn born(conn: &Connection, mid: i64, old: &[i64]) -> Result<()> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_memories'";
    if old.is_empty() || !conn.prepare_cached(q)?.exists([])? {
        return Ok(());
    }
    conn.execute_batch(SCHEMA)?;
    let q = "INSERT OR IGNORE INTO team_born (memory_id, old) SELECT ?1, ?2 WHERE
                 EXISTS (SELECT 1 FROM team_memories WHERE memory_id = ?2 AND state < ?3
                         AND memory_id NOT IN (SELECT memory_id FROM team_met))
                 OR EXISTS (SELECT 1 FROM team_born WHERE memory_id = ?2)";
    for o in old {
        conn.prepare_cached(q)?.execute([mid, *o, PRIVATE])?;
    }
    Ok(())
}

/// Whether what holds now in place of memory `id` was saved as its new value,
/// and each value between them, and none of these was unshared.
fn follows(conn: &Connection, id: i64, private: &HashSet<i64>) -> Result<bool> {
    let mut at = id;
    for _ in 0..64 {
        let q = "SELECT superseded_by FROM memories WHERE id = ?1";
        let Some(by): Option<i64> = conn.prepare_cached(q)?.query_row([at], |r| r.get(0))? else {
            return Ok(at != id);
        };
        let q = "SELECT 1 FROM team_born WHERE memory_id = ?1 AND old = ?2";
        if private.contains(&by) || !conn.prepare_cached(q)?.exists([by, at])? {
            return Ok(false);
        }
        at = by;
    }
    Ok(false)
}

fn unmap(engine: &Engine, ns: &str, sid: &str) -> Result<()> {
    engine.conn().execute("DELETE FROM team_memories WHERE namespace = ?1 AND sid = ?2", params![ns, sid])?;
    Ok(())
}

/// Memories `drop` are to go behind `keep`. Those of them that the user shared
/// and that leave the team's file with that, as `keep` is not shared.
pub fn leaves(engine: &Engine, keep: i64, drop: &[i64]) -> Result<Vec<i64>> {
    let Some((ns, ..)) = row(engine, keep)?.filter(|r| shareable(&r.0)) else { return Ok(vec![]) };
    if !has_schema(engine)? {
        return Ok(vec![]);
    }
    ensure_schema(engine)?;
    let there = mapped(engine, &ns)?;
    let state = |id: i64| there.iter().filter(|t| t.mid == id).map(|t| t.state).min();
    // Where every memory is shared, that one is too, unless the user said no.
    let all = || -> Result<bool> {
        let Some(r) = repo(engine, &ns)? else { return Ok(false) };
        shares_all(engine, &ns, &r.root)
    };
    if state(keep).is_some_and(|s| s < PRIVATE) || state(keep).is_none() && all()? {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for &id in drop {
        if state(id).is_some_and(|s| s < PRIVATE) && own(engine.conn(), id)? {
            out.push(id);
        }
    }
    Ok(out)
}

/// `tidy --undo` made `ids` live again: what left the file when it was merged
/// is shared again. Not what the user unshared.
pub fn again(conn: &Connection, ids: &[i64]) -> Result<()> {
    if !knows(conn)? {
        return Ok(());
    }
    conn.execute_batch(SCHEMA)?;
    for id in ids {
        if conn.execute("DELETE FROM team_taken WHERE memory_id = ?1", [id])? > 0 {
            let q = "UPDATE team_memories SET state = ?2 WHERE memory_id = ?1 AND state = ?3";
            conn.execute(q, [*id, PENDING, PRIVATE])?;
        }
    }
    Ok(())
}

/// What to say once of the memories of `ns` that took the place of a shared
/// one and are not shared themselves; None if all was said.
pub fn take_alone(engine: &Engine, ns: &str) -> Result<Option<String>> {
    if !has_schema(engine)? {
        return Ok(None);
    }
    ensure_schema(engine)?;
    let shared = shared_ids(engine, ns)?;
    let ids: Vec<i64> = engine
        .conn()
        .prepare_cached("DELETE FROM team_alone WHERE namespace = ?1 RETURNING memory_id")?
        .query_map([ns], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut said = Vec::new();
    for id in ids {
        if !shared.contains(&id) && row(engine, id)?.is_some_and(|r| r.2.is_none()) {
            said.push(not_shared(id));
        }
    }
    Ok((!said.is_empty()).then(|| said.join("; ")))
}

/// The user has been told about `ids`.
pub fn told(engine: &Engine, ids: &[i64]) -> Result<()> {
    for id in ids {
        engine.conn().execute("DELETE FROM team_alone WHERE memory_id = ?1", [id])?;
    }
    Ok(())
}

fn not_shared(id: i64) -> String {
    format!(
        "#{id} is not shared with the team, though what it replaced was: hippo-mem team share {id} shares it"
    )
}

/// Follow `superseded_by` from `id` to the live memory at the end, if any.
fn live_end(engine: &Engine, mut id: i64) -> Result<Option<(String, Memory)>> {
    for _ in 0..64 {
        match row(engine, id)? {
            Some((ns, m, None)) => return Ok(Some((ns, m))),
            Some((_, _, Some(next))) => id = next,
            None => return Ok(None),
        }
    }
    Ok(None)
}

/// Settings of a sharing repository.
pub struct Repo {
    pub root: PathBuf,
}

/// The repository registered for `ns`, if it shares.
pub fn repo(engine: &Engine, ns: &str) -> Result<Option<Repo>> {
    if !has_schema(engine)? {
        return Ok(None);
    }
    Ok(engine
        .conn()
        .query_row("SELECT root FROM team_repos WHERE namespace = ?1", [ns], |r| {
            Ok(Repo { root: PathBuf::from(r.get::<_, String>(0)?) })
        })
        .optional()?)
}

fn register(engine: &Engine, ns: &str, root: &Path) -> Result<()> {
    ensure_schema(engine)?;
    engine.conn().execute(
        "INSERT INTO team_repos (namespace, root) VALUES (?1, ?2)
         ON CONFLICT (namespace) DO UPDATE SET root = ?2",
        params![ns, root.to_string_lossy()],
    )?;
    Ok(())
}

/// Whether two paths are one repository: the same folder, by a link or another
/// spelling too, or worktrees of one.
fn same_repo(a: &Path, b: &Path) -> bool {
    let git = |p: &Path| crate::project::locate(p).map(|p| p.git);
    a == b
        || dunce::canonicalize(a).is_ok_and(|a| dunce::canonicalize(b).is_ok_and(|b| a == b))
        || git(a).is_some_and(|a| git(b) == Some(a))
}

/// What `init --all` was said about: the repository's git directory, and what
/// is left of that when the folder is moved (see `project::Place`).
fn said_of(root: &Path) -> (String, String) {
    match crate::project::locate(root) {
        Some(p) => (p.git.to_string_lossy().into_owned(), p.birth),
        None => {
            let p = dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
            (p.to_string_lossy().into_owned(), String::new())
        }
    }
}

/// Whether the repository at `root` shares every memory of `ns`: only the one
/// the user said it in (`init --all`), by whatever folder it is reached now.
/// Another of the same name must not get what was saved in the first.
pub fn shares_all(engine: &Engine, ns: &str, root: &Path) -> Result<bool> {
    if !has_schema(engine)? {
        return Ok(false);
    }
    ensure_schema(engine)?;
    let (git, birth) = said_of(root);
    let said: Option<(String, String)> = engine
        .conn()
        .prepare_cached("SELECT git, birth FROM team_all WHERE namespace = ?1 AND paused = 0")?
        .query_row([ns], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    Ok(said
        .is_some_and(|(at, then)| crate::project::moved((Path::new(&at), &then), (Path::new(&git), &birth))))
}

/// Up to 0.15.0, `share_all` went to whichever repository of the name was
/// opened last, so it no longer says where the user wanted it: it is paused
/// until said again. Cleared, it also ends for an older hippo on this store.
fn pause_old(engine: &Engine) -> Result<()> {
    if !engine.conn().prepare_cached("SELECT 1 FROM team_repos WHERE share_all != 0")?.exists([])? {
        return Ok(());
    }
    engine.conn().execute_batch(
        "SAVEPOINT pause_old;
         INSERT OR IGNORE INTO team_all (namespace, git, birth, paused)
             SELECT namespace, '', '', 1 FROM team_repos WHERE share_all != 0;
         UPDATE team_repos SET share_all = 0 WHERE share_all != 0;
         RELEASE pause_old;",
    )?;
    Ok(())
}

/// What to say in the repository at `root` when sharing everything was paused
/// under one of its `names`; None when there is nothing to say.
pub fn paused(engine: &Engine, names: &[String], root: &Path) -> Result<Option<String>> {
    if !has_schema(engine)? || !file_in(root).exists() {
        return Ok(None);
    }
    ensure_schema(engine)?;
    pause_old(engine)?;
    let mut s = engine.conn().prepare_cached("SELECT 1 FROM team_all WHERE namespace = ?1 AND paused = 1")?;
    for n in names {
        if s.exists([n])? && !shares_all(engine, &names[0], root)? {
            return Ok(Some(format!(
                "sharing every project memory with the team is paused for {n:?}: hippo up to 0.15.0 could go on \
                 with it in another repository of the same folder name. Look through {DIR}/{FILE} for memories of \
                 another project before pushing it. To share everything from this repository again: hippo-mem team \
                 init --all"
            )));
        }
    }
    Ok(None)
}

/// `paused`, once in each repository.
pub fn take_paused(engine: &Engine, names: &[String], root: &Path) -> Result<Option<String>> {
    let Some(said) = paused(engine, names, root)? else { return Ok(None) };
    let new =
        engine.conn().execute("INSERT OR IGNORE INTO team_told (git) VALUES (?1)", [said_of(root).0])?;
    Ok((new > 0).then_some(said))
}

/// Note that `ns` is used from the repository at `root`; whether that one
/// shares every memory.
fn enter(engine: &Engine, ns: &str, root: &Path) -> Result<bool> {
    ensure_schema(engine)?;
    pause_old(engine)?;
    if !repo(engine, ns)?.is_some_and(|r| same_repo(&r.root, root)) {
        register(engine, ns, root)?;
    }
    shares_all(engine, ns, root)
}

/// A cheap fingerprint of the file and of this store's side of it: when it
/// matches the last sync's, there is nothing to do.
fn signature(engine: &Engine, ns: &str, file: &[u8], share_all: bool) -> Result<i64> {
    let mut h = Fnv::new().bytes(file).int(LOGIC);
    let mut s = engine.conn().prepare_cached(
        "SELECT t.sid, t.memory_id, t.state, m.id IS NULL, coalesce(m.superseded_by, 0),
                coalesce(m.cues, '')
         FROM team_memories t LEFT JOIN memories m ON m.id = t.memory_id
         WHERE t.namespace = ?1 ORDER BY t.sid",
    )?;
    let mut rows = s.query([ns])?;
    while let Some(r) = rows.next()? {
        h = h
            .bytes(r.get::<_, String>(0)?.as_bytes())
            .int(r.get(1)?)
            .int(r.get(2)?)
            .int(r.get(3)?)
            .int(r.get(4)?)
            .bytes(r.get::<_, String>(5)?.as_bytes());
    }
    if share_all {
        let (n, max): (i64, i64) = engine.conn().query_row(
            "SELECT count(*), coalesce(max(id), 0) FROM memories WHERE namespace = ?1 AND superseded_by IS NULL",
            [ns],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        h = h.int(n).int(max);
    }
    Ok(h.0 as i64)
}

/// Sync if the file or this store's shared memories changed since the last
/// sync. The cheap path (nothing changed) reads the file and a few rows.
/// Does nothing outside a repository that has a team file.
pub fn maybe_sync(engine: &mut Engine, ns: &str, root: &Path) -> Result<Option<Report>> {
    if !shareable(ns) {
        return Ok(None);
    }
    let Ok(bytes) = std::fs::read(file_in(root)) else { return Ok(None) };
    // It catches up afterwards.
    if engine.paused || crate::pause::of_project(engine.conn(), &engine.own_names(ns))?.is_some() {
        return Ok(None);
    }
    let share_all = enter(engine, ns, root)?;
    let seen: i64 =
        engine.conn().query_row("SELECT seen FROM team_repos WHERE namespace = ?1", [ns], |r| r.get(0))?;
    if signature(engine, ns, &bytes, share_all)? == seen {
        return Ok(None);
    }
    sync(engine, ns, root).map(Some)
}

/// Bring the team file and this store in line: write what was shared or
/// changed here, read what others added, replaced or forgot.
pub fn sync(engine: &mut Engine, ns: &str, root: &Path) -> Result<Report> {
    if !shareable(ns) {
        bail!("\"{ns}\" is not a project namespace; only project memories can be shared");
    }
    let path = file_in(root);
    let before = std::fs::read_to_string(&path)
        .with_context(|| format!("no team file at {} (run `hippo-mem team init`)", path.display()))?;
    let share_all = enter(engine, ns, root)?;
    let (mut entries, skipped) = parse(&before);
    let mut report = Report { skipped_lines: skipped, ..Default::default() };
    if share_all {
        mark_all(engine, ns)?;
    }
    // Export, settle, import, then once more: importing can end local
    // memories (forgetting one also forgets what it replaced), and those
    // ends belong in the file in this same pass.
    export(engine, ns, &mut entries, &mut report)?;
    settle(&mut entries);
    import(engine, ns, &entries, &mut report)?;
    export(engine, ns, &mut entries, &mut report)?;
    settle(&mut entries);
    let after = render(&entries);
    if after != before {
        write_atomic(&path, &after)?;
        report.file_changed = true;
    }
    let sig = signature(engine, ns, after.as_bytes(), share_all)?;
    engine.conn().execute("UPDATE team_repos SET seen = ?1 WHERE namespace = ?2", params![sig, ns])?;
    Ok(report)
}

fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let tmp = path.with_extension(format!("jsonl.tmp-{}", std::process::id()));
    std::fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

/// `--all`: every live memory of the project not yet known to sharing.
fn mark_all(engine: &mut Engine, ns: &str) -> Result<()> {
    let known: HashSet<i64> = mapped(engine, ns)?.into_iter().map(|m| m.mid).collect();
    for m in engine.list(ns, usize::MAX, None)? {
        // Expiring memories stay personal: a teammate's copy would never expire.
        // Facts from manifests: every clone reads them from the same files.
        if !known.contains(&m.id)
            && secret_in(&m).is_none()
            && engine.expiry_of(m.id)?.is_never()
            && !crate::stack::is_fact(m.key.as_deref())
        {
            set_mapping(engine, ns, &sid(&m, 0), m.id, PENDING)?;
            wrote(engine, m.id, true)?;
        }
    }
    Ok(())
}

/// What happened here, into the file.
fn export(
    engine: &mut Engine,
    ns: &str,
    entries: &mut BTreeMap<String, Entry>,
    report: &mut Report,
) -> Result<()> {
    // Rounds: a replacement shared on the way is written in the next one.
    for _ in 0..8 {
        let mut again = false;
        let by_mid: HashMap<i64, String> =
            mapped(engine, ns)?.into_iter().filter(|m| m.state < PRIVATE).map(|m| (m.mid, m.sid)).collect();
        let private: HashSet<i64> =
            mapped(engine, ns)?.into_iter().filter(|m| m.state == PRIVATE).map(|m| m.mid).collect();
        for t in mapped(engine, ns)? {
            let entry_stage = entries.get(&t.sid).map(Entry::stage);
            if t.state == OVER {
                continue;
            }
            if t.state == PRIVATE {
                if entry_stage.is_some_and(|s| s < 2) {
                    entries.insert(t.sid.clone(), Entry::tombstone(&t.sid));
                    report.ended += 1;
                }
                continue;
            }
            let Some((mns, m, sup)) = row(engine, t.mid)? else {
                // Forgotten here.
                if entry_stage.is_some_and(|s| s < 2) {
                    entries.insert(t.sid.clone(), Entry::tombstone(&t.sid));
                    report.ended += 1;
                }
                // Known from now on as forgotten: another worktree or branch
                // still has the line, and must not bring it back.
                if t.state == PENDING {
                    unmap(engine, ns, &t.sid)?;
                }
                continue;
            };
            if mns != ns {
                unmap(engine, ns, &t.sid)?;
                continue;
            }
            match sup {
                None if t.state == PENDING => {
                    if let Some(why) = secret_in(&m) {
                        report.refused.push((m, why));
                        unmap(engine, ns, &t.sid)?;
                        continue;
                    }
                    // An id deleted from the file stays deleted: sharing the
                    // same memory again needs a fresh one.
                    let mut sid_now = t.sid.clone();
                    let mut n = 0;
                    while entries.get(&sid_now).is_some_and(|e| e.deleted) {
                        n += 1;
                        sid_now = sid(&m, n);
                    }
                    if sid_now != t.sid {
                        unmap(engine, ns, &t.sid)?;
                    }
                    if !entries.contains_key(&sid_now) {
                        entries.insert(
                            sid_now.clone(),
                            Entry {
                                cues: shared_cues(engine, m.id)?,
                                paths: crate::paths::of(engine.conn(), m.id)?,
                                ..Entry::of(&sid_now, &m)
                            },
                        );
                        report.written.push(m);
                    }
                    set_mapping(engine, ns, &sid_now, t.mid, SYNCED)?;
                }
                None => {
                    if let Some(e) = entries.get_mut(&t.sid).filter(|e| e.live() && e.cues.is_empty()) {
                        e.cues = shared_cues(engine, m.id)?;
                    }
                    if let Some(e) = entries.get_mut(&t.sid).filter(|e| e.live() && e.paths.is_empty()) {
                        e.paths = crate::paths::of(engine.conn(), m.id)?;
                    }
                }
                Some(_) if t.state == PENDING && entry_stage != Some(0) => {
                    // Replaced before it was ever written: share nothing.
                    unmap(engine, ns, &t.sid)?;
                }
                Some(by) => {
                    if entry_stage != Some(0) {
                        continue;
                    }
                    let Some((lns, l)) = live_end(engine, by)? else { continue };
                    let tidied = m.tags.iter().any(|t| t == crate::tidy::TAG);
                    if lns != ns && tidied {
                        // Merged into a personal memory by tidy: that stays personal.
                        continue;
                    }
                    // Replaced here, it no longer holds, whatever the new one
                    // is. A teammate's stays theirs to take back.
                    let mine = own(engine.conn(), t.mid)?;
                    let target = match by_mid.get(&l.id) {
                        Some(s) => s.clone(),
                        // A value saved in its place after it was shared is an
                        // edit of it, and is shared too. Nothing else is.
                        None if lns == ns
                            && follows(engine.conn(), t.mid, &private)?
                            && secret_in(&l).is_none()
                            && engine.expiry_of(l.id)?.is_never() =>
                        {
                            let s = sid(&l, 0);
                            set_mapping(engine, ns, &s, l.id, PENDING)?;
                            wrote(engine, l.id, true)?;
                            again = true;
                            s
                        }
                        // Not to be shared: the user has not said so, a
                        // secret, or for a while.
                        None if mine => {
                            entries.insert(t.sid.clone(), Entry::tombstone(&t.sid));
                            set_mapping(engine, ns, &t.sid, t.mid, PRIVATE)?;
                            let c = engine.conn();
                            c.execute("INSERT OR IGNORE INTO team_taken (memory_id) VALUES (?1)", [t.mid])?;
                            report.ended += 1;
                            if lns == ns && !report.alone.contains(&l.id) {
                                report.alone.push(l.id);
                                let q =
                                    "INSERT OR IGNORE INTO team_alone (memory_id, namespace) VALUES (?1, ?2)";
                                c.execute(q, params![l.id, ns])?;
                            }
                            continue;
                        }
                        None => continue,
                    };
                    if let Some(e) = entries.get_mut(&t.sid) {
                        e.superseded_by = Some(target);
                        report.ended += 1;
                    }
                    // Its line was there from before it was unshared.
                    if t.state == PENDING {
                        set_mapping(engine, ns, &t.sid, t.mid, SYNCED)?;
                    }
                }
            }
        }
        if !again {
            break;
        }
    }
    Ok(())
}

/// What the file says, into this store.
fn import(
    engine: &mut Engine,
    ns: &str,
    entries: &BTreeMap<String, Entry>,
    report: &mut Report,
) -> Result<()> {
    let known: HashMap<String, Mapped> =
        mapped(engine, ns)?.into_iter().map(|m| (m.sid.clone(), m)).collect();
    // New memories, oldest first, so a key ends on its latest value.
    for e in entries.values().filter(|e| e.live() && !known.contains_key(&e.id)) {
        let (text, at) = (e.full_text(), e.at.unwrap_or(0));
        if crate::off_record::strip_closed(&text).is_empty() {
            continue;
        }
        if let Some(k) = &e.key {
            // A newer value of your own under the same key wins here.
            let newer: bool = engine.conn().query_row(
                "SELECT EXISTS (SELECT 1 FROM memories WHERE namespace = ?1 AND key = ?2
                 AND superseded_by IS NULL AND created_at > ?3 AND id NOT IN
                 (SELECT memory_id FROM team_memories WHERE namespace = ?1 AND state != ?4))",
                params![ns, k, at, PRIVATE],
                |r| r.get(0),
            )?;
            if newer {
                report.shadowed += 1;
                continue;
            }
        }
        let saved = engine.remember(ns, &text, e.key.as_deref(), &e.tags, None);
        let Some(o) = crate::never::or_none(saved)? else {
            report.never += 1;
            continue;
        };
        engine.set_cues(&[(o.id, o.cues(e.cues.clone()))])?;
        let globs: Vec<String> = e.paths.iter().filter_map(|g| crate::paths::clean(g).ok()).collect();
        crate::paths::add(engine, o.duplicate_of.unwrap_or(o.id), &globs)?;
        match o.duplicate_of {
            Some(d) => {
                // The user's own, and not shared by them: what they make of it is theirs.
                if !mapped(engine, ns)?.iter().any(|t| t.mid == d && t.state < PRIVATE) {
                    engine.conn().execute("INSERT OR IGNORE INTO team_met (memory_id) VALUES (?1)", [d])?;
                }
                set_mapping(engine, ns, &e.id, d, SYNCED)?;
            }
            None => {
                engine.set_created_at(ns, o.id, at)?;
                set_mapping(engine, ns, &e.id, o.id, SYNCED)?;
                wrote(engine, o.id, false)?;
                report.imported += 1;
            }
        }
    }
    // Cues that a line got since it was read; your own stay.
    for e in entries.values().filter(|e| e.live() && !e.cues.is_empty()) {
        if let Some(t) = known.get(&e.id).filter(|t| t.state == SYNCED)
            && engine.cues_of(t.mid)?.is_empty()
        {
            engine.set_cues(&[(t.mid, e.cues.clone())])?;
        }
    }
    // And paths, likewise.
    for e in entries.values().filter(|e| e.live() && !e.paths.is_empty()) {
        if let Some(t) = known.get(&e.id).filter(|t| t.state == SYNCED)
            && crate::paths::of(engine.conn(), t.mid)?.is_empty()
        {
            let globs: Vec<String> = e.paths.iter().filter_map(|g| crate::paths::clean(g).ok()).collect();
            crate::paths::add(engine, t.mid, &globs)?;
        }
    }
    ends(engine, ns, entries, report)
}

/// The live memory that line `e` of the file was replaced by, if it is here.
fn successor(
    engine: &Engine,
    ns: &str,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, i64>,
) -> Result<Option<i64>> {
    let mut end = e.superseded_by.clone().filter(|_| !e.deleted);
    for _ in 0..64 {
        match end.as_ref().and_then(|s| entries.get(s)) {
            Some(n) if n.superseded_by.is_some() && !n.deleted => end = n.superseded_by.clone(),
            _ => break,
        }
    }
    let Some(mid) =
        end.filter(|s| entries.get(s).is_some_and(Entry::live)).and_then(|s| known.get(&s).copied())
    else {
        return Ok(None);
    };
    Ok(live_end(engine, mid)?.filter(|(n, _)| n == ns).map(|(_, m)| m.id))
}

/// Lines the file has as replaced or deleted. A teammate's goes, or goes
/// behind what replaced it. One of the user's own is replaced as a key's older
/// value is, but never deleted: whoever took it back, only they delete it.
fn ends(engine: &mut Engine, ns: &str, entries: &BTreeMap<String, Entry>, report: &mut Report) -> Result<()> {
    // Rounds: what is taken out may leave one live that is over too.
    for _ in 0..16 {
        let mut again = false;
        let all = mapped(engine, ns)?;
        let known: HashMap<String, i64> =
            all.iter().filter(|t| t.state != PENDING).map(|t| (t.sid.clone(), t.mid)).collect();
        for t in all.iter().filter(|t| t.state == SYNCED) {
            let Some(e) = entries.get(&t.sid).filter(|e| !e.live()) else { continue };
            let Some((mns, _, sup)) = row(engine, t.mid)? else { continue };
            if mns != ns {
                continue;
            }
            // Two lines that say the same are one memory here.
            let other = all.iter().any(|o| {
                o.mid == t.mid
                    && o.sid != t.sid
                    && o.state <= SYNCED
                    && entries.get(&o.sid).is_none_or(Entry::live)
            });
            if other || theirs(engine.conn(), t.mid)? {
                set_mapping(engine, ns, &t.sid, t.mid, OVER)?;
                again = true;
                continue;
            }
            if sup.is_none() && !e.deleted {
                let by = successor(engine, ns, e, entries, &known)?;
                if by == Some(t.mid) {
                    continue;
                }
                if let Some(by) = by
                    && engine.supersede(ns, t.mid, by)?
                {
                    report.removed += 1;
                    again = true;
                    continue;
                }
            }
            if sup.is_none() || e.deleted {
                set_mapping(engine, ns, &t.sid, t.mid, PRIVATE)?;
                again = true;
                if sup.is_none() && !report.kept.contains(&t.mid) {
                    report.kept.push(t.mid);
                }
            }
        }
        for t in mapped(engine, ns)?.iter().filter(|t| t.state == OVER) {
            let Some((mns, _, None)) = row(engine, t.mid)? else { continue };
            if mns != ns || !over(engine.conn(), t.mid)? {
                continue;
            }
            let by = match entries.get(&t.sid) {
                Some(e) if e.live() => continue, // On this branch it holds.
                Some(e) => successor(engine, ns, e, entries, &known)?,
                None => None,
            };
            if by == Some(t.mid) {
                continue;
            }
            if !by.map(|by| engine.supersede(ns, t.mid, by)).transpose()?.unwrap_or(false) {
                engine.forget_alone(&[t.mid], |_| false)?;
            }
            report.removed += 1;
            again = true;
        }
        if !again {
            break;
        }
    }
    Ok(())
}

/// Start sharing: create the team file (keeping one already committed by a
/// teammate) and its merge rule, remember the choice, and sync.
pub fn init(engine: &mut Engine, ns: &str, root: &Path, share_all: bool) -> Result<Report> {
    if !shareable(ns) {
        bail!("\"{ns}\" is not a project namespace; run this inside the repository to share");
    }
    let dir = root.join(DIR);
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(FILE);
    if !file.exists() {
        std::fs::write(&file, "")?;
    }
    let attrs = dir.join(".gitattributes");
    if !attrs.exists() {
        std::fs::write(&attrs, ATTRIBUTES)?;
    }
    ensure_schema(engine)?;
    pause_old(engine)?;
    if share_all {
        let (git, birth) = said_of(root);
        engine.conn().execute(
            "INSERT OR REPLACE INTO team_all (namespace, git, birth, paused) VALUES (?1, ?2, ?3, 0)",
            params![ns, git, birth],
        )?;
    } else {
        engine.conn().execute("DELETE FROM team_all WHERE namespace = ?1", [ns])?;
    }
    register(engine, ns, root)?;
    sync(engine, ns, root)
}

/// What `init --all` would share: (memory, why not) for each live project
/// memory not yet shared.
pub fn preview_all(engine: &mut Engine, ns: &str) -> Result<Vec<(Memory, Option<&'static str>)>> {
    let known: HashSet<i64> = if has_schema(engine)? {
        mapped(engine, ns)?.into_iter().map(|m| m.mid).collect()
    } else {
        HashSet::new()
    };
    let mut v: Vec<_> = engine
        .list(ns, usize::MAX, None)?
        .into_iter()
        .filter(|m| !known.contains(&m.id) && engine.expiry_of(m.id).is_ok_and(|x| x.is_never()))
        .map(|m| {
            let why = secret_in(&m);
            (m, why)
        })
        .collect();
    v.reverse();
    Ok(v)
}

/// Mark project memories for sharing; the next sync writes them.
pub fn share(engine: &mut Engine, ns: &str, ids: &[i64]) -> Result<Vec<Memory>> {
    if !shareable(ns) {
        bail!("only project memories can be shared, not \"{ns}\"");
    }
    ensure_schema(engine)?;
    // Check them all before marking any.
    let mut out = Vec::new();
    for &id in ids {
        let Some((mns, m, sup)) = row(engine, id)? else { bail!("no memory #{id}") };
        if mns != ns {
            bail!(
                "#{id} belongs to \"{mns}\", not this project (\"{ns}\"); personal memories are never shared"
            );
        }
        if sup.is_some() {
            bail!("#{id} has been replaced; share the memory that replaced it");
        }
        if let Some(why) = secret_in(&m) {
            bail!("#{id} looks like it contains {why}; it was not shared");
        }
        if !engine.expiry_of(id)?.is_never() {
            bail!("#{id} expires; only permanent memories are shared");
        }
        out.push(m);
    }
    for m in &out {
        let id = m.id;
        wrote(engine, id, true)?;
        for t in ["team_met", "team_taken", "team_alone"] {
            engine.conn().execute(&format!("DELETE FROM {t} WHERE memory_id = ?1"), [id])?;
        }
        let existing: Option<(String, i64)> = engine
            .conn()
            .query_row(
                "SELECT sid, state FROM team_memories WHERE namespace = ?1 AND memory_id = ?2",
                params![ns, id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match existing {
            Some((_, SYNCED | PENDING)) => {}
            Some((s, _)) => {
                // Shared again after being unshared: a fresh line.
                unmap(engine, ns, &s)?;
                set_mapping(engine, ns, &sid(m, 0), id, PENDING)?;
            }
            None => set_mapping(engine, ns, &sid(m, 0), id, PENDING)?,
        }
    }
    Ok(out)
}

/// Remove memories from the team file (teammates' copies go on their next
/// sync) and keep them here as personal to this machine. One that was not
/// shared yet is not shared later either. Those it holds for.
pub fn unshare(engine: &mut Engine, ns: &str, ids: &[i64]) -> Result<Vec<i64>> {
    ensure_schema(engine)?;
    let mut done = Vec::new();
    for &id in ids {
        let Some((_, m, _)) = row(engine, id)?.filter(|r| r.0 == ns) else { continue };
        done.push(id);
        let n = engine.conn().execute(
            "UPDATE team_memories SET state = ?1 WHERE namespace = ?2 AND memory_id = ?3",
            params![PRIVATE, ns, id],
        )?;
        if n == 0 {
            let there: HashSet<String> = mapped(engine, ns)?.into_iter().map(|t| t.sid).collect();
            let free = (0..).map(|n| sid(&m, n)).find(|s| !there.contains(s)).expect("one is free");
            set_mapping(engine, ns, &free, id, PRIVATE)?;
        }
        // A teammate's too is the user's own from now on.
        let q = "INSERT OR REPLACE INTO team_wrote (memory_id, own) VALUES (?1, 1)";
        engine.conn().execute(q, [id])?;
        engine.conn().execute("DELETE FROM team_taken WHERE memory_id = ?1", [id])?;
    }
    Ok(done)
}

/// Namespaces that share through a team file.
pub fn repos(engine: &Engine) -> Result<Vec<String>> {
    if !has_schema(engine)? {
        return Ok(vec![]);
    }
    let mut s = engine.conn().prepare_cached("SELECT namespace FROM team_repos ORDER BY namespace")?;
    let v = s.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

/// Ids of the live memories of `ns` that are shared (or about to be).
pub fn shared_ids(engine: &Engine, ns: &str) -> Result<HashSet<i64>> {
    if !has_schema(engine)? {
        return Ok(HashSet::new());
    }
    let mut s = engine.conn().prepare_cached(
        "SELECT t.memory_id FROM team_memories t JOIN memories m ON m.id = t.memory_id
         WHERE t.namespace = ?1 AND t.state != ?2 AND m.superseded_by IS NULL",
    )?;
    let v = s.query_map(params![ns, PRIVATE], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

#[cfg(test)]
mod tests;
