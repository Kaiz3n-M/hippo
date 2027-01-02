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
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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
-- The user's own that the file has as taken back, not by them.
-- To hold again once the shared one in front of it is undone too.
CREATE TABLE IF NOT EXISTS team_due (memory_id INTEGER PRIMARY KEY);
-- A teammate's that the user deleted as the history of another: only here.
CREATE TABLE IF NOT EXISTS team_gone (memory_id INTEGER PRIMARY KEY);
-- Undone here: what these lines had replaced and this store never had is to hold again.
CREATE TABLE IF NOT EXISTS team_lift (namespace TEXT NOT NULL, sid TEXT NOT NULL, PRIMARY KEY (namespace, sid));
-- Undone here, for good: who had not read yet that such a line had gone may still say
-- that it replaced something.
CREATE TABLE IF NOT EXISTS team_undid (namespace TEXT NOT NULL, sid TEXT NOT NULL, PRIMARY KEY (namespace, sid));
-- What is live as a teammate's note that it stood behind went, by the lines of that.
CREATE TABLE IF NOT EXISTS team_freed (
    memory_id INTEGER NOT NULL, sid TEXT NOT NULL, tidied INTEGER NOT NULL, PRIMARY KEY (memory_id, sid));
-- The user's own that a teammate deleted, behind the older one that the team has again.
CREATE TABLE IF NOT EXISTS team_under (memory_id INTEGER PRIMARY KEY, by INTEGER NOT NULL);
-- Lines that others replaced, and not this store: undoing a merge here leaves them so.
CREATE TABLE IF NOT EXISTS team_others (namespace TEXT NOT NULL, sid TEXT NOT NULL, PRIMARY KEY (namespace, sid));
-- Lines that this store takes as written, kept until the file at `root` has them.
-- `fresh`: it has none with that id. The text of such a one goes with its memory.
-- `git`, `birth`: which repository that is, if the folder is moved or was a worktree.
CREATE TABLE IF NOT EXISTS team_unwritten (
    namespace TEXT NOT NULL, root TEXT NOT NULL, sid TEXT NOT NULL, line TEXT NOT NULL, fresh INTEGER NOT NULL,
    git TEXT NOT NULL, birth TEXT NOT NULL,
    PRIMARY KEY (namespace, root, sid));
CREATE TRIGGER IF NOT EXISTS team_unwritten_gone AFTER DELETE ON memories BEGIN
    DELETE FROM team_unwritten WHERE fresh AND EXISTS (SELECT 1 FROM team_memories t
        WHERE t.memory_id = OLD.id AND t.namespace = team_unwritten.namespace AND t.sid = team_unwritten.sid);
END;
CREATE TABLE IF NOT EXISTS team_kept (memory_id INTEGER PRIMARY KEY);
CREATE TABLE IF NOT EXISTS team_met (memory_id INTEGER PRIMARY KEY);
CREATE TABLE IF NOT EXISTS team_over (
    namespace TEXT NOT NULL,
    sid       TEXT NOT NULL,
    by        TEXT NOT NULL,
    PRIMARY KEY (namespace, sid)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS team_again (memory_id INTEGER PRIMARY KEY, first TEXT NOT NULL, line TEXT, made TEXT);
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
/// Raised when a sync learns something new, so that every store syncs once.
const LOGIC: i64 = 3;
/// In `team_over`, in place of the line that replaced one: it was taken back
/// here.
const UNDONE: &str = "-";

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
    /// The line that this one brings back: a line only ends, so a value that
    /// holds again, as what had replaced it was undone, gets a new one. A
    /// version that does not know the field keeps it, and reads a new memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<String>,
    /// Which one it is of the lines that bring that one back, from 1 on: what the latest
    /// says of the memory is so (`Ways`). From 0.30 on; missing, it is taken for the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nth: Option<u32>,
    /// All that replaced it, as far as a hippo-mem from 0.30 on wrote it: more than one
    /// where two people replaced it by something else each. Nothing is ever taken out,
    /// and a deleted line keeps it too, so that a merge in any order comes to the same
    /// (see `hold`). A version that does not know the field keeps it, but not in a line that
    /// is deleted.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub over: BTreeSet<String>,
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

    /// It holds, though it was replaced (`hold`).
    fn held(&self) -> bool {
        self.live() && !self.over.is_empty()
    }

    fn line(&self) -> String {
        let json = |e: &Entry| serde_json::to_string(e).expect("plain data");
        if self.held() {
            // The file has it as replaced.
            return json(&Entry { superseded_by: self.over.last().cloned(), ..self.clone() });
        }
        json(self)
    }

    /// Nothing is left of it but which line of the same memory was the first, and what replaced it.
    fn tombstone(&self) -> Self {
        let (again, over) = (self.again.clone(), self.over.clone());
        Entry { id: self.id.clone(), deleted: true, again, nth: self.nth, over, ..Default::default() }
    }

    /// The first line of the same memory.
    fn first(&self) -> &String {
        self.again.as_ref().unwrap_or(&self.id)
    }

    /// 0 for that one.
    fn nth(&self) -> u32 {
        self.nth.unwrap_or(u32::from(self.again.is_some()))
    }

    /// The number of one more line that brings back `first`.
    fn next(entries: &BTreeMap<String, Entry>, first: &String) -> u32 {
        entries.values().filter(|e| e.first() == first).map(Entry::nth).max().unwrap_or(0).saturating_add(1)
    }

    /// Line `by` replaces it.
    fn end(&mut self, by: String) {
        self.over.insert(by.clone());
        self.superseded_by = Some(by);
    }

    /// What an older hippo-mem wrote that replaced it.
    fn unmarked(&self) -> Option<&String> {
        self.superseded_by.as_ref().filter(|s| !self.over.contains(*s))
    }

    /// Everything that replaced it.
    fn by(&self) -> impl Iterator<Item = &String> {
        self.over.iter().chain(self.unmarked())
    }

    /// Two versions of one line: this one, and what replaced the other.
    fn with(mut self, other: Entry) -> Self {
        if !self.deleted && self.unmarked().is_none() {
            self.superseded_by = other.unmarked().or(self.superseded_by.as_ref()).cloned();
        }
        self.over.extend(other.over);
        // An older one takes these out as it deletes a line.
        self.again = self.again.or(other.again);
        self.nth = self.nth.max(other.nth);
        self
    }

    /// Line `sid` is deleted.
    fn delete(entries: &mut BTreeMap<String, Entry>, sid: &str) {
        if let Some(e) = entries.get_mut(sid) {
            *e = e.tombstone();
        }
    }

    fn of(sid: &str, m: &Memory) -> Self {
        Entry {
            id: sid.to_string(),
            at: Some(m.created_at),
            key: m.key.as_deref().map(shown).filter(|k| !k.is_empty()),
            tags: tags(&m.tags),
            text: Some(shown(&m.text)),
            form: Some(crate::visible::text(m.text.trim()).into_owned())
                .filter(|t| playbook::is_memory(m) && t.contains('\n')),
            ..Default::default()
        }
    }

    fn memory(&self) -> Memory {
        let (key, created_at) = (self.key.clone(), self.at.unwrap_or(0));
        Memory { text: self.full_text(), key, created_at, ..Memory::of_text("") }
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

/// `normalise`, of what can be shown (`visible`).
fn shown(s: &str) -> String {
    normalise(&crate::visible::text(s))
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
/// larger line, so every clone picks the same one), and what replaced either
/// replaced it. Conflict markers are skipped, which keeps both sides of a conflict.
pub fn parse(text: &str) -> (BTreeMap<String, Entry>, usize) {
    let (mut entries, skipped) = lines(text);
    hold(&mut entries);
    (entries, skipped)
}

/// `parse`, with each line as it is written.
fn lines(text: &str) -> (BTreeMap<String, Entry>, usize) {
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
            e = e.tombstone();
        } else {
            e.key = e.key.as_deref().map(normalise).filter(|k| !k.is_empty());
            e.text = e.text.as_deref().map(normalise).filter(|t| !t.is_empty());
            let same = |f: &String| Some(normalise(f)) == e.text && playbook::is(e.key.as_deref(), f);
            e.form = e.form.take().filter(same);
            e.tags = tags(&e.tags);
            e.superseded_by = e.superseded_by.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            if e.superseded_by.is_none() {
                e.superseded_by = e.over.last().cloned();
            }
            if e.text.is_none() || e.at.is_none() {
                skipped += 1;
                continue;
            }
        }
        // Of two alike, the one with cues: they may be added later.
        let rank = |e: &Entry| (e.stage(), !e.cues.is_empty(), e.again.is_some(), e.line());
        let e = match out.remove(&e.id) {
            Some(old) if rank(&old) >= rank(&e) => old.with(e),
            Some(old) => e.with(old),
            None => e,
        };
        out.insert(e.id.clone(), e);
    }
    (out, skipped)
}

/// Settle what concurrent edits leave: the same unkeyed sentence shared
/// twice keeps its first line, and of the live memories under one key the
/// latest (then the larger id) wins. The others are marked superseded.
pub fn settle(entries: &mut BTreeMap<String, Entry>) {
    hold(entries);
    let mut first: HashMap<String, String> = HashMap::new();
    let mut by_key: HashMap<String, Vec<(i64, bool, String)>> = HashMap::new();
    let mut retire: Vec<(String, String)> = Vec::new();
    // One that an older hippo-mem reads as live too comes before one that only holds here.
    let (plain, held): (Vec<_>, Vec<_>) =
        entries.iter().filter(|(_, e)| e.live()).partition(|(_, e)| !e.held());
    for (id, e) in plain.into_iter().chain(held) {
        let text = e.text.clone().unwrap_or_default();
        match &e.key {
            Some(k) => by_key.entry(k.clone()).or_default().push((e.at.unwrap_or(0), !e.held(), id.clone())),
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
        let (.., winner) = v.pop().expect("non-empty");
        retire.extend(v.into_iter().map(|(.., id)| (id, winner.clone())));
    }
    for (id, by) in retire {
        if let Some(e) = entries.get_mut(&id) {
            e.end(by);
        }
    }
    hold(entries);
}

/// The lines as memories, each replaced by others: all lines of one (`again`) count as
/// one, and what its latest line says is so. An earlier one was brought back by the next,
/// so what had replaced it was undone.
struct Ways<'a> {
    /// The memory of each line.
    of: HashMap<&'a str, usize>,
    /// The latest line of each.
    last: Vec<&'a Entry>,
    /// Memories that lead to each other have the same number here.
    circle: Vec<usize>,
    /// By that number: whether they lead nowhere else.
    round: Vec<bool>,
    /// And whether one of them can hold for that (`hold`).
    holds: Vec<bool>,
}

impl<'a> Ways<'a> {
    fn new(entries: &'a BTreeMap<String, Entry>) -> Self {
        let (mut of, mut first): (HashMap<&str, usize>, HashMap<&str, usize>) = Default::default();
        let mut last: Vec<&Entry> = Vec::new();
        // One of its lines is live as it is; which is the latest cannot be told.
        let (mut lives, mut open): (Vec<bool>, Vec<bool>) = Default::default();
        for e in entries.values() {
            let n = *first.entry(e.first()).or_insert(last.len());
            of.insert(&e.id, n);
            let live = !e.deleted && e.over.is_empty() && e.superseded_by.is_none();
            if n == last.len() {
                last.push(e);
                lives.push(live);
                open.push(false);
                continue;
            }
            let old = last[n].nth();
            if e.nth() >= old {
                // Which of two with the same number is the later one cannot be told.
                (last[n], open[n]) = (e, e.nth() == old);
            }
            lives[n] |= live;
        }
        let next: Vec<Vec<usize>> =
            last.iter().map(|e| e.by().filter_map(|s| of.get(s.as_str()).copied()).collect()).collect();
        let circle = circles(&next);
        let n = circle.iter().max().map_or(0, |n| n + 1);
        let (mut round, mut holds) = (vec![true; n], vec![true; n]);
        for (i, e) in last.iter().enumerate() {
            let c = circle[i];
            let unknown = e.by().any(|s| !of.contains_key(s.as_str()));
            // Two of its own lines in the same words, of which one was taken out.
            let twice = e.by().any(|s| *s != e.id && of.get(s.as_str()) == Some(&i));
            round[c] &= !next[i].is_empty() && !unknown && !twice;
            round[c] &= next[i].iter().all(|j| circle[*j] == c);
            holds[c] &= !open[i] && !lives[i] && !e.over.is_empty() && e.unmarked().is_none();
        }
        holds.iter_mut().zip(&round).for_each(|(h, r)| *h &= r);
        Ways { of, last, circle, round, holds }
    }

    /// Whether line `e` is of a circle of which none holds.
    fn stuck(&self, e: &Entry) -> bool {
        let c = self.circle[self.of[e.id.as_str()]];
        self.round[c] && !self.holds[c]
    }

    /// Whether line `a` and line `b` lead to each other.
    fn meet(&self, a: &str, b: &str) -> bool {
        let of = |s| self.of.get(s).map(|n| self.circle[*n]);
        of(a).is_some() && of(a) == of(b)
    }

    /// The lines of each circle, by its number: the latest of each memory, in order.
    fn lines(&self) -> Vec<Vec<&'a Entry>> {
        let mut v = vec![Vec::new(); self.round.len()];
        for (e, c) in self.last.iter().zip(&self.circle) {
            v[*c].push(*e);
        }
        v.iter_mut().for_each(|v| v.sort_by_key(|e| &e.id));
        v
    }
}

/// A number for each of `next`, which names those that it leads to: the same for those that
/// lead to each other, and a smaller one for whatever they lead to besides (Tarjan's way).
fn circles(next: &[Vec<usize>]) -> Vec<usize> {
    const NONE: usize = usize::MAX;
    let (mut seen, mut low, mut circle) =
        (vec![NONE; next.len()], vec![0; next.len()], vec![NONE; next.len()]);
    let (mut at, mut n, mut stack) = (0, 0, Vec::new());
    for start in 0..next.len() {
        let mut way = if seen[start] == NONE { vec![(start, 0)] } else { vec![] };
        while let Some((i, k)) = way.pop() {
            if k == 0 {
                (seen[i], low[i]) = (at, at);
                at += 1;
                stack.push(i);
            } else {
                low[i] = low[i].min(low[next[i][k - 1]]);
            }
            let mut k = k;
            while let Some(&j) = next[i].get(k) {
                k += 1;
                if seen[j] == NONE {
                    way.extend([(i, k), (j, 0)]);
                    break;
                }
                if circle[j] == NONE {
                    low[i] = low[i].min(seen[j]);
                }
            }
            if way.last().is_some_and(|w| w.1 == 0) {
                continue;
            }
            if low[i] == seen[i] {
                while let Some(j) = stack.pop() {
                    (circle[j], low[j]) = (n, NONE);
                    if j == i {
                        break;
                    }
                }
                n += 1;
            }
        }
    }
    circle
}

/// Which lines hold though they were replaced: of memories that replaced each other in a
/// circle, as when two people replaced one by the other at once, the latest (the
/// larger id, which starts with the time). Nothing is written for that: the file keeps
/// every line as it was, each clone reads the same from it, and what becomes of that line
/// afterwards ends it as it ends any other. A line that an undo brought back speaks for all
/// lines of that memory before it (`Ways`): once it has ended, none of them holds. A circle
/// holds nothing if one of its lines was replaced by something else as well, or by a
/// hippo-mem from before 0.30, which left no trace when somebody deleted or replaced one of
/// them later. Such a version also takes `over` and `again` out of every deleted line when it
/// writes the file: what held in a circle with that line then no longer does, and an earlier
/// line of its memory may. That cannot be told from a line that was deleted before anything
/// replaced it.
fn hold(entries: &mut BTreeMap<String, Entry>) {
    let ways = Ways::new(entries);
    let held: HashSet<String> = (ways.lines().iter().zip(&ways.holds))
        .filter_map(|(its, holds)| its.last().filter(|_| *holds).map(|e| e.id.clone()))
        .collect();
    let live =
        |e: &Entry| held.contains(&e.id) || !e.deleted && e.over.is_empty() && e.superseded_by.is_none();
    // The others name one that holds, or else one that does not lead back.
    let mut by = Vec::new();
    for e in entries.values().filter(|e| !e.deleted && !e.over.is_empty() && e.unmarked().is_none()) {
        let rank = |s: &&String| {
            let there = entries.get(*s).is_some_and(live);
            let again = there || ways.of.get(s.as_str()).is_some_and(|n| live(ways.last[*n]));
            (again, there, !ways.meet(s, &e.id), s.to_string())
        };
        let best = e.over.iter().max_by_key(rank);
        by.push((e.id.clone(), best.filter(|_| !held.contains(&e.id)).cloned()));
    }
    for (id, by) in by {
        entries.entry(id).and_modify(|e| e.superseded_by = by);
    }
}

/// The texts of lines in the file at `root` that replace each other, so that none
/// holds (`hold`), and nobody has said one of them again since.
pub fn stuck(root: &Path) -> Result<Vec<Vec<String>>> {
    Ok(stuck_in(&parse(&std::fs::read_to_string(file_in(root))?).0))
}

fn stuck_in(entries: &BTreeMap<String, Entry>) -> Vec<Vec<String>> {
    let live = || entries.values().filter(|e| e.live());
    let texts: HashSet<_> = live().map(|e| &e.text).collect();
    let keys: HashSet<_> = live().filter_map(|e| e.key.as_ref()).collect();
    let again = |e: &&Entry| texts.contains(&e.text) || e.key.as_ref().is_some_and(|k| keys.contains(k));
    let ways = Ways::new(entries);
    let mut found: Vec<Vec<&Entry>> = (ways.lines().into_iter().zip(&ways.round))
        .filter(|(its, round)| **round && its.iter().all(|e| e.stage() == 1) && !its.iter().any(again))
        .map(|f| f.0)
        .collect();
    found.sort_by_key(|its| &its[0].id);
    found.into_iter().map(|its| its.into_iter().filter_map(|e| e.text.clone()).collect()).collect()
}

/// The first line of the memory that `m` says again, if that is one of a circle of which
/// none holds: with it, what is said is chosen, and the others are over for everybody.
fn chosen(entries: &BTreeMap<String, Entry>, m: &Memory) -> Option<String> {
    let new = Entry::of("", m);
    let like = |a: &Option<String>, b: &Option<String>| a.as_deref().map(shown) == *b;
    let mut same =
        entries.values().filter(|e| e.stage() == 1 && like(&e.text, &new.text) && like(&e.key, &new.key));
    let one = same.next()?;
    let ways = Ways::new(entries);
    std::iter::once(one).chain(same).find(|e| ways.stuck(e)).map(|e| e.first().clone())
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
    /// Shared and live here, but the file has no line of them.
    pub missing: Vec<i64>,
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
        if !self.missing.is_empty() {
            parts.push(not_in_file(&self.missing));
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

/// Live memories of `places` that came from the team's file, with a number above `last`.
pub fn came_after(e: &Engine, places: &[String], last: i64) -> Result<Vec<Memory>> {
    let mut came = Vec::new();
    if !knows(e.conn())? {
        return Ok(came);
    }
    for p in places {
        let q = "SELECT id FROM memories WHERE namespace = ?1 AND id > ?2 AND superseded_by IS NULL
                     AND EXISTS (SELECT 1 FROM team_memories WHERE memory_id = id AND state = ?3) ORDER BY id";
        let ids: Vec<i64> = (e.conn().prepare_cached(q)?)
            .query_map(rusqlite::params![p, last, SYNCED], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for id in ids {
            if theirs(e.conn(), id)? {
                came.extend(e.stored(id)?);
            }
        }
    }
    Ok(came)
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

/// By which line `sid` was replaced, as the file had it last. None: it holds.
fn by(conn: &Connection, ns: &str, sid: &str) -> Result<Option<String>> {
    let q = "SELECT by FROM team_over WHERE namespace = ?1 AND sid = ?2";
    Ok(conn.prepare_cached(q)?.query_row([ns, sid], |r| r.get(0)).optional()?)
}

/// The line of memory `old` that the team has as replaced only by what is undone now:
/// one of `gone`, or, if `before`, something that was undone here before while
/// one that is shared stood in between (`team_due`). Not if its writer, or
/// somebody else, took it back or replaced it since.
pub fn undone_by(conn: &Connection, old: i64, gone: &[i64], before: bool) -> Result<Option<String>> {
    if !knows(conn)? {
        return Ok(None);
    }
    conn.execute_batch(SCHEMA)?;
    let sids = |id: i64| -> Result<Vec<(String, String, i64)>> {
        let q = "SELECT namespace, sid, state FROM team_memories WHERE memory_id = ?1 ORDER BY rowid";
        let mut q = conn.prepare_cached(q)?;
        let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
        Ok(q.query_map([id], row)?.collect::<rusqlite::Result<_>>()?)
    };
    let mine = sids(old)?;
    if mine.iter().all(|m| m.2 == PRIVATE) {
        return Ok(None);
    }
    for (ns, sid, _) in mine.iter().filter(|m| m.2 < PRIVATE) {
        if by(conn, ns, sid)?.is_none() {
            return Ok(None); // It holds.
        }
    }
    let (mut end, mut first) =
        (HashSet::new(), conn.prepare_cached("SELECT first FROM team_again WHERE memory_id = ?1")?);
    for g in gone {
        end.extend(sids(*g)?.into_iter().map(|s| s.1));
        end.extend(first.query_map([g], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
    }
    let due = "SELECT 1 FROM team_due WHERE memory_id = ?1";
    let due = before && conn.prepare_cached(due)?.exists([old])?;
    let between = "SELECT 1 FROM team_memories t JOIN memories m ON m.id = memory_id
                   WHERE t.namespace = ?1 AND sid = ?2 AND state != ?3 AND memory_id != ?4";
    let away = "SELECT 1 FROM team_memories t JOIN team_wrote w USING (memory_id)
                WHERE t.namespace = ?1 AND sid = ?2 AND state != ?3 AND own = 0
                  AND NOT EXISTS (SELECT 1 FROM memories m WHERE m.id = t.memory_id)";
    // From its latest line: what had replaced one before that was undone, and what the team
    // has said of it since is there. Through every line of what stood between.
    let last = mine.into_iter().next_back();
    let mut look: Vec<(String, String, String)> = last.into_iter().map(|m| (m.0, m.1.clone(), m.1)).collect();
    let mut seen = HashSet::new();
    while let Some((ns, sid, from)) = look.pop() {
        if !seen.insert((from.clone(), sid.clone())) {
            continue;
        }
        match by(conn, &ns, &sid)? {
            Some(to) if due && to == UNDONE || end.contains(&to) => return Ok(Some(from)),
            Some(to) if !to.is_empty() => {
                let q = "SELECT l.namespace, l.sid, l.state FROM team_memories l
                         JOIN team_memories t USING (namespace, memory_id) WHERE t.namespace = ?1 AND t.sid = ?2
                         UNION SELECT l.namespace, l.sid, l.state FROM team_memories l
                         JOIN team_again USING (memory_id) WHERE l.namespace = ?1 AND first = ?2";
                let mut q = conn.prepare_cached(q)?;
                let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
                let same: Vec<(String, String, i64)> =
                    q.query_map([&ns, &to], row)?.collect::<rusqlite::Result<_>>()?;
                let mut holds = false;
                for (ns, sid, state) in &same {
                    holds |= *state < PRIVATE && by(conn, ns, sid)?.is_none();
                }
                // One that stood between and is here holds again itself; so does a teammate's
                // that this store does not have (`lift`).
                let missing = by(conn, &ns, &to)?.is_some_and(|b| !b.is_empty() && b != UNDONE);
                holds |= missing && conn.prepare_cached(away)?.exists(params![ns, to, PRIVATE])?;
                holds |= conn.prepare_cached(between)?.exists(params![ns, to, PRIVATE, old])?;
                if !holds {
                    look.extend(same.into_iter().map(|s| (s.0, s.1, from.clone())));
                    look.push((ns, to, from));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

/// `undone_by` for a merge that is undone: a line that others had replaced stays so.
pub fn unmerged(conn: &Connection, old: i64, gone: &[i64]) -> Result<bool> {
    let Some(line) = undone_by(conn, old, gone, true)? else { return Ok(false) };
    let q = "SELECT 1 FROM team_others JOIN memories USING (namespace) WHERE id = ?1 AND sid = ?2";
    Ok(!conn.prepare_cached(q)?.exists(params![old, line])?)
}

/// Before anything is written: what was live when last read and is replaced now.
fn replaced_by_others(engine: &Engine, ns: &str, entries: &BTreeMap<String, Entry>) -> Result<()> {
    let q = "INSERT OR IGNORE INTO team_others (namespace, sid) SELECT namespace, sid FROM team_memories m
             WHERE namespace = ?1 AND sid = ?2 AND state = ?3 AND NOT EXISTS
                 (SELECT 1 FROM team_over o WHERE o.namespace = m.namespace AND o.sid = m.sid)";
    let mut q = engine.conn().prepare_cached(q)?;
    for e in entries.values().filter(|e| e.stage() == 1) {
        q.execute(params![ns, e.id, SYNCED])?;
    }
    Ok(())
}

/// Memory `id` of the user holds again, and `now` is what holds under its key: whether
/// that is an older one of a teammate, which came as `id` was away (`import`).
pub fn yields(conn: &Connection, now: i64, id: i64) -> Result<bool> {
    let older = "SELECT 1 FROM memories n JOIN memories m ON m.id = ?2 WHERE n.id = ?1 AND n.created_at < m.created_at";
    Ok(knows(conn)?
        && theirs(conn, now)?
        && !theirs(conn, id)?
        && conn.prepare_cached(older)?.exists([now, id])?)
}

/// Memory `id` is live, as a teammate's `by` that it stood behind is deleted.
pub fn freed(conn: &Connection, id: i64, by: i64, tidied: bool) -> Result<()> {
    if !knows(conn)? {
        return Ok(());
    }
    conn.execute_batch(SCHEMA)?;
    let q = "INSERT OR REPLACE INTO team_freed (memory_id, sid, tidied)
             SELECT ?1, sid, ?3 FROM team_memories WHERE memory_id = ?2
             UNION SELECT ?1, first, ?3 FROM team_again WHERE memory_id = ?2";
    conn.prepare_cached(q)?.execute(params![id, by, tidied])?;
    Ok(())
}

/// What `gone` had replaced is undone: `ids`, that stood behind it, have their
/// place in the team's file again if the team had it so. Of one that the team
/// does not have, what stands behind it.
pub fn hold_behind(conn: &Connection, ids: &[i64], gone: &[i64]) -> Result<()> {
    let mut look = ids.to_vec();
    while let Some(id) = look.pop() {
        if let Some(line) = undone_by(conn, id, gone, ids.contains(&id))? {
            hold_again(conn, id, &line)?;
            continue;
        }
        let mut q = conn.prepare_cached("SELECT id FROM memories WHERE superseded_by = ?1")?;
        for b in q.query_map([id], |r| r.get(0))? {
            look.push(b?);
        }
    }
    Ok(())
}

/// Whether memory `id` stands behind `by` only as a teammate deleted it (`older_again`).
pub fn is_under(conn: &Connection, id: i64, by: i64) -> Result<bool> {
    if !knows(conn)? {
        return Ok(false);
    }
    conn.execute_batch(SCHEMA)?;
    let q = "SELECT 1 FROM team_under WHERE memory_id = ?1 AND by = ?2";
    Ok(conn.prepare_cached(q)?.exists([id, by])?)
}

/// Of `ids`, which are live again as `gone` was undone, those that a teammate had
/// deleted and that only stood behind it for that (`older_again`): they go behind
/// what else is live again.
pub fn under(conn: &Connection, ids: &mut Vec<i64>, gone: i64) -> Result<()> {
    if !knows(conn)? {
        return Ok(());
    }
    let mut under = Vec::new();
    for id in ids.iter() {
        if is_under(conn, *id, gone)? {
            under.push(*id);
        }
    }
    let ends = |id: i64| -> Result<bool> {
        let q = "SELECT 1 FROM memories WHERE id = ?1 AND expires_at IS NOT NULL";
        Ok(conn.prepare_cached(q)?.exists([id])?)
    };
    let mut over = None;
    for id in ids.iter().filter(|i| !under.contains(i)) {
        if over.is_none() && !ends(*id)? {
            over = Some(*id);
        }
    }
    let Some(over) = over else { return Ok(()) };
    for id in &under {
        conn.execute("UPDATE memories SET superseded_by = ?2 WHERE id = ?1", [*id, over])?;
        conn.execute("UPDATE team_under SET by = ?2 WHERE memory_id = ?1", [*id, over])?;
    }
    ids.retain(|i| !under.contains(i));
    Ok(())
}

/// What had replaced memory `id` for the team was undone: it has its place in the
/// team's file again, on a new line, whoever wrote it, unless something else
/// that is shared stands in its place (`export`). `line` is what was replaced.
fn hold_again(conn: &Connection, id: i64, line: &str) -> Result<()> {
    let ns: String = conn.query_row("SELECT namespace FROM memories WHERE id = ?1", [id], |r| r.get(0))?;
    let m = conn.query_row("SELECT text, key, created_at FROM memories WHERE id = ?1", [id], |r| {
        Ok(Memory { text: r.get(0)?, key: r.get(1)?, created_at: r.get(2)?, ..Memory::of_text("") })
    })?;
    conn.execute(
        "UPDATE team_memories SET state = ?2 WHERE memory_id = ?1 AND state = ?3",
        [id, OVER, SYNCED],
    )?;
    let q = "INSERT INTO team_again (memory_id, first, line) VALUES (?1, ?2, ?2)
             ON CONFLICT (memory_id) DO UPDATE SET line = ?2";
    conn.execute(q, params![id, line])?;
    conn.execute("DELETE FROM team_due WHERE memory_id = ?1", [id])?;
    let mut there = conn.prepare_cached("SELECT 1 FROM team_memories WHERE namespace = ?1 AND sid = ?2")?;
    let mut n = 1;
    while there.exists(params![ns, sid(&m, n)])? {
        n += 1;
    }
    let q =
        "INSERT INTO team_memories (namespace, sid, memory_id, state, synced_at) VALUES (?1, ?2, ?3, ?4, ?5)";
    conn.execute(q, params![ns, sid(&m, n), id, PENDING, now()])?;
    Ok(())
}

/// In place of a line's id, for memory `id` that has none in the file: a teammate may
/// write a line of the same words and time, and so of the same id.
fn no_line(id: i64) -> String {
    format!("private-{id}")
}

fn was_undone(conn: &Connection, id: i64) -> Result<bool> {
    let q =
        "SELECT 1 FROM team_over JOIN team_memories USING (namespace, sid) WHERE memory_id = ?1 AND by = ?2";
    Ok(conn.prepare_cached(q)?.exists(params![id, UNDONE])?)
}

/// Memory `id` is undone here: what its line had replaced may hold again.
pub fn mark_undone(conn: &Connection, id: i64) -> Result<()> {
    if knows(conn)? {
        conn.execute_batch(SCHEMA)?;
        let q = "INSERT OR REPLACE INTO team_over (namespace, sid, by)
                 SELECT namespace, sid, ?2 FROM team_memories WHERE memory_id = ?1";
        conn.execute(q, params![id, UNDONE])?;
        let q = "INSERT OR IGNORE INTO team_lift (namespace, sid)
                 SELECT namespace, sid FROM team_memories WHERE memory_id = ?1 AND state != ?2
                 UNION SELECT namespace, first FROM team_again JOIN team_memories USING (memory_id)
                 WHERE memory_id = ?1 AND state != ?2";
        conn.execute(q, [id, PRIVATE])?;
    }
    Ok(())
}

/// Note by what each line known here was replaced, as the file has it now.
fn note_over(engine: &Engine, ns: &str, entries: &BTreeMap<String, Entry>) -> Result<()> {
    let c = engine.conn();
    let had: HashMap<String, String> = c
        .prepare_cached("SELECT sid, by FROM team_over WHERE namespace = ?1")?
        .query_map([ns], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let here: HashSet<String> = c
        .prepare_cached(
            "SELECT sid FROM team_memories t JOIN memories ON id = memory_id WHERE t.namespace = ?1 AND state != ?2",
        )?
        .query_map(params![ns, PRIVATE], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for (sid, e) in entries.iter().filter(|(s, _)| here.contains(*s)) {
        let by = e.superseded_by.as_deref().filter(|_| !e.deleted).unwrap_or_default();
        if e.live() {
            if had.contains_key(sid) {
                c.execute("DELETE FROM team_over WHERE namespace = ?1 AND sid = ?2", [ns, sid])?;
            }
        } else if had.get(sid).is_none_or(|h| h != by) {
            c.prepare_cached("INSERT OR REPLACE INTO team_over (namespace, sid, by) VALUES (?1, ?2, ?3)")?
                .execute([ns, sid, by])?;
        }
    }
    Ok(())
}

fn met(conn: &Connection, mid: i64) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM team_met WHERE memory_id = ?1")?.exists([mid])?)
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
        if conn.prepare_cached(q)?.execute([*g, OVER, SYNCED])? > 0 {
            conn.execute("INSERT OR IGNORE INTO team_gone (memory_id) VALUES (?1)", [*g])?;
        }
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
                 OR EXISTS (SELECT 1 FROM team_born WHERE memory_id = ?2
                            AND memory_id NOT IN (SELECT memory_id FROM team_met))";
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
        let c = engine.conn();
        if state(id).is_some_and(|s| s < PRIVATE) && own(c, id)? && !met(c, id)? {
            out.push(id);
        }
    }
    Ok(out)
}

/// An undo made `ids` live again: what left the file when it was merged
/// is shared again. Not what the user unshared.
pub fn again(conn: &Connection, ids: &[i64]) -> Result<()> {
    if !knows(conn)? {
        return Ok(());
    }
    conn.execute_batch(SCHEMA)?;
    for id in ids {
        if conn.execute("DELETE FROM team_taken WHERE memory_id = ?1", [id])? > 0 {
            let q = "INSERT INTO team_again (memory_id, first, line)
                     SELECT memory_id, sid, sid FROM team_memories WHERE memory_id = ?1 AND state = ?2
                     ORDER BY synced_at DESC, rowid DESC LIMIT 1
                     ON CONFLICT (memory_id) DO UPDATE SET line = excluded.line";
            conn.execute(q, [*id, PRIVATE])?;
            let q = "UPDATE team_memories SET state = ?2 WHERE memory_id = ?1 AND state = ?3 AND sid =
                         (SELECT sid FROM team_memories WHERE memory_id = ?1 AND state = ?3
                          ORDER BY synced_at DESC, rowid DESC LIMIT 1)";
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
        .prepare_cached("SELECT memory_id FROM team_alone WHERE namespace = ?1 ORDER BY memory_id")?
        .query_map([ns], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let (mut said, mut numbers, mut wait) = (Vec::new(), Vec::new(), 0);
    for id in ids {
        let alone = !shared.contains(&id) && row(engine, id)?.is_some_and(|r| r.2.is_none());
        if alone && said.len() + numbers.len() == IN_FULL + NUMBERED {
            wait += 1;
            continue;
        }
        // Another session may have said it just now.
        let mine = match engine.conn().execute("DELETE FROM team_alone WHERE memory_id = ?1", [id]) {
            Ok(n) => n > 0,
            // What was taken out is said now; the rest next time.
            Err(_) if !said.is_empty() || !numbers.is_empty() => break,
            Err(x) => return Err(x.into()),
        };
        if alone && mine {
            if said.len() < IN_FULL { said.push(not_shared(id)) } else { numbers.push(format!("#{id}")) }
        }
    }
    if !numbers.is_empty() {
        let rest = if wait == 0 { String::new() } else { format!(" ({wait} more are named next time)") };
        said.push(format!("nor are {}{rest}", numbers.join(", ")));
    }
    Ok((!said.is_empty()).then(|| said.join("; ")))
}

/// Of those not shared, how many get a sentence each, and how many more a number:
/// it all goes into one hook's output.
const IN_FULL: usize = 5;
const NUMBERED: usize = 40;

/// The user has been told about `ids`.
pub fn told(engine: &Engine, ids: &[i64]) -> Result<()> {
    for id in ids {
        engine.conn().execute("DELETE FROM team_alone WHERE memory_id = ?1", [id])?;
    }
    Ok(())
}

/// Of `mems`, which hold here, the user's own that a teammate had taken back: the team
/// does not have them until they are shared again.
pub fn taken_back(engine: &Engine, mems: &[Memory]) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    if mems.is_empty() || !knows(engine.conn())? {
        return Ok(out);
    }
    engine.conn().execute_batch(SCHEMA)?;
    let q = "SELECT 1 FROM memories m JOIN team_wrote w ON w.memory_id = m.id AND own = 1
             JOIN team_repos r ON r.namespace = m.namespace
             WHERE m.id = ?1 AND superseded_by IS NULL
               AND (m.id IN (SELECT memory_id FROM team_under) OR m.id IN (SELECT memory_id FROM team_kept))
               AND NOT EXISTS (SELECT 1 FROM team_memories t WHERE t.memory_id = m.id AND state != ?2)";
    let mut q = engine.conn().prepare_cached(q)?;
    for m in mems {
        if q.exists(params![m.id, PRIVATE])? {
            out.push(m.id);
        }
    }
    Ok(out)
}

/// Nobody can tell a line that was lost from one that was taken out, so it is asked.
pub fn not_in_file(ids: &[i64]) -> String {
    let named: Vec<String> = ids.iter().map(|i| format!("#{i}")).collect();
    let typed: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
    format!(
        "{} shared, but not in the team file: taken out of it by hand, or lost with a change of the file or the \
         branch, which hippo-mem cannot tell apart. To write it again: hippo-mem team share {ids}. To keep it to \
         yourself: hippo-mem team unshare {ids}",
        named.join(", "),
        ids = typed.join(" ")
    )
}

/// Memories of `ns` that are shared and live here, and of which `entries` has no line.
fn missing(engine: &Engine, ns: &str, entries: &BTreeMap<String, Entry>) -> Result<Vec<i64>> {
    let q = "SELECT t.memory_id, t.sid FROM team_memories t JOIN memories m ON m.id = t.memory_id
             WHERE t.namespace = ?1 AND m.namespace = ?1 AND t.state = ?2 AND m.superseded_by IS NULL";
    let mut there: BTreeMap<i64, bool> = BTreeMap::new();
    let mut q = engine.conn().prepare_cached(q)?;
    let mut rows = q.query(params![ns, SYNCED])?;
    while let Some(r) = rows.next()? {
        *there.entry(r.get(0)?).or_default() |= entries.contains_key(&r.get::<_, String>(1)?);
    }
    Ok(there.into_iter().filter(|(_, there)| !there).map(|(id, _)| id).collect())
}

/// The user says to share `ids`: of one whose line is not in the file, it is to
/// be written again. Only then, as somebody may have taken it out.
pub fn rewrite(engine: &mut Engine, ns: &str, root: &Path, ids: &[i64]) -> Result<()> {
    let Ok(text) = std::fs::read_to_string(file_in(root)) else { return Ok(()) };
    ensure_schema(engine)?;
    let gone = missing(engine, ns, &parse(&text).0)?;
    let q = "UPDATE team_memories SET state = ?3 WHERE rowid =
                 (SELECT max(rowid) FROM team_memories WHERE namespace = ?1 AND memory_id = ?2 AND state = ?4)";
    for id in ids.iter().filter(|i| gone.contains(i)) {
        engine.conn().execute(q, params![ns, id, PENDING, SYNCED])?;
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

/// The lines that memory `id` has had in a team's file: the file, and the
/// line's id.
pub fn lines_of(engine: &Engine, id: i64) -> Result<Vec<(PathBuf, String)>> {
    if !has_schema(engine)? {
        return Ok(vec![]);
    }
    let q = "SELECT r.root, t.sid FROM team_memories t JOIN team_repos r USING (namespace)
             WHERE t.memory_id = ?1 AND t.state != ?2";
    let mut q = engine.conn().prepare_cached(q)?;
    let rows = q.query_map([id, PENDING], |r| {
        Ok((file_in(Path::new(&r.get::<_, String>(0)?)), r.get::<_, String>(1)?))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Whether git tracks the file, so that its history and clones have it. Where
/// git cannot be run, it may.
pub fn in_git(path: &Path) -> bool {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return false };
    std::process::Command::new("git")
        .args(["ls-files", "--error-unmatch", "--"])
        .arg(name)
        .current_dir(dir)
        .output()
        .map_or(true, |o| o.status.success())
}

/// Whether the file at `path` still has the text of line `sid`, or cannot be
/// read to tell.
pub fn still_says(path: &Path, sid: &str) -> bool {
    match std::fs::read_to_string(path) {
        Ok(t) => lines(&t).0.get(sid).is_some_and(|l| {
            let v = serde_json::to_value(l).unwrap_or_default();
            v["text"].as_str().is_some_and(|t| !t.is_empty())
        }),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Lines of a team's file that hold what looks like a secret.
#[derive(Default)]
pub struct Held {
    /// Memories here, each with whether its line is known to be the user's:
    /// `forget` takes a line that was replaced out only for who wrote it.
    pub notes: Vec<(i64, bool)>,
    /// How many lines have no memory here.
    pub others: usize,
}

/// The team files that hold what looks like a secret, each with those lines.
pub fn files_with_secrets(engine: &Engine) -> Result<Vec<(PathBuf, Held)>> {
    if !has_schema(engine)? {
        return Ok(vec![]);
    }
    let c = engine.conn();
    let repos: Vec<(String, String)> = c
        .prepare("SELECT namespace, root FROM team_repos ORDER BY namespace")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let has_wrote =
        c.prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_wrote'")?.exists([])?;
    let mut out = Vec::new();
    for (ns, root) in repos {
        let path = file_in(Path::new(&root));
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let held: Vec<&str> = text.lines().filter(|l| !crate::secrets::find(l).is_empty()).collect();
        if held.is_empty() {
            continue;
        }
        let mut lines = Held::default();
        let q = "SELECT memory_id FROM team_memories WHERE namespace = ?1 AND sid = ?2
                 AND memory_id IN (SELECT id FROM memories)";
        for l in held {
            let v: serde_json::Value = serde_json::from_str(l).unwrap_or_default();
            let sid = v["id"].as_str().unwrap_or_default();
            let id: Option<i64> = c.query_row(q, [ns.as_str(), sid], |r| r.get(0)).optional()?;
            let Some(id) = id else {
                lines.others += 1;
                continue;
            };
            // What an older version synced has no row: it may be a teammate's.
            let own = has_wrote
                && c.query_row("SELECT own FROM team_wrote WHERE memory_id = ?1", [id], |r| r.get(0))
                    .optional()?
                    .unwrap_or(false);
            lines.notes.push((id, own));
        }
        lines.notes.sort_unstable();
        lines.notes.dedup();
        out.push((path, lines));
    }
    Ok(out)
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
fn signature(conn: &Connection, ns: &str, file: &[u8], share_all: bool) -> Result<i64> {
    let mut h = Fnv::new().bytes(file).int(LOGIC);
    let mut s = conn.prepare_cached(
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
        let (n, max): (i64, i64) = conn.query_row(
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
    if signature(engine.conn(), ns, &bytes, share_all)? == seen && unwritten(engine, ns, root)?.is_empty() {
        return Ok(None);
    }
    sync(engine, ns, root).map(Some)
}

/// Whether the team's file at `root` deletes or replaces memory `id` of `ns`, and
/// this store has not taken that in yet: `look` and the check before a command
/// take nothing in. It only reads, and reads the whole file as a sync does only
/// where a line says so.
pub fn ending(conn: &Connection, ns: &str, root: &Path, id: i64) -> bool {
    let ends = || -> Result<bool> {
        if !shareable(ns) {
            return Ok(false);
        }
        let Ok(text) = std::fs::read_to_string(file_in(root)) else { return Ok(false) };
        let known = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'team_memories'";
        if !conn.prepare_cached(known)?.exists([])? {
            return Ok(false);
        }
        let q = "SELECT sid FROM team_memories WHERE namespace = ?1 AND memory_id = ?2 AND state = ?3";
        let sid: Option<String> =
            conn.prepare_cached(q)?.query_row(params![ns, id, SYNCED], |r| r.get(0)).optional()?;
        let q = "SELECT key, created_at FROM memories WHERE id = ?1 AND namespace = ?2";
        let (key, at): (Option<String>, i64) =
            conn.prepare_cached(q)?.query_row(params![id, ns], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let key = key.map(|k| normalise(&k)).filter(|k| !k.is_empty());
        let quoted = |s: &str| serde_json::to_string(s).expect("plain data");
        let having = |what: &str| -> Vec<Entry> {
            let found: Vec<&str> = text.lines().filter(|l| l.contains(what)).collect();
            lines(&found.join("\n")).0.into_values().collect()
        };
        let line = sid
            .as_deref()
            .and_then(|sid| having(&quoted(sid)).into_iter().find(|e| e.id == sid && !e.live()));
        // A later value under its key.
        let other = key.as_deref().is_some_and(|k| {
            having(&quoted(k)).iter().any(|e| {
                e.live() && e.key.as_deref() == Some(k) && Some(&e.id) != sid.as_ref() && e.at > Some(at)
            })
        });
        if line.is_none() && !other {
            return Ok(false);
        }
        let q = "SELECT seen FROM team_repos WHERE namespace = ?1";
        let seen: Option<i64> = conn.prepare_cached(q)?.query_row([ns], |r| r.get(0)).optional()?;
        for share_all in [false, true] {
            if seen == Some(signature(conn, ns, text.as_bytes(), share_all)?) {
                return Ok(false);
            }
        }
        // Deleted is the end of a line. One that is replaced may hold all the same,
        // by what the other lines say.
        if other || line.is_some_and(|l| l.deleted) {
            return Ok(true);
        }
        Ok(sid.is_some_and(|sid| !parse(&text).0.get(&sid).is_some_and(Entry::live)))
    };
    // What can't be told is not held back: the note is this store's own.
    ends().unwrap_or_else(|x| {
        eprintln!("hippo-mem team: {x:#}");
        false
    })
}

/// Bring the team file and this store in line: write what was shared or
/// changed here, read what others added, replaced or forgot.
pub fn sync(engine: &mut Engine, ns: &str, root: &Path) -> Result<Report> {
    if !shareable(ns) {
        bail!("{} is not a project namespace; only project memories can be shared", crate::shell::told(ns));
    }
    let path = file_in(root);
    let read = || {
        std::fs::read_to_string(&path)
            .with_context(|| format!("no team file at {} (run `hippo-mem team init`)", path.display()))
    };
    read()?;
    let share_all = enter(engine, ns, root)?;
    if share_all {
        mark_all(engine, ns)?;
    }
    let mut report = Report::default();
    // Export, settle, import, then once more: importing can end local
    // memories (forgetting one also forgets what it replaced), and those
    // ends belong in the file in this same pass. What this store takes as
    // written is kept in it until the file has it: whatever stops this sync,
    // the next one goes on from there.
    let (before, entries) = engine.write(&[], |e| {
        let before = read()?;
        let (file, skipped) = parse(&before);
        report.skipped_lines = skipped;
        let mut entries = file.clone();
        for l in unwritten(e, ns, root)? {
            let was = file.get(&l.id).map(Entry::stage);
            match known_as(e, ns, &l.id)? {
                Some(m) if l.live() && was.is_none() => report.written.push(m),
                _ => report.ended += usize::from(was.is_some_and(|w| w < l.stage())),
            }
            put(&mut entries, l);
        }
        hold(&mut entries);
        replaced_by_others(e, ns, &file)?;
        crossed(e, ns, &entries)?;
        lift(e, ns, &mut entries)?;
        export(e, ns, &mut entries, &mut report)?;
        settle(&mut entries);
        crossed(e, ns, &entries)?;
        keep(e, ns, root, &file, &entries)?;
        Ok((before, entries))
    })?;
    import(engine, ns, &entries, &mut report)?;
    let after = |e: &Engine| signature(e.conn(), ns, &[], share_all);
    let known = engine.write(&[], |e| {
        let mut entries = entries;
        crossed(e, ns, &entries)?;
        ends(e, ns, &entries, &mut report)?;
        export(e, ns, &mut entries, &mut report)?;
        if behind_again(e, ns)? {
            export(e, ns, &mut entries, &mut report)?;
        }
        settle(&mut entries);
        note_over(e, ns, &entries)?;
        keep(e, ns, root, &parse(&before).0, &entries)?;
        after(e)
    })?;
    // One at a time for this store, and not over what came into the file meanwhile.
    report.file_changed = engine.write(&[], |e| {
        let now = read()?;
        // Nor what somebody deleted or unshared here meanwhile.
        let mut all = lines(&now).0;
        for l in unwritten(e, ns, root)? {
            put(&mut all, l);
        }
        settle(&mut all);
        report.missing = missing(e, ns, &all)?;
        let text = render(&all);
        if text != now && !e.dry {
            write_atomic(&path, &text).context(
                "the team's file is not written; what changed here goes into it with the next sync, and until \
                 then it says what it said before, forgotten notes too",
            )?;
        }
        e.conn().execute(
            "DELETE FROM team_unwritten WHERE namespace = ?1 AND root = ?2",
            params![ns, root.to_string_lossy()],
        )?;
        if now == before && after(e)? == known {
            let sig = signature(e.conn(), ns, text.as_bytes(), share_all)?;
            e.conn().execute("UPDATE team_repos SET seen = ?1 WHERE namespace = ?2", params![sig, ns])?;
        }
        Ok(text != now)
    })?;
    Ok(report)
}

/// The store as it would be after `maybe_sync`, in a copy in memory, for a search
/// while another process holds the database: what the file deletes, replaces or
/// brings back is so there, by the same code as ever. Neither the database nor
/// the file is written. Notes that are new in the file are left out, as their
/// numbers are not theirs yet; the second value says that there are some.
pub fn ahead(engine: &Engine, ns: &str, root: &Path) -> Result<(Engine, bool)> {
    let mut copy = engine.copy()?;
    let last: i64 = copy.conn().query_row("SELECT coalesce(max(id), 0) FROM memories", [], |r| r.get(0))?;
    maybe_sync(&mut copy, ns, root)?;
    let new = copy.conn().execute("DELETE FROM memories WHERE id > ?1", [last])?;
    copy.search_as(engine);
    Ok((copy, new > 0))
}

/// Line `l`, as it is written, over the one that is there, unless that is further along.
fn put(entries: &mut BTreeMap<String, Entry>, l: Entry) {
    let l = match entries.remove(&l.id) {
        Some(e) if e.stage() > l.stage() => e.with(l),
        Some(e) => l.with(e),
        None => l,
    };
    entries.insert(l.id.clone(), l);
}

/// Of lines that replaced each other in a circle, the one that holds (`hold`) is live here
/// too, and the others stand behind it: whoever has it behind one of them put it there
/// before all of this was known. Not one that is deleted or unshared here.
fn crossed(engine: &mut Engine, ns: &str, entries: &BTreeMap<String, Entry>) -> Result<()> {
    if !entries.values().any(Entry::held) {
        return Ok(());
    }
    let (all, ways) = (mapped(engine, ns)?, Ways::new(entries));
    for e in entries.values().filter(|e| e.held()) {
        let Some(t) = all.iter().find(|t| t.sid == e.id) else { continue };
        let Some((_, _, sup)) = row(engine, t.mid)?.filter(|r| r.0 == ns) else {
            // It went as something replaced it: it is read again.
            if t.state == OVER && theirs(engine.conn(), t.mid)? && !gone_here(engine.conn(), t.mid)? {
                unmap(engine, ns, &t.sid)?;
            }
            continue;
        };
        if t.state == PRIVATE
            && engine.conn().execute("DELETE FROM team_kept WHERE memory_id = ?1", [t.mid])? == 0
        {
            continue;
        }
        if t.state >= PRIVATE {
            set_mapping(engine, ns, &t.sid, t.mid, SYNCED)?;
        }
        let Some((_, by)) = sup.map(|_| live_end(engine, t.mid)).transpose()?.flatten() else { continue };
        let its: Vec<&Mapped> = all.iter().filter(|o| o.mid == by.id && o.state != PRIVATE).collect();
        if its.iter().any(|o| ways.meet(&o.sid, &e.id))
            && !its.iter().any(|o| o.state == PENDING || entries.get(&o.sid).is_some_and(Entry::live))
        {
            engine.swap(t.mid, by.id)?;
        }
    }
    Ok(())
}

/// What the file at `root` is still to get of `entries`.
fn keep(
    engine: &Engine,
    ns: &str,
    root: &Path,
    file: &BTreeMap<String, Entry>,
    entries: &BTreeMap<String, Entry>,
) -> Result<()> {
    let (git, birth) = said_of(root);
    let q = "INSERT OR REPLACE INTO team_unwritten (namespace, root, sid, line, fresh, git, birth)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
    let mut q = engine.conn().prepare_cached(q)?;
    for e in entries.values().filter(|e| file.get(&e.id) != Some(e)) {
        let fresh = !file.contains_key(&e.id);
        q.execute(params![ns, root.to_string_lossy(), e.id, e.line(), fresh, git, birth])?;
    }
    Ok(())
}

/// The lines that the file at `root` is still to get: a sync was stopped, or could
/// not write it. Those of a folder that is gone go into this one if it is the same
/// repository, moved or another worktree of it: another of the same name must not get them.
fn unwritten(engine: &Engine, ns: &str, root: &Path) -> Result<Vec<Entry>> {
    let (c, at, root) = (engine.conn(), root, root.to_string_lossy());
    let q = "SELECT DISTINCT root, git, birth FROM team_unwritten WHERE namespace = ?1 AND root != ?2";
    let others: Vec<(String, String, String)> = c
        .prepare_cached(q)?
        .query_map(params![ns, root], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (r, was, then) in others.iter().filter(|r| !Path::new(&r.0).exists()) {
        let (git, birth) = said_of(at);
        if !crate::project::moved((Path::new(was), then), (Path::new(&git), &birth)) {
            continue;
        }
        let q = "UPDATE OR IGNORE team_unwritten SET root = ?2, git = ?4, birth = ?5
                 WHERE namespace = ?1 AND root = ?3";
        c.execute(q, params![ns, root, r, git, birth])?;
        c.execute("DELETE FROM team_unwritten WHERE namespace = ?1 AND root = ?2", [ns, r])?;
    }
    let lines: Vec<String> = c
        .prepare_cached("SELECT line FROM team_unwritten WHERE namespace = ?1 AND root = ?2 ORDER BY sid")?
        .query_map(params![ns, root], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(self::lines(&lines.join("\n")).0.into_values().collect())
}

/// The memory here that line `sid` is, if it is live.
fn known_as(engine: &Engine, ns: &str, sid: &str) -> Result<Option<Memory>> {
    let q = "SELECT memory_id FROM team_memories WHERE namespace = ?1 AND sid = ?2";
    let mid: Option<i64> = engine.conn().prepare_cached(q)?.query_row([ns, sid], |r| r.get(0)).optional()?;
    let row = mid.map(|m| row(engine, m)).transpose()?.flatten();
    Ok(row.filter(|r| r.2.is_none()).map(|r| r.1))
}

/// Memories of `ns` that the team's file does not have yet, though they are to be in it.
pub fn not_yet(engine: &Engine, ns: &str) -> Result<HashSet<i64>> {
    if !has_schema(engine)? {
        return Ok(HashSet::new());
    }
    ensure_schema(engine)?;
    let q = "SELECT memory_id FROM team_memories t WHERE namespace = ?1 AND (state = ?2 OR EXISTS
                 (SELECT 1 FROM team_unwritten u WHERE u.namespace = t.namespace AND u.sid = t.sid))";
    let mut q = engine.conn().prepare_cached(q)?;
    Ok(q.query_map(params![ns, PENDING], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// What was live only as a teammate's note that it stood behind had gone, goes behind
/// that again as it is back, also if both came in one sync.
fn behind_again(engine: &mut Engine, ns: &str) -> Result<bool> {
    let q = "SELECT f.memory_id, max(a.memory_id), f.tidied FROM team_freed f JOIN team_again a ON a.first = f.sid
             JOIN memories m ON m.id = a.memory_id
             WHERE m.namespace = ?1 AND m.superseded_by IS NULL AND a.memory_id != f.memory_id
             GROUP BY f.memory_id";
    let back: Vec<(i64, i64, bool)> = engine
        .conn()
        .prepare_cached(q)?
        .query_map([ns], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut any = false;
    for (id, by, tidied) in back {
        engine.conn().execute("DELETE FROM team_freed WHERE memory_id = ?1", [id])?;
        if row(engine, id)?.is_some_and(|r| r.0 == ns && r.2.is_none()) && engine.supersede(ns, id, by)? {
            any = true;
            if tidied {
                engine.tag_tidied(id)?;
            }
        }
    }
    Ok(any)
}

fn write_atomic(path: &Path, text: &str) -> Result<()> {
    // What a writer that was killed left holds memories that may be gone by
    // now, and would go into git with the rest.
    remove_left(path);
    let tmp = path.with_extension(format!("jsonl.tmp-{}", std::process::id()));
    std::fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

/// Delete the temporary files of `write_atomic` for `path`.
fn remove_left(path: &Path) {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str())) else {
        return;
    };
    let prefix = format!("{name}.tmp-");
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_str().is_some_and(|n| n.starts_with(&prefix)) {
            let _ = std::fs::remove_file(e.path());
        }
    }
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
fn gone_here(conn: &Connection, mid: i64) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM team_gone WHERE memory_id = ?1")?.exists([mid])?)
}

/// Whether line `e` was brought back once: a later line of the same memory is there.
fn was_back(entries: &BTreeMap<String, Entry>, e: &Entry) -> bool {
    let m = e.memory();
    // An older version takes out of a deleted line which one it brought back.
    let next = (0..64).find(|n| sid(&m, *n) == e.id).map(|n| sid(&m, n + 1));
    next.is_some_and(|s| entries.contains_key(&s))
        || entries.values().any(|x| x.first() == e.first() && x.nth() > e.nth())
}

/// Lines that were replaced by one that is undone here, and that this store does not
/// have: they were replaced before it read them, or went with what stood in front, or
/// the user deleted them, and then they stay deleted here. For the team they are back, on a new line each.
/// Once each, whenever it is read that they had been replaced so.
fn lift(engine: &Engine, ns: &str, entries: &mut BTreeMap<String, Entry>) -> Result<()> {
    let undone: Vec<String> = engine
        .conn()
        .prepare_cached("DELETE FROM team_lift WHERE namespace = ?1 RETURNING sid")?
        .query_map([ns], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let q = "INSERT OR IGNORE INTO team_undid (namespace, sid) VALUES (?1, ?2)";
    for s in &undone {
        engine.conn().prepare_cached(q)?.execute([ns, s])?;
    }
    let before: Vec<String> = engine
        .conn()
        .prepare_cached("SELECT sid FROM team_undid WHERE namespace = ?1")?
        .query_map([ns], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut all: HashSet<String> = before.into_iter().collect();
    // Also as somebody had brought it back meanwhile, if that is gone too.
    let its: HashSet<&String> = all.iter().filter_map(|s| entries.get(s)).map(Entry::first).collect();
    let its = entries.values().filter(|e| e.deleted && its.contains(e.first())).map(|e| e.id.clone());
    let its: Vec<String> = its.collect();
    all.extend(its);
    if !entries.values().any(|e| e.stage() == 1 && e.by().any(|s| all.contains(s))) {
        return Ok(());
    }
    let known: HashMap<String, Mapped> =
        mapped(engine, ns)?.into_iter().map(|m| (m.sid.clone(), m)).collect();
    // What would hold had they never been there.
    let mut without = entries.clone();
    for e in without.values_mut() {
        e.over.retain(|s| !all.contains(s));
        e.superseded_by = e.superseded_by.take().filter(|s| !all.contains(s)).or(e.over.last().cloned());
    }
    hold(&mut without);
    let over = |e: &&Entry| e.stage() == 1 && without[&e.id].live();
    let back: Vec<Entry> = entries.values().filter(over).cloned().collect();
    for e in back {
        if !e.by().any(|s| undone.contains(s)) && was_back(entries, &e) {
            continue;
        }
        let mut here = known.get(&e.id).map(|t| t.mid);
        if let Some(t) = known.get(&e.id)
            && !gone_here(engine.conn(), t.mid)?
        {
            let (mine, row) = (own(engine.conn(), t.mid)?, row(engine, t.mid)?);
            if mine && row.as_ref().is_some_and(|r| r.2.is_none()) {
                // The user's own, which only the team had as over.
                let kept = "DELETE FROM team_kept WHERE memory_id = ?1";
                if t.state == PRIVATE && engine.conn().execute(kept, [t.mid])? > 0 {
                    set_mapping(engine, ns, &e.id, t.mid, OVER)?;
                    hold_again(engine.conn(), t.mid, &e.id)?;
                }
                continue;
            }
            // Its writer took it back since: so it stays.
            let since = "SELECT o.sid FROM team_memories o JOIN team_memories t USING (memory_id)
                         WHERE t.namespace = ?1 AND t.sid = ?2 AND o.rowid > t.rowid";
            let mut since = engine.conn().prepare_cached(since)?;
            let since: Vec<String> =
                since.query_map([ns, &e.id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let deleted = since.iter().any(|s| entries.get(s).is_some_and(|e| e.deleted));
            // Only a note of the user's in the same words, which they went on from: the
            // line is a teammate's.
            let met = row.is_some() && met(engine.conn(), t.mid)?;
            if deleted || !met && (t.state != OVER || mine) {
                continue;
            }
            if row.is_some() && !met {
                // Behind a note of the user's that is not shared.
                if !known.values().any(|o| o.mid == t.mid && o.state < PRIVATE) {
                    hold_again(engine.conn(), t.mid, &e.id)?;
                }
                continue;
            }
            here = None;
        }
        let first = e.again.clone().unwrap_or_else(|| e.id.clone());
        if entries.values().any(|x| x.live() && (x.id == first || x.again.as_ref() == Some(&first))) {
            continue;
        }
        let m = e.memory();
        let mut n = 1;
        while entries.contains_key(&sid(&m, n)) {
            n += 1;
        }
        let id = sid(&m, n);
        if let Some(mid) = here {
            set_mapping(engine, ns, &id, mid, OVER)?;
        }
        let nth = Some(Entry::next(entries, &first));
        let over = BTreeSet::new();
        entries.insert(id.clone(), Entry { id, again: Some(first), nth, superseded_by: None, over, ..e });
    }
    Ok(())
}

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
        // Of those to be written, whose id the file has as ended: they get another.
        let renamed: HashSet<i64> = mapped(engine, ns)?
            .into_iter()
            .filter(|m| m.state == PENDING && entries.get(&m.sid).is_some_and(|e| !e.live()))
            .map(|m| m.mid)
            .collect();
        let private: HashSet<i64> = mapped(engine, ns)?
            .into_iter()
            .filter(|m| m.state == PRIVATE && !by_mid.contains_key(&m.mid))
            .map(|m| m.mid)
            .collect();
        for mut t in mapped(engine, ns)? {
            let mut entry_stage = entries.get(&t.sid).map(Entry::stage);
            if t.state == OVER {
                continue;
            }
            if t.state == PRIVATE {
                // Live again without an undo (what had replaced it ended): a later undo of
                // something else does not share it.
                let q = "DELETE FROM team_taken WHERE memory_id = ?1 AND EXISTS
                             (SELECT 1 FROM memories WHERE id = ?1 AND superseded_by IS NULL)";
                engine.conn().prepare_cached(q)?.execute([t.mid])?;
                // One that the team replaced is over as it is, and may be brought back, unless
                // its writer has forgotten it since.
                let kept = "SELECT 1 FROM team_kept JOIN memories ON id = memory_id WHERE memory_id = ?1";
                let kept = entry_stage == Some(1) && engine.conn().prepare_cached(kept)?.exists([t.mid])?;
                if entry_stage.is_some_and(|s| s < 2) && !kept {
                    Entry::delete(entries, &t.sid);
                    report.ended += 1;
                }
                continue;
            }
            let was: Option<(String, Option<String>, Option<String>)> = engine
                .conn()
                .prepare_cached("SELECT first, line, made FROM team_again WHERE memory_id = ?1")?
                .query_row([t.mid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()?;
            let line = was.as_ref().and_then(|w| w.1.as_ref()).and_then(|l| entries.get(l)).cloned();
            // Brought back here by an undo, and over again before that was ever written.
            let back =
                line.as_ref().filter(|e| t.state == PENDING && entry_stage != Some(0) && e.stage() == 1);
            let back = back.map(|e| e.id.clone());
            let Some((mns, m, sup)) = row(engine, t.mid)? else {
                // Forgotten here.
                if entry_stage.is_some_and(|s| s < 2) {
                    Entry::delete(entries, &t.sid);
                    report.ended += 1;
                }
                if let Some(l) = back {
                    report.ended += 1;
                    if entry_stage.is_none() && t.sid != no_line(t.mid) {
                        // Deleted on the line that it would have had: another who undid the
                        // same gives it one with the same id.
                        let first = entries[&l].first().clone();
                        let nth = Some(Entry::next(entries, &first));
                        let e = Entry { id: t.sid.clone(), again: Some(first), nth, ..Default::default() };
                        entries.insert(t.sid.clone(), e.tombstone());
                        set_mapping(engine, ns, &t.sid, t.mid, SYNCED)?;
                        continue;
                    }
                    Entry::delete(entries, &l);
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
            let brought = t.state == PENDING
                || entries.get(&t.sid).is_some_and(Entry::live)
                    && was.as_ref().is_some_and(|w| w.2.as_ref() == Some(&t.sid));
            if brought && line.as_ref().is_some_and(|e| e.deleted) && theirs(engine.conn(), t.mid)? {
                // Its writer took it back meanwhile, which was read only now.
                Entry::delete(entries, &t.sid);
                set_mapping(engine, ns, &t.sid, t.mid, OVER)?;
                engine.conn().execute("UPDATE team_again SET line = NULL WHERE memory_id = ?1", [m.id])?;
                continue;
            }
            // The first of the lines of the one that was replaced: two that say the same
            // are one memory here, and may be two for the others.
            let of = line.map(|e| e.again.clone().unwrap_or_else(|| e.id.clone()));
            let first = of.or(was.map(|w| w.0)).filter(|_| t.state == PENDING);
            // A teammate's that the team has again, behind a note here that is not shared.
            let holds = match sup {
                Some(by)
                    if first.is_some()
                        && entry_stage.is_none()
                        && (theirs(engine.conn(), t.mid)? || met(engine.conn(), t.mid)?) =>
                {
                    live_end(engine, by)?.is_some_and(|(_, l)| !by_mid.contains_key(&l.id))
                }
                _ => false,
            };
            // A teammate's behind what is not shared is as it was for the others.
            let its = own(engine.conn(), t.mid)? && !met(engine.conn(), t.mid)?;
            let ours = match sup {
                Some(by) => its || live_end(engine, by)?.is_some_and(|(_, l)| by_mid.contains_key(&l.id)),
                None => false,
            };
            if back.is_some() && ours && !holds {
                // It gets the line that it would have had, and that is over: whoever undoes
                // what is in its place now finds it.
                let mut n = 0;
                let there = mapped(engine, ns)?;
                let mut new = if t.sid == no_line(t.mid) { sid(&m, n) } else { t.sid.clone() };
                while entries.contains_key(&new) || there.iter().any(|o| o.sid == new && o.sid != t.sid) {
                    n += 1;
                    new = sid(&m, n);
                }
                let nth = first.as_ref().map(|f| Entry::next(entries, f));
                entries.insert(new.clone(), Entry { again: first.clone(), nth, ..Entry::of(&new, &m) });
                unmap(engine, ns, &t.sid)?;
                set_mapping(engine, ns, &new, t.mid, SYNCED)?;
                (t.sid, t.state, entry_stage) = (new, SYNCED, Some(0));
            }
            match sup.filter(|_| !holds) {
                None if t.state == PENDING => {
                    if let Some(why) = secret_in(&m) {
                        report.refused.push((m, why));
                        unmap(engine, ns, &t.sid)?;
                        continue;
                    }
                    // An id deleted or replaced in the file stays so: sharing the
                    // same memory again needs a fresh one.
                    let unwritten = t.sid == no_line(t.mid);
                    let mut sid_now = if unwritten { sid(&m, 0) } else { t.sid.clone() };
                    let mut n = 0;
                    let taken: HashSet<String> =
                        mapped(engine, ns)?.into_iter().map(|m| m.sid).filter(|s| *s != t.sid).collect();
                    while entries.get(&sid_now).is_some_and(|e| !e.live()) || taken.contains(&sid_now) {
                        n += 1;
                        sid_now = sid(&m, n);
                    }
                    if sid_now != t.sid && first.is_some() && !unwritten {
                        // What that line had replaced still names it.
                        set_mapping(engine, ns, &t.sid, t.mid, OVER)?;
                    } else if sid_now != t.sid {
                        unmap(engine, ns, &t.sid)?;
                    }
                    let q = "UPDATE team_again SET made = ?2 WHERE memory_id = ?1";
                    engine.conn().execute(q, params![m.id, sid_now])?;
                    if !entries.contains_key(&sid_now) {
                        let first = first.or_else(|| chosen(entries, &m));
                        entries.insert(
                            sid_now.clone(),
                            Entry {
                                cues: shared_cues(engine, m.id)?,
                                paths: crate::paths::of(engine.conn(), m.id)?,
                                nth: first.as_ref().map(|f| Entry::next(entries, f)),
                                again: first,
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
                    if first.is_some() && own(engine.conn(), t.mid)? && !met(engine.conn(), t.mid)? {
                        // It was, once, and an undo shares it again.
                        let mut sid = t.sid.clone();
                        if entry_stage.is_none() {
                            unmap(engine, ns, &sid)?;
                            sid = no_line(t.mid);
                        }
                        set_mapping(engine, ns, &sid, t.mid, PRIVATE)?;
                        let q = "INSERT OR IGNORE INTO team_taken (memory_id) VALUES (?1)";
                        engine.conn().execute(q, [t.mid])?;
                    } else {
                        unmap(engine, ns, &t.sid)?;
                        if first.is_some() {
                            let q = "INSERT OR IGNORE INTO team_due (memory_id) VALUES (?1)";
                            engine.conn().execute(q, [t.mid])?;
                        }
                    }
                }
                Some(by) => {
                    if entry_stage != Some(0) {
                        continue;
                    }
                    let Some((lns, l)) = live_end(engine, by)? else { continue };
                    if its && taken_from_front(engine, ns, &t.sid, l.id, entries)? {
                        continue;
                    }
                    let tidied = m.tags.iter().any(|t| t == crate::tidy::TAG);
                    if lns != ns && tidied {
                        // Merged into a personal memory by tidy: that stays personal.
                        continue;
                    }
                    // Replaced here, it no longer holds, whatever the new one
                    // is. A teammate's stays theirs to take back.
                    // So does a line that says what a private note of theirs did.
                    let target = match by_mid.get(&l.id) {
                        Some(_) if renamed.contains(&l.id) => {
                            again = true;
                            continue;
                        }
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
                        None if its => {
                            Entry::delete(entries, &t.sid);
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
                        e.end(target);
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

/// Whether line `sid`, which holds for the team, stands here only behind the user's own `by`
/// that the team took back: it had been replaced by that, and is back since. Then `by` goes
/// behind it (`ends`), and nobody has replaced it anew.
fn taken_from_front(
    engine: &Engine,
    ns: &str,
    sid: &str,
    by: i64,
    entries: &BTreeMap<String, Entry>,
) -> Result<bool> {
    let Some(first) = entries.get(sid).and_then(|e| e.again.as_ref()) else { return Ok(false) };
    if !engine.conn().prepare_cached("SELECT 1 FROM team_kept WHERE memory_id = ?1")?.exists([by])? {
        return Ok(false);
    }
    let its = "SELECT 1 FROM team_memories WHERE namespace = ?1 AND sid = ?2 AND memory_id = ?3";
    let mut its = engine.conn().prepare_cached(its)?;
    for s in entries.values().filter(|e| e.first() == first).flat_map(Entry::by) {
        if its.exists(params![ns, s, by])? {
            return Ok(true);
        }
    }
    Ok(false)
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
    ended_since(engine, ns, entries, &known)?;
    // New memories, oldest first, so a key ends on its latest value.
    for e in entries.values().filter(|e| !e.deleted && !known.contains_key(&e.id)) {
        if !e.live() && e.again.is_none() {
            continue;
        }
        // Each whole or not at all, and no lock over all of them: they are embedded.
        let names = if e.live() { vec![ns.to_string()] } else { vec![] };
        engine.write(&names, |g| read_in(g, ns, e, entries, &known, report))?;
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
    Ok(())
}

/// A teammate's memory that is here, whose latest line was deleted before this store read it:
/// that is noted, so that an undo here does not go by the line before (`undone_by`).
fn ended_since(
    engine: &Engine,
    ns: &str,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, Mapped>,
) -> Result<()> {
    let new = |e: &&Entry| e.deleted && e.again.is_some() && !known.contains_key(&e.id);
    let mut last: HashMap<&String, &Entry> = HashMap::new();
    for e in entries.values().filter(new) {
        let l = last.entry(e.first()).or_insert(e);
        if e.nth() > l.nth() {
            *l = e;
        }
    }
    if last.is_empty() {
        return Ok(());
    }
    let mut here: HashMap<&String, (u32, i64)> = HashMap::new();
    for e in entries.values().filter(|e| last.contains_key(e.first())) {
        if let Some(t) = known.get(&e.id) {
            let h = here.entry(e.first()).or_insert((e.nth(), t.mid));
            *h = (*h).max((e.nth(), t.mid));
        }
    }
    for (first, e) in last {
        if let Some((nth, mid)) = here.get(first)
            && e.nth() > *nth
            && row(engine, *mid)?.is_some()
            && theirs(engine.conn(), *mid)?
        {
            set_mapping(engine, ns, &e.id, *mid, OVER)?;
        }
    }
    Ok(())
}

/// Whether the user has under `key` a value said after `at`, never shared, that
/// only stands behind a teammate's memory whose last line has been deleted: it
/// holds again when that one goes (`ends`), and wins as it did before it came.
/// `ends_too`: one that only holds for a while counts.
fn uncovered(
    engine: &Engine,
    ns: &str,
    key: &str,
    at: i64,
    ends_too: bool,
    entries: &BTreeMap<String, Entry>,
) -> Result<bool> {
    let q = "SELECT superseded_by FROM memories WHERE namespace = ?1 AND key = ?2 AND created_at > ?3
                 AND superseded_by IS NOT NULL AND (expires_at IS NULL OR ?5) AND id NOT IN
                 (SELECT memory_id FROM team_memories WHERE namespace = ?1 AND state != ?4)";
    let covers: Vec<i64> = (engine.conn().prepare_cached(q)?)
        .query_map(params![ns, key, at, PRIVATE, ends_too], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if covers.is_empty() {
        return Ok(false);
    }
    let all = mapped(engine, ns)?;
    for by in covers {
        let lines: Vec<&Entry> =
            all.iter().filter(|t| t.mid == by).filter_map(|t| entries.get(&t.sid)).collect();
        if theirs(engine.conn(), by)?
            && lines.iter().max_by_key(|e| e.nth()).is_some_and(|e| e.deleted)
            && !lines.iter().any(|e| e.live())
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Line `e`, new here, into this store.
fn read_in(
    engine: &mut Engine,
    ns: &str,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, Mapped>,
    report: &mut Report,
) -> Result<()> {
    if brought_back(engine, ns, e, entries, known)? || !e.live() {
        return Ok(());
    }
    // The line stays as it is written; what comes in here is what can be shown.
    let (text, at) = (crate::visible::text(&e.full_text()).into_owned(), e.at.unwrap_or(0));
    let key = e.key.as_deref().map(shown).filter(|k| !k.is_empty());
    if crate::off_record::strip_closed(&text).trim().is_empty() {
        return Ok(());
    }
    let key = key.map(|k| engine.key_kept(ns, &k));
    let had = e.again.as_ref().and_then(|a| known.get(a)).map(|t| t.mid);
    if let Some(k) = &key {
        // A newer value of your own under the same key wins here. One that
        // ends was beside a line that was here and is brought back now; one that stood
        // behind that line, and holds only as it had gone, does again.
        let newer: bool = engine.conn().query_row(
            "SELECT EXISTS (SELECT 1 FROM memories WHERE namespace = ?1 AND key = ?2
                 AND +superseded_by IS NULL AND created_at > ?3 AND (expires_at IS NULL OR ?5) AND id NOT IN
                 (SELECT memory_id FROM team_memories WHERE namespace = ?1 AND state != ?4
                  UNION SELECT memory_id FROM team_freed WHERE sid = ?6))",
            params![ns, k, at, PRIVATE, had.is_none(), e.again],
            |r| r.get(0),
        )?;
        if newer || uncovered(engine, ns, k, at, had.is_none(), entries)? {
            report.shadowed += 1;
            return Ok(());
        }
    }
    // Of the user's under that key, what ends and was said later stays beside it.
    let beside: Vec<i64> = engine
        .conn()
        .prepare_cached(
            "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND id > ?3
                 AND +superseded_by IS NULL AND expires_at IS NOT NULL",
        )?
        .query_map(params![ns, key, had], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    // An edit of a line that is here, by a full stop or so: the same-text rule
    // would take it for that note again, and the edit would not arrive.
    let mut edited = None;
    for t in
        entries.values().filter(|x| x.superseded_by.as_ref() == Some(&e.id)).filter_map(|x| known.get(&x.id))
    {
        let q = "SELECT text FROM memories WHERE id = ?1 AND namespace = ?2 AND superseded_by IS NULL";
        let had: Option<String> = engine.conn().query_row(q, params![t.mid, ns], |r| r.get(0)).optional()?;
        if had.is_some_and(|h| h != text && crate::tidy::same(&h, &text)) {
            edited = Some(t.mid);
        }
    }
    let saved = engine.remember_until(ns, &text, key.as_deref(), &e.tags, edited, &Default::default());
    let Some(o) = crate::never::or_none(saved)? else {
        report.never += 1;
        return Ok(());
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
            if let Some(first) = &e.again {
                let q = "INSERT OR IGNORE INTO team_again (memory_id, first) VALUES (?1, ?2)";
                engine.conn().execute(q, params![d, first])?;
            }
        }
        None => {
            engine.set_created_at(ns, o.id, at)?;
            if let Some(first) = &e.again {
                its_lines(engine, ns, o.id, first, entries, known)?;
            }
            set_mapping(engine, ns, &e.id, o.id, SYNCED)?;
            wrote(engine, o.id, false)?;
            report.imported += 1;
            for b in beside {
                engine.beside(b, o.id)?;
            }
            if let Some(first) = &e.again {
                let c = engine.conn();
                let q = "INSERT OR IGNORE INTO team_again (memory_id, first) VALUES (?1, ?2)";
                c.execute(q, params![o.id, first])?;
            }
        }
    }
    Ok(())
}

/// Memory `mid` had these lines before: what they replaced names them. They are noted
/// before the one that it has now, so that the last is the newest.
fn its_lines(
    engine: &Engine,
    ns: &str,
    mid: i64,
    first: &String,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, Mapped>,
) -> Result<()> {
    let new = |x: &&Entry| x.stage() == 1 && x.first() == first && !known.contains_key(&x.id);
    let mut its: Vec<&Entry> = entries.values().filter(new).collect();
    its.sort_by_key(|x| x.nth());
    for x in its {
        set_mapping(engine, ns, &x.id, mid, OVER)?;
    }
    Ok(())
}

/// Whether line `e`, new here, brings back a memory that is here: replaced,
/// taken back by the team, or taken back by its writer. The first two are that
/// line's again, and hold once what replaced them is gone (`ends`). The last
/// stays taken back, so the line goes. One that was replaced in turn is noted. A row that is live is found by its words.
fn brought_back(
    engine: &mut Engine,
    ns: &str,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, Mapped>,
) -> Result<bool> {
    let Some(first) = e.again.as_ref() else { return Ok(false) };
    let of = |s: &String| s == first || entries.get(s).is_some_and(|x| x.again.as_ref() == Some(first));
    // Deleted here once and read anew since: the newer one.
    let mut same: Vec<&Mapped> = known.values().filter(|t| of(&t.sid)).collect();
    same.sort_by_key(|t| std::cmp::Reverse(t.mid));
    for t in same {
        let there = row(engine, t.mid)?;
        let mine = own(engine.conn(), t.mid)?;
        let kept = "SELECT 1 FROM team_kept WHERE memory_id = ?1";
        let kept = known.values().any(|o| o.mid == t.mid && o.state != PRIVATE)
            || engine.conn().prepare_cached(kept)?.exists([t.mid])?;
        let state = match there {
            Some((mns, ..)) if mns != ns => continue,
            None if gone_here(engine.conn(), t.mid)? => OVER,
            // Forgotten here: the line is too.
            None if mine || t.state == SYNCED => SYNCED,
            Some(_) if mine && !kept => PRIVATE,
            Some((_, m, Some(by))) if e.live() => {
                // It went there as the file said so, which it no longer does.
                if theirs(engine.conn(), by)? && !m.tags.iter().any(|t| t == crate::tidy::TAG) {
                    engine.release(t.mid)?;
                }
                SYNCED
            }
            Some(_) if mine || !e.live() => SYNCED,
            _ => continue,
        };
        if e.live() {
            // It holds by a line of its own, also if what it stood behind is back too.
            engine.conn().execute("DELETE FROM team_freed WHERE memory_id = ?1", [t.mid])?;
        }
        if engine.conn().execute("DELETE FROM team_kept WHERE memory_id = ?1", [t.mid])? > 0
            && state == SYNCED
        {
            // The line that was taken back stays as it is: it is not its writer who did it.
            engine.conn().execute(
                "UPDATE team_memories SET state = ?2 WHERE memory_id = ?1 AND state = ?3",
                [t.mid, OVER, PRIVATE],
            )?;
        }
        let q = "INSERT INTO team_again (memory_id, first) VALUES (?1, ?2)
                 ON CONFLICT (memory_id) DO UPDATE SET line = NULL";
        engine.conn().execute(q, params![t.mid, first])?;
        its_lines(engine, ns, t.mid, first, entries, known)?;
        set_mapping(engine, ns, &e.id, t.mid, state)?;
        return Ok(true);
    }
    Ok(false)
}

/// Where line `e` leads: the lines, live or deleted, at the end of what replaced it,
/// also of what replaced the lines that brought it, or one on the way, back since.
fn leads_to<'a>(e: &'a Entry, entries: &'a BTreeMap<String, Entry>) -> Vec<&'a Entry> {
    let (mut seen, mut look, mut end) = (HashSet::new(), vec![e], Vec::new());
    while let Some(e) = look.pop() {
        let first = e.again.as_ref().unwrap_or(&e.id);
        if !seen.insert(first) {
            continue;
        }
        let same = entries.values().filter(|x| x.again.as_ref() == Some(first) || x.id == *first);
        let same: Vec<&Entry> = same.collect();
        if let Some(live) = same.iter().find(|x| x.live()) {
            end.push(*live);
            continue;
        }
        let next = same.iter().filter(|x| !x.deleted).flat_map(|x| x.by());
        let next: Vec<&Entry> = next.filter_map(|s| entries.get(s)).collect();
        if next.is_empty() {
            end.extend(same);
        }
        look.extend(next);
    }
    end
}

/// The live memory that line `e` of the file was replaced by, if it is here.
fn successor(
    engine: &Engine,
    ns: &str,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, i64>,
) -> Result<Option<i64>> {
    if e.deleted {
        return Ok(None);
    }
    for n in leads_to(e, entries).into_iter().filter(|n| n.live()) {
        if let Some(mid) = known.get(&n.id) {
            return Ok(live_end(engine, *mid)?.filter(|(n, _)| n == ns).map(|(_, m)| m.id));
        }
    }
    Ok(None)
}

/// What replaced line `e` of memory `mid` stands behind that here: it is turned round.
fn turned(
    engine: &mut Engine,
    mid: i64,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    known: &HashMap<String, i64>,
) -> Result<bool> {
    let front = leads_to(e, entries).into_iter().filter(|n| n.live() && n.first() != e.first());
    let front = front.filter_map(|n| known.get(&n.id)).find(|m| **m != mid);
    Ok(front.map(|m| engine.swap(*m, mid)).transpose()?.is_some())
}

/// Whether line `e` of memory `mid` was replaced by one that the user undid, or, of
/// two of their own, deleted: then nobody else took `e` back.
fn taken_back_here(
    engine: &Engine,
    mid: i64,
    e: &Entry,
    entries: &BTreeMap<String, Entry>,
    all: &[Mapped],
) -> Result<bool> {
    let Some(by) = e.by().map(|s| entries.get(s)).collect::<Option<Vec<_>>>() else { return Ok(false) };
    let ends: Vec<&Entry> = by.into_iter().flat_map(|by| leads_to(by, entries)).collect();
    let mine = own(engine.conn(), mid)?;
    for n in &ends {
        let Some(t) = all.iter().find(|t| t.sid == n.id) else { return Ok(false) };
        let gone = row(engine, t.mid)?.is_none();
        if !gone || !(mine && own(engine.conn(), t.mid)? || was_undone(engine.conn(), t.mid)?) {
            return Ok(false);
        }
    }
    Ok(!ends.is_empty())
}

/// Memory `id` was deleted by the team. If the team has something again that it had
/// replaced, that holds here too, and `id`, which only its writer deletes, goes behind it.
fn older_again(
    engine: &mut Engine,
    id: i64,
    all: &[Mapped],
    entries: &BTreeMap<String, Entry>,
) -> Result<bool> {
    let behind = crate::behind::of(engine, &[id])?;
    let holds = |m: &Memory| {
        let line = |t: &&Mapped| t.mid == m.id && t.state == SYNCED;
        all.iter().filter(line).any(|t| entries.get(&t.sid).is_some_and(Entry::live))
    };
    let Some(older) = behind.iter().find(|m| holds(m)).map(|m| m.id) else { return Ok(false) };
    engine.swap(older, id)?;
    let q = "INSERT OR REPLACE INTO team_under (memory_id, by) VALUES (?1, ?2)";
    engine.conn().execute(q, [id, older])?;
    Ok(true)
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
            let theirs = theirs(engine.conn(), t.mid)?;
            if theirs
                && !other
                && sup.is_none()
                && !e.deleted
                && taken_back_here(engine, t.mid, e, entries, &all)?
            {
                hold_again(engine.conn(), t.mid, &t.sid)?;
                again = true;
                continue;
            }
            if other || theirs {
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
            if sup.is_none() && older_again(engine, t.mid, &all, entries)? {
                // The team has what it had replaced again: it goes behind that.
                report.removed += 1;
                again = true;
                set_mapping(engine, ns, &t.sid, t.mid, PRIVATE)?;
                continue;
            }
            if sup.is_none() && !e.deleted && taken_back_here(engine, t.mid, e, entries, &all)? {
                hold_again(engine.conn(), t.mid, &t.sid)?;
                again = true;
                continue;
            }
            if sup.is_none() || e.deleted {
                set_mapping(engine, ns, &t.sid, t.mid, PRIVATE)?;
                engine.conn().execute("INSERT OR IGNORE INTO team_kept (memory_id) VALUES (?1)", [t.mid])?;
                again = true;
                if sup.is_none() && !report.kept.contains(&t.mid) {
                    report.kept.push(t.mid);
                }
            }
        }
        // The user's own, which stayed as nothing held in its place: now something does.
        for t in all.iter().filter(|t| t.state == PRIVATE) {
            let kept = "SELECT 1 FROM team_kept JOIN memories ON id = memory_id
                        WHERE memory_id = ?1 AND namespace = ?2 AND superseded_by IS NULL";
            let Some(e) = entries.get(&t.sid).filter(|e| !e.live()) else { continue };
            if !engine.conn().prepare_cached(kept)?.exists(params![t.mid, ns])? {
                continue;
            }
            if older_again(engine, t.mid, &all, entries)? {
                // Not at once: something else held in between.
                engine.conn().execute("DELETE FROM team_kept WHERE memory_id = ?1", [t.mid])?;
                report.removed += 1;
                again = true;
                continue;
            }
            if e.deleted {
                continue;
            }
            let Some(by) = successor(engine, ns, e, entries, &known)? else { continue };
            let gone = if by == t.mid {
                turned(engine, t.mid, e, entries, &known)?
            } else {
                engine.supersede(ns, t.mid, by)?
            };
            if gone {
                engine.conn().execute("DELETE FROM team_kept WHERE memory_id = ?1", [t.mid])?;
                set_mapping(engine, ns, &t.sid, t.mid, SYNCED)?;
                report.removed += 1;
                again = true;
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
                if let Some(e) = entries.get(&t.sid)
                    && turned(engine, t.mid, e, entries, &known)?
                {
                    report.removed += 1;
                    again = true;
                }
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
        bail!(
            "{} is not a project namespace; run this inside the repository to share",
            crate::shell::told(ns)
        );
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
        bail!("only project memories can be shared, not {}", crate::shell::told(ns));
    }
    ensure_schema(engine)?;
    // Check them all before marking any.
    let mut out = Vec::new();
    for &id in ids {
        let Some((mns, m, sup)) = row(engine, id)? else { bail!("no memory #{id}") };
        if mns != ns {
            bail!(
                "#{id} belongs to {}, not this project ({}); personal memories are never shared",
                crate::shell::told(&mns),
                crate::shell::told(ns)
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
        for t in ["team_met", "team_taken", "team_kept", "team_alone", "team_freed", "team_due"] {
            engine.conn().execute(&format!("DELETE FROM {t} WHERE memory_id = ?1"), [id])?;
        }
        let existing: Option<(String, i64)> = engine
            .conn()
            .query_row(
                "SELECT sid, state FROM team_memories WHERE namespace = ?1 AND memory_id = ?2 ORDER BY state",
                params![ns, id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match existing {
            // The file that was to get it is gone, with its repository.
            Some((s, SYNCED)) if adrift(engine, ns, &s)? => set_mapping(engine, ns, &s, id, PENDING)?,
            Some((_, SYNCED | PENDING)) => {}
            Some((s, _)) => {
                // Shared again after being unshared: a fresh line.
                engine.conn().execute("DELETE FROM team_again WHERE memory_id = ?1", [id])?;
                unmap(engine, ns, &s)?;
                set_mapping(engine, ns, &sid(m, 0), id, PENDING)?;
            }
            None => set_mapping(engine, ns, &sid(m, 0), id, PENDING)?,
        }
    }
    Ok(out)
}

/// Line `sid` was only ever to be written to files whose folders are gone: none is left to
/// get it. Forgotten then.
fn adrift(engine: &Engine, ns: &str, sid: &str) -> Result<bool> {
    let q = "SELECT root, fresh FROM team_unwritten WHERE namespace = ?1 AND sid = ?2";
    let roots: Vec<(String, bool)> = (engine.conn().prepare_cached(q)?)
        .query_map([ns, sid], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if roots.is_empty() || roots.iter().any(|(r, fresh)| !fresh || Path::new(r).exists()) {
        return Ok(false);
    }
    engine.conn().execute("DELETE FROM team_unwritten WHERE namespace = ?1 AND sid = ?2", [ns, sid])?;
    Ok(true)
}

/// Remove memories from the team file (teammates' copies go on their next
/// sync) and keep them here as personal to this machine. One that was not
/// shared yet is not shared later either. Those it holds for.
pub fn unshare(engine: &mut Engine, ns: &str, ids: &[i64]) -> Result<Vec<i64>> {
    ensure_schema(engine)?;
    let mut done = Vec::new();
    for &id in ids {
        if row(engine, id)?.is_none_or(|r| r.0 != ns) {
            continue;
        }
        done.push(id);
        // What is not in the file yet does not get there.
        let q = "DELETE FROM team_unwritten WHERE namespace = ?1 AND fresh AND sid IN
                     (SELECT sid FROM team_memories WHERE namespace = ?1 AND memory_id = ?2)";
        engine.conn().execute(q, params![ns, id])?;
        let n = engine.conn().execute(
            "UPDATE team_memories SET state = ?1 WHERE namespace = ?2 AND memory_id = ?3",
            params![PRIVATE, ns, id],
        )?;
        if n == 0 {
            set_mapping(engine, ns, &no_line(id), id, PRIVATE)?;
        }
        // A teammate's too is the user's own from now on.
        let q = "INSERT OR REPLACE INTO team_wrote (memory_id, own) VALUES (?1, 1)";
        engine.conn().execute(q, [id])?;
        for t in ["team_taken", "team_kept", "team_freed", "team_due"] {
            engine.conn().execute(&format!("DELETE FROM {t} WHERE memory_id = ?1"), [id])?;
        }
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
mod hold_tests;
#[cfg(test)]
mod tests;
