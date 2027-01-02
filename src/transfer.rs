//! Export and import as JSON Lines, including the knowledge-graph file of the
//! reference MCP memory server (`@modelcontextprotocol/server-memory`).

use crate::engine::{Engine, Expiry, NewMemory};
use crate::off_record;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// Every live memory, oldest first so an import replays keys in order. With
/// `sources`, also where each came from (`origin`), which no import takes.
pub fn export(engine: &mut Engine, only: Option<&str>, sources: bool, out: &mut impl Write) -> Result<usize> {
    let mut n = 0;
    let namespaces: Vec<String> = match only {
        Some(ns) => vec![ns.to_string()],
        None => engine.stats()?.into_iter().map(|(ns, _, _)| ns).collect(),
    };
    for ns in namespaces {
        let mut mems = engine.list(&ns, usize::MAX, None)?;
        mems.reverse();
        for m in mems {
            // A session's memories end with it: not backed up.
            let expiry = engine.expiry_of(m.id)?;
            if expiry.session.is_some() {
                continue;
            }
            // An older hippo may have stored a secret: none goes in the file.
            let c = crate::secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
            let mut v = json!({
                "namespace": ns, "text": c.text, "key": c.key, "tags": c.tags, "created_at": m.created_at,
                "source": engine.source_there(m.id)?.or(engine.source_of(m.id)?),
            });
            let cues = engine.cues_of(m.id)?;
            if !cues.is_empty() {
                v["cues"] = json!(cues);
            }
            let globs = crate::paths::of(engine.conn(), m.id)?;
            if !globs.is_empty() {
                v["paths"] = json!(globs);
            }
            if let Some(g) = crate::guard::of(engine.conn(), m.id)? {
                v["avoid"] = json!(g);
            }
            if let Some(at) = expiry.at {
                v["expires_at"] = json!(at);
            }
            if let Some(o) = crate::origin::exported(engine.conn(), m.id).filter(|_| sources) {
                v["said"] = o;
            }
            // An older hippo stored what this one would not (`visible`). The
            // project's name stays: it is where the memory is found again.
            if let Some(o) = v.as_object_mut() {
                o.iter_mut().filter(|f| f.0 != "namespace").for_each(|f| _ = crate::visible::value(f.1));
            }
            writeln!(out, "{}", crate::visible::escaped(&v.to_string()))?;
            n += 1;
        }
    }
    Ok(n)
}

#[derive(Debug, Default, PartialEq)]
pub struct Imported {
    pub saved: usize,
    pub duplicates: usize,
    pub skipped: usize,
    /// Saved with a secret value masked.
    pub redacted: usize,
    /// Saved with a key or a tag cut, which was too long (`limits`).
    pub cut: usize,
    /// Left out: the store has a later value under the same key.
    pub older: usize,
    /// Left out: they name something on the never-save list.
    pub never: usize,
    /// Left out: replaced here since.
    pub replaced: Vec<(String, crate::outdated::Old)>,
}

/// One memory to store: (namespace, text, key, tags, created_at, expires_at, cues,
/// avoid (see `guard`), paths, source).
pub type Item = (
    String,
    String,
    Option<String>,
    Vec<String>,
    Option<i64>,
    Option<i64>,
    Vec<String>,
    Option<String>,
    Vec<String>,
    Option<String>,
);

/// Reads hippo's export format, or the reference memory server's
/// `memory.jsonl` (entities with observations, and relations), which go to
/// `into` or else the global scope. With `again` also what was replaced here since.
pub fn import(engine: &mut Engine, input: impl BufRead, into: Option<&str>, again: bool) -> Result<Imported> {
    let mut r = Imported::default();
    let was = std::mem::replace(&mut engine.source, crate::engine::source::IMPORT);
    let out = import_lines(engine, input, into, again, &mut r);
    engine.source = was;
    out.map(|()| r)
}

fn import_lines(
    engine: &mut Engine,
    input: impl BufRead,
    into: Option<&str>,
    again: bool,
    r: &mut Imported,
) -> Result<()> {
    let mut old = crate::outdated::Outdated::default();
    let mut batch: Vec<Item> = Vec::new();
    let mut touched: Vec<String> = Vec::new();
    for (i, line) in input.lines().enumerate() {
        let line = line.with_context(|| format!("line {}: {}", i + 1, crate::import::NOT_TEXT))?;
        let line = line.trim_start_matches('\u{feff}');
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                // What came before the bad line is saved, as line by line.
                save(engine, &mut batch, r)?;
                return Err(e).with_context(|| format!("line {}: not JSON", i + 1));
            }
        };
        let items = items(&v, into);
        if items.is_empty() {
            r.skipped += 1;
        }
        for it in items {
            // Already expired: nothing to keep.
            if it.5.is_some_and(|t| t <= engine.clock()) {
                r.skipped += 1;
                continue;
            }
            // Under a key `save` asks, also with `again`.
            if !again
                && !older(engine, &it.0, it.2.as_deref(), &it.1, it.4)?
                && let Some(o) = old.find(engine.conn(), &it.0, &it.1, it.2.as_deref(), it.4)?
            {
                let key = it.2.as_ref().map_or(String::new(), |k| format!("[{k}] "));
                r.replaced
                    .push((crate::secrets::redact(&format!("{key}{}", crate::mcp::brief_text(&it.1))).0, o));
                continue;
            }
            if !touched.contains(&it.0) {
                touched.push(it.0.clone());
            }
            batch.push(it);
        }
        if batch.len() >= BATCH {
            save(engine, &mut batch, r)?;
        }
    }
    save(engine, &mut batch, r)?;
    // The next process loads the index instead of catching up with all of this.
    for ns in &touched {
        engine.save_snapshot(ns)?;
    }
    Ok(())
}

/// Memories saved together (see `Engine::remember_many`).
const BATCH: usize = 512;

fn save(engine: &mut Engine, batch: &mut Vec<Item>, r: &mut Imported) -> Result<()> {
    // Restoring a backup must not put yesterday's value of a key in the place
    // of today's.
    let mut fresh = Vec::with_capacity(batch.len());
    for it in batch.drain(..) {
        if older(engine, &it.0, it.2.as_deref(), &it.1, it.4)? {
            r.older += 1;
        } else {
            fresh.push(it);
        }
    }
    *batch = fresh;
    let news: Vec<NewMemory> = batch
        .iter()
        .map(|(ns, text, key, tags, created, expires, ..)| NewMemory {
            ns,
            text,
            key: key.as_deref(),
            tags,
            replaces: None,
            created_at: *created,
            expiry: Expiry { at: *expires, session: None },
        })
        .collect();
    let out = engine.remember_many(&news)?;
    let cues: Vec<(i64, Vec<String>)> =
        out.iter().zip(&*batch).map(|(o, it)| (o.id, o.cues(it.6.clone()))).collect();
    engine.set_cues(&cues)?;
    for (o, it) in out.iter().zip(&*batch) {
        if !o.refused {
            crate::guard::restore(engine, o.id, it.7.as_deref())?;
            crate::paths::add(engine, o.id, &it.8)?;
        }
        if !o.refused && o.duplicate_of.is_none() {
            keep_source(engine, o.id, it.9.as_deref())?;
        }
    }
    for o in out {
        if o.refused {
            r.never += 1;
            continue;
        }
        if o.duplicate_of.is_some() {
            r.duplicates += 1;
            continue;
        }
        r.saved += 1;
        r.redacted += usize::from(!o.redacted.is_empty());
        r.cut += usize::from(o.cut);
    }
    batch.clear();
    Ok(())
}

/// Note where imported memory `id` came from in the store that it is from, as
/// its export says. What that says of an import it did not know either.
pub fn keep_source(engine: &Engine, id: i64, from: Option<&str>) -> Result<()> {
    let Some(from) = from.filter(|f| *f != crate::engine::source::IMPORT) else { return Ok(()) };
    let from: String = from.chars().filter(char::is_ascii_lowercase).take(20).collect();
    engine
        .conn()
        .prepare_cached("UPDATE memories SET source_there = ?1 WHERE id = ?2")?
        .execute(rusqlite::params![from, id])?;
    Ok(())
}

/// Said of each that `older` leaves out.
pub const OLDER: &str = "a later value is stored under the same key";

/// Whether the store has a later value than this one, of `at`, under its key.
pub fn older(engine: &Engine, ns: &str, key: Option<&str>, text: &str, at: Option<i64>) -> Result<bool> {
    let (Some(key), Some(at)) = (key, at) else { return Ok(false) };
    later(engine, ns, key, text, at)
}

/// Whether another text is stored under `key` that was saved after `at`.
/// (`+superseded_by`: without the plus SQLite takes the index on that, and reads
/// every live memory of the namespace. So in each query by key.)
fn later(engine: &Engine, ns: &str, key: &str, text: &str, at: i64) -> Result<bool> {
    let key = engine.key_kept(ns, key);
    let q =
        "SELECT EXISTS (SELECT 1 FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL
             AND created_at > ?3 AND text != ?4)";
    Ok(engine.conn().query_row(q, rusqlite::params![ns, key, at, text], |r| r.get(0))?)
}

pub fn items(v: &Value, into: Option<&str>) -> Vec<Item> {
    let mut all = raw_items(v, into);
    // What is marked private is not imported; a line of nothing else is skipped.
    for it in &mut all {
        off_record::scrub_closed(&mut it.1);
    }
    all.retain(|it| !it.1.is_empty());
    all
}

fn raw_items(v: &Value, into: Option<&str>) -> Vec<Item> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
    let graph_ns = || into.unwrap_or(crate::mcp::GLOBAL).to_string();
    match s("type") {
        Some("entity") => {
            let Some(name) = s("name") else { return vec![] };
            let tags: Vec<String> = s("entityType").map(|t| vec![t.to_lowercase()]).unwrap_or_default();
            v.get("observations")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|o| !o.trim().is_empty())
                .map(|o| {
                    (
                        graph_ns(),
                        format!("{name}: {}", o.trim()),
                        None,
                        tags.clone(),
                        None,
                        None,
                        vec![],
                        None,
                        vec![],
                        None,
                    )
                })
                .collect()
        }
        Some("relation") => match (s("from"), s("relationType"), s("to")) {
            (Some(f), Some(rel), Some(t)) => {
                vec![(
                    graph_ns(),
                    format!("{f} {} {t}", rel.replace('_', " ")),
                    None,
                    vec![],
                    None,
                    None,
                    vec![],
                    None,
                    vec![],
                    None,
                )]
            }
            _ => vec![],
        },
        Some(_) => vec![],
        None => {
            let Some(text) = s("text") else { return vec![] };
            let ns = into.or(s("namespace")).unwrap_or("default").to_string();
            let list = |k: &str| -> Vec<String> {
                v.get(k)
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default()
            };
            let created = v.get("created_at").and_then(Value::as_i64);
            let expires = v.get("expires_at").and_then(Value::as_i64);
            vec![(
                ns,
                text.to_string(),
                s("key").map(str::to_string),
                list("tags"),
                created,
                expires,
                list("cues"),
                s("avoid").map(str::to_string),
                crate::paths::read(v.get("paths")),
                s("source").map(str::to_string),
            )]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_that_is_too_long_is_cut_and_told_and_an_old_store_reads_its_own_export() {
        let mut a = Engine::in_memory(None).unwrap();
        let id = a.remember("shop", "The widget is glued", None, &[], None).unwrap().id;
        let (key, tag) = ("k".repeat(5000), "t".repeat(5000));
        let q = "UPDATE memories SET key = ?1, tags = ?2 WHERE id = ?3";
        a.conn().execute(q, rusqlite::params![key, tag, id]).unwrap();
        a.indexes_clear();
        let mut out = Vec::new();
        export(&mut a, None, true, &mut out).unwrap();
        assert!(String::from_utf8_lossy(&out).contains(&key), "whole in the export");
        let mut b = Engine::in_memory(None).unwrap();
        for want in [(1, 0, 1), (0, 1, 0)] {
            let r = import(&mut b, &out[..], None, false).unwrap();
            assert_eq!((r.saved, r.duplicates, r.cut), want);
        }
        let m = b.list("shop", 9, None).unwrap().remove(0);
        assert_eq!(m.key.unwrap().chars().count(), crate::limits::KEY);
        assert_eq!(m.tags[0].chars().count(), crate::limits::TAG);
        let r = import(&mut a, &out[..], None, false).unwrap();
        assert_eq!((r.saved, r.duplicates), (0, 1), "it is there, under its long key");
    }

    #[test]
    fn an_old_backup_does_not_undo_a_later_value() {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("global", "User lives in Berlin", Some("user.city"), &[], None).unwrap();
        let backup = r#"{"namespace":"global","text":"User lives in London","key":"user.city","created_at":1700000000}
{"namespace":"global","text":"User was born in Leeds","key":"user.birthplace","created_at":1700000000}"#;
        let r = import(&mut e, backup.as_bytes(), None, false).unwrap();
        assert_eq!((r.saved, r.older), (1, 1));
        let texts: Vec<String> = e.list("global", 9, None).unwrap().into_iter().map(|m| m.text).collect();
        assert_eq!(texts, ["User was born in Leeds", "User lives in Berlin"]);
        // A value saved after the stored one replaces it, as ever.
        let newer =
            r#"{"namespace":"global","text":"User lives in Rome","key":"user.city","created_at":4000000000}"#;
        assert_eq!(import(&mut e, newer.as_bytes(), None, false).unwrap().saved, 1);
        assert_eq!(e.list("global", 9, Some("user.city")).unwrap()[0].text, "User lives in Rome");
    }

    #[test]
    fn round_trips_through_export() {
        let mut a = Engine::in_memory(None).unwrap();
        a.remember("shop", "The shop deploys to Fly.io", Some("deploy.target"), &["ops".into()], None)
            .unwrap();
        let id = a.remember("global", "User prefers pnpm over npm", None, &[], None).unwrap().id;
        crate::guard::restore(&a, id, Some("npm install")).unwrap();
        a.set_cues(&[(id, vec!["JavaScript tooling".into()])]).unwrap();
        let mut buf = Vec::new();
        assert_eq!(export(&mut a, None, false, &mut buf).unwrap(), 2);

        let mut b = Engine::in_memory(None).unwrap();
        let r = import(&mut b, buf.as_slice(), None, false).unwrap();
        assert_eq!(r, Imported { saved: 2, ..Default::default() });
        let m = &b.list("shop", 10, None).unwrap()[0];
        assert_eq!((m.key.as_deref(), m.tags.clone()), (Some("deploy.target"), vec!["ops".to_string()]));
        assert_eq!(m.created_at, a.list("shop", 10, None).unwrap()[0].created_at);
        let pnpm = b.list("global", 10, None).unwrap()[0].id;
        assert_eq!(b.cues_of(pnpm).unwrap(), ["JavaScript tooling"]);
        assert_eq!(crate::guard::of(b.conn(), pnpm).unwrap().as_deref(), Some("npm install"));
        // Importing again adds nothing.
        assert_eq!(import(&mut b, buf.as_slice(), None, false).unwrap().duplicates, 2);
    }

    #[test]
    fn reads_the_reference_memory_server_graph() {
        let graph = r#"{"type":"entity","name":"John_Smith","entityType":"person","observations":["Speaks fluent Spanish","Graduated in 2019"]}
{"type":"relation","from":"John_Smith","to":"Anthropic","relationType":"works_at"}
{"type":"something_else"}"#;
        let mut e = Engine::in_memory(None).unwrap();
        let r = import(&mut e, graph.as_bytes(), None, false).unwrap();
        assert_eq!(r, Imported { saved: 3, skipped: 1, ..Default::default() });
        let texts: Vec<String> = e.list("global", 10, None).unwrap().into_iter().map(|m| m.text).collect();
        assert!(texts.contains(&"John_Smith: Speaks fluent Spanish".to_string()));
        assert!(texts.contains(&"John_Smith works at Anthropic".to_string()));
        assert_eq!(e.recall(&["global"], "what languages does John speak", 3).unwrap().len(), 1);
    }
}
