//! `--json` on the command line: one object per run, on one line, with
//! `"version": 1`. Fields may be added within a version; one that changes its
//! meaning or goes away makes the next version. See docs/cli.md.

use crate::engine::{Engine, Memory, RememberOutcome};
use crate::history::Store;
use crate::{day, mcp, secrets};
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::HashMap;

pub const VERSION: u32 = 1;

/// Print the result of `command`, an object, under the version.
pub fn print(command: &str, body: Value) {
    let mut body = under(command, body);
    crate::visible::value(&mut body);
    println!("{body}");
}

/// `body` with the version and the command's name.
pub fn under(command: &str, mut body: Value) -> Value {
    body["version"] = json!(VERSION);
    body["command"] = json!(command);
    body
}

/// A memory: secrets masked, as everywhere it is shown.
pub fn memory(e: &Engine, m: &Memory, notes: &HashMap<i64, String>) -> Result<Value> {
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
    let q = "SELECT namespace FROM memories WHERE id = ?1";
    let project: Option<String> = e.conn().query_row(q, [m.id], |r| r.get(0)).ok();
    Ok(json!({
        "id": m.id,
        "project": project,
        "key": c.key,
        "tags": c.tags,
        "text": c.text,
        "saved_at": m.created_at,
        "saved": day::date(m.created_at),
        "source": e.source_of(m.id)?,
        "expires_at": e.expiry_of(m.id)?.at,
        "paths": crate::paths::of(e.conn(), m.id)?,
        "note": notes.get(&m.id),
    }))
}

pub fn memories(e: &Engine, all: &[Memory], notes: &HashMap<i64, String>) -> Result<Vec<Value>> {
    all.iter().map(|m| memory(e, m, notes)).collect()
}

/// `history`: each line with its values, oldest first.
pub fn history(e: &Engine, store: &Store, ids: &[i64]) -> Result<Value> {
    let now = e.clock();
    let lines: Vec<Value> = store
        .lines(ids)
        .iter()
        .map(|line| {
            let values: Result<Vec<Value>> = line
                .iter()
                .map(|r| {
                    let mut v = memory(e, &r.memory, &HashMap::new())?;
                    let was = store.replaced(r);
                    v["how"] = json!(crate::history::how(r.source.as_deref()));
                    v["status"] = json!(crate::history::status(store, r, now));
                    v["replaced_by"] = json!(was.map(|w| w.by));
                    v["replaced_at"] = json!(was.and_then(|w| w.at));
                    Ok(v)
                })
                .collect();
            Ok(json!({ "project": line.last().map(|r| &r.ns), "values": values? }))
        })
        .collect::<Result<_>>()?;
    Ok(json!({ "lines": lines }))
}

/// `remember`: what was saved, and what it did.
pub fn remembered(
    conn: &rusqlite::Connection,
    o: &RememberOutcome,
    expires_at: Option<i64>,
    said: &str,
) -> Value {
    let only = crate::paths::labels(conn, &o.similar.iter().map(|x| x.0).collect::<Vec<_>>());
    let similar: Vec<Value> = o
        .similar
        .iter()
        .map(|(id, t, s)| {
            let mut v = json!({"id": id, "score": s, "text": secrets::redact(&mcp::brief_text(t)).0});
            if only.contains_key(id) {
                v["paths"] = json!(crate::paths::of(conn, *id).unwrap_or_default());
            }
            v
        })
        .collect();
    json!({
        "saved": o.duplicate_of.is_none(),
        "id": o.id,
        "duplicate_of": o.duplicate_of,
        "replaced": o.superseded,
        "redacted": o.redacted,
        "expires_at": expires_at,
        "similar": similar,
        "message": said.trim(),
    })
}
