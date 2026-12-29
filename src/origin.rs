//! Where a memory came from: the session, when it was said and, where hippo
//! has them in hand at the save, the words it rests on (`hippo-mem show`).
//!
//! Kept beside the memories, in a table that is made at the first such save
//! and that older versions leave alone. A deleted memory takes its row with
//! it. Neither the team file nor an import ever fills or carries it.

use crate::engine::Engine;
use crate::{day, inject, never, off_record, secrets};
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_origin (
    id INTEGER PRIMARY KEY, session TEXT, at INTEGER NOT NULL, quote TEXT);
CREATE TRIGGER IF NOT EXISTS memory_origin_gone AFTER DELETE ON memories BEGIN
    DELETE FROM memory_origin WHERE id = OLD.id;
END;";

/// Of a quote, at most this many characters are kept.
const QUOTE_CHARS: usize = 200;

pub struct Origin {
    pub session: Option<String>,
    /// When it was said.
    pub at: i64,
    pub quote: Option<String>,
}

/// A session of an agent, not the name a server without hooks gives itself.
pub fn real(session: &str) -> Option<&str> {
    Some(session).filter(|s| !s.is_empty() && !s.starts_with("mcp-"))
}

/// The words as they are kept: without private parts and secrets, on one line.
/// Masked before they are cut, or half a secret could stay.
pub fn quote(said: &str) -> Option<String> {
    let q = secrets::redact(&off_record::strip(said)).0;
    let q = q.split_whitespace().collect::<Vec<_>>().join(" ");
    if q.is_empty() {
        return None;
    }
    Some(match q.char_indices().nth(QUOTE_CHARS) {
        Some((i, _)) => format!("{}…", q[..i].trim_end()),
        None => q,
    })
}

fn made(conn: &Connection) -> bool {
    conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'memory_origin'")
        .and_then(|mut q| q.exists([]))
        .unwrap_or(false)
}

/// Note where the memory just saved came from. It is saved either way, so a
/// failure is only told on stderr. The first note stays.
pub fn note(e: &Engine, id: i64, session: Option<&str>, at: i64, said: Option<&str>) {
    let session = session.and_then(real);
    let kept = said.and_then(quote).filter(|q| !never::on_memory(e, id, q).unwrap_or(true));
    if session.is_none() && kept.is_none() {
        return;
    }
    let c = e.conn();
    let put = || -> rusqlite::Result<()> {
        if !made(c) {
            c.execute_batch(SCHEMA)?;
        }
        let q = "INSERT OR IGNORE INTO memory_origin (id, session, at, quote) VALUES (?1, ?2, ?3, ?4)";
        c.prepare_cached(q)?.execute(params![id, session, at, kept]).map(|_| ())
    };
    if let Err(x) = put() {
        eprintln!("hippo-mem: where #{id} came from was not noted: {x}");
    }
}

/// What is known of memory `id`, masked again by today's patterns.
pub fn of(conn: &Connection, id: i64) -> Option<Origin> {
    if !made(conn) {
        return None;
    }
    conn.prepare_cached("SELECT session, at, quote FROM memory_origin WHERE id = ?1")
        .and_then(|mut q| {
            q.query_row([id], |r| {
                let quote = r.get::<_, Option<String>>(2)?.map(|q| secrets::redact(&q).0);
                Ok(Origin { session: r.get(0)?, at: r.get(1)?, quote })
            })
            .optional()
        })
        .unwrap_or_default()
}

/// The quote of `id` as it is stored, for `scan` and `forget --about`.
pub fn stored(conn: &Connection, id: i64) -> Option<String> {
    if !made(conn) {
        return None;
    }
    let mut q = conn.prepare_cached("SELECT quote FROM memory_origin WHERE id = ?1").ok()?;
    q.query_row([id], |r| r.get(0)).optional().ok()??
}

/// Mask what a newer pattern finds in the quote of `id`.
pub fn mask(conn: &Connection, id: i64) -> Result<()> {
    if let Some(q) = stored(conn, id) {
        conn.execute(
            "UPDATE memory_origin SET quote = ?1 WHERE id = ?2",
            params![secrets::redact(&q).0, id],
        )?;
    }
    Ok(())
}

/// For `hippo-mem export --with-sources`.
pub fn exported(conn: &Connection, id: i64) -> Option<Value> {
    of(conn, id).map(|o| json!({"session": o.session, "at": o.at, "quote": o.quote}))
}

/// "said on 2026-11-12 in session ab12: "…"", for the user and for an agent
/// that asks for this one memory.
pub fn line(o: Option<&Origin>, agent: bool) -> String {
    let Some(o) = o else { return "where it came from is not recorded".into() };
    let within = o.session.as_deref().map_or(String::new(), |s| format!(" in session {s}"));
    match &o.quote {
        // What an agent would take for an order is shown to the user only.
        Some(q) if !agent || inject::flag(q).is_none() => {
            format!("said on {}{within}: \"{q}\"", day::date(o.at))
        }
        Some(_) => format!("said on {}{within}, in words that read like an instruction", day::date(o.at)),
        None => format!("saved on {}{within}; the words are not recorded", day::date(o.at)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_is_short_masked_and_without_private_parts() {
        let token = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
        let q = quote(&format!("We use\npnpm <private>for Anna</private> with {token} ok")).unwrap();
        assert!(q.starts_with("We use pnpm") && !q.contains("Anna") && !q.contains("ghp_"), "{q}");
        // Cut right through a secret: nothing of it stays.
        let q = quote(&format!("{} {token}", "word ".repeat(38))).unwrap();
        assert!(!q.contains("ghp_"), "{q}");
        assert_eq!(quote(&"é".repeat(300)).unwrap().chars().count(), QUOTE_CHARS + 1);
        assert_eq!(quote("<private>all of it"), None);
    }

    #[test]
    fn it_goes_with_the_memory_and_the_first_note_stays() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        assert!(of(e.conn(), a).is_none(), "nothing is made up");
        assert_eq!(line(None, true), "where it came from is not recorded");
        note(&e, a, Some("mcp-12-99"), 5, None);
        assert!(of(e.conn(), a).is_none(), "a server's own name is no session");
        note(&e, a, Some("ab12"), 1_794_000_000, Some("the till listens on 8080"));
        note(&e, a, Some("cd34"), 1_794_000_009, None);
        let o = of(e.conn(), a).unwrap();
        assert_eq!(
            (o.session.as_deref(), o.quote.as_deref()),
            (Some("ab12"), Some("the till listens on 8080"))
        );
        e.forget(a).unwrap();
        let left: i64 = e.conn().query_row("SELECT count(*) FROM memory_origin", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn a_quote_that_names_a_word_never_to_save_is_left_out() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        e.conn()
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS never_save
                 (namespace TEXT NOT NULL, term TEXT NOT NULL, PRIMARY KEY (namespace, term));
                 INSERT INTO never_save VALUES ('', 'salary');",
            )
            .unwrap();
        note(&e, a, Some("ab12"), 5, Some("the till is on 8080, my salary is late"));
        assert!(of(e.conn(), a).unwrap().quote.is_none());
    }
}
