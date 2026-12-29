//! What somebody has decided about a note already is not decided again by a
//! model that reads the session later. In the transcript stand the notes the
//! agent saved (`remember`) and the statements the prompt hook picks up;
//! in the database, what became of them:
//!
//! - gone: it was forgotten, so what it said stays out;
//! - replaced by a later one: what was said before that is no news;
//! - still there: once is enough. An answer in a question dialog gets here
//!   this way: the dialog itself is never sent, but the agent that saved the
//!   answer goes on to talk about it.
//!
//! And a note that a person wrote or edited by hand (`hippo-mem ui`, the command
//! line) is changed by the user's words only, not by the assistant's.

use super::{Fact, bare, hash, numbers, without_dates};
use crate::engine::{Engine, source};
use crate::{capture, pause, secrets, session};
use anyhow::Result;
use regex::Regex;
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use std::collections::HashMap;
use std::io::BufRead;
use std::path::Path;
use std::sync::LazyLock;

/// So alike are two notes that say the same (cosine).
const SAME: f32 = 0.8;
/// Without a model: so many of the words of the one are in the other.
const SAME_WORDS: f32 = 0.7;

#[derive(Debug, PartialEq)]
enum Now {
    Gone,
    /// By a note of this time that says this.
    Replaced(i64, String),
    There,
}

/// The notes that were saved while the session ran, and what became of them.
#[derive(Debug, Default)]
pub(super) struct Kept {
    notes: Vec<(String, Now)>,
    /// What the prompt hook saved of the user's words here and is there still
    /// (id, when it was said): the user may take it back later on.
    pub(super) picked: Vec<(i64, i64)>,
}

/// A note of the prompt hook may bear another clock than the transcript.
const APART: i64 = 3600;

impl Kept {
    pub(super) fn of(conn: &Connection, transcript: &Path) -> Result<Kept> {
        let Ok(f) = std::fs::File::open(transcript) else { return Ok(Kept::default()) };
        let (mut asked, mut out): (HashMap<String, String>, Vec<(String, Now)>) = Default::default();
        let mut picked = Vec::new();
        let mut queued = crate::off_record::Queued::default();
        for raw in std::io::BufReader::new(f).split(b'\n') {
            let raw = raw?;
            let line = String::from_utf8_lossy(&raw);
            if !pause::heard(transcript, &line) {
                continue;
            }
            let Ok(mut v) = serde_json::from_str::<Value>(&line) else { continue };
            queued.take(&mut v);
            if ["isMeta", "isCompactSummary"].iter().any(|k| v[*k] == true) {
                continue;
            }
            let content = &v["message"]["content"];
            let items = || content.as_array().into_iter().flatten();
            for it in items().filter(|i| i["type"] == "tool_use") {
                let name = it["name"].as_str().unwrap_or_default();
                if name.contains("hippo")
                    && name.ends_with("remember")
                    && let (Some(id), Some(t)) = (it["id"].as_str(), it["input"]["text"].as_str())
                {
                    asked.insert(id.into(), t.into());
                }
            }
            for it in items().filter(|i| i["type"] == "tool_result") {
                let Some(text) = it["tool_use_id"].as_str().and_then(|i| asked.remove(i)) else { continue };
                if let Some(id) = saved_as(&it["content"]) {
                    out.push((text, now(conn, id)?));
                }
            }
            let result = items().any(|i| i["type"] == "tool_result");
            if v["type"] == "user" && v["isSidechain"] != true && !result {
                // The hook passes over commands, and so nothing of them was saved.
                let said = session::typed_text(content)
                    .filter(|t| !t.starts_with(['/', '!']))
                    .map(|t| secrets::redact(&t).0);
                let facts = said.iter().flat_map(|t| capture::extract(t));
                for x in facts.filter(|x| x.scope != capture::Scope::Nowhere) {
                    let q = "SELECT id FROM memories WHERE text = ?1 ORDER BY id DESC LIMIT 1";
                    let id = conn.prepare_cached(q)?.query_row([&x.text], |r| r.get(0)).optional()?;
                    match id.map_or(Ok(Now::Gone), |i| now(conn, i))? {
                        // The user's words as they were: a sentence that is
                        // understood by itself may stand beside them.
                        Now::There => {
                            let at = v["timestamp"].as_str().and_then(pause::seconds).map_or(0, |t| t as i64);
                            picked.extend(id.filter(|&i| by_hook(conn, i, at)).map(|i| (i, at)));
                        }
                        n => out.push((x.text, n)),
                    }
                }
            }
        }
        Ok(Kept { notes: out, picked })
    }

    /// Whether `f` is not to be stored, as this was decided before.
    pub(super) fn settles(&self, e: &Engine, f: &Fact) -> bool {
        by_hand(e, f)
            || again(e.conn(), f)
            || self.notes.iter().any(|(text, now)| match now {
                Now::Gone => same(e, &f.text, text),
                Now::There => f.replaces.is_none() && same(e, &f.text, text),
                Now::Replaced(at, by) => {
                    f.at < *at && same(e, &f.text, text) && !same_values(&f.text, by, text)
                }
            })
    }
}

/// Whether the prompt hook saved note `id` when this was said, and not long
/// before, in another session.
fn by_hook(conn: &Connection, id: i64, at: i64) -> bool {
    let q = "SELECT 1 FROM memories WHERE id = ?1 AND source = ?2 AND key IS NULL AND created_at >= ?3";
    let row = rusqlite::params![id, source::CAPTURE, at - APART];
    at > 0 && conn.prepare_cached(q).and_then(|mut q| q.exists(row)).unwrap_or(false)
}

/// Whether the user takes something back in `text`: without such words a
/// model's word is not enough to delete what they said.
pub(super) fn takes_back(text: &str) -> bool {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?ix)\b(?: scrap | scratch | strike | forget | ignore | disregard | never\ ?mind | retract | misspoke
            | mistaken | wrong | not\ (?:true|right|so) | mixed?(?:\ \w+)?\ up | mixing | confus\w+ | thinking\ of
            | between\ us | off\ the\ record | to\ yourself | (?:don.?t|do\ not|no\ need\ to|needn.?t|not\ to)\ (?:\w+\ )?(?:save|keep|note|store|remember|record|write)
            | take\ (?:that|it|this)\ back | (?:leave|keep)\ (?:that|it|this)\ out | drop\ (?:that|it|this) | delete
            | (?:what|as)\ i\ (?:just\ )?said | said\ (?:that|it|earlier) )\b",
        )
        .expect("a valid pattern")
    });
    R.is_match(&text.replace('\u{2019}', "'"))
}

/// `saved #12`, `already known as #12`.
fn saved_as(reply: &Value) -> Option<i64> {
    static R: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:saved|already known as) #(\d+)").expect("a pattern"));
    let text = reply.as_str().or_else(|| reply.as_array()?.iter().find_map(|i| i["text"].as_str()))?;
    R.captures(text.trim_start())?[1].parse().ok()
}

fn now(conn: &Connection, id: i64) -> Result<Now> {
    let q = "SELECT n.created_at, n.text FROM memories m LEFT JOIN memories n ON n.id = m.superseded_by WHERE m.id = ?1";
    let row = conn
        .prepare_cached(q)?
        .query_row([id], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?)))
        .optional()?;
    Ok(match row {
        None => Now::Gone,
        Some((Some(at), Some(by))) => Now::Replaced(at, by),
        Some(_) => Now::There,
    })
}

/// It would replace a note that is newer than it, or that a person wrote by
/// hand while only the assistant says so.
fn by_hand(e: &Engine, f: &Fact) -> bool {
    let Some(old) = f.replaces else { return false };
    let of = e.source_of(old).ok().flatten();
    let hand = matches!(of.as_deref(), Some(source::UI | source::CLI));
    // What the hook picked up are the very words the fact is made of.
    let own = matches!(of.as_deref(), Some(source::SESSION | source::CAPTURE));
    let newer = !own && e.stored(old).ok().flatten().is_some_and(|m| f.at > 0 && m.created_at > f.at);
    hand && !f.theirs || newer
}

/// In the same words a reading saved it once, and it was forgotten since or
/// put right by hand; only the user can say it again.
fn again(conn: &Connection, f: &Fact) -> bool {
    let q = "SELECT 1 FROM capture_saved s LEFT JOIN memories m ON m.id = s.memory_id
             LEFT JOIN memories n ON n.id = m.superseded_by
             WHERE s.hash = ?1 AND (m.id IS NULL OR n.source IN ('ui', 'cli'))";
    !f.theirs && conn.prepare_cached(q).and_then(|mut q| q.exists([hash(&f.text)])).unwrap_or(false)
}

/// Whether `text` says what `note` says: as good as the same words, and no
/// number, name or "not" that the note lacks.
pub(super) fn same(e: &Engine, text: &str, note: &str) -> bool {
    if !same_values(text, note, "") {
        return false;
    }
    match e.closeness(text, &[note.to_string()]).first() {
        Some(c) => *c > SAME,
        None => {
            let (a, b) = (words(text), words(note));
            let both = a.iter().filter(|w| b.contains(w)).count();
            both as f32 >= SAME_WORDS * a.len().min(b.len()).max(1) as f32
        }
    }
}

/// Whether every number, name and "not" of `text` is in `note` too. With
/// `before`, what `note` replaced: only by what the two differ in.
fn same_values(text: &str, note: &str, before: &str) -> bool {
    let (t, n) = (without_dates(text), words(note));
    let there = numbers(note);
    let names = t.split_whitespace().skip(1).filter(|w| w.chars().any(char::is_uppercase)).map(bare);
    let all = numbers(&t).iter().all(|x| there.contains(x))
        && names.filter(|w| !w.is_empty()).all(|w| bare(note).contains(&w))
        && denies(text) == denies(note);
    // "uses MySQL" was put right to "uses Postgres": a word of the old one
    // that the new one dropped gives it away.
    all && words(before).iter().filter(|w| !n.contains(w)).all(|w| !words(text).contains(w))
}

fn denies(s: &str) -> bool {
    let s = s.to_lowercase().replace('\u{2019}', "'");
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| matches!(w, "not" | "no" | "never" | "nobody" | "nothing" | "without") || w.ends_with("n't"))
        || s.contains("no longer")
}

pub(super) fn words(s: &str) -> Vec<String> {
    let mut w: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| {
            w.len() > 2 && !matches!(w.as_str(), "the" | "and" | "for" | "are" | "was" | "its" | "with")
        })
        .collect();
    w.sort_unstable();
    w.dedup();
    w
}
