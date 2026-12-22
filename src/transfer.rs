//! Export and import as JSON Lines, including the knowledge-graph file of the
//! reference MCP memory server (`@modelcontextprotocol/server-memory`).

use crate::engine::{Engine, Expiry, NewMemory};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// Every live memory, oldest first so an import replays keys in order.
pub fn export(engine: &mut Engine, only: Option<&str>, out: &mut impl Write) -> Result<usize> {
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
                "source": engine.source_of(m.id)?,
            });
            let cues = engine.cues_of(m.id)?;
            if !cues.is_empty() {
                v["cues"] = json!(cues);
            }
            if let Some(at) = expiry.at {
                v["expires_at"] = json!(at);
            }
            writeln!(out, "{v}")?;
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
}

/// One memory to store: (namespace, text, key, tags, created_at, expires_at, cues).
type Item = (String, String, Option<String>, Vec<String>, Option<i64>, Option<i64>, Vec<String>);

/// Reads hippo's export format, or the reference memory server's
/// `memory.jsonl` (entities with observations, and relations), which go to
/// `into` or else the global scope.
pub fn import(engine: &mut Engine, input: impl BufRead, into: Option<&str>) -> Result<Imported> {
    let mut r = Imported::default();
    let was = std::mem::replace(&mut engine.source, crate::engine::source::IMPORT);
    let out = import_lines(engine, input, into, &mut r);
    engine.source = was;
    out.map(|()| r)
}

fn import_lines(
    engine: &mut Engine,
    input: impl BufRead,
    into: Option<&str>,
    r: &mut Imported,
) -> Result<()> {
    let mut batch: Vec<Item> = Vec::new();
    let mut touched: Vec<String> = Vec::new();
    for (i, line) in input.lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = match serde_json::from_str(&line) {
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
    let news: Vec<NewMemory> = batch
        .iter()
        .map(|(ns, text, key, tags, created, expires, _)| NewMemory {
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
    for o in out {
        if o.duplicate_of.is_some() {
            r.duplicates += 1;
            continue;
        }
        r.saved += 1;
        r.redacted += usize::from(!o.redacted.is_empty());
    }
    batch.clear();
    Ok(())
}

fn items(v: &Value, into: Option<&str>) -> Vec<Item> {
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
                    (graph_ns(), format!("{name}: {}", o.trim()), None, tags.clone(), None, None, vec![])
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
            )]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_export() {
        let mut a = Engine::in_memory(None).unwrap();
        a.remember("shop", "The shop deploys to Fly.io", Some("deploy.target"), &["ops".into()], None)
            .unwrap();
        let id = a.remember("global", "User prefers pnpm over npm", None, &[], None).unwrap().id;
        a.set_cues(&[(id, vec!["JavaScript tooling".into()])]).unwrap();
        let mut buf = Vec::new();
        assert_eq!(export(&mut a, None, &mut buf).unwrap(), 2);

        let mut b = Engine::in_memory(None).unwrap();
        let r = import(&mut b, buf.as_slice(), None).unwrap();
        assert_eq!(r, Imported { saved: 2, duplicates: 0, skipped: 0, redacted: 0 });
        let m = &b.list("shop", 10, None).unwrap()[0];
        assert_eq!((m.key.as_deref(), m.tags.clone()), (Some("deploy.target"), vec!["ops".to_string()]));
        assert_eq!(m.created_at, a.list("shop", 10, None).unwrap()[0].created_at);
        let pnpm = b.list("global", 10, None).unwrap()[0].id;
        assert_eq!(b.cues_of(pnpm).unwrap(), ["JavaScript tooling"]);
        // Importing again adds nothing.
        assert_eq!(import(&mut b, buf.as_slice(), None).unwrap().duplicates, 2);
    }

    #[test]
    fn reads_the_reference_memory_server_graph() {
        let graph = r#"{"type":"entity","name":"John_Smith","entityType":"person","observations":["Speaks fluent Spanish","Graduated in 2019"]}
{"type":"relation","from":"John_Smith","to":"Anthropic","relationType":"works_at"}
{"type":"something_else"}"#;
        let mut e = Engine::in_memory(None).unwrap();
        let r = import(&mut e, graph.as_bytes(), None).unwrap();
        assert_eq!(r, Imported { saved: 3, duplicates: 0, skipped: 1, redacted: 0 });
        let texts: Vec<String> = e.list("global", 10, None).unwrap().into_iter().map(|m| m.text).collect();
        assert!(texts.contains(&"John_Smith: Speaks fluent Spanish".to_string()));
        assert!(texts.contains(&"John_Smith works at Anthropic".to_string()));
        assert_eq!(e.recall(&["global"], "what languages does John speak", 3).unwrap().len(), 1);
    }
}
