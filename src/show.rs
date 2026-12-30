//! `hippo-mem show <id>`: one memory and everything the store knows about it.
//! The session and the words come from what was noted at the save (`origin`);
//! for a memory from before that, the session from what `capture` read or from
//! `last`, and either may be unknown.

use crate::engine::Engine;
use crate::history::{self, Store};
use crate::{day, guard, inject, origin, secrets};
use anyhow::{Result, bail};
use rusqlite::{Connection, params};
use serde_json::{Value, json};

/// Rows of an optional table; none where hippo has not made it yet.
fn rows<T>(
    conn: &Connection,
    sql: &str,
    id: i64,
    row: impl Fn(&rusqlite::Row) -> rusqlite::Result<T>,
) -> Vec<T> {
    let Ok(mut q) = conn.prepare(sql) else { return vec![] };
    q.query_map(params![id], |r| row(r)).map(|r| r.filter_map(Result::ok).collect()).unwrap_or_default()
}

/// The session that saved it, and how hippo knows.
fn session(conn: &Connection, id: i64, scoped: &Option<String>) -> Option<(String, &'static str)> {
    let text = |sql| rows(conn, sql, id, |r| r.get::<_, String>(0)).into_iter().next();
    if let Some(s) = scoped {
        return Some((s.clone(), "it holds for that session only"));
    }
    let read =
        "SELECT r.session FROM capture_saved s JOIN capture_runs r ON r.id = s.run WHERE s.memory_id = ?1";
    if let Some(s) = text(read) {
        return Some((s, "capture read it there"));
    }
    // A server whose agent has no hooks writes a name of its own.
    let wrote = "SELECT r.session FROM receipt_items i JOIN receipts r ON r.seq = i.seq
                 WHERE i.id = ?1 AND i.why = 'wrote' AND r.session != '' AND r.session NOT GLOB 'mcp-*'
                 ORDER BY r.at";
    if let Some(s) = text(wrote) {
        return Some((s, "the agent saved it there"));
    }
    origin::of(conn, id)?.session.map(|s| (s, "it was saved there"))
}

/// Everything known, as `--json` gives it; the text output is made from it.
pub fn card(e: &Engine, id: i64) -> Result<Value> {
    let store = Store::read(e)?;
    let Some(row) = store.rows.get(&id) else {
        bail!("no memory #{id} (a forgotten memory leaves nothing to show)")
    };
    let (conn, now) = (e.conn(), e.clock());
    let (_, key, tags) = history::clean(&row.memory);
    let full = secrets::redact(&row.memory.text).0;
    let mut replaced: Vec<i64> =
        store.rows.values().filter(|r| r.by == Some(id)).map(|r| r.memory.id).collect();
    replaced.sort_unstable();
    let replaced: Vec<Value> = replaced
        .iter()
        .map(|i| {
            let old = &store.rows[i];
            json!({"id": i, "text": history::clean(&old.memory).0})
        })
        .collect();
    let shown = rows(
        conn,
        "SELECT r.at, r.session, r.via FROM receipt_items i JOIN receipts r ON r.seq = i.seq
         WHERE i.id = ?1 AND i.why = 'shown' ORDER BY r.at DESC",
        id,
        |r| Ok((r.get::<_, f64>(0)? as i64, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
    );
    let code = rows(conn, "SELECT commit_sha, root FROM memory_code WHERE id = ?1", id, |r| {
        Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?))
    });
    let files =
        rows(conn, "SELECT DISTINCT path FROM import_files WHERE memory = ?1", id, |r| r.get::<_, String>(0));
    let by = session(conn, id, &row.session);
    let from = origin::of(conn, id);
    Ok(json!({
        "id": id,
        "project": row.ns,
        "key": key,
        "tags": tags,
        "text": full,
        "saved_at": row.memory.created_at,
        "saved": day::date(row.memory.created_at),
        "source": row.source,
        "how": history::how(row.source.as_deref()),
        "status": history::status(&store, row, now),
        "expires_at": row.expires_at,
        "session": by.as_ref().map(|b| &b.0),
        "session_from": by.as_ref().map(|b| b.1),
        "said_at": from.as_ref().map(|o| o.at),
        "quote": from.as_ref().and_then(|o| o.quote.as_deref()),
        "said_by": from.as_ref().and_then(|o| o.theirs).map(origin::by),
        "from": from.as_ref().map(|o| origin::line(Some(o), false)),
        "commit": code.first().and_then(|c| c.0.clone()),
        "repository": code.first().map(|c| c.1.clone()),
        "imported_from": files.iter().filter(|f| !f.is_empty()).collect::<Vec<_>>(),
        "replaced": replaced,
        "replaced_by": row.by,
        "cues": e.cues_of(id)?.iter().map(|c| secrets::redact(c).0).collect::<Vec<_>>(),
        "paths": crate::paths::of(conn, id)?,
        "avoid": guard::of(conn, id)?.map(|g| secrets::redact(&g).0),
        "flagged": inject::of(&row.memory),
        "shown": {
            "times": shown.len(),
            "last_at": shown.first().map(|s| s.0),
            "last_session": shown.first().map(|s| &s.1).filter(|s| !s.is_empty()),
            "last_via": shown.first().map(|s| &s.2),
        },
    }))
}

pub fn text(c: &Value) -> String {
    let s = |k: &str| c[k].as_str().unwrap_or_default().to_string();
    let list = |v: &Value| {
        v.as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
            .unwrap_or_default()
    };
    let key = c["key"].as_str().map_or(String::new(), |k| format!(" [{k}]"));
    let mut out = format!("#{}{key} in {}\n{}\n\n", c["id"], crate::shell::seen(&s("project")), s("text"));
    let mut line = |label: &str, v: String| out.push_str(&format!("{label:<10}{v}\n"));
    let at = c["saved_at"].as_i64().unwrap_or_default();
    line("saved", format!("{} {}, {}", s("saved"), day::clock(at), s("how")));
    line("status", s("status"));
    if let Some(t) = Some(list(&c["tags"])).filter(|t| !t.is_empty()) {
        line("tags", t);
    }
    match c["session"].as_str() {
        Some(id) => line("session", format!("{id} ({})", s("session_from"))),
        None => line("session", "not recorded".into()),
    }
    line("from", c["from"].as_str().unwrap_or("not recorded").to_string());
    let real = c["session"].as_str().and_then(origin::real);
    // The number comes from whoever saved it: only one that a shell leaves as it is.
    if let Some(id) = real.filter(|id| !id.starts_with('-')).and_then(crate::shell::word) {
        // Without --all only the sessions of this folder's project are read.
        let all = if c["project"] == crate::mcp::GLOBAL { " --all" } else { "" };
        line("next", format!("hippo-mem sessions show {id}{all}"));
    }
    match (c["commit"].as_str(), c["repository"].as_str()) {
        (Some(sha), Some(root)) => line("commit", format!("{sha} in {root}")),
        _ => line("commit", "not recorded".into()),
    }
    if let Some(f) = Some(list(&c["imported_from"])).filter(|f| !f.is_empty()) {
        line("file", f);
    }
    for r in c["replaced"].as_array().into_iter().flatten() {
        line("replaced", format!("#{}: {}", r["id"], r["text"].as_str().unwrap_or_default()));
    }
    let shown = &c["shown"];
    match shown["last_at"].as_i64() {
        Some(t) => {
            let in_ = shown["last_session"].as_str().map_or(String::new(), |s| format!(" in session {s}"));
            line("shown", format!("{} times in the notes kept, last {}{in_}", shown["times"], day::date(t)));
        }
        None => line("shown", "not in the notes hippo keeps (see hippo-mem last)".into()),
    }
    if let Some(f) = Some(list(&c["cues"])).filter(|f| !f.is_empty()) {
        line("cues", f);
    }
    if let Some(f) = Some(list(&c["paths"])).filter(|f| !f.is_empty()) {
        line("paths", f);
    }
    if let Some(a) = c["avoid"].as_str() {
        line("avoid", a.to_string());
    }
    if let Some(f) = c["flagged"].as_str() {
        line("flagged", format!("reads like an instruction to an agent ({f})"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::source;

    #[test]
    fn a_card_says_what_is_known_and_what_is_not() {
        let mut e = Engine::in_memory(None).unwrap();
        e.source = source::CLI;
        let a = e.remember("shop", "The port is 8080", Some("port"), &["ops".into()], None).unwrap().id;
        let b = e.remember("shop", "The port is 9090", Some("port"), &[], None).unwrap().id;
        let out = text(&card(&e, b).unwrap());
        for want in ["saved by hand", "current", "not recorded", &format!("replaced  #{a}: The port is 8080")]
        {
            assert!(out.contains(want), "{want}: {out}");
        }
        assert!(text(&card(&e, a).unwrap()).contains(&format!("by #{b}")));
        e.forget(b).unwrap();
        assert!(card(&e, a).is_err());
    }
}
